use crate::world::World;
use render::frame_view::FrameView;
use render::new_year::{DecorationsBuilder, LitTrees, NewYearLights, Surroundings};
use render::night::{Glow, LampBridge, LampSources, NightLights, NightView, StreetLight, wet_lamps};
use render::scene::Scene;
use render::settings::Setting;
use render::stage::Stage;
use shared::driving::surface::RaisedBridge;
use shared::math::Vec2;
use world::player::find_clear_ground;

/// Сколько миллисекунд за кадр расставлять огни всего города.
const BUILD_BUDGET: f64 = 3.;
/// Ближе этого фонари рисуются с лучами и ореолами, м.
const NEAR_LIGHTS: f64 = 500.;
/// Раз в столько кадров выбирают фонари для дорожек на мокрой земле.
const WET_STEP: u32 = 12;

/// Свет города: фонари, витрины, ночные огни и новогодние гирлянды.
pub struct CityGlow {
    pub night: NightLights,
    pub street: StreetLight,
    glows: Vec<Glow>,
    new_year: Option<NewYearLights>,
    decorations: DecorationsBuilder,
    /// точки, где деревья в гирляндах освещают землю
    garlands: Vec<[f64; 2]>,
    /// ближние фонари с последней карты света
    lamps: Vec<f32>,
    /// обработка кадра о них ещё не знает
    has_new_lamps: bool,
    lights_version: u64,
    wet_steps: u32,
}

impl CityGlow {
    pub fn new(scene: &mut Scene) -> Self {
        let (shared, is_mobile) = (scene.shared.all().clone(), scene.graphics.device.is_mobile);
        Self {
            night: NightLights::new(scene),
            street: StreetLight::new(&mut scene.store, &shared, is_mobile),
            glows: vec![],
            new_year: None,
            decorations: DecorationsBuilder::default(),
            garlands: vec![],
            lamps: vec![],
            has_new_lamps: false,
            lights_version: 0,
            wet_steps: 0,
        }
    }
}

/// Место на мосту: вдоль от первого берега и поперёк от середины.
fn on_bridge(bridge: &RaisedBridge, along: f64, across: f64) -> [f64; 2] {
    let (a, b) = (bridge.start_bank, bridge.end_bank);
    let direction = [(b[0] - a[0]) / bridge.length, (b[1] - a[1]) / bridge.length];
    let (x, y) = (a[0] + direction[0] * along - direction[1] * across, a[1] + direction[1] * along + direction[0] * across);
    [x, -y]
}

pub(super) fn show(world: &mut World, stage: &mut Stage, view: &FrameView) {
    light_streets(world, stage, view);
    light_wet_ground(world, stage, view);
    light_night(world, stage, view);
    light_new_year(world, stage, view);
}

/// Карта света вокруг игрока.
fn light_streets(world: &mut World, stage: &mut Stage, view: &FrameView) {
    let World { town, sights, ground, .. } = world;
    let (glow, eye) = (&mut town.glow, Vec2::new(view.x, view.y));
    if std::mem::replace(&mut glow.lights_version, town.around.lights_version()) != town.around.lights_version() {
        glow.street.mark_stale();
    }
    sights.landmarks.light_towers(&mut stage.scene, &mut glow.night);
    if !glow.street.is_due(eye, view.sky.night, view.sky.winter) {
        return;
    }
    let bridge = ground.palace_bridge.place;
    let place = |along, across| bridge.as_ref().map_or([0.; 2], |bridge| on_bridge(bridge, along, across));
    let sources = LampSources {
        outlines: ground.landmark_walls.contours.clone(),
        bridge: bridge.map(|bridge| LampBridge { length: bridge.length, place: &place }),
        garlands: &glow.garlands,
        glows: glow.glows.clone(),
        ..town.around.lamp_sources()
    };
    let store = &mut stage.scene.store;
    let points = glow.street.draw(&mut stage.renderer, store, &sources, eye, view.sky.winter);
    glow.night.set_near(store, &points.lamps, eye, NEAR_LIGHTS);
    glow.night.set_signs(store, &points.signs);
    (glow.lamps, glow.has_new_lamps) = (points.lamps, true);
}

/// Дорожки от фонарей на мокрой земле.
fn light_wet_ground(world: &mut World, stage: &mut Stage, view: &FrameView) {
    let glow = &mut world.town.glow;
    if view.sky.wetness < 0.05 || view.sky.night < 0.05 {
        return;
    }
    glow.wet_steps += 1;
    if glow.wet_steps % WET_STEP == 1 {
        let lamps = wet_lamps(&glow.lamps, Vec2::new(view.x, view.y), view.yaw);
        stage.scene.shared.nearest_lamps.set(lamps.to_vec());
    }
}

fn light_night(world: &mut World, stage: &mut Stage, view: &FrameView) {
    let World { town, outdoors, platform, city, .. } = world;
    let night = &mut town.glow.night;
    if !night.is_placed() && view.sky.night >= 0.05 {
        let started = platform.clock.now();
        let water = &outdoors.drawing.water_mask;
        night.build(&mut stage.scene, city, &|x, y| water.is_water(x, y), || platform.clock.now() - started < BUILD_BUDGET);
    }
    let graphics = &stage.scene.graphics;
    let moment = NightView {
        place: Vec2::new(view.x, view.y),
        height: view.eye_height,
        night: view.sky.night,
        lights: graphics.settings[Setting::Lights] as u8,
        crowd: graphics.settings[Setting::Crowd],
        is_weak: graphics.device.is_mobile && graphics.is_weak_and_low(),
    };
    night.step(&mut stage.renderer, &mut stage.scene.store, &moment);
}

/// Гирлянды: строятся первой же зимой.
fn light_new_year(world: &mut World, stage: &mut Stage, view: &FrameView) {
    let World { town, ground, platform, city, .. } = world;
    let (glow, greenery, scene) = (&mut town.glow, &town.greenery, &mut stage.scene);
    let is_on = view.sky.winter > 0.4;
    let Some(new_year) = &mut glow.new_year else {
        let started = platform.clock.now();
        let around = Surroundings {
            is_blocked: &|x, y| ground.is_inside_building(x, y) || ground.landmark_walls.contains(x, y),
            free_spot: &|x, y, radius| find_clear_ground(ground, [x, y], radius, |_, _| false),
        };
        while is_on && glow.new_year.is_none() && platform.clock.now() - started < BUILD_BUDGET {
            if let Some(decorations) = glow.decorations.step(city, &around) {
                glow.new_year = Some(NewYearLights::new(scene, decorations, std::array::from_fn(|kind| greenery.branches(kind))));
            }
        }
        return;
    };
    new_year.show(scene, is_on, view.sky.night);
    let eye = Vec2::new(view.x, view.y);
    if !is_on {
        glow.garlands.clear();
    } else if new_year.is_due(eye, scene.tiles.version) {
        let trees = LitTrees::around(greenery.trees(), [eye.x, eye.y]);
        new_year.hang(&mut scene.store, &trees, eye, scene.tiles.version);
        glow.garlands = trees.glows;
        glow.street.mark_stale();
    }
}

impl CityGlow {
    /// Фонари для дымки обработки, если с прошлого раза они сменились.
    pub fn take_lamps(&mut self) -> Option<Vec<f32>> {
        std::mem::take(&mut self.has_new_lamps).then(|| self.lamps.clone())
    }

    /// Огни уличных сценок: их кладут сами сценки.
    pub fn set_glows(&mut self, glows: Vec<Glow>) {
        if self.glows != glows {
            self.glows = glows;
            self.street.mark_stale();
        }
    }
}
