//! Крыши: скатные, вальмовые, купола и плоские с тем, что на них стоит.

mod band;
mod cottage;
mod dome;
mod flat;
mod pitched;
mod ridge;
mod spots;

use shared::geometry::Rgb;
use shared::people::pick_at;

use super::outline::{doubled_area, oriented_size};
use super::{House, Ring};
use crate::geometry::clip::{Ends, JoinStyle, Operation, Path, Point, area_of, clip_to_polygons, offset_paths_with, to_path};
use crate::geometry::fill_polygon;
use crate::geometry::wall_colors::ROOFS;
use crate::tiles::TileMeshBuilder;
use band::{Band, add_band};

pub use dome::{DomeShape, add_dome};

/// Труба или техническая будка.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct RoofItem {
    pub at: [f64; 3],
    pub kind: u8,
    pub angle: f64,
}

impl RoofItem {
    /// Вид и поворот одним числом, как их хранила старая игра.
    pub fn packed(&self) -> f64 {
        f64::from(self.kind) + self.angle / 20.0
    }
}

/// Слуховое окно или антенна.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct Dormer {
    pub at: [f64; 3],
    pub angle: f64,
    pub is_antenna: bool,
}

/// Крыша, над которой вдали хватает плоской крышки.
#[derive(Clone, Debug, PartialEq)]
struct CappedRoof {
    rings: Vec<Ring>,
    y: f64,
    color: Rgb,
    material: i16,
}

/// Что крыши добавили к плитке, кроме сетки.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoofParts {
    pub items: Vec<RoofItem>,
    pub dormers: Vec<Dormer>,
    /// `None`: крышки этой плитке не нужны.
    caps: Option<Vec<CappedRoof>>,
}

impl RoofParts {
    pub fn new(draws_caps: bool) -> Self {
        Self { caps: draws_caps.then(Vec::new), ..Self::default() }
    }
}

/// Крыша одного дома.
#[derive(Clone, Copy)]
pub struct RoofPlan<'a> {
    pub house: House<'a>,
    /// Контуры дома.
    pub rings: &'a [Ring],
    /// Те же контуры, разделённые там, где к стене примыкает сосед.
    pub split_rings: &'a [Ring],
    /// Для каждого ребра `split_rings`: примыкает ли сосед.
    pub firewalls: Option<&'a [Vec<bool>]>,
    pub firewall_color: Rgb,
    pub eave: f64,
    pub origin: [f64; 2],
}

/// Площадь контура в метрах.
fn area_in_meters(path: &[Point]) -> f64 {
    area_of(path).abs() / 100.0 / 100.0
}

/// Сужает контуры на столько метров, углы остаются острыми.
fn shrink(paths: &[Path], distance: f64) -> Vec<Path> {
    offset_paths_with(paths, -distance, Ends::Closed, JoinStyle::Sharp)
}

/// Заливает контуры ровной крышей.
fn add_flat_top(mesh: &mut TileMeshBuilder, paths: &[Path], y: f64, material: i16, color: Rgb, alpha: f64) {
    for polygon in clip_to_polygons(Operation::Union, paths, &[]) {
        fill_polygon(mesh, &polygon, |mesh, x, py| {
            mesh.add_vertex_with_alpha([x, y, -py], material, [0.0, 1.0, 0.0], color, [x % 1000.0, py % 1000.0], alpha)
        });
    }
}

