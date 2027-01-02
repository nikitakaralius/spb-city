//! Бой: самолёт, парашют, круг, самокаты, общие машины, аптечки, места и победа. Сами правила в `play::battle`.
//! В городе эта же часть держит парапланы и истребитель.

mod arena;
mod crossing;
mod orders;
mod show;
mod sky;

pub use crossing::cross;

use crate::input::{InputEvent, MouseButton};
use crate::part::{Part, Setup};
use crate::parts::player::{News, act};
use crate::screen::command::Command;
use crate::screen::pages::Page;
use crate::world::World;
use arena::within;
use play::battle::story::{Screen, StoryKey};
use play::battle::zone::WallLayer;
use play::battle::{self, BattleView};
use play::health::feet::FeetEvent;
use play::net::protocol::Phase;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::stage::Stage;
use shared::js;
use shared::motion::PlayerMode;
use sky::Sky;
use world::player::{Hold, Place, RideSpot};

const LONGEST_STEP: f64 = 0.1;
/// Под этими именами уроки лежат и у старой игры.
const JUMP_LESSON: &str = "lesson-jump";
const SCOOTER_LESSON: &str = "lesson-scooter";

/// Что игрок уже умеет, подсказывать не надо.
#[derive(Clone, Copy, Debug, Default)]
struct Lessons {
    knows_jump: bool,
    knows_scooter: bool,
}

pub struct Battle {
    /// Сам бой. Нет в городе; пусто и пока он сам шагает.
    pub fight: Option<Box<battle::Battle>>,
    /// Что показали в прошлом шаге.
    pub view: BattleView,
    /// Игрока переносят на сбор: прыжок отменится, если сбор кончился раньше.
    is_gathering: bool,
    lessons: Lessons,
    wall: WallLayer,
    scooters: battle::scooters::ScooterLayers,
    pub sky: Sky,
}

impl Battle {
    pub fn new(setup: &mut Setup) -> Self {
        let has_learnt = |name| setup.platform.storage.get(name).is_some();
        Self {
            fight: None,
            view: BattleView::default(),
            is_gathering: false,
            lessons: Lessons { knows_jump: has_learnt(JUMP_LESSON), knows_scooter: has_learnt(SCOOTER_LESSON) },
            wall: WallLayer::default(),
            scooters: battle::scooters::ScooterLayers::default(),
            sky: Sky::default(),
        }
    }

    /// Новости сервера доходят до боя. В городе они ему не нужны.
    pub fn listen(world: &mut World) {
        for message in std::mem::take(&mut world.net.messages) {
            within(world, |fight, arena, orders| fight.receive(&message, arena, orders));
        }
    }
}

/// Заводит бой: до первого слова сервера ящики закрыты, а игрока нельзя ранить.
fn begin(world: &mut World) {
    let Some(mut gun) = world.weapon.lend() else { return };
    world.battle.fight = Some(Box::new(battle::Battle::new(&mut gun, &mut world.player.health)));
    world.weapon.give_back(gun);
}

fn story_key(code: &str) -> Option<StoryKey> {
    match code {
        "Enter" => Some(StoryKey::Enter),
        "Space" => Some(StoryKey::Space),
        "KeyI" => Some(StoryKey::Invite),
        "KeyA" | "ArrowLeft" => Some(StoryKey::Left),
        "KeyD" | "ArrowRight" => Some(StoryKey::Right),
        "Slash" => Some(StoryKey::Slash),
        _ => None,
    }
}

fn is_benched(world: &World) -> bool {
    world.weapon.gun().is_some_and(|gun| gun.bench_view(&crate::parts::weapon::sight_of(world)).is_some())
}

/// Клавиша экрана боя, самоката или аптечки. true: до игры она не доходит.
fn press(world: &mut World, code: &str, is_repeat: bool) -> bool {
    if let Some(key) = story_key(code)
        && !is_benched(world)
        && within(world, |fight, arena, orders| fight.press_key(key, is_repeat, arena, orders)) == Some(true)
    {
        return true;
    }
    if is_repeat || world.input.is_any_down(&["ControlLeft", "ControlRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight"]) {
        return false;
    }
    match code {
        "KeyF" if world.player.body.hold == Hold::Free && !world.input.is_any_down(&["ShiftLeft", "ShiftRight"]) => {
            within(world, |fight, arena, orders| fight.press_scooter(arena, orders)) == Some(true)
        }
        "Digit4" if !world.net.is_cabin_open() => within(world, |fight, arena, _| fight.press_heal(arena)).is_some(),
        _ => false,
    }
}

/// Самолёт или тот, за кем игрок наблюдает, везёт его сам.
fn ride(world: &mut World, dt: f64) {
    let Some(spot) = spot_of(world) else { return };
    let input = crate::parts::player::held(&world.input);
    act(world, dt, input, |body, moment| body.step_ride(moment, &spot));
}

