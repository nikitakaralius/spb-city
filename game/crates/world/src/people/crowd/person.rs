use std::collections::HashSet;
use std::sync::Arc;

use shared::city::Road;

use super::appearance::Appearance;
use super::pedestrians::PedestrianKind;
use crate::people::clips::{Clip, HandSide};

/// Человек на улице: номер места в списке и сколько раз это место занимали.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PersonId {
    slot: u32,
    turn: u32,
}

impl PersonId {
    /// Никто: такого человека на улице нет.
    pub const NOBODY: Self = Self { slot: u32::MAX, turn: 0 };

    /// Номер одним числом, в нём заняты 62 бита.
    pub const fn to_number(self) -> u64 {
        ((self.turn & 0x3fff_ffff) as u64) << 32 | self.slot as u64
    }

    pub const fn from_number(number: u64) -> Self {
        Self { slot: number as u32, turn: (number >> 32) as u32 & 0x3fff_ffff }
    }
}

/// Чем человек занят, пока не пойдёт дальше.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Act {
    pub clip: Clip,
    pub ends_at: f64,
    pub yaw: Option<f64>,
}

/// Занятие без конца.
pub const FOREVER: f64 = 1_000_000_000.0;

impl Act {
    pub const fn new(clip: Clip, ends_at: f64) -> Self {
        Self { clip, ends_at, yaw: None }
    }

    pub const fn forever(clip: Clip) -> Self {
        Self::new(clip, FOREVER)
    }
}

/// Шаги человека под пройденный путь.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steps {
    /// Фаза ног в радианах, пусто до первого расчёта.
    pub phase: Option<f64>,
    pub counted_at: Option<f64>,
    /// Скорость в ростах за секунду.
    pub speed: Option<f64>,
    /// Насколько человек идёт, а не стоит.
    pub amount: f64,
    pub previous: [f64; 2],
    pub walk_clip: Option<Clip>,
    pub stand_clip: Option<Clip>,
    pub previous_clip: Option<Clip>,
    pub blend_start: f64,
}

/// Куда человек смотрит.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gaze {
    pub yaw: f64,
    pub pitch: f64,
    pub glance_timer: Option<f64>,
    pub glance_yaw: f64,
    pub is_at_player: bool,
    pub is_at_player_until: f64,
}

/// Толчок в сторону: скорость и шаг за кадр.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shove {
    pub speed: [f64; 2],
    pub step: [f64; 2],
}

/// Дорога пешехода: улица города или тропинка двора.
#[derive(Clone, Debug)]
pub enum WalkRoad {
    Street(usize),
    Yard(Arc<YardPath>),
}

/// Тропинка двора со своим номером.
#[derive(Clone, Debug)]
pub struct YardPath {
    pub number: u64,
    pub road: Road,
}

impl PartialEq for WalkRoad {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Street(own), Self::Street(other)) => own == other,
            (Self::Yard(own), Self::Yard(other)) => own.number == other.number,
            _ => false,
        }
    }
}

impl WalkRoad {
    pub fn road<'a>(&'a self, streets: &'a [Road]) -> &'a Road {
        match self {
            Self::Street(index) => &streets[*index],
            Self::Yard(path) => &path.road,
        }
    }

    pub fn is_yard(&self) -> bool {
        matches!(self, Self::Yard(_))
    }
}

/// Место на тротуаре и то, что человек обходит по пути.
#[derive(Clone, Debug)]
pub struct Route {
    pub road: WalkRoad,
    pub is_bridge: bool,
    pub segment: usize,
    /// Сколько пройдено по отрезку, в метрах.
    pub along: f64,
    /// 1: по ходу точек дороги, -1: навстречу.
    pub direction: f64,
    pub side: f64,
    pub lateral_offset: f64,
    /// Насколько тротуар поджат стеной.
    pub wall_inset: f64,
    pub shift: [f64; 2],
    /// Столы и лавки рядом: x, y, радиус.
    pub obstacles: Vec<[f64; 3]>,
    pub obstacle_timer: f64,
    pub detour_side: f64,
    pub detour_car: Option<u64>,
    pub car_detour_side: f64,
    pub slide_car: Option<u64>,
    pub slide_direction: Option<f64>,
    pub is_side_push: bool,
    pub wall_check_timer: f64,
    pub wall_turn_side: f64,
    pub blocked_time: f64,
    pub check_timer: Option<f64>,
    pub road_check_timer: Option<f64>,
    pub road_checks: u32,
    /// Уже проверен: стоит на тротуаре, а не на проезжей части.
    pub is_settled: bool,
    pub flipped_road: Option<WalkRoad>,
}

