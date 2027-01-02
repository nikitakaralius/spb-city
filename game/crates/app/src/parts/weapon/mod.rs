//! Оружие: в руках, на земле и в ящиках. Сами правила в `play::weapon`.

mod hands;
mod models;

use super::field::{Field, fork};
use crate::input::{InputEvent, MouseButton};
use crate::part::{Part, Setup};
use crate::screen::pages::Page;
use crate::world::World;
use models::Rack;
use play::kill::{Kill, KillMark};
use play::shots::Thud;
use play::weapon::city::{Bearer, Heard, Moment, Sight};
use play::weapon::crates::Cell;
use play::weapon::gun::{Gun, ShotReport};
use play::weapon::input::{Button, Key, KeyPress};
use play::weapon::lean::Footing;
use play::weapon::light::SkyColors;
use play::weapon::names::WeaponName;
use play::weapon::on_ground::GroundLayers;
use play::weapon::overlay::GunOverlay;
use play::weapon::pack::Pack;
use play::weapon::projection::Size;
use play::weapon::quads::Tracer;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::sky::sun_direction;
use render::stage::Stage;
use shared::math::Vec3;
use shared::view::CameraMatrices;

/// Звуки никто не забирает: дальше их не копят.
const MOST_NOISES: usize = 64;

/// Что услышать от стрельбы.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Noise {
    Gun(Heard),
    /// пуля просвистела у уха
    Whizz {
        closeness: f64,
        pan: f64,
    },
    /// пуля во что-то попала
    Thud {
        thud: Thud,
        loudness: f64,
    },
}

/// Просьба к серверу. Ответ он шлёт в [`Gun::open_crate`] и [`Gun::lift_things`].
#[derive(Clone, Debug)]
pub enum Plea {
    Crate(Cell),
    Things { number: u32, pack: Pack, left: Option<WeaponName> },
}

/// Руки игрока и всё, что из них стреляет.
pub struct Weapon {
    /// пусто, пока оружие само стреляет: тогда его берут через [`with_gun`]
    gun: Option<Box<Gun>>,
    /// что услышать в этом кадре; забирает звук
    pub noises: Vec<Noise>,
    /// есть ли сервер: без него ящики открываются сами; кладёт сеть
    pub is_online: bool,
    /// выстрелы игрока; забирает сеть
    pub reports: Vec<ShotReport>,
    /// просьбы к серверу; забирает сеть
    pub pleas: Vec<Plea>,
    pub kill_mark: KillMark,
    /// игрок кого-то убил: звук ещё не сыграл
    pub is_kill_new: bool,
    rack: Rack,
    camera: CameraMatrices,
    /// чужие следы пуль: лягут в картинку со следующим шагом
    tracers: Vec<Tracer>,
    overlay: GunOverlay,
    ground: GroundLayers,
    is_occupied: bool,
}

impl Weapon {
    pub fn new(setup: &mut Setup) -> Self {
        Self {
            gun: Some(Box::new(Gun::start(setup.launch.is_battle, 0.))),
            noises: vec![],
            is_online: false,
            reports: vec![],
            pleas: vec![],
            kill_mark: KillMark::default(),
            is_kill_new: false,
            rack: Rack::default(),
            camera: CameraMatrices::default(),
            tracers: vec![],
            overlay: GunOverlay::new(&mut setup.stage.scene.store),
            ground: GroundLayers::default(),
            is_occupied: true,
        }
    }

    /// Пусто, пока оружие само стреляет.
    pub fn gun(&self) -> Option<&Gun> {
        self.gun.as_deref()
    }

    /// Отдаёт оружие правилам боя. Вернуть его надо в том же шаге.
    pub fn lend(&mut self) -> Option<Box<Gun>> {
        self.gun.take()
    }

    pub fn give_back(&mut self, gun: Box<Gun>) {
        self.gun = Some(gun);
    }

    /// Начинает заново: в бою сначала нет ничего.
    pub fn start_over(&mut self, is_battle: bool, now: f64) {
        self.gun = Some(Box::new(Gun::start(is_battle, now)));
        self.reports.clear();
        self.pleas.clear();
        (self.kill_mark, self.is_kill_new) = (KillMark::default(), false);
    }

