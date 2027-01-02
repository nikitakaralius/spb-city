use std::f64::consts::PI;

use shared::js::{atan2, cos, hypot, max, sin};
use shared::math::wrap_angle;
use shared::motion::PlayerMode;

use crate::battle::orders::KeptPlace;
use crate::battle::round::{Outcome, Ring, plane_at};
use crate::net::protocol::{Phase, Reason, Round, Zone};

/// Экран, который видит игрок во время боя.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    Seek,
    Lost,
    Offline,
    Full,
    Outdated,
    Gathering,
    Plane,
    Air,
    Fight,
    Fall,
    Victory,
    Defeat,
    Over,
    Watch,
}

impl Screen {
    /// Экран во всю страницу: на нём курсор свободен.
    pub const fn is_card(self) -> bool {
        matches!(self, Self::Victory | Self::Defeat | Self::Over | Self::Offline | Self::Full | Self::Outdated)
    }
}

/// По чему выбирают экран.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenFacts {
    /// Есть ли связь.
    pub is_ready: bool,
    pub phase: Option<Phase>,
    pub result: Option<Outcome>,
    /// Прыгнул ли из самолёта.
    pub has_jumped: bool,
    pub mode: PlayerMode,
    /// Ещё падает после смерти.
    pub is_falling: bool,
    /// Сколько миллисекунд нет связи.
    pub waited: f64,
    /// Ждёт первого ответа или нового боя.
    pub is_seeking: bool,
    pub refused: Option<Reason>,
    pub is_watching: bool,
}

/// Сколько миллисекунд падает убитый, прежде чем появится экран с местом.
pub const FALL: f64 = 3000.0;
const PATIENCE: f64 = 8000.0;
/// Место в бою сервер держит дольше: заставка поверх боя раньше времени только мешает.
const RETURN: f64 = 25_000.0;
const GOLDEN_ANGLE: f64 = 2.39996;
const CLOSEST: f64 = 0.35;

fn choose_without_server(facts: &ScreenFacts) -> Screen {
    match facts.refused {
        Some(Reason::Version) => Screen::Outdated,
        Some(Reason::Full) => Screen::Full,
        None if facts.waited > if facts.is_seeking { PATIENCE } else { RETURN } => Screen::Offline,
        None if facts.is_seeking => Screen::Seek,
        None => Screen::Lost,
    }
}

pub fn choose_screen(facts: &ScreenFacts) -> Screen {
    if !facts.is_ready {
        return choose_without_server(facts);
    }
    match (facts.phase, facts.result) {
        (None, _) => Screen::Seek,
        (Some(Phase::Gathering), _) => Screen::Gathering,
        (_, Some(Outcome { place: 1, .. })) => Screen::Victory,
        (_, Some(_)) if facts.is_falling => Screen::Fall,
        (Some(Phase::Over), _) => Screen::Over,
        (_, Some(_)) if facts.is_watching => Screen::Watch,
        (_, Some(_)) => Screen::Defeat,
        (Some(Phase::Flight), None) if !facts.has_jumped => Screen::Plane,
        _ if facts.mode == PlayerMode::Glide => Screen::Air,
        _ => Screen::Fight,
    }
}

pub fn format_clock(ms: f64) -> String {
    let seconds = max(0.0, (ms / 1000.0).ceil()) as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub const fn plural(count: u32, [one, few, many]: [&str; 3]) -> &str {
    match (count % 100, count % 10) {
        (11..=19, _) => many,
        (_, 1) => one,
        (_, 2..=4) => few,
        _ => many,
    }
}

/// Число в таблице сверху.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableCell {
    pub value: String,
    pub label: &'static str,
    pub is_main: bool,
    /// Пора торопиться.
    pub is_hot: bool,
}

impl TableCell {
    fn count(value: u8, names: [&'static str; 3]) -> Self {
        Self { value: value.to_string(), label: plural(value.into(), names), ..Self::default() }
    }

    fn main(value: String, label: &'static str) -> Self {
        Self { value, label, is_main: true, is_hot: false }
    }
}

/// Таблица сверху: где идёт бой и числа под ним.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub title: String,
    pub cells: Vec<TableCell>,
}

