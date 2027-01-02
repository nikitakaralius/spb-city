//! Порядок кадра. Кто за кем шагает, видно только здесь; от порядка зависят и картинка, и случайные числа.
//!
//! Образец: `client/src/engine/page/boot/startup/frame-loop.ts`, `visible-city.ts`, `render/render-frame.ts` и `client/src/game.ts`.

use crate::input::InputEvent;
use crate::part::{Part, TrackWalker};
use crate::parts::battle::Battle;
use crate::parts::car::Car;
use crate::parts::net::Net;
use crate::parts::outdoors::Outdoors;
use crate::parts::people::People;
use crate::parts::player::Player;
use crate::parts::police::Police;
use crate::parts::props::Props;
use crate::parts::screen::Screen;
use crate::parts::sights::Sights;
use crate::parts::sound::Sound;
use crate::parts::streets::Streets;
use crate::parts::town::Town;
use crate::parts::weapon::Weapon;
use crate::world::World;
use gpu::scene::TargetKey;
use render::camera::Camera;
use render::camera_rig::CameraPose;
use render::frame::{FrameWorld, MovingVehicle, OwnVehicle, PanoramaWish};
use render::frame_view::FrameView;
use render::post::{PostPipeline, VehicleTrack};
use render::stage::Stage;
use shared::math::{Mat4, Vec3};

/// Зовёт одну и ту же функцию у частей в этом порядке.
macro_rules! in_order {
    ($hook:ident $arguments:tt: $($part:ident),+ $(,)?) => {
        $(<$part as Part>::$hook $arguments;)+
    };
}

pub fn connect(world: &mut World, stage: &mut Stage) {
    in_order!(connect(world, stage): Town, Sights, Outdoors, Player, Car, Streets, People, Weapon, Police, Battle, Net, Sound, Screen);
}

/// Кому достаётся ввод: сначала меню и приборам, последним городу.
pub fn handle(world: &mut World, stage: &mut Stage, event: &InputEvent) {
    world.sound.wake_by(event);
    let order: [fn(&mut World, &mut Stage, &InputEvent) -> bool; 13] = [
        Screen::handle,
        Battle::handle,
        Net::handle,
        Weapon::handle,
        Car::handle,
        Player::handle,
        Police::handle,
        People::handle,
        Streets::handle,
        Outdoors::handle,
        Sights::handle,
        Town::handle,
        Sound::handle,
    ];
    let mut is_taken = false;
    for take in order {
        if take(world, stage, event) && !event.is_for_all() {
            is_taken = true;
            break;
        }
    }
    world.input.note(event, is_taken);
}

/// Игрок двигается: `movePlayer`. Сеть и бой могут держать его, дальше его ведёт один из режимов.
pub fn walk(world: &mut World, stage: &mut Stage, dt: f64) {
    in_order!(walk(world, stage, dt): Battle, Net, Player, Car);
}

/// Всё остальное до рисования.
pub fn before_frame(world: &mut World, stage: &mut Stage, dt: f64) {
    // assembleArrivedTiles, stepBuildQueue, streamTiles
    in_order!(stream(world, stage, dt): Town, Sights, Streets, People, Car, Weapon, Net, Screen);
    if world.is_veiled {
        return;
    }
    // stepVisibleCity: мосты, вода, стены, машины, люди, вещи вокруг игрока, его машина, остальные игроки
    in_order!(live(world, stage, dt): Sights, Outdoors, Town, Streets, People, Props, Player, Car, Net, Battle, Weapon, Police);
}

/// Всё, что после картинки города: подписки `everyFrame` из `game.ts`, в том же порядке.
pub fn after_frame(world: &mut World, stage: &mut Stage, dt: f64) {
    in_order!(step(world, stage, dt): People, Car, Player, Weapon, Police, Net, Battle, Streets, Town, Sights, Outdoors, Sound, Screen);
    // руки с оружием под приборами
    in_order!(draw_over(world, stage, dt): Weapon, Battle, Net, Screen);
}

/// Складывает ответы всех частей.
macro_rules! sum_of {
    ($hook:ident $arguments:tt: $($part:ident),+ $(,)?) => {
        0 $(+ <$part as Part>::$hook $arguments)+
    };
}

