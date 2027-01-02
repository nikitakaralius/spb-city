mod lights;
mod paint;

use crate::pacing::Chore;
use crate::part::{Part, Setup};
use crate::world::World;
use lights::CityGlow;
use paint::Paint;
use play::car::CarTiles;
use render::camera::Camera;
use render::frame_view::{FrameView, PlayerMode};
use render::scene::Scene;
use render::settings::Setting;
use render::stage::Stage;
use render::tiles::TileLayer;
use std::rc::Rc;
use world::props::greenery::{GreenMoment, Greenery, TownLand};
use world::town::{
    BuiltTile, LocalDetails, Machine, Site, StreamMoment, TileBuilder, TileGuest, TileJob, Town as Tiles, TownTile,
    first_ready_radii, tiles_around,
};
use world::traffic::drawing::VehicleMeshes;

/// Раз в столько кадров туман узнаёт, докуда построен город.
const REACH_STEP: u64 = 20;
/// Окно уже этого: листья рисуются вдвое мельче.
const NARROW_WINDOW: f64 = 900.;

/// Плитки города: дома, земля, улицы, деревья и фонари.
pub struct Town {
    /// что построено вокруг игрока
    pub around: Tiles,
    pub greenery: Greenery,
    pub glow: CityGlow,
    pub details: LocalDetails,
    builder: Box<dyn TileBuilder>,
    machine: Machine,
    paint: Paint,
    frames: u64,
}

impl Town {
    pub fn new(setup: &mut Setup) -> Self {
        let Setup { stage, office, platform, window, .. } = setup;
        let threads = &platform.threads;
        let scene = &mut stage.scene;
        let machine = Machine { cores: threads.count() + 2, has_much_memory: threads.has_much_memory() };
        let is_mobile = scene.graphics.device.is_mobile;
        let is_narrow = window.width < NARROW_WINDOW;
        let has_small_leaves = is_mobile || (scene.graphics.level() < 1 && is_narrow);
        Self {
            around: Tiles::new(),
            greenery: Greenery::new(scene, is_narrow),
            glow: CityGlow::new(scene),
            details: LocalDetails::new(),
            builder: threads.tile_builder(office, machine.first_builders(&scene.graphics)),
            machine,
            paint: Paint::start(office, threads, if has_small_leaves { 1024 } else { 2048 }),
            frames: 0,
        }
    }
}

/// Игрок после шага, но до кадра: снимок кадра ещё не сделан.
fn viewer(world: &World) -> FrameView {
    let mut view = world.view;
    world.describe(&mut view);
    <crate::parts::player::Player as Part>::describe(world, &mut view);
    view
}

/// Кому достаются плитки: деревьям место в сцене, машине игрока стены и предметы.
struct Guests<'a> {
    greenery: &'a mut Greenery,
    car: &'a mut CarTiles,
}

impl TileGuest for Guests<'_> {
    fn greet(&mut self, built: &BuiltTile) {
        self.car.greet(built);
    }

    fn settle(&mut self, scene: &mut Scene, tile: &TownTile) {
        self.greenery.settle(scene, tile);
    }

    fn leave(&mut self, tile: usize) {
        self.greenery.leave(tile);
        self.car.leave(tile);
    }

    fn leave_street(&mut self, tile: usize) {
        self.car.leave_street(tile);
    }
}

/// Плитки, без которых город не показывают, уже собраны.
pub fn is_nearby_built(world: &World, stage: &Stage) -> bool {
    let World { town, player, .. } = world;
    town.around.is_ready_around(player.x, player.y, first_ready_radii(&stage.scene.graphics))
}

impl Part for Town {
    fn stream(world: &mut World, stage: &mut Stage, _: f64) {
        let view = viewer(world);
        let clock = Rc::clone(&world.platform.clock);
        let World { town, sights, ground, pacer, is_veiled, car, .. } = world;
        let Town { around, greenery, builder, machine, paint, .. } = town;
        let is_building_landmarks = !sights.landmarks.is_ready();
        let scene = &mut stage.scene;
        paint.take(scene, greenery);
        // на слабом телефоне стены и земля остаются простыми, пока он сам не поднимет уровень
        let can_be_full = !scene.graphics.device.is_mobile || scene.graphics.level() > 0;
        if can_be_full && !around.has_right_walls(&scene.graphics) {
            around.upgrade_walls(scene);
            Tiles::upgrade_ground(scene);
            VehicleMeshes::upgrade_cars(scene);
        }
        around.collect(&mut **builder);
        let site = &mut Site { scene, ground, guest: &mut Guests { greenery, car: &mut car.tiles } };
        let mut now = || clock.now();
        around.assemble(site, &view, !*is_veiled, &mut now, &mut || pacer.job(Chore::Tile));
        let moment = StreamMoment {
            view: &view,
            is_world_ready: !*is_veiled,
            is_building_landmarks,
            is_on_hold: false,
            has_much_memory: machine.has_much_memory,
        };
        around.stream(site, &mut **builder, &moment, &mut now);
        if !*is_veiled {
            around.tend_builders(&mut **builder, machine, &site.scene.graphics, is_building_landmarks);
        }
    }

    fn show(world: &mut World, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        let now = world.moment.now;
        let World { town, city, .. } = world;
        town.around.see(&mut stage.scene, view, now);
        if view.is_veiled {
            town.greenery.warm(stage);
        }
        let graphics = &stage.scene.graphics;
        let is_smooth = graphics.economy == 0 && graphics.settings[Setting::Smoothing] == 1.;
        town.greenery.step(stage, &GreenMoment { view, land: &TownLand { city, town: &town.around }, now, is_smooth });
        lights::show(world, stage, view);
        let World { town, ground, .. } = world;
        let is_in_city = !matches!(view.mode, PlayerMode::Intro | PlayerMode::Metro);
        town.details.step(&mut stage.scene, ground, view, is_in_city);
        if town.frames.is_multiple_of(REACH_STEP) {
            let moment = StreamMoment {
                view,
                is_world_ready: !view.is_veiled,
                is_building_landmarks: false,
                is_on_hold: false,
                has_much_memory: town.machine.has_much_memory,
            };
            let reach = town.around.loaded_distance(&stage.scene.graphics, &moment);
            let hole = stage.scene.shared.loaded_reach.vec2();
            stage.scene.shared.loaded_reach.set(shared::math::Vec2::new(reach, hole.y));
        }
        town.frames += 1;
    }

    fn left(world: &World, stage: &Stage) -> usize {
        let Town { around, paint, frames, .. } = &world.town;
        let tiles = &stage.scene.tiles;
        let uploading = tiles.city.values().chain(tiles.detail.values()).filter(|tile| !tile.is_ready).count();
        around.streaming.missing() + around.waiting() + uploading + usize::from(paint.is_drawing()) + usize::from(*frames == 0)
    }

    fn left_to_enter(world: &World, stage: &Stage) -> usize {
        let World { town: Town { around, paint, frames, .. }, player, .. } = world;
        let tiles = &stage.scene.tiles;
        let [far, near] = first_ready_radii(&stage.scene.graphics);
        let is_missing = |job: &TileJob| {
            let drawn = match job.layer {
                TileLayer::City => tiles.city.get(&(job.tile as i32)),
                TileLayer::Detail => tiles.detail.get(&(job.tile as i32)),
            };
            !around.has(*job) || drawn.is_some_and(|tile| !tile.is_ready)
        };
        let missing = tiles_around(player.x, player.y, far, near).iter().filter(|job| is_missing(job)).count();
        missing + usize::from(paint.is_drawing()) + usize::from(*frames == 0)
    }
}
