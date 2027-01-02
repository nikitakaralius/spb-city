use shared::city::{TILE_SIZE, hash01};
use shared::js::{clamp, int32, max};
use shared::math::length2;

use super::{HouseFacades, LitWall};
use crate::geometry::is_inside_rings;
use crate::props::Lamp;
use crate::tiles::{CityPlan, bounds_of, tile_origin};

/// Чем светит стена.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    /// Витрина обычного магазина.
    Shop,
    Pharmacy,
    /// Неон бара: номер цвета и номер рисунка, оба от 0 до 4.
    Bar {
        color: u8,
        picture: u8,
    },
    /// Фонарь над крыльцом.
    Porch,
    /// Окна жилого дома.
    Windows {
        is_panel_house: bool,
    },
}

impl LightKind {
    /// Одно число для видеокарты.
    pub fn code(self) -> i32 {
        match self {
            Self::Shop => 0,
            Self::Pharmacy => 1,
            Self::Bar { color, picture } => 2 + i32::from(color) + i32::from(picture) * 5,
            Self::Porch => -1,
            Self::Windows { is_panel_house: false } => -2,
            Self::Windows { is_panel_house: true } => -3,
        }
    }

    fn has_neon(self) -> bool {
        matches!(self, Self::Pharmacy | Self::Bar { .. })
    }
}

/// Световое пятно на стене.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacadeLight {
    pub at: [f64; 2],
    /// Куда смотрит стена.
    pub normal: [f64; 2],
    pub height: f64,
    /// Ширина витрины, у неона сдвиг от середины вывески до двери, у окон ноль.
    pub extent: f64,
    pub kind: LightKind,
}

impl FacadeLight {
    /// С точностью f32: в таком виде старая игра сверяет с вывесками остальной свет.
    pub(super) fn rounded(self) -> Self {
        let round = |v: f64| f64::from(v as f32);
        let Self { at, normal, height, extent, kind } = self;
        Self { at: at.map(round), normal: normal.map(round), height: round(height), extent: round(extent), kind }
    }

    pub fn packed(&self) -> [f64; 7] {
        let ([x, y], [nx, ny]) = (self.at, self.normal);
        [x, y, nx, ny, self.height, self.extent, f64::from(self.kind.code())]
    }
}

const BAR_STREETS: [[[f64; 2]; 2]; 3] =
    [[[1691.0, -691.0], [1481.0, -1418.0]], [[804.0, -471.0], [630.0, -747.0]], [[1309.0, -583.0], [1240.0, -860.0]]];
const PHARMACY_WORDS: [&str; 5] = ["аптек", "apteka", "ригла", "живика", "озерки"];
/// Слово бара считается, только если с него начинается слово вывески.
const BAR_WORDS: [&str; 12] = ["бар", "паб", "bar", "pub", "пиво", "beer", "рюмоч", "клуб", "club", "вино", "wine", "кальян"];
const NOT_BAR_WORDS: [&str; 14] =
    ["опти", "optic", "салон", "банк", "школ", "студи", "клиник", "магаз", "цвет", "стомат", "отел", "hotel", "хостел", "нотар"];

