//! Стройка памятников по просьбам игры: далёкие группы, достройка клеток, предпросмотр. Главные строит [`super::core_scene`].

use std::collections::HashSet;

use indexmap::IndexMap;
use shared::city::District;
use shared::geometry::{BuiltMesh, DRAWN_VERTEX_LIMIT, MeshBuilder, MeshSettings, PackedMesh};
use shared::js::{max, min};
use shared::landmarks::{TopsCollector, TopsPatch};
use shared::math::length2;

use super::cells::{CellCollector, CellFilter, CellKey, CellLevel, CollectedCell};
use super::city_landmarks::add_city_landmarks;
use super::city_landmarks::new_metro_sites::add_new_metro_sites;
use super::city_landmarks::outskirts_sites::add_outskirts_sites;
use super::historic_buildings::add_historic_landmarks;
use super::outer_landmarks::western_diameter::{DiameterSection, add_western_diameter_details};
use super::outer_landmarks::{add_landmark_ground, add_landmark_shells};

/// Что памятникам нужно знать о городе.
#[derive(Clone, Debug, Default)]
pub struct LandmarkPlan {
    /// Стены Зимнего дворца, отрезками.
    pub winter_palace: Vec<[f64; 4]>,
    pub district: District,
    pub diameter_sections: Vec<DiameterSection>,
}

/// Группа памятников, которая строится за один раз.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum LandmarkSource {
    Core,
    NewMetro,
    Outskirts,
    Shells,
    Ground,
    WesternDiameter,
}

impl LandmarkSource {
    /// Группы, которые строят, когда игрок подходит к их району.
    pub const DISTANT: [Self; 4] = [Self::Outskirts, Self::Shells, Self::Ground, Self::WesternDiameter];

    /// С каких расстояний группу меняют на грубую: номер ряда дальностей.
    pub fn range_class(self) -> usize {
        match self {
            Self::Core => 0,
            Self::NewMetro | Self::Outskirts | Self::Shells => 1,
            Self::Ground => 2,
            Self::WesternDiameter => 3,
        }
    }

    /// Мешают ли полёту. Земля и ЗСД не мешают.
    fn is_standing(self) -> bool {
        !matches!(self, Self::Ground | Self::WesternDiameter)
    }

    fn build(self, plan: &LandmarkPlan, near: Option<[f64; 3]>, far_detail: Option<f64>) -> Vec<BuiltMesh> {
        let built = |draw: &dyn Fn(&mut MeshBuilder)| {
            let settings = MeshSettings { near, far_detail, vertex_limit: Some(DRAWN_VERTEX_LIMIT) };
            let mut mesh = MeshBuilder::with_settings(settings);
            draw(&mut mesh);
            mesh.finish()
        };
        match self {
            Self::Core => vec![built(&|mesh| add_city_landmarks(mesh, &plan.winter_palace)), built(&add_historic_landmarks)],
            Self::NewMetro => vec![built(&add_new_metro_sites)],
            Self::Outskirts => vec![built(&|mesh| add_outskirts_sites(mesh, &plan.district))],
            Self::Shells => vec![built(&add_landmark_shells)],
            Self::Ground => vec![built(&add_landmark_ground)],
            Self::WesternDiameter => vec![built(&|mesh| add_western_diameter_details(mesh, &plan.diameter_sections))],
        }
    }
}

/// Откуда смотрит игрок и до каких расстояний нужны подробный и средний вид.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NearView {
    pub at: [f64; 2],
    pub ranges: [f64; 2],
}

impl NearView {
    /// Нужен ли этот вид клетке с серединой `center` уже сейчас.
    pub fn needs(&self, center: [f64; 2], level: CellLevel) -> bool {
        let distance = distance_to_cell(self.at, center, 110.0);
        match level {
            CellLevel::Detailed => distance < self.ranges[0],
            CellLevel::Middle => distance < self.ranges[1],
            CellLevel::Far => true,
        }
    }
}

/// `center` в сцене: вторая координата смотрит на юг.
fn distance_to_cell(at: [f64; 2], center: [f64; 2], margin: f64) -> f64 {
    length2(max(0.0, (center[0] - at[0]).abs() - margin), max(0.0, (center[1] + at[1]).abs() - margin))
}

/// Клетка с памятниками и группа, из которой она вышла. Сетки забирают через [`CollectedCell::take`].
#[derive(Clone, Debug, PartialEq)]
pub struct LandmarkCell {
    pub source: LandmarkSource,
    pub cell: CollectedCell,
}

/// Далёкая группа памятников.
pub struct DistantLandmarks {
    pub solids: Vec<[f64; 4]>,
    pub tops: TopsPatch,
    pub cells: Vec<LandmarkCell>,
}