/// Где сейчас место, в котором едет игрок.
fn spot_of(world: &mut World) -> Option<RideSpot> {
    let fight = world.battle.fight.take()?;
    let spot = arena::in_town(world, |town| fight.story.ride(town));
    world.battle.fight = Some(fight);
    let battle::story::RideSpot { x, y, height, yaw, distance, up, can_jump } = spot?;
    Some(RideSpot { place: Place { x, y, height }, yaw, distance: Some(distance), up: Some(up), can_jump })
}

fn step_fight(world: &mut World, dt: f64) {
    Battle::listen(world);
    if world.screen.page() == Page::Start {
        return;
    }
    let has_left = world.player.news.iter().any(|news| matches!(news, News::Feet(FeetEvent::LeaveScooter)));
    if has_left {
        within(world, |fight, arena, orders| fight.leave_scooter(arena, orders));
    }
    if let Some(number) = world.car.asked.take() {
        within(world, |fight, arena, orders| fight.ask_car(number, arena, orders));
    }
    while let Some(action) = world.screen.take(|command| if let Command::Fight(action) = command { Some(*action) } else { None }) {
        within(world, |fight, arena, orders| fight.act(action, arena, orders));
    }
    while let Some(is_held) = world.screen.take(|command| if let Command::HoldFinish(is_held) = command { Some(*is_held) } else { None }) {
        if let Some(fight) = &mut world.battle.fight {
            let button = &mut fight.story.finish;
            if is_held { button.press(world.moment.now) } else { button.release() }
        }
    }
    if let (Some(is_copied), Some(fight)) = (world.platform.home.copied(), &mut world.battle.fight) {
        fight.story.note_invite(is_copied, world.moment.now);
    }
    if let Some(view) = within(world, |fight, arena, orders| fight.step(arena, js::min(LONGEST_STEP, dt), orders)) {
        world.car.advice = view.advice;
        world.battle.view = view;
    }
    follow(world);
}

/// Что из состояния боя нужно соседям.
fn follow(world: &mut World) {
    let body = world.player.as_body();
    let World { battle, player, input, net, streets, .. } = world;
    let Some(fight) = &battle.fight else { return };
    player.scene.is_out = player.health.life.is_out();
    player.scene.is_fighting = fight.story.screen() == Some(Screen::Fight);
    if battle.is_gathering && fight.round.phase() != Some(Phase::Gathering) {
        player.body.cancel_jump();
        battle.is_gathering = false;
    }
    if fight.loot.holds_steps(&body) {
        input.release(&["ShiftLeft", "ShiftRight"]);
    }
    // цвет общей машины один, кто бы её ни вёл
    for (owner, id) in net.session.iter().flat_map(|session| session.cars.ids()) {
        let number = fight.garage.number_of(owner.target).filter(|_| owner.officer == 0);
        if let (Some(number), Some(car)) = (number, streets.standing.get_mut(id)) {
            car.color_seed = world::traffic::fleet::color_of_number(number);
        }
    }
}

impl Part for Battle {
    fn connect(world: &mut World, _: &mut Stage) {
        if world.launch.is_battle {
            begin(world);
        }
    }

    fn handle(world: &mut World, _: &mut Stage, event: &InputEvent) -> bool {
        if world.screen.page() != Page::Game || world.player.is_led {
            return false;
        }
        match event {
            InputEvent::KeyDown { code, is_repeat } if world.launch.is_battle => press(world, code, *is_repeat),
            InputEvent::KeyDown { code, is_repeat: false } => sky::press(world, code),
            InputEvent::MouseDown(MouseButton::Left) => sky::hold(world, true),
            InputEvent::MouseUp(MouseButton::Left) | InputEvent::Focused(false) => sky::hold(world, false),
            _ => false,
        }
    }

    fn walk(world: &mut World, _: &mut Stage, dt: f64) {
        if world.player.mode == PlayerMode::Plane {
            ride(world, dt);
            world.player.is_moved = true;
        }
        sky::fly(world, dt);
    }

    fn adjust_camera(world: &mut World, camera: &mut Camera) {
        sky::adjust_camera(world, camera);
    }

    fn show(world: &mut World, stage: &mut Stage, _: &FrameView, _: &Camera, _: f64) {
        show::show(world, stage);
    }

    fn step(world: &mut World, _: &mut Stage, dt: f64) {
        if world.battle.fight.is_some() {
            step_fight(world, dt);
        } else {
            sky::step(world, js::min(LONGEST_STEP, dt));
            world.net.messages.clear();
        }
        let is_ridden = world.player.mode == PlayerMode::Plane && world.player.body.ride.can_jump;
        world.screen.shown.can_leave_plane = is_ridden;
        show::report(world);
    }
}