/// Выбирает крышу по стилю и форме дома и строит её.
pub fn add_roof(mesh: &mut TileMeshBuilder, parts: &mut RoofParts, plan: RoofPlan<'_>) {
    let RoofPlan { house, eave, origin, .. } = plan;
    let style = if house.style() == 10 { 6 } else { house.style() };
    let roll = house.roll(7.0);
    let tagged = house.tagged_roof_color();
    let (shape, rise, kind) = (house.roof_shape(), house.roof_rise(), house.facade_kind());
    let is_gilded = tagged.is_some_and(|color| color[0] > 240.0 && color[2] < 100.0);
    let is_flat = matches!(style, 2 | 3 | 4 | 5 | 7 | 8 | 11);
    let color = tagged
        .unwrap_or_else(|| if is_flat { [96.0 + roll * 30.0, 96.0 + roll * 28.0, 98.0 + roll * 24.0] } else { *pick_at(ROOFS, roll) });
    let material = if is_gilded {
        11
    } else if is_flat && (shape == 0 || (shape == 1 && kind > 0)) {
        4
    } else {
        3
    };
    if let Some(caps) = &mut parts.caps {
        caps.push(CappedRoof { rings: plan.rings.to_vec(), y: eave, color, material });
    }
    let local = |ring: &Ring| ring.iter().map(|[x, y]| [x - origin[0], y - origin[1]]).collect::<Ring>();
    let rings: Vec<Ring> = plan.split_rings.iter().map(local).collect();
    if matches!(shape, 2..=4) {
        let shape = match shape {
            2 => dome::DomeShape::Round,
            3 => dome::DomeShape::Onion,
            _ => dome::DomeShape::Cone,
        };
        let alpha = if is_flat { 240.0 } else { 255.0 };
        return dome::add_dome(mesh, &rings[0], [eave, rise], shape, color, material, alpha);
    }
    let is_old = matches!(style, 0 | 1 | 6) && !house.is_new_build();
    let is_boxy = || !(is_old && shape == 5) || (plan.rings.len() < 2 && fills_its_box(&rings[0]));
    if ((shape == 5 && style != 9) || matches!(shape, 7 | 8)) && rise > 0.2 && is_boxy() {
        return ridge::add_ridge_roof(mesh, &rings[0], [eave, rise], shape, color, material);
    }
    let paths: Vec<Path> = rings.iter().map(|ring| to_path(ring.iter().copied(), [0.0, 0.0])).collect();
    if style == 9 && shape != 1 && !house.is_new_build() {
        return cottage::add_cottage_roof(mesh, parts, house, &paths, &rings[0], eave);
    }
    if is_old && (shape != 1 || style < 2) {
        return pitched::add_pitched_roof(mesh, parts, &plan, &paths, style, color);
    }
    if shape != 1 && (shape == 6 || matches!(style, 0 | 1 | 9)) {
        return add_hipped_roof(mesh, &paths, style, [eave, rise], color, material);
    }
    let area = area_in_meters(&paths[0]);
    if is_flat && area > 150.0 && style != 7 && !house.is_new_build() {
        let parapet = shrink(&paths, 0.4);
        if !parapet.is_empty() {
            return flat::add_parapet_roof(mesh, parts, &plan, &paths, &parapet, style, color, material);
        }
    }
    let alpha = if matches!(style, 0 | 1 | 6) { 240.0 } else { 255.0 };
    add_flat_top(mesh, &paths, eave, material, color, alpha);
}

/// Контур почти прямоугольный.
fn fills_its_box(outline: &[[f64; 2]]) -> bool {
    let size = oriented_size(outline);
    (doubled_area(outline) / 2.0).abs() / (size.length * size.width) > 0.8
}

/// Простая вальмовая крыша в два пояса.
fn add_hipped_roof(mesh: &mut TileMeshBuilder, paths: &[Path], style: u8, [eave, rise]: [f64; 2], color: Rgb, material: i16) {
    let inset = if style == 9 { 3.0 } else { 4.6 };
    let default_rise = match style {
        9 => 2.4,
        6 => 2.8,
        _ => 2.1,
    };
    let rise = if rise > 0.0 { rise } else { default_rise };
    let mut lower = paths.to_vec();
    let mut low = 0.0;
    for (step_inset, step_rise) in [(inset * 0.55, rise * 0.55), (inset, rise)] {
        let inner = without_slivers(shrink(paths, step_inset), 15000.0);
        if inner.is_empty() {
            break;
        }
        add_band(mesh, &lower, &inner, Band { low: eave + low, high: eave + step_rise, color, material, is_smooth: false });
        lower = inner;
        low = step_rise;
    }
    add_flat_top(mesh, &lower, eave + low, material, color, 255.0);
}

/// Выбрасывает контуры мельче стольких квадратных сантиметров.
fn without_slivers(mut paths: Vec<Path>, min_area: f64) -> Vec<Path> {
    paths.retain(|path| area_of(path).abs() > min_area);
    paths
}

/// Плоские крышки над всеми крышами плитки: их рисует вдали слабое устройство. Возвращает место в индексах.
pub fn add_roof_caps(mesh: &mut TileMeshBuilder, parts: &RoofParts, origin: [f64; 2]) -> std::ops::Range<usize> {
    let first = mesh.indices.len();
    for cap in parts.caps.iter().flatten() {
        let paths: Vec<Path> = cap.rings.iter().map(|ring| to_path(ring.iter().copied(), origin)).collect();
        add_flat_top(mesh, &paths, cap.y, cap.material + 64, cap.color, 240.0);
    }
    first..mesh.indices.len()
}
