use crate::input::InputEvent;
use crate::part::{Part, Setup};
use crate::world::World;
use render::camera::Camera;
use render::frame_view::FrameView;
use render::outdoors::{self, WaterSurroundings, WeatherMoment};
use render::settings::Setting;
use render::sky::{SkyLight, WeatherKind};
use render::stage::Stage;
use render::time_of_day::TimeOfDay;
use render::water::spray::FloodedCity;
use render::water::{Vessel, VesselPose, WaterBox, WaterBoxes};
use shared::city::tile_index_at;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use world::physics::ground::CityGround;
use world::town::TownLawns;
use world::traffic::ships::{Ship, ShipKind};
use world::water::{BoatWaters, Flood, FloodNews, can_boat_be_at};
use world::weather::{DayState, Wind};

/// Небо, погода, вода и трава.
pub struct Outdoors {
    pub drawing: outdoors::Outdoors,
    pub day: DayState,
    pub flood: Flood,
    pub wind: Wind,
    /// чьи следы на воде в этом кадре; кладут те, кто плывёт
    pub vessels: Vec<(Vessel, VesselPose)>,
    /// скорость катера игрока, в воздухе меньше; None: он не на катере
    pub boat_speed: Option<f64>,
    /// что случилось с водой за кадр
    pub flood_news: FloodNews,
    /// гром: громкость, если ударило в этом кадре
    pub thunder: Option<f64>,
    /// сколько секунд осталось салюту, 0: его нет
    pub salute_left: f64,
    piers: Vec<WaterBox>,
}

/// Столько идёт салют, который запустил игрок.
pub const SALUTE: f64 = 62.;

/// Город глазами воды и травы.
struct Banks<'a> {
    ground: &'a CityGround,
    piers: &'a [WaterBox],
    water_level: f64,
}

fn box_of(center: [f64; 2], axis: [f64; 2], half: [f64; 2]) -> WaterBox {
    WaterBox { center, axis, half }
}

impl WaterBoxes for Banks<'_> {
    fn piers(&self) -> &[WaterBox] {
        self.piers
    }

    fn stairs(&self, tile: usize) -> Vec<WaterBox> {
        let obstacles = self.ground.water_obstacles_in(tile).iter().filter(|obstacle| !obstacle.is_pier);
        obstacles.map(|stairs| box_of([stairs.x, stairs.y], stairs.direction, [stairs.half_length, stairs.half_width])).collect()
    }
}

impl BoatWaters for Banks<'_> {
    fn is_water(&self, x: f64, y: f64) -> bool {
        self.ground.is_water(x, y)
    }

    fn is_inside_pier(&self, x: f64, y: f64) -> bool {
        self.ground.piers.contains(x, y)
    }

    fn is_blocked(&self, x: f64, y: f64, is_flood: bool) -> bool {
        self.ground.is_water_blocked(x, y, is_flood)
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn road_deck_height(&self, x: f64, y: f64, limit: f64) -> f64 {
        self.ground.deck_height(x, y, limit).unwrap_or(0.)
    }

    fn push_out_of_walls(&self, x: f64, y: f64, radius: f64) -> [f64; 2] {
        let pushed = self.ground.push_out_of_walls(x, y, radius, 0., 0.);
        [pushed.x, pushed.y]
    }
}

impl FloodedCity for Banks<'_> {
    fn walls_of(&self, tile: usize) -> Vec<[f64; 4]> {
        self.ground.wall_segments(Some(tile)).iter().map(|wall| [wall.from[0], wall.from[1], wall.to[0], wall.to[1]]).collect()
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn is_navigable(&self, x: f64, y: f64) -> bool {
        can_boat_be_at(self, self.water_level, x, y)
    }
}

/// Полширины следа «Метеора»: на крыльях он режет воду уже корпуса.
const HYDROFOIL_WAKE: f64 = 1.6;

