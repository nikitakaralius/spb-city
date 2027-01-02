use shared::js::{cos, sin};
use shared::math::{clamp, length2};

use crate::player::around::Around;

const GULF: &str = "Финский залив";
/// Западнее уже залив.
const GULF_SHORE: f64 = -5300.0;
const NEAR_GULF: f64 = -3500.0;
/// Мост над головой: выше этого настил уже мешает.
const LOWEST_DECK: f64 = -5.0;
/// Сколько метров простора стоят лишней дороги.
const OPEN_BONUS: f64 = 170.0;

/// Место для катера и курс, которым с него уйти.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatSpot {
    pub at: [f64; 2],
    pub heading: f64,
}

/// Сколько метров свободной воды впереди.
pub(super) fn free_water_ahead(around: &Around<'_>, standing: f64, [x, y]: [f64; 2], heading: f64, reach: f64) -> f64 {
    let (dx, dy) = (sin(heading), cos(heading));
    let mut distance = 0.0;
    while distance < reach && around.can_boat_be_at(standing, [x + dx * (distance + 6.0), y + dy * (distance + 6.0)]) {
        distance += 6.0;
    }
    distance
}

/// Поиск места: `standing` это высота, на которой игрок стоит, `yaw`: куда он смотрит.
struct Search<'a> {
    around: &'a Around<'a>,
    standing: f64,
    from: [f64; 2],
    yaw: f64,
    is_flooded: bool,
}

impl Search<'_> {
    fn is_open(&self, at: [f64; 2]) -> bool {
        self.around.can_boat_be_at(self.standing, at)
    }

    fn is_ring_clear(&self, [x, y]: [f64; 2], radius: f64) -> bool {
        (0..8).all(|i| self.is_open([x + cos(f64::from(i) * 0.785) * radius, y + sin(f64::from(i) * 0.785) * radius]))
    }

    fn is_clear(&self, at: [f64; 2], radius: f64, player: [f64; 2]) -> bool {
        let has_deck = || self.around.ground.deck_height(at[0], at[1], 30.0).is_some_and(|deck| deck > LOWEST_DECK);
        let has_ship = || self.around.hulls_near(player).iter().any(|hull| length2(hull.x - at[0], hull.y - at[1]) < 26.0);
        self.is_open(at)
            && self.is_ring_clear(at, radius)
            && self.is_ring_clear(at, radius / 2.0)
            && (self.is_flooded || !has_deck() && !has_ship())
    }

    /// Курс с самым длинным свободным ходом, ближе к взгляду лучше, и сам этот ход.
    fn best_heading(&self, at: [f64; 2]) -> (f64, f64) {
        let mut best = (-1.0, 0.0, 0.0);
        for index in 0..24 {
            let heading = self.yaw + f64::from(index) * 0.2618;
            let run = free_water_ahead(self.around, self.standing, at, heading, 240.0);
            let score = run - f64::from(index.min(24 - index)) * 5.0;
            if score > best.0 {
                best = (score, heading, run);
            }
        }
        (best.1, best.2)
    }

    /// Ищет кругами от игрока. `radius`: сколько простора нужно вокруг, `least_run`: сколько впереди.
    fn around(&self, radius: f64, least_run: f64, reach: f64, player: [f64; 2]) -> Option<BoatSpot> {
        let [x, y] = self.from;
        let mut best = None;
        let mut best_score = 1e9;
        let mut distance = 0.0;
        while distance < reach && distance - OPEN_BONUS < best_score {
            let count = if distance == 0.0 { 1.0 } else { (distance * 6.3 / 14.0).ceil() + 5.0 };
            for index in 0..count as u32 {
                let angle = f64::from(index) / count * 6.2832;
                let at = [x + cos(angle) * distance, y + sin(angle) * distance];
                if !self.is_clear(at, radius, player) {
                    continue;
                }
                let score = distance - if !self.is_flooded && self.is_ring_clear(at, 45.0) { OPEN_BONUS } else { 0.0 };
                if score >= best_score {
                    continue;
                }
                let (heading, run) = self.best_heading(at);
                if run >= least_run {
                    best = Some(BoatSpot { at, heading });
                    best_score = score;
                }
            }
            distance += 6.0;
        }
        best
    }
}

/// Ищет место и курс для катера у точки `from`. `player`: где игрок и на какой высоте стоит.
pub fn find_boat_spot(around: &Around<'_>, player: [f64; 3], from: [f64; 2], yaw: f64) -> Option<BoatSpot> {
    let is_flooded = around.is_flooded();
    let [x, y, standing] = player;
    let search = Search { around, standing, from, yaw, is_flooded };
    if is_flooded {
        return search.around(4.5, 30.0, 1000.0, [x, y]).or_else(|| search.around(3.8, 0.0, 1000.0, [x, y]));
    }
    let wide = search.around(10.0, 90.0, 1000.0, [x, y]);
    let is_far = |spot: &BoatSpot| length2(spot.at[0] - from[0], spot.at[1] - from[1]) > OPEN_BONUS;
    match wide {
        Some(spot) if !is_far(&spot) => Some(spot),
        Some(far) => search.around(6.0, 60.0, 110.0, [x, y]).or(Some(far)),
        None => search.around(6.0, 60.0, 1000.0, [x, y]),
    }
}

/// Название реки или канала под катером.
pub fn water_place_name(around: &Around<'_>, [x, y]: [f64; 2]) -> String {
    let (ground, city) = (around.ground, &around.ground.city);
    let is_open = (0..8).all(|i| ground.is_water(x + cos(f64::from(i) * 0.785) * 46.0, y + sin(f64::from(i) * 0.785) * 46.0));
    if is_open && x < GULF_SHORE {
        return GULF.to_owned();
    }
    let is_neva = |name: usize| city.name(name).contains("Нев");
    let mut nearest = (1e9, 0);
    for line in city.water_lines.iter().filter(|line| !is_open || is_neva(line.name_index)) {
        let points = line.points.as_chunks::<2>().0;
        for [from, to] in points.array_windows::<2>() {
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let t = clamp(((x - from[0]) * dx + (y - from[1]) * dy) / (dx * dx + dy * dy + 1e-9), 0.0, 1.0);
            let distance = length2(from[0] + dx * t - x, from[1] + dy * t - y);
            nearest = if distance < nearest.0 { (distance, line.name_index) } else { nearest };
        }
    }
    let (distance, name) = nearest;
    if distance > if is_neva(name) { 420.0 } else { 130.0 } {
        return if x < NEAR_GULF { GULF } else { "На катере" }.to_owned();
    }
    city.name(name).to_owned()
}