pub fn left(world: &World, stage: &Stage) -> usize {
    sum_of!(left(world, stage): Town, Sights, Outdoors, Player, Car, Streets, People, Weapon, Police, Battle, Net, Sound, Screen)
}

pub fn left_to_enter(world: &World, stage: &Stage) -> usize {
    sum_of!(left_to_enter(world, stage): Town, Sights, Outdoors, Player, Car, Streets, People, Weapon, Police, Battle, Net, Sound, Screen)
}

pub fn arrive(world: &mut World, stage: &mut Stage) {
    in_order!(arrive(world, stage): Town, Sights, Outdoors, Player, Car, Streets, People, Weapon, Police, Battle, Net, Sound, Screen);
}

pub fn sleep(world: &mut World, is_asleep: bool) {
    in_order!(sleep(world, is_asleep): Net, Weapon, Car, Player, Sound, Screen);
}

/// Игру спрятали, кадров нет: новости сервера разбирают и без них.
pub fn listen(world: &mut World) {
    Net::listen(world);
    Battle::listen(world);
}

/// Кадр города. Порядок самих мест задаёт `render::frame::Frame::draw`.
impl FrameWorld for World {
    fn begin(&mut self, stage: &mut Stage, dt: f64) -> FrameView {
        Outdoors::step_sky(self, stage, dt);
        let mut view = FrameView { clock: self.moment.seconds % 3600., ..FrameView::default() };
        self.describe(&mut view);
        let world = &*self;
        in_order!(describe(world, &mut view): Town, Outdoors, Player, Car, Net, Battle);
        self.outdoors.step_sea(&view);
        self.view = view;
        view
    }

    fn draw_underground(&mut self, stage: &mut Stage, post: &mut PostPipeline, dt: f64) {
        let _ = <Player as Part>::draw_underground(self, stage, post, dt) || <Sights as Part>::draw_underground(self, stage, post, dt);
    }

    fn place_camera(&mut self, pose: &mut CameraPose, dt: f64) {
        in_order!(place_camera(self, pose, dt): Player, Battle, Car);
    }

    fn adjust_camera(&mut self, camera: &mut Camera) {
        in_order!(adjust_camera(self, camera): Player, Weapon, Battle, Net);
    }

    fn update(&mut self, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        // видимость плиток, деревья, фонари, огни, потом всё, что двигается
        in_order!(show(self, stage, view, camera, dt): Town, Props, Sights, Outdoors, Car, Streets, People, Player, Weapon, Police, Net, Battle, Screen);
    }

    fn show_figures(&mut self, stage: &mut Stage, track: TrackWalker<'_>) {
        in_order!(show_figures(self, stage, track): People, Police, Net, Battle);
    }

    fn step_water(&mut self, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        Outdoors::step_water(self, stage, view, camera, dt);
    }

    fn step_weather(&mut self, stage: &mut Stage, eye: Vec3, dt: f64) {
        Outdoors::step_weather(self, stage, eye, dt);
    }

    fn show_weather(&mut self, stage: &mut Stage, is_main: bool) {
        self.outdoors.drawing.show_weather(stage, is_main);
    }

    fn take_mirror(&mut self, stage: &mut Stage, picture: TargetKey) {
        self.outdoors.drawing.take_mirror(stage, picture);
    }

    fn set_mirror_matrix(&mut self, matrix: Mat4) {
        self.outdoors.drawing.set_mirror_matrix(matrix);
    }

    fn draw_panorama(&mut self, stage: &mut Stage, view: &FrameView, eye: Vec3, wish: &PanoramaWish) {
        self.outdoors.drawing.draw_panorama(stage, view, eye, wish);
    }

    fn before_main(&mut self, stage: &mut Stage) {
        in_order!(show_last(self, stage): Car, Player);
    }

    fn own_vehicle(&self) -> Option<OwnVehicle> {
        self.car.own_vehicle().or_else(|| self.player.own_vehicle())
    }

    fn take_lamps(&mut self) -> Option<Vec<f32>> {
        self.town.glow.take_lamps()
    }

    fn visit_vehicles(&mut self, visit: &mut dyn FnMut(&mut VehicleTrack, &MovingVehicle)) {
        self.streets.visit_vehicles(visit);
    }
}
