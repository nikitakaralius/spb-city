use shared::js::min;
use shared::motion::PlayerMode;
use sound::city::scape::SoundPlace;
use sound::city::space::{HALL, OPEN, Space, SpaceProbe};
use sound::city::{HeardTraffic, Surface, Surroundings as Ambience};

use super::sound_levels::{SoundLevels, Trees};
use super::street_sound::{Listener, StreetCar, near_cars, nearest_tram};
use crate::physics::ground::CityGround;
use crate::traffic::trams::StreetTram;

const MEASURE_PAUSE: f64 = 0.4;
const SOUND_PAUSE: f64 = 0.1;
/// Выше улиц уже не слышно.
const HIGHEST: f64 = 420.0;
const RAIN_HIGHEST: f64 = 400.0;

/// Игрок и улица вокруг него в этот кадр.
pub struct Around<'a> {
    pub listener: Listener,
    pub mode: PlayerMode,
    pub eye_height: f64,
    /// Своя скорость в полёте и на катере, иначе ноль.
    pub own_speed: f64,
    /// Дождь от 0.
    pub pour: f64,
    pub is_winter: bool,
    pub is_night: bool,
    pub is_flooded: bool,
    /// Часы и минуты.
    pub time: (u32, u32),
    pub ground: &'a CityGround,
    pub trees_in: &'a dyn Fn(usize) -> Option<Trees<'a>>,
    pub cars: &'a dyn Fn() -> Vec<StreetCar>,
    pub trams: &'a [StreetTram],
    /// Сколько машин слышно сразу: шесть, на телефоне три.
    pub voices: usize,
}

/// Что отдать звуку города: `CitySound::place`, `surround`, `drive` и `update` с этим же `dt`.
#[derive(Clone, Debug)]
pub struct Heard {
    pub dt: f64,
    pub place: SoundPlace,
    pub traffic: HeardTraffic,
    /// Пусто: в метро мотор катера и куранты молчат.
    pub ambience: Option<Ambience>,
}

/// Слух игрока: раз в 0.4 секунды меряет место, раз в 0.1 отдаёт звук.
#[derive(Default)]
pub struct Ear {
    pub levels: SoundLevels,
    until_measure: f64,
    unheard: f64,
    probe: SpaceProbe,
}

fn silence() -> HeardTraffic {
    HeardTraffic { cars: Vec::new(), tram: None, wetness: 0.0 }
}

impl Ear {
    /// Рядом ли улицы: над облаками и в заставке нет ни чаек, ни трамваев.
    pub fn is_near_ground(mode: PlayerMode, eye_height: f64) -> bool {
        eye_height < HIGHEST && mode != PlayerMode::Intro
    }

    /// Раз в 0.4 секунды меряет, что вокруг, и отвечает `true`: пора искать метро и трамвай под рукой.
    pub fn measure(&mut self, around: &Around<'_>, dt: f64) -> bool {
        self.until_measure -= dt;
        if self.until_measure >= 0.0 {
            return false;
        }
        self.until_measure = MEASURE_PAUSE;
        let Listener { x, y, .. } = around.listener;
        self.levels = SoundLevels::measure(around.ground, [x, y], around.is_flooded, around.trees_in);
        true
    }

    /// По чему ступает игрок.
    pub fn surface(&self, mode: PlayerMode, is_winter: bool) -> Surface {
        if mode == PlayerMode::Roof {
            Surface::Roof
        } else if is_winter {
            Surface::Snow
        } else if self.levels.green > 0.5 && self.levels.road < 0.3 {
            Surface::Grass
        } else {
            Surface::Stone
        }
    }

    fn high_above(around: &Around<'_>, dt: f64) -> Heard {
        let &Around { eye_height: height, own_speed: speed, pour, time, .. } = around;
        let rain = if height < RAIN_HIGHEST { pour } else { 0.0 };
        let flying = if around.mode == PlayerMode::Fly { speed } else { 0.0 };
        let ambience = Ambience { speed: flying, time, ..Ambience::default() };
        let place = SoundPlace { height, speed, rain, space: OPEN, ..SoundPlace::default() };
        Heard { dt, place, traffic: silence(), ambience: Some(ambience) }
    }

    fn on_street(&mut self, around: &Around<'_>, dt: f64) -> Heard {
        let &Around { listener, eye_height: height, own_speed: speed, pour, time, ground, .. } = around;
        let is_wall = |x, y| ground.is_inside_building(x, y) || ground.landmark_walls.contains(x, y);
        let space = Space::describe(self.probe.look(listener.x, listener.y, is_wall), height);
        let SoundLevels { water, green, road, fort } = self.levels;
        let place = SoundPlace { water, green, road, rain: pour, winter: around.is_winter, night: around.is_night, height, speed, space };
        let traffic = HeardTraffic {
            cars: near_cars((around.cars)(), &listener, around.voices),
            tram: nearest_tram(around.trams, &listener),
            wetness: min(1.0, pour),
        };
        let ambience = Ambience { boat: around.mode == PlayerMode::Boat, speed, fort, time };
        Heard { dt, place, traffic, ambience: Some(ambience) }
    }

    /// Пусто: звук обновлять ещё рано.
    pub fn listen(&mut self, around: &Around<'_>, dt: f64) -> Option<Heard> {
        if around.mode == PlayerMode::Sub {
            let place = SoundPlace { height: f64::INFINITY, space: HALL, ..SoundPlace::default() };
            return Some(Heard { dt, place, traffic: silence(), ambience: None });
        }
        self.unheard += dt;
        if self.unheard < SOUND_PAUSE {
            return None;
        }
        let dt = std::mem::take(&mut self.unheard);
        let is_near = Self::is_near_ground(around.mode, around.eye_height);
        Some(if is_near { self.on_street(around, dt) } else { Self::high_above(around, dt) })
    }
}
