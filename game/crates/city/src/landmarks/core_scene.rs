//! Памятники, которые строятся первыми, одним заданием: весь центр, храмы, новые станции, Дворцовый мост и корабль.

use std::collections::HashMap;

use shared::geometry::{BuiltMesh, DRAWN_VERTEX_LIMIT, Mesh, MeshBuilder, MeshSettings};
use shared::landmarks::{TopsCollector, TopsPatch};

use super::cells::{CellCollector, CellFilter, CellLevel};
use super::city_landmarks::add_city_landmarks;
use super::city_landmarks::new_metro_sites::add_new_metro_sites;
use super::city_landmarks::palace_bridge::{PalaceBridge, build_palace_bridge};
use super::city_landmarks::scarlet_sails_ship::add_scarlet_sails_ship;
use super::historic_buildings::add_historic_landmarks;

/// Подпись памятника: место на карте и как далеко от него искать верхушку.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct LandmarkTag {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    /// С какой высоты вершина считается верхушкой. Ниже девяти метров не считается и при нуле.
    pub lowest_top: f64,
    /// Самая высокая вершина рядом, в сцене.
    pub top: Option<[f32; 3]>,
}

const TAG_CELL: f64 = 64.0;
const LOWEST_TAG_TOP: f32 = 9.0;

/// Ищет самую высокую вершину у каждой подписи.
struct TagTops<'a> {
    tags: &'a mut [LandmarkTag],
    by_cell: HashMap<[i32; 2], Vec<usize>>,
}

fn tag_cell(x: f64, y: f64) -> [i32; 2] {
    [x, y].map(|value| (value / TAG_CELL).floor() as i32)
}

impl<'a> TagTops<'a> {
    fn new(tags: &'a mut [LandmarkTag]) -> Self {
        let mut by_cell: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
        for (index, tag) in tags.iter().enumerate() {
            let from = tag_cell(tag.x - tag.radius, tag.y - tag.radius);
            let to = tag_cell(tag.x + tag.radius, tag.y + tag.radius);
            for x in from[0]..=to[0] {
                for y in from[1]..=to[1] {
                    by_cell.entry([x, y]).or_default().push(index);
                }
            }
        }
        Self { tags, by_cell }
    }

    fn add(&mut self, mesh: &Mesh) {
        for vertex in 0..mesh.vertex_count() {
            let place = mesh.position(vertex);
            if place[1] <= LOWEST_TAG_TOP {
                continue;
            }
            let (x, y) = (f64::from(place[0]), -f64::from(place[2]));
            for &index in self.by_cell.get(&tag_cell(x, y)).into_iter().flatten() {
                let tag = &mut self.tags[index];
                let is_near = (x - tag.x).abs() < tag.radius && (y - tag.y).abs() < tag.radius;
                if is_near && tag.top.map_or(f64::from(place[1]) > tag.lowest_top, |top| place[1] > top[1]) {
                    tag.top = Some(place);
                }
            }
        }
    }
}

pub struct CoreLandmarks<'a> {
    /// Клетки центра и храмов.
    pub city_cells: CellCollector<'a>,
    /// Клетки новых станций метро, они видны с других расстояний.
    pub metro_cells: CellCollector<'a>,
    /// Стены: город, храмы, новые станции.
    pub solids: [Vec<[f64; 4]>; 3],
    pub tops: TopsPatch,
    pub palace_bridge: PalaceBridge,
    pub ship: MeshBuilder,
}

fn build(add: impl FnOnce(&mut MeshBuilder)) -> BuiltMesh {
    let settings = MeshSettings { far_detail: Some(1.0), vertex_limit: Some(DRAWN_VERTEX_LIMIT), ..MeshSettings::default() };
    let mut mesh = MeshBuilder::with_settings(settings);
    add(&mut mesh);
    mesh.finish()
}

/// Строит всё сразу. `is_near` решает, какие клетки нужны подробно уже сейчас, подписям дописываются верхушки.
pub fn build_core_landmarks<'a>(
    winter_palace: &[[f64; 4]],
    bridge_profile: &[[f64; 2]],
    tags: &mut [LandmarkTag],
    is_near: &'a dyn Fn([f64; 2], CellLevel) -> bool,
) -> CoreLandmarks<'a> {
    let mut city_cells = CellCollector::new(CellFilter::Near(is_near));
    let mut metro_cells = CellCollector::new(CellFilter::Near(is_near));
    let mut tops = TopsCollector::default();
    let mut tag_tops = TagTops::new(tags);
    let mut collect_city = |built: BuiltMesh| {
        for part in &built.parts {
            tag_tops.add(part);
            tops.add(part);
            city_cells.add(part);
        }
        built.solids
    };
    let city_solids = collect_city(build(|mesh| add_city_landmarks(mesh, winter_palace)));
    let historic_solids = collect_city(build(add_historic_landmarks));
    let metro = build(add_new_metro_sites);
    for part in &metro.parts {
        tops.add(part);
        metro_cells.add(part);
    }
    let mut ship = MeshBuilder::new();
    add_scarlet_sails_ship(&mut ship);
    CoreLandmarks {
        city_cells,
        metro_cells,
        solids: [city_solids, historic_solids, metro.solids],
        tops: tops.finish(),
        palace_bridge: build_palace_bridge(bridge_profile),
        ship,
    }
}
