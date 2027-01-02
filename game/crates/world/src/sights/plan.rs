use city::landmarks::construction::LandmarkPlan;
use city::landmarks::outer_landmarks::western_diameter::DiameterSection;
use city::tiles::open_district;
use shared::city::{BadPack, City, Road, tile_index_at};
use shared::js;
use shared::landmarks::southern_details::mast_warning_lights;
use shared::math::length2;

use crate::props::TowerSpot;

/// Что памятникам нужно от города. Собирается один раз, дальше им пользуются фоновые потоки.
#[derive(Clone, Debug)]
pub struct SightsPlan {
    pub landmarks: LandmarkPlan,
    /// Полотно Дворцового моста: доля пути от берега и высота.
    pub bridge_profile: Vec<[f64; 2]>,
    /// Опоры электропередачи и башенные краны.
    pub pylons: Vec<TowerSpot>,
    pub cranes: Vec<TowerSpot>,
}

/// Высота крана в натуральную величину.
const CRANE_HEIGHT: f64 = 72.8;

impl SightsPlan {
    /// Телефон ЗСД подробно не рисует.
    pub fn new(city: &City, is_mobile: bool) -> Result<Self, BadPack> {
        let district = open_district()?;
        let mut pylons = Vec::new();
        for line in &district.power_lines {
            let last = line.path.len().saturating_sub(1);
            pylons.extend(line.path.iter().enumerate().map(|(index, &[x, y])| {
                let ([x0, y0], [x1, y1]) = (line.path[index.saturating_sub(1)], line.path[last.min(index + 1)]);
                let heading = js::atan2(y1 - y0, x1 - x0) + std::f64::consts::PI / 2.0;
                TowerSpot { x, y, heading, scale: if line.is_high_voltage { 1.2 } else { 1.0 } }
            }));
        }
        let tall_sites = district.construction_sites.iter().enumerate().filter(|(_, site)| site.numbers[1] > 3);
        let cranes = tall_sites.map(|(index, site)| {
            const REACH: f64 = 13.5;
            let floors = site.numbers[1] as f64;
            TowerSpot {
                x: site.x + js::sin(site.angle) * REACH,
                y: site.y - js::cos(site.angle) * REACH,
                heading: index as f64 * 2.4,
                scale: if floors < 9.0 { 0.24 + floors * 0.05 } else { 0.72 + ((index * 7) % 10) as f64 * 0.045 },
            }
        });
        let cranes = cranes.collect();
        let diameter_sections = if is_mobile { Vec::new() } else { diameter_sections(city) };
        Ok(Self {
            landmarks: LandmarkPlan { winter_palace: winter_palace_walls(city), district, diameter_sections },
            bridge_profile: palace_bridge_profile(city),
            pylons,
            cranes,
        })
    }

    /// Верхушки кранов: x, y, высота. Ночью на них горят огни.
    pub fn crane_tips(&self) -> Vec<[f64; 3]> {
        self.cranes.iter().map(|crane| [crane.x, crane.y, CRANE_HEIGHT * crane.scale]).collect()
    }

    /// Все верхушки с красными огнями: сначала южные мачты, потом краны. От номера зависит, когда огонь мигает.
    pub fn red_tips(&self) -> Vec<[f64; 3]> {
        mast_warning_lights().chain(self.crane_tips()).collect()
    }
}

/// Контур дома, который стоит там, где Зимний дворец: он один в округе такой изрезанный.
fn winter_palace_walls(city: &City) -> Vec<[f64; 4]> {
    const PLACE: [f64; 2] = [-106.8, 155.0];
    const TILE: f64 = 250.0;
    let buildings = &city.buildings;
    let outline_of = |building: u32| {
        let ring = buildings.first_ring[building as usize] as usize;
        buildings.ring[ring] as usize..buildings.ring[ring + 1] as usize
    };
    let mut nearest = (60.0, None);
    for row in [-1.0, 0.0, 1.0] {
        for column in [-1.0, 0.0, 1.0] {
            let Some(tile) = tile_index_at(PLACE[0] + column * TILE, PLACE[1] + row * TILE) else { continue };
            for building in buildings.tiles[tile].clone() {
                let outline = outline_of(building);
                let count = outline.len() as f64;
                let center = |values: &[f32]| values[outline.clone()].iter().fold(0.0, |sum, &value| sum + f64::from(value) / count);
                let distance = length2(center(&buildings.point_x) - PLACE[0], center(&buildings.point_y) - PLACE[1]);
                if distance < nearest.0 && outline.len() > 30 {
                    nearest = (distance, Some(building));
                }
            }
        }
    }
    let Some(building) = nearest.1 else { return Vec::new() };
    let outline = outline_of(building);
    let point = |index: usize| [f64::from(buildings.point_x[index]), f64::from(buildings.point_y[index])];
    let wall = |index: usize| {
        let ([x0, y0], [x1, y1]) = (point(index), point(if index + 1 < outline.end { index + 1 } else { outline.start }));
        [x0, y0, x1, y1]
    };
    outline.clone().map(wall).collect()
}

fn points_of(road: &Road) -> Vec<[f64; 2]> {
    road.points.as_chunks::<2>().0.iter().map(|point| point.map(f64::from)).collect()
}

fn heights_of(road: &Road) -> Vec<f64> {
    road.heights.iter().flatten().copied().map(f64::from).collect()
}

fn palace_bridge_profile(city: &City) -> Vec<[f64; 2]> {
    const START: [f64; 2] = [-507.0, 342.5];
    const END: [f64; 2] = [-353.0, 134.5];
    let is_deck = |road: &&Road| city.name(road.name_index) == "Дворцовый мост" && road.heights.is_some() && road.points.len() > 10;
    let Some(road) = city.roads.iter().find(is_deck) else { return Vec::new() };
    let (dx, dy) = (END[0] - START[0], END[1] - START[1]);
    let length = length2(dx, dy);
    let along = |[x, y]: [f64; 2]| ((x - START[0]) * dx + (y - START[1]) * dy) / length / length;
    let mut profile: Vec<[f64; 2]> = points_of(road).into_iter().zip(heights_of(road)).map(|(at, height)| [along(at), height]).collect();
    profile.sort_by(|a, b| a[0].total_cmp(&b[0]));
    profile
}

fn diameter_sections(city: &City) -> Vec<DiameterSection> {
    let is_diameter = |road: &&Road| road.heights.is_some() && road.width >= 14.0 && city.name(road.name_index) == "ЗСД";
    let section = |road| DiameterSection { points: points_of(road), heights: heights_of(road), deck_width: road.width };
    city.roads.iter().filter(is_diameter).map(section).collect()
}