fn describe_zone(zone: &Zone, now: f64) -> TableCell {
    if now < zone.since {
        return TableCell::main(format_clock(zone.since - now), "до сжатия");
    }
    let (value, label) = if now < zone.until {
        (format_clock(zone.until - now), "круг сжимается")
    } else {
        ("Финал".to_owned(), "круг больше не сжимается")
    };
    TableCell { is_hot: true, ..TableCell::main(value, label) }
}

pub fn describe_table(screen: Screen, data: &Round, now: f64, kills: u8) -> Option<Table> {
    let alive = || TableCell::count(data.left, ["живой", "живых", "живых"]);
    let (title, cells) = if screen == Screen::Gathering {
        let people = TableCell::count(data.fighters, ["человек", "человека", "человек"]);
        (data.place.clone(), vec![people, TableCell::main(format_clock(data.until - now), "до вылета")])
    } else if data.phase == Phase::Flight {
        (String::new(), vec![alive(), TableCell::main(format_clock(data.flight.until - now), "до конца полёта")])
    } else if data.phase == Phase::Fight && !screen.is_card() {
        let kills = TableCell::count(kills, ["убийство", "убийства", "убийств"]);
        (String::new(), vec![alive(), describe_zone(&data.zone, now), kills])
    } else {
        return None;
    };
    Some(Table { title, cells })
}

/// Куда и сколько идти до края круга.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayBack {
    pub meters: f64,
    /// Поворот стрелки от взгляда игрока.
    pub turn: f64,
}

pub fn way_back([x, y]: [f64; 2], yaw: f64, circle: &Ring) -> WayBack {
    let (dx, dy) = (circle.x - x, circle.y - y);
    WayBack { meters: max(1.0, (hypot(&[dx, dy]) - circle.radius).ceil()), turn: wrap_angle(atan2(dx, dy) - yaw) }
}

/// Своё место на сборе: номера расходятся по кругу, но дом не отделяет от середины никого.
pub fn camp_place(camp: &Ring, id: u16, is_blocked: impl Fn([f64; 2]) -> bool) -> [f64; 2] {
    const NEARER: [f64; 5] = [1.0, 0.8, 0.6, 0.4, 0.2];
    const SHOULDER: f64 = 1.0;
    let id = f64::from(id);
    let (east, north) = (sin(id * GOLDEN_ANGLE), cos(id * GOLDEN_ANGLE));
    let distance = camp.radius * (CLOSEST + (1.0 - CLOSEST) * (id * 0.618 % 1.0));
    let at = |away: f64| [camp.x + east * away, camp.y + north * away];
    let is_open = |away: f64| (0..).map(f64::from).take_while(|&step| step <= away + SHOULDER).all(|step| !is_blocked(at(step)));
    at(distance * NEARER.into_iter().find(|share| is_open(distance * share)).unwrap_or(0.0))
}

/// Куда смотреть, в градусах.
pub fn look_at([x, y]: [f64; 2], to: [f64; 2]) -> f64 {
    atan2(to[0] - x, to[1] - y) * 180.0 / PI
}

/// Где скоро окажется игрок. Весь бой это первый круг, а пока все собираются, ещё и путь самолёта: маршрут сервер присылает сразу.
pub fn places_ahead(round: &Round) -> Vec<KeptPlace> {
    if round.phase == Phase::Over {
        return Vec::new();
    }
    let Ring { x, y, .. } = Ring::from(&round.zone.from);
    let mut places = vec![KeptPlace { x, y, height: 0.0 }];
    if round.phase != Phase::Fight {
        places.extend([round.flight.since, round.flight.until].map(|time| {
            let plane = plane_at(&round.flight, time);
            KeptPlace { x: plane.x, y: plane.y, height: plane.height }
        }));
    }
    places
}