pub fn build_distant_landmarks(source: LandmarkSource, plan: &LandmarkPlan, view: NearView) -> DistantLandmarks {
    let needs = |center: [f64; 2], level| view.needs(center, level);
    let far_detail = if source == LandmarkSource::Outskirts { 3.0 } else { 1.0 };
    let mut collector = CellCollector::new(CellFilter::Near(&needs));
    let mut tops = TopsCollector::default();
    let mut solids = Vec::new();
    for built in source.build(plan, None, Some(far_detail)) {
        for part in built.parts {
            if source.is_standing() {
                tops.add(&part);
            }
            collector.add(&part);
        }
        solids.extend(built.solids);
    }
    DistantLandmarks {
        solids,
        tops: tops.finish(),
        cells: collector.cells.into_values().map(|cell| LandmarkCell { source, cell }).collect(),
    }
}

/// Какие клетки достроить, когда игрок к ним подошёл.
#[derive(Clone, Debug)]
pub struct WantedCells {
    pub source: LandmarkSource,
    pub keys: HashSet<CellKey>,
    /// Строить только в круге: x, y, радиус. Быстрее, когда клетки рядом.
    pub circle: Option<[f64; 3]>,
    pub has_occlusion: bool,
}

/// Вид клетки, готовый к показу.
#[derive(Clone, Debug, PartialEq)]
pub struct CellMesh {
    pub key: CellKey,
    pub level: CellLevel,
    pub mesh: PackedMesh,
}

/// Подробные и средние виды нужных клеток. Памятники строятся сразу, а сетки клеток готовятся по одной.
pub fn build_wanted_cells(plan: &LandmarkPlan, wanted: WantedCells) -> impl Iterator<Item = CellMesh> + use<> {
    let WantedCells { source, keys, circle, has_occlusion } = wanted;
    let mut collector = CellCollector::new(CellFilter::Wanted(keys));
    for part in source.build(plan, circle, None).into_iter().flat_map(|built| built.parts) {
        collector.add(&part);
    }
    collector.cells.into_values().flat_map(move |mut cell| {
        [CellLevel::Detailed, CellLevel::Middle].into_iter().filter_map(move |level| {
            let mut mesh = cell.take(level)?;
            if has_occlusion {
                cell.bake_occlusion(&mut mesh);
            }
            Some(CellMesh { key: cell.key, level, mesh })
        })
    })
}

/// Грубая клетка, которую показывают, пока строится остальное.
#[derive(Clone, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct PreviewCell {
    pub x: f64,
    pub z: f64,
    pub bounds: [f64; 6],
    pub mesh: PackedMesh,
}

/// Памятники в `radius` метрах от игрока, вблизи чуть подробнее.
pub fn build_preview(plan: &LandmarkPlan, at: [f64; 2], radius: f64) -> Vec<PreviewCell> {
    let needs = |center: [f64; 2], level| {
        let distance = distance_to_cell(at, center, 90.0);
        match level {
            CellLevel::Detailed => distance < 130.0,
            CellLevel::Middle => (130.0..900.0).contains(&distance),
            CellLevel::Far => false,
        }
    };
    let mut collector = CellCollector::new(CellFilter::Near(&needs));
    let circle = Some([at[0], at[1], radius]);
    for part in LandmarkSource::Core.build(plan, circle, None).into_iter().flat_map(|built| built.parts) {
        collector.add(&part);
    }
    let mut preview = Vec::new();
    for mut cell in collector.cells.into_values() {
        for level in [CellLevel::Detailed, CellLevel::Middle] {
            if let Some(mut mesh) = cell.take(level) {
                mesh.indices = mesh.indices.pop().into_iter().collect();
                preview.push(PreviewCell { x: cell.x, z: cell.z, bounds: cell.bounds, mesh });
            }
        }
    }
    preview
}

/// Прямоугольники далёких групп: рядом с ними группу пора строить. От и до по x, от и до по z.
pub fn distant_landmark_boxes(plan: &LandmarkPlan) -> Vec<(LandmarkSource, Vec<[f64; 4]>)> {
    const SQUARE: f64 = 500.0;
    let has_diameter = !plan.diameter_sections.is_empty();
    let sources = LandmarkSource::DISTANT.into_iter().filter(|&source| has_diameter || source != LandmarkSource::WesternDiameter);
    sources
        .map(|source| {
            let mut boxes: IndexMap<[i32; 2], [f64; 4]> = IndexMap::new();
            for part in source.build(plan, None, None).into_iter().flat_map(|built| built.parts) {
                for &[x, _, z, _] in part.positions.as_chunks::<4>().0 {
                    let [x, z] = [x, z].map(f64::from);
                    let square = [x, z].map(|value| (value / SQUARE).floor() as i32);
                    let [left, right, near, far] = boxes.entry(square).or_insert([x, x, z, z]);
                    (*left, *right) = (min(*left, x), max(*right, x));
                    (*near, *far) = (min(*near, z), max(*far, z));
                }
            }
            (source, boxes.into_values().collect())
        })
        .collect()
}