impl Route {
    pub fn new(road: WalkRoad, is_bridge: bool, segment: usize, along: f64) -> Self {
        Self {
            road,
            is_bridge,
            segment,
            along,
            direction: 1.0,
            side: 1.0,
            lateral_offset: 0.0,
            wall_inset: 0.0,
            shift: [0.0; 2],
            obstacles: Vec::new(),
            obstacle_timer: 0.0,
            detour_side: 0.0,
            detour_car: None,
            car_detour_side: 0.0,
            slide_car: None,
            slide_direction: None,
            is_side_push: false,
            wall_check_timer: 0.0,
            wall_turn_side: 0.0,
            blocked_time: 0.0,
            check_timer: None,
            road_check_timer: None,
            road_checks: 0,
            is_settled: false,
            flipped_road: None,
        }
    }
}

/// Спутник: за кем идёт и на каком месте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Following {
    pub leader: PersonId,
    /// Сдвиг вбок и назад.
    pub aside: f64,
    pub behind: f64,
    pub hand: Option<HandSide>,
    /// Ведущего обступили стены: спутник идёт следом.
    pub is_tight: bool,
}

impl Following {
    /// Ведущего больше нет: человек уйдёт с улицы со следующим шагом.
    pub const NOBODY: Self = Self { leader: PersonId::NOBODY, aside: 0.0, behind: 0.0, hand: None, is_tight: false };
}

/// Цель гуляющего по площади.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroll {
    pub target: Option<[f64; 2]>,
    /// Сколько секунд не может пройти.
    pub blocked_time: f64,
}

/// Человек: место, походка, внешность, взгляд, занятие.
#[derive(Clone, Debug)]
pub struct Person {
    /// Пока человек не сделал первый шаг, места нет: NaN.
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: Option<f64>,
    /// От 0 до 1, от него зависят внешность и сдвиг движений.
    pub seed: f64,
    pub speed: f64,
    /// Рост относительно 1,84 м.
    pub height_scale: f64,
    pub walk_speed: f64,
    pub has_own_pace: bool,
    pub act: Option<Act>,
    /// Через сколько секунд выбрать новое занятие.
    pub next_act_in: Option<f64>,
    pub is_hidden: bool,
    pub is_sitting: bool,
    pub sits_in_pair: bool,
    /// Рыбак на льду.
    pub is_ice_fisher: bool,
    /// Бегающий ребёнок.
    pub is_playing: bool,
    pub is_kid: bool,
    pub is_female: Option<bool>,
    pub leads_child: bool,
    pub is_stationary: bool,
    /// Пассажир трамвая: у него своя дорога.
    pub is_passenger: bool,
    /// Со сцены ушёл, но спутники ещё смотрят на него.
    pub is_gone: bool,
    pub following: Option<Following>,
    pub mate: Option<PersonId>,
    /// Кого держит за руку.
    pub hand_companion: Option<PersonId>,
    pub hand: Option<HandSide>,
    pub is_on_road: bool,
    pub is_road_ahead: bool,
    pub wait_time: f64,
    pub kind: Option<PedestrianKind>,
    pub look: Option<Appearance>,
    pub steps: Steps,
    pub gaze: Gaze,
    pub next_scare_at: f64,
    pub shove: Shove,
    /// Время, которое далёкий пешеход копит до своего хода.
    pub pending_time: f64,
    pub player_pass_side: f64,
    /// Виден ли игроку: проверяется не каждый кадр.
    pub sight_timer: f64,
    pub is_in_sight: bool,
    /// Подскок и падение от удара.
    pub hop_height: f64,
    pub fall: f64,
    pub route: Option<Route>,
    pub stroll: Stroll,
}

