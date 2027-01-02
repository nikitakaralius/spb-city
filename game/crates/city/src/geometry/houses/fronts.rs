use shared::js::{cos, or, sin};
use shared::math::length2;

use super::outline::{edge_at, edges, length_of};
use super::{House, is_edge_covered};
use crate::geometry::FacadeGrid;
use crate::tiles::{NearRoad, RoadSegment, nearest_road};

/// Улица перед стеной.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// Двор или дорога далеко.
    Blind,
    Street,
    /// На первом этаже магазины.
    Shops,
}

impl Front {
    /// Биты в признаках стены.
    pub fn flags(self) -> u8 {
        match self {
            Self::Blind => 0,
            Self::Street => 4,
            Self::Shops => 12,
        }
    }
}

/// Ближайшие дороги в двух и в восьми метрах перед серединой стены.
fn roads_in_front(ring: &[[f64; 2]], edge: usize, roads: &[RoadSegment], reach: f64) -> Option<(NearRoad, Option<NearRoad>)> {
    let (a, b) = edge_at(ring, edge);
    let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let length = or(length_of((a, b)), 1.0);
    let normal = [(b[1] - a[1]) / length, -(b[0] - a[0]) / length];
    let at = |offset: f64| nearest_road(roads, middle[0] + normal[0] * offset, middle[1] + normal[1] * offset, reach);
    Some((at(2.0)?, at(8.0)))
}

/// Выходит ли стена на улицу и на какую.
pub fn street_front(ring: &[[f64; 2]], edge: usize, roads: &[RoadSegment]) -> Front {
    match roads_in_front(ring, edge, roads, 26.0) {
        Some((near, far)) if near.distance < 4.0 || far.is_some_and(|far| far.distance < near.distance) => {
            if near.class < 3 {
                Front::Shops
            } else {
                Front::Street
            }
        }
        _ => Front::Blind,
    }
}

/// Выходит ли стена на улицу или на открытое место перед ней.
pub fn is_street_facade(ring: &[[f64; 2]], edge: usize, roads: &[RoadSegment]) -> bool {
    street_front(ring, edge, roads) != Front::Blind
        || roads_in_front(ring, edge, roads, 48.0).is_some_and(|(near, far)| far.is_some_and(|far| far.distance < near.distance - 3.0))
}

pub(super) fn is_shopping_street(name: &str) -> bool {
    const STREETS: [&str; 20] = [
        "Рубинштейна",
        "Белинского",
        "Жуковского",
        "Некрасова",
        "Конюшенн",
        "Казанская",
        "Марата",
        "Маяковского",
        "Восстания",
        "Гороховая",
        "Садовая",
        "Итальянская",
        "Ломоносова",
        "Пестеля",
        "Моховая",
        "Литейн",
        "Владимирск",
        "Большая Морская",
        "Большой проспект",
        "Каменноостровск",
    ];
    STREETS.iter().any(|street| name.contains(street))
}

/// Добавляет магазины старым домам на торговых улицах и трети остальных.
pub fn shopfront(house: House<'_>, style: u8, front: Front) -> Front {
    let buildings = house.buildings();
    if front != Front::Street || style > 1 || buildings.no_shops[house.number] {
        return front;
    }
    let street = usize::from(buildings.street[house.number]).checked_sub(1);
    let is_shopping = street.is_some_and(|street| house.index.is_shopping_street[street]);
    if is_shopping || house.roll(71.0) < 0.33 { Front::Shops } else { Front::Street }
}

pub const CORNER_TURRET_RADIUS: f64 = 2.5;
pub const CORNER_TURRET_MARGIN: f64 = 3.3;

/// Ищет парадный угол двух уличных стен под башенку. Возвращает ребро перед углом.
pub fn turret_corner(
    house: House<'_>,
    ring: &[[f64; 2]],
    height: f64,
    roads: &[RoadSegment],
    is_covered: impl Fn(f64, f64) -> bool,
) -> Option<usize> {
    let style = house.style();
    let is_plain = style > 1 || house.tagged_wall_color().is_some() || house.is_new_build();
    if is_plain || !(13.0..=27.0).contains(&height) || (style > 0 && house.roll(41.0) > 0.5) {
        return None;
    }
    let suits = |&edge: &usize| {
        if house.roll(edge as f64 * 2.0 + 61.0) > 0.55 {
            return false;
        }
        let next = (edge + 1) % ring.len();
        let (a, b) = edge_at(ring, edge);
        let (_, c) = edge_at(ring, next);
        let ([ax, ay], [bx, by]) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let (length_a, length_b) = (length2(ax, ay), length2(bx, by));
        if length_a < 9.0 || length_b < 9.0 || ax * by - ay * bx < 0.2 * length_a * length_b {
            return false;
        }
        let turn = (ax * bx + ay * by) / length_a / length_b;
        let has_arch_near = house
            .arches()
            .iter()
            .any(|arch| (arch.edge == edge && arch.offset > length_a - 6.0) || (arch.edge == next && arch.offset < 6.0));
        let [x, y] = corner_turret_center(ring, edge);
        !(turn > 0.5 || turn < -0.35 || has_arch_near)
            && [edge, next].into_iter().all(|edge| street_front(ring, edge, roads) != Front::Blind)
            && ![edge, next].into_iter().any(|edge| is_edge_covered(&is_covered, ring, edge))
            && !(0..8).map(f64::from).any(|side| is_covered(x + cos(side * 0.785) * 3.2, y + sin(side * 0.785) * 3.2))
    };
    (0..ring.len()).find(suits)
}