    pub fn hear(&mut self, noise: Noise) {
        if self.noises.len() < MOST_NOISES {
            self.noises.push(noise);
        }
    }

    pub fn add_tracers(&mut self, tracers: Vec<Tracer>) {
        self.tracers.extend(tracers);
    }

    /// false: сервера нет, решай сам.
    pub fn ask_crate(&mut self, cell: Cell) -> bool {
        self.is_online && self.plead(Plea::Crate(cell))
    }

    pub fn ask_things(&mut self, number: u32, pack: &Pack, left: Option<WeaponName>) -> bool {
        self.is_online && self.plead(Plea::Things { number, pack: pack.clone(), left })
    }

    fn plead(&mut self, plea: Plea) -> bool {
        self.pleas.push(plea);
        true
    }

    /// Череп и очки за убийство.
    pub fn show_kill(&mut self, kill: &Kill, now: f64) {
        self.kill_mark.show(kill, now);
        self.is_kill_new = true;
    }
}

/// Руки заняты не оружием: игра ещё не началась, открыта карта, игрок ранен насмерть. В меню и настройках оружие остаётся видно.
fn is_occupied(world: &World) -> bool {
    matches!(world.screen.page(), Page::Start | Page::Map) || !world.player.health.life.has_control()
}

/// Чем и на что смотрит игрок. Камера прошлого кадра, как и в старой игре.
pub fn sight_of(world: &World) -> Sight {
    let sky = world.outdoors.day.sky();
    let colors = |[r, g, b]: [f64; 3]| Vec3::new(r, g, b);
    Sight {
        camera: world.weapon.camera,
        screen: Size { width: world.window.width, height: world.window.height },
        sun: sun_direction(sky.azimuth, sky.elevation),
        sky: SkyColors { sun: colors(sky.sun), top: colors(sky.ambient_top), bottom: colors(sky.ambient_bottom) },
        is_touch: world.platform.is_mobile,
        is_pointer_locked: world.input.is_captured,
    }
}

fn bearer(world: &World) -> Bearer {
    let (player, feet) = (&world.player, &world.player.feet);
    let bearer = hands::bearer_of(&player.as_body(), is_occupied(world));
    let footing = Footing { crouched: feet.crouched(), sliding: feet.sliding(), ..bearer.footing };
    Bearer { velocity: player.velocity, footing, ..bearer }
}