/// След судна. Своего номера у судна нет, его заменяет зерно окраски: оно у каждого своё.
fn wake_of(ship: &Ship) -> (Vessel, VesselPose) {
    let spec = ship.kind.spec();
    let half_width = if ship.kind == ShipKind::Hydrofoil { HYDROFOIL_WAKE } else { spec.half_width };
    let pose = VesselPose { x: ship.x, y: ship.y, heading: ship.heading, half_width, length: spec.hull_length, speed: ship.speed };
    (Vessel::Ship((ship.color_seed * f64::from(u32::MAX)) as u32), pose)
}

/// Зовёт дело, показывая ему город глазами воды. Сама часть при этом свободна для правки.
fn with_banks<T>(world: &mut World, work: impl FnOnce(&mut Outdoors, &Banks, &mut shared::random::SeededRandom) -> T) -> T {
    let World { outdoors, ground, random, .. } = world;
    let piers = std::mem::take(&mut outdoors.piers);
    let banks = Banks { ground, piers: &piers, water_level: outdoors.flood.water_level() };
    let answer = work(outdoors, &banks, random);
    outdoors.piers = piers;
    answer
}

impl Outdoors {
    pub fn new(setup: &mut Setup) -> Self {
        let usual = if setup.launch.has_full_effects { TimeOfDay::Dusk } else { TimeOfDay::Day };
        let time = setup.launch.time.unwrap_or(usual);
        let mut drawing = outdoors::Outdoors::new(setup.stage, setup.studio, setup.city);
        let mut day = DayState::new(Some(time.key()), None, usual);
        if let Some(kind) = setup.launch.weather {
            day.set_weather_at_once(kind, &mut drawing.weather, 0.);
        }
        Self {
            drawing,
            day,
            flood: Flood::default(),
            wind: Wind::default(),
            vessels: vec![],
            boat_speed: None,
            flood_news: FloodNews::default(),
            thunder: None,
            salute_left: 0.,
            piers: vec![],
        }
    }

    pub fn set_time(&mut self, time: TimeOfDay) {
        self.day.set_time(time, &mut self.drawing.weather);
    }

    pub fn set_weather(&mut self, kind: WeatherKind) {
        self.day.set_weather(kind, &mut self.drawing.weather);
    }

    pub fn set_rain(&mut self, is_raining: bool) {
        self.day.set_rain(is_raining, &mut self.drawing.weather);
    }

    /// false: вода уже там, куда просят.
    pub fn set_flood(&mut self, is_on: bool) -> bool {
        self.flood.set(is_on, &mut self.day, &mut self.drawing.weather)
    }

    /// Вода сразу там, куда шла.
    pub fn finish_flood(&mut self) {
        self.flood.finish();
    }

    /// Салют на столько секунд, 0: остановить.
    pub fn play_salute(&mut self, seconds: f64) {
        self.salute_left = seconds;
    }

    /// Вода сразу уходит с улиц.
    pub fn dry(&mut self) {
        self.flood.dry(&mut self.day, &mut self.drawing.weather);
    }

    pub fn weather(&self) -> WeatherKind {
        self.drawing.weather.kind()
    }

    /// Ведёт небо к целевому и отдаёт его шейдерам.
    pub(crate) fn step_sky(world: &mut World, stage: &mut Stage, dt: f64) {
        let Outdoors { day, drawing, flood, .. } = &mut world.outdoors;
        day.step(dt);
        let settings = &stage.scene.graphics.settings;
        let light = SkyLight {
            indirect: settings[Setting::IndirectLight],
            shadow: settings[Setting::Shadows],
            is_city_graphics: !settings.has_full_effects,
            has_volume_clouds: settings[Setting::Clouds] > 0.,
        };
        light.show(day.sky(), drawing.weather.kind(), stage.scene.shared.all());
        stage.scene.shared.water_level.set(flood.water_level());
    }

    pub(crate) fn step_sea(&mut self, view: &FrameView) {
        self.drawing.step_sea(view);
    }

