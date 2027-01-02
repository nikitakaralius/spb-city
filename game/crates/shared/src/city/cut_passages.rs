//! Проезды сквозь дома: дом режется на три части, средняя висит над проездом.

use super::buildings::Buildings;
use super::fix_tables::FIXES;
use crate::js;

/// Что поправить у части дома.
struct PartSettings {
    base_quarters: u16,
    /// Ноль: верх как у исходного дома.
    height_quarters: u16,
    has_no_number: bool,
}

struct Part {
    source: usize,
    rings: Vec<Vec<f64>>,
    settings: Option<PartSettings>,
}

/// Прямая: точка, нормаль и отступ вдоль неё.
struct CutLine {
    origin: [f64; 2],
    normal: [f64; 2],
    offset: f64,
}

/// Оставляет от контура часть по одну сторону прямой: `side` 1 или -1.
fn clip_by_line(points: &[f64], line: &CutLine, side: f64) -> Vec<f64> {
    let mut clipped = Vec::new();
    let distance = |index: usize| {
        side * ((points[index] - line.origin[0]) * line.normal[0] + (points[index + 1] - line.origin[1]) * line.normal[1] - line.offset)
    };
    for i in (0..points.len()).step_by(2) {
        let j = (i + 2) % points.len();
        let (a, b) = (distance(i), distance(j));
        if a >= 0.0 {
            clipped.extend([points[i], points[i + 1]]);
        }
        if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
            let t = a / (a - b);
            clipped.extend([points[i] + (points[j] - points[i]) * t, points[i + 1] + (points[j + 1] - points[i + 1]) * t]);
        }
    }
    clipped
}

/// Плитка с разрезанным домом переезжает в конец списка целиком, чтобы её дома шли подряд.
fn split_buildings(buildings: &mut Buildings) -> Vec<Part> {
    let mut parts = Vec::new();
    for passage in &FIXES.building_passages {
        let cut_building = passage[0] as u32;
        let Some(tile) = buildings.tiles.iter().position(|range| range.contains(&cut_building)) else { continue };
        let range = buildings.tiles[tile].clone();
        let new_start = (buildings.count + parts.len()) as u32;
        for source in range.start as usize..range.end as usize {
            let rings: Vec<Vec<f64>> = buildings
                .rings_of(source)
                .map(|ring| buildings.points_of_ring(ring).flat_map(|index| buildings.point(index)).collect())
                .collect();
            if source != cut_building as usize {
                parts.push(Part { source, rings, settings: None });
                continue;
            }
            let line = |offset| CutLine { origin: [passage[1], passage[2]], normal: [passage[3], passage[4]], offset };
            let (near, far) = (line(passage[5]), line(passage[6]));
            let clearance_quarters = (passage[7] * 4.0) as u16;
            let height_quarters = passage.get(8).map_or(0, |height| (height * 4.0) as u16);
            let mut add = |ring, base_quarters, has_no_number| {
                let settings = Some(PartSettings { base_quarters, height_quarters, has_no_number });
                parts.push(Part { source, rings: vec![ring], settings });
            };
            add(clip_by_line(&rings[0], &near, -1.0), 0, true);
            add(clip_by_line(&clip_by_line(&rings[0], &near, 1.0), &far, -1.0), clearance_quarters, true);
            add(clip_by_line(&rings[0], &far, 1.0), 0, false);
        }
        buildings.tiles[tile] = new_start..new_start + range.len() as u32 + 2;
    }
    parts
}

fn repeat<Cell: Copy>(column: &mut Vec<Cell>, parts: &[Part]) {
    let copies: Vec<Cell> = parts.iter().map(|part| column[part.source]).collect();
    column.extend(copies);
}

/// Части наследуют свойства исходного дома, а он сам опускается до нуля.
fn append_properties(buildings: &mut Buildings, parts: &[Part]) {
    let old_count = buildings.count;
    repeat(&mut buildings.height_quarters, parts);
    repeat(&mut buildings.base_height_quarters, parts);
    repeat(&mut buildings.style, parts);
    repeat(&mut buildings.wall_color, parts);
    repeat(&mut buildings.roof_color, parts);
    repeat(&mut buildings.roof_shape, parts);
    repeat(&mut buildings.roof_height_quarters, parts);
    repeat(&mut buildings.flags, parts);
    repeat(&mut buildings.no_shops, parts);
    repeat(&mut buildings.street, parts);
    repeat(&mut buildings.house_number, parts);
    buildings.seed = vec![0; old_count + parts.len()];
    for (index, part) in parts.iter().enumerate() {
        let new = old_count + index;
        if let Some(settings) = &part.settings {
            buildings.base_height_quarters[new] = settings.base_quarters;
            if settings.height_quarters != 0 {
                buildings.height_quarters[new] = settings.height_quarters;
            }
            if settings.has_no_number {
                buildings.house_number[new] = None;
            }
            buildings.roof_shape[new] = 0;
            buildings.roof_height_quarters[new] = 0;
            let [x, y] = buildings.first_point_of(part.source).map(|v| js::round(v * 4.0) as i32);
            buildings.seed[new] = (x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663)) | 1;
        }
        if let Some(arches) = buildings.arches.get(&part.source).cloned() {
            buildings.arches.insert(new, arches);
        }
        if let Some(&name) = buildings.name.get(&part.source) {
            buildings.name.insert(new, name);
        }
        buildings.house_number[part.source] = None;
        buildings.height_quarters[part.source] = 0;
        buildings.base_height_quarters[part.source] = 0;
    }
}

fn append_rings(buildings: &mut Buildings, parts: &[Part]) {
    for part in parts {
        for ring in &part.rings {
            for point in ring.as_chunks::<2>().0 {
                buildings.point_x.push(point[0] as f32);
                buildings.point_y.push(point[1] as f32);
            }
            buildings.ring.push(buildings.point_x.len() as u32);
        }
        buildings.first_ring.push(buildings.ring.len() as u32 - 1);
    }
}

pub(super) fn cut_passages_through_buildings(buildings: &mut Buildings) {
    let parts = split_buildings(buildings);
    append_properties(buildings, &parts);
    append_rings(buildings, &parts);
    buildings.count += parts.len();
}