/// Даёт оружию дело в городе. Пусто, если оно уже занято.
pub fn with_gun<T>(world: &mut World, work: impl FnOnce(&mut Gun, &mut Moment<'_>) -> T) -> Option<T> {
    let mut gun = world.weapon.gun.take()?;
    let (sight, now) = (sight_of(world), world.moment.now);
    let mut bearer = bearer(world);
    let mut random = fork(&mut world.random);
    let mut field = Field::new(world);
    let mut moment = Moment { city: &mut field, random: &mut random, player: &mut bearer, sight: &sight, now };
    let answer = work(&mut gun, &mut moment);
    (world.player.yaw, world.player.pitch) = (bearer.look.yaw, bearer.look.pitch);
    world.weapon.gun = Some(gun);
    Some(answer)
}

fn press_key(world: &mut World, code: &str, is_repeat: bool) -> bool {
    let Some(key) = Key::from_code(code) else { return false };
    let is_typed = world.input.is_any_down(&["ControlLeft", "ControlRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight"]);
    let press = KeyPress { is_repeat, is_typed, is_menu_open: world.screen.page() != Page::Game, ..KeyPress::new(key) };
    with_gun(world, |gun, moment| gun.key_down(moment, press)).unwrap_or(false)
}

fn button_of(button: MouseButton) -> Option<Button> {
    match button {
        MouseButton::Left => Some(Button::Fire),
        MouseButton::Right => Some(Button::Aim),
        MouseButton::Middle => None,
    }
}

impl Part for Weapon {
    fn handle(world: &mut World, _: &mut Stage, event: &InputEvent) -> bool {
        match event {
            InputEvent::KeyDown { code, is_repeat } => return press_key(world, code, *is_repeat),
            InputEvent::KeyUp { code } => {
                if let Some(key) = Key::from_code(code) {
                    with_gun(world, |gun, moment| gun.key_up(moment, key));
                }
            }
            InputEvent::MouseDown(button) => {
                let taken = button_of(*button).and_then(|button| {
                    with_gun(world, |gun, moment| {
                        let owns = gun.owns_mouse(moment);
                        gun.button_down(moment, button);
                        owns
                    })
                });
                return taken.unwrap_or(false);
            }
            InputEvent::MouseUp(button) => {
                if let Some(button) = button_of(*button) {
                    with_gun(world, |gun, moment| gun.button_up(moment, button));
                }
            }
            InputEvent::Look { dx, dy } => {
                with_gun(world, |gun, moment| gun.move_pointer(moment, [*dx, *dy]));
            }
            InputEvent::Wheel(delta) => {
                with_gun(world, |gun, moment| gun.wheel(moment, *delta));
            }
            InputEvent::Focused(false) | InputEvent::Captured(false) => {
                if let Some(gun) = &mut world.weapon.gun {
                    gun.blur();
                }
            }
            _ => {}
        }
        false
    }

    fn stream(world: &mut World, _: &mut Stage, _: f64) {
        world.weapon.is_occupied = is_occupied(world);
        if let Err(failure) = world.weapon.rack.step(&*world.platform.files) {
            world.screen.say(format!("Оружия не видно: {failure}"), world.moment.now);
        }
    }

    fn left(world: &World, _: &Stage) -> usize {
        usize::from(world.weapon.rack.is_waiting())
    }

    fn adjust_camera(world: &mut World, camera: &mut Camera) {
        let bearer = bearer(world);
        let Some(gun) = &world.weapon.gun else { return };
        let [pitch, yaw, roll] = camera.angles();
        let (angles, zoom) = gun.shake(&bearer, Vec3::new(pitch, yaw, roll));
        camera.set_angles(angles.to_array());
        camera.set_fov(camera.fov() * zoom);
    }

    fn show(world: &mut World, stage: &mut Stage, _: &FrameView, camera: &Camera, _: f64) {
        let Weapon { gun, rack, ground, camera: seen, .. } = &mut world.weapon;
        *seen = CameraMatrices { world: camera.world, projection: camera.projection };
        if let (Some(gun), Some(models)) = (gun, rack.models()) {
            ground.show(&mut stage.scene, gun, models, [world.player.x, world.player.y]);
        }
    }

    fn step(world: &mut World, stage: &mut Stage, _: f64) {
        with_gun(world, |gun, moment| gun.step(moment));
        let sight = sight_of(world);
        let World { weapon, screen, player, moment, .. } = world;
        let Weapon { gun: Some(gun), overlay, rack, tracers, reports, is_online, kill_mark, .. } = weapon else { return };
        gun.add_tracers(tracers.drain(..));
        reports.extend(gun.take_reports());
        if !*is_online {
            reports.clear();
        }
        let shown = &mut screen.shown;
        shown.weapon = Some(gun.hud.clone());
        shown.bench = gun.name().zip(gun.bench_view(&sight));
        shown.search = gun.search_view(&sight);
        shown.kill = kill_mark.is_shown(moment.now).then(|| kill_mark.clone());
        let finds = gun.finds_on_map([player.x, player.y]);
        let yaw = player.yaw;
        shown.mini_marks.push(Box::new(move |canvas, scale, edge| finds.draw(canvas, yaw, scale, edge)));
        let Stage { renderer, scene, .. } = stage;
        overlay.prepare(renderer, &mut scene.store);
        if let Some(models) = rack.models() {
            shown.models = Some(models.clone());
            if let Some(picture) = &gun.picture {
                overlay.arrange(&mut scene.store, models, picture);
                shown.gun = Some(overlay.scene());
            }
        }
    }

    fn sleep(world: &mut World, is_asleep: bool) {
        if let Some(gun) = world.weapon.gun.as_mut().filter(|_| is_asleep) {
            gun.blur();
        }
    }
}