    pub(crate) fn step_water(world: &mut World, stage: &mut Stage, view: &FrameView, camera: &Camera, dt: f64) {
        let ships: Vec<_> = world.streets.ships.ships.iter().map(wake_of).collect();
        with_banks(world, |outdoors, banks, random| {
            let mut vessels = std::mem::take(&mut outdoors.vessels);
            vessels.extend(ships);
            let around = WaterSurroundings {
                city: &banks.ground.city,
                boxes: banks,
                houses: banks,
                vessels: &vessels,
                boat_speed: outdoors.boat_speed,
            };
            outdoors.drawing.step_water(stage, view, camera, dt, &around, random);
        });
    }

    pub(crate) fn step_weather(world: &mut World, stage: &mut Stage, eye: Vec3, dt: f64) {
        let moment =
            WeatherMoment { now: world.moment.seconds, is_in_car: world.player.mode == PlayerMode::Car, bakes_left: world.patterns_left };
        let World { outdoors, random, view, .. } = world;
        let news = outdoors.drawing.step_weather(stage, view, eye, dt, &moment, random);
        outdoors.thunder = news.thunder;
        if news.has_dried {
            outdoors.day.refresh(&mut outdoors.drawing.weather);
        }
    }
}

impl Part for Outdoors {
    fn connect(world: &mut World, _: &mut Stage) {
        let piers = &world.ground.piers.all;
        world.outdoors.piers =
            piers.iter().map(|pier| box_of([pier.x, pier.y], pier.direction, [pier.half_along, pier.half_across])).collect();
        if world.launch.is_flooded {
            world.outdoors.flood = Flood::flooded();
            world.outdoors.day.expect_rain();
        }
    }

    fn handle(world: &mut World, _: &mut Stage, event: &InputEvent) -> bool {
        let InputEvent::KeyDown { code, is_repeat: false } = event else { return false };
        if world.launch.is_battle {
            return false;
        }
        let outdoors = &mut world.outdoors;
        match code.as_str() {
            "KeyT" => {
                let at = TimeOfDay::ALL.iter().position(|time| *time == outdoors.day.time()).unwrap_or(0);
                outdoors.set_time(TimeOfDay::ALL[(at + 1) % TimeOfDay::ALL.len()]);
            }
            "KeyR" => outdoors.set_rain(!outdoors.day.is_raining()),
            "KeyU" => {
                outdoors.set_flood(!outdoors.flood.is_flooding());
            }
            _ => return false,
        }
        true
    }

    fn live(world: &mut World, _: &mut Stage, dt: f64) {
        let World { outdoors, player, ground, .. } = world;
        outdoors.salute_left = shared::js::max(0., outdoors.salute_left - dt);
        outdoors.flood_news = match player.mode {
            PlayerMode::Intro => FloodNews::default(),
            mode => outdoors.flood.step(dt, mode, || ground.is_water(player.x, player.y)),
        };
        let is_flood = outdoors.flood.water_level() > world::water::NORMAL_WATER_LEVEL;
        outdoors.wind = Wind::new(outdoors.day.sky().wetness, is_flood, outdoors.weather() == WeatherKind::Storm);
    }

    fn left(world: &World, _: &Stage) -> usize {
        usize::from(!world.outdoors.drawing.surface.is_ready())
    }

    fn describe(world: &World, view: &mut FrameView) {
        let Outdoors { day, flood, .. } = &world.outdoors;
        view.sky = *day.sky();
        view.target_azimuth = day.goal().azimuth;
        view.water_level = flood.water_level();
        let water = &world.city.water;
        let near = [-400., 0., 400.];
        view.is_water_near = near.iter().any(|dx| {
            near.iter().any(|dy| tile_index_at(world.player.x + dx, world.player.y + dy).is_some_and(|tile| water.contains_key(&tile)))
        });
    }

    fn show(world: &mut World, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        if !stage.scene.graphics.is_weak_and_low() {
            let World { outdoors, town, ground, .. } = world;
            outdoors.drawing.step_grass(stage, view, &TownLawns { town: &town.around, ground });
        }
    }
}