/// Середина башенки на углу после ребра.
pub fn corner_turret_center(ring: &[[f64; 2]], edge: usize) -> [f64; 2] {
    let (a, b) = edge_at(ring, edge);
    let (_, c) = edge_at(ring, (edge + 1) % ring.len());
    let (length_a, length_b) = (length_of((a, b)), length_of((b, c)));
    let x = (b[1] - a[1]) / length_a + (c[1] - b[1]) / length_b;
    let y = -(b[0] - a[0]) / length_a - (c[0] - b[0]) / length_b;
    let length = length2(x, y);
    [b[0] - (x / length) * 1.1, b[1] - (y / length) * 1.1]
}

/// Из двух самых длинных стен берёт ту, от которой дальше до дороги: там входы.
pub fn main_facade_edge(ring: &[[f64; 2]], roads: &[RoadSegment]) -> Option<usize> {
    let mut walls: Vec<(f64, usize)> = edges(ring).map(length_of).zip(0..).collect();
    walls.sort_by(|a, b| b.0.total_cmp(&a.0));
    let longest = walls.first()?.0;
    let mut best = None;
    let mut best_clearance = -1.0;
    for &(length, edge) in walls.iter().take(2).filter(|&&(length, _)| length >= longest * 0.75 && length >= 9.0) {
        let (a, b) = edge_at(ring, edge);
        let x = (a[0] + b[0]) / 2.0 + ((b[1] - a[1]) / length) * 2.0;
        let y = (a[1] + b[1]) / 2.0 - ((b[0] - a[0]) / length) * 2.0;
        let clearance = nearest_road(roads, x, y, 40.0).map_or(40.0, |road| road.distance);
        if clearance > best_clearance {
            best_clearance = clearance;
            best = Some(edge);
        }
    }
    best
}

/// Вход в подъезд.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entrance {
    pub at: [f64; 2],
    /// Вдоль стены.
    pub direction: [f64; 2],
    pub roll: f64,
}

/// Подъезды вдоль главной стены, через каждые шесть секций.
pub fn entrance_spots(house: House<'_>, roads: &[RoadSegment]) -> Vec<Entrance> {
    let style = house.style();
    let height = house.top() - house.base();
    if !matches!(style, 2 | 8) || house.base() >= 2.25 || height < if style == 2 { 8.0 } else { 4.0 } {
        return vec![];
    }
    let ring = house.outline();
    let Some(edge) = main_facade_edge(&ring, roads) else { return vec![] };
    let (a, b) = edge_at(&ring, edge);
    let length = length_of((a, b));
    let direction = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
    let grid = FacadeGrid::new(length, height, style, house.roll(1.0), house.facade_kind());
    let spot = |bay: u32| {
        let along = (f64::from(bay) + 0.5) * grid.bay_width;
        Entrance { at: [a[0] + direction[0] * along, a[1] + direction[1] * along], direction, roll: house.roll(f64::from(bay)) }
    };
    (2..grid.bay_count.saturating_sub(1)).step_by(6).map(spot).collect()
}

/// Дом с редким украшением фасада: эркеров у него нет.
pub fn is_rare_facade(style: u8, height: f64, roll: f64) -> bool {
    style == 0 && height > 12.0 && (((roll * 255.0).trunc() / 255.0) * 61.7) % 1.0 < 0.016
}

/// Эркер: откуда начинается и какой ширины, в метрах и в секциях.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BayWindow {
    pub start: f64,
    pub width: f64,
    pub span: u32,
}

/// Где на стене эркеры.
pub fn bay_windows(
    house: House<'_>,
    ring: &[[f64; 2]],
    edge: usize,
    [width, height]: [f64; 2],
    style: u8,
    is_covered: impl Fn(f64, f64) -> bool,
) -> Vec<BayWindow> {
    let roll = house.roll(1.0);
    if style > 1
        || house.tagged_wall_color().is_some()
        || width < 13.0
        || !(14.0..=28.0).contains(&height)
        || is_rare_facade(style, height, roll)
        || house.roll(31.0) > if style > 0 { 0.22 } else { 0.3 }
    {
        return vec![];
    }
    let grid = FacadeGrid::new(width, height, style, roll, 0);
    let bays = f64::from(grid.bay_count);
    let span = if grid.bay_count % 2 == 1 { 1 } else { 2 };
    let (a, b) = edge_at(ring, edge);
    let (dx, dy) = ((b[0] - a[0]) / width, (b[1] - a[1]) / width);
    let fits = |window: &BayWindow| {
        let BayWindow { start, width, .. } = *window;
        let meets_arch = |arch: &shared::city::Arch| arch.edge == edge && arch.offset + 2.2 > start && arch.offset - 2.2 < start + width;
        !house.arches().iter().any(meets_arch)
            && ![-0.3, width / 2.0, width + 0.3]
                .into_iter()
                .any(|along| is_covered(a[0] + dx * (start + along) + dy * 1.1, a[1] + dy * (start + along) - dx * 1.1))
    };
    let place = |bays: &[f64]| -> Vec<BayWindow> {
        let window = |&bay: &f64| BayWindow { start: bay * grid.bay_width, width: f64::from(span) * grid.bay_width, span };
        bays.iter().map(window).filter(fits).collect()
    };
    let side = (bays * 0.2).trunc().max(1.0);
    let paired = [side, bays - side - f64::from(span)];
    let is_long = width > 26.0 && grid.bay_count > 8;
    if is_long && house.roll(33.0) < 0.6 {
        return place(&paired);
    }
    let centered = place(&[(bays - f64::from(span)) / 2.0]);
    if centered.is_empty() && is_long { place(&paired) } else { centered }
}

/// Портик у сталинских домов с длинной стеной.
pub fn has_portico(house: House<'_>, style: u8, width: f64, grid: &FacadeGrid) -> bool {
    style == 1 && width > 19.0 && grid.floor_count > 4 && grid.bay_count > 5 && house.roll(51.0) < 0.6
}