impl Person {
    pub fn new(seed: f64, height_scale: f64) -> Self {
        Self {
            x: f64::NAN,
            y: f64::NAN,
            z: 0.0,
            yaw: None,
            seed,
            speed: 0.0,
            height_scale,
            walk_speed: 0.0,
            has_own_pace: false,
            act: None,
            next_act_in: None,
            is_hidden: false,
            is_sitting: false,
            sits_in_pair: false,
            is_ice_fisher: false,
            is_playing: false,
            is_kid: false,
            is_female: None,
            leads_child: false,
            is_stationary: false,
            is_passenger: false,
            is_gone: false,
            following: None,
            mate: None,
            hand_companion: None,
            hand: None,
            is_on_road: false,
            is_road_ahead: false,
            wait_time: 0.0,
            kind: None,
            look: None,
            steps: Steps::default(),
            gaze: Gaze::default(),
            next_scare_at: f64::NEG_INFINITY,
            shove: Shove::default(),
            pending_time: 0.0,
            player_pass_side: 0.0,
            sight_timer: 0.0,
            is_in_sight: false,
            hop_height: 0.0,
            fall: 0.0,
            route: None,
            stroll: Stroll::default(),
        }
    }

    pub fn at(mut self, x: f64, y: f64, z: f64, yaw: f64) -> Self {
        (self.x, self.y, self.z, self.yaw) = (x, y, z, Some(yaw));
        self
    }

    pub fn is_placed(&self) -> bool {
        !self.x.is_nan()
    }

    /// Курс в радианах, до первого шага ноль.
    pub fn heading(&self) -> f64 {
        self.yaw.unwrap_or(0.0)
    }

    /// Рост в позе относительно 1,84 м: у внешности он свой.
    pub fn look_height(&self) -> f64 {
        self.look.as_ref().map_or(1.0, |look| look.height_scale)
    }
}

#[derive(Clone, Debug, Default)]
struct Slot {
    turn: u32,
    person: Option<Person>,
}

/// Все люди города: пешеходы, гуляющие, сидящие, пассажиры. Списки держат номера.
#[derive(Clone, Debug, Default)]
pub struct People {
    slots: Vec<Slot>,
    free: Vec<u32>,
    /// Ушедшие, которых ещё помнят спутники.
    gone: Vec<PersonId>,
}

impl People {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, person: Person) -> PersonId {
        let slot = self.free.pop().unwrap_or_else(|| {
            self.slots.push(Slot::default());
            self.slots.len() as u32 - 1
        });
        let place = &mut self.slots[slot as usize];
        place.person = Some(person);
        PersonId { slot, turn: place.turn }
    }

    pub fn remove(&mut self, id: PersonId) -> Option<Person> {
        let slot = self.slots.get_mut(id.slot as usize).filter(|slot| slot.turn == id.turn)?;
        let person = slot.person.take()?;
        slot.turn += 1;
        self.free.push(id.slot);
        Some(person)
    }

    pub fn get(&self, id: PersonId) -> Option<&Person> {
        self.slots.get(id.slot as usize).filter(|slot| slot.turn == id.turn)?.person.as_ref()
    }

    pub fn get_mut(&mut self, id: PersonId) -> Option<&mut Person> {
        self.slots.get_mut(id.slot as usize).filter(|slot| slot.turn == id.turn)?.person.as_mut()
    }

    /// Человек есть и никуда не ушёл.
    pub fn is_present(&self, id: PersonId) -> bool {
        self.get(id).is_some_and(|person| !person.is_gone)
    }

    /// Убирает человека с улицы. Последнее место помнится, пока на него смотрят спутники.
    pub fn retire(&mut self, id: PersonId) {
        if let Some(person) = self.get_mut(id).filter(|person| !person.is_gone) {
            person.is_gone = true;
            self.gone.push(id);
        }
    }

    /// Забывает ушедших, на которых больше никто не смотрит.
    pub fn forget_gone(&mut self) {
        if self.gone.is_empty() {
            return;
        }
        let mut needed = HashSet::new();
        for person in self.slots.iter().filter_map(|slot| slot.person.as_ref()).filter(|person| !person.is_gone) {
            needed.extend(person.following.map(|following| following.leader));
            needed.extend(person.mate);
        }
        let (kept, forgotten): (Vec<_>, Vec<_>) = std::mem::take(&mut self.gone).into_iter().partition(|id| needed.contains(id));
        self.gone = kept;
        for id in forgotten {
            self.remove(id);
        }
    }

    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