fn is_on_bar_street([x, y]: [f64; 2]) -> bool {
    BAR_STREETS.iter().any(|[[ax, ay], [bx, by]]| {
        let (dx, dy) = (bx - ax, by - ay);
        let t = clamp(((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy), 0.0, 1.0);
        length2(ax + dx * t - x, ay + dy * t - y) < 26.0
    })
}

fn has_bar_word(sign: &str) -> bool {
    let is_letter = |letter: char| matches!(letter, 'а'..='я' | 'a'..='z');
    let starts_word = |at: usize| !sign[..at].chars().next_back().is_some_and(is_letter);
    BAR_WORDS.iter().any(|word| sign.match_indices(word).any(|(at, _)| starts_word(at)))
}

/// Свет витрины: у баров и аптек он неоновый, если сбоку есть место для двери.
/// `roll`: случайное число вывески, `door`: место двери вдоль стены.
pub(super) fn shop_light(wall: &LitWall, along: f64, width: f64, height: f64, sign: &str, roll: f64, door: Option<f64>) -> FacadeLight {
    let at = wall.point(along);
    let sign = sign.to_lowercase();
    let has_any = |words: &[&str]| words.iter().any(|word| sign.contains(word));
    let kind = if has_any(&PHARMACY_WORDS) {
        LightKind::Pharmacy
    } else if has_bar_word(&sign) || (is_on_bar_street(at) && roll < 0.62 && !has_any(&NOT_BAR_WORDS)) {
        LightKind::Bar { color: (int32(roll * 997.0) % 5) as u8, picture: ((roll * 371.0) % 1.0 * 5.0) as u8 }
    } else {
        LightKind::Shop
    };
    let (kind, extent) = match door {
        Some(door) if kind.has_neon() => (kind, door - along),
        _ => (LightKind::Shop, width),
    };
    FacadeLight { at, normal: wall.normal(), height, extent, kind }
}

/// Редкий свет из окон домов плитки. Рядом с фонарями и уже занятым светом его нет.
pub fn window_lights(plan: &CityPlan, tile: usize, houses: &impl HouseFacades, lamps: &[Lamp], lights: &[FacadeLight]) -> Vec<FacadeLight> {
    const MOST: usize = 70;
    let buildings = &plan.city.buildings;
    let [left, bottom] = tile_origin(tile);
    let (columns, rows) = (left..left + TILE_SIZE, bottom..bottom + TILE_SIZE);
    let footprints: Vec<_> = plan
        .buildings_in(tile)
        .map(|building| {
            let rings = plan.rings_of(building);
            (building, bounds_of(rings[0].iter().copied()), rings)
        })
        .collect();
    let is_inside_neighbour = |house: usize, [x, y]: [f64; 2]| {
        footprints.iter().any(|(building, [x0, y0, x1, y1], rings)| {
            let [corner_x, corner_y] = rings[0][0];
            *building != house
                && buildings.base_height_quarters[*building] <= 20
                && buildings.height_quarters[*building] >= 2
                && (corner_x - x).abs() <= 260.0
                && (corner_y - y).abs() <= 260.0
                && (*x0..=*x1).contains(&x)
                && (*y0..=*y1).contains(&y)
                && is_inside_rings(rings, [x, y])
        })
    };

    // место и радиус, ближе которого света больше нет
    let mut taken: Vec<([f64; 2], f64)> = lamps.iter().map(|lamp| ([left + lamp.at[0], bottom - lamp.at[2]], 24.0)).collect();
    taken.extend(lights.iter().map(|light| (light.at, 11.0)));
    let mut added = vec![];
    for (building, _, rings) in &footprints {
        let building = *building;
        let height = f64::from(buildings.height_quarters[building]) - f64::from(buildings.base_height_quarters[building]);
        let height = height / 4.0;
        let has_windows = matches!(buildings.style[building], 0 | 1 | 3..=7);
        if !has_windows || buildings.base_height_quarters[building] > 4 || height < 5.0 {
            continue;
        }
        let kind = LightKind::Windows { is_panel_house: houses.facade_kind(building) == 7 };
        let outline = &rings[0];
        for (edge, (from, to)) in outline.iter().zip(outline.iter().cycle().skip(1)).enumerate() {
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let length = length2(dx, dy);
            if added.len() >= MOST {
                return added;
            }
            if length < 9.0 {
                continue;
            }
            let normal = [dy / length, -dx / length];
            let count = max(1.0, (length / 30.0).trunc());
            for k in 0..count as usize {
                let roll = hash01(building as f64, (edge * 6 + k) as f64);
                let t = (k as f64 + 0.3 + 0.4 * roll) / count;
                let at = [from[0] + dx * t, from[1] + dy * t];
                if !columns.contains(&at[0]) || !rows.contains(&at[1]) {
                    continue;
                }
                let is_taken = taken.iter().any(|&([x, y], radius)| length2(x - at[0], y - at[1]) <= radius);
                if is_taken || is_inside_neighbour(building, [at[0] + normal[0] * 1.5, at[1] + normal[1] * 1.5]) {
                    continue;
                }
                taken.push((at, 19.0));
                added.push(FacadeLight { at, normal, height: if height > 9.0 { 3.7 } else { 3.1 }, extent: 0.0, kind });
            }
        }
    }
    added
}
