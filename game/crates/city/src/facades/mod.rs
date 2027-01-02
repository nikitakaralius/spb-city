//! Обмеренные фасады Васильевского острова и Невского: рисуются вместо обычной стены,
//! если дом на карте остался таким, каким его обмерили.

mod catalog;
mod matching;
mod painters;
mod pen;
mod trim_slots;

pub use trim_slots::{HungTrim, TakenSlots, TrimPlace, TrimSlots};

use std::collections::HashMap;
use std::sync::LazyLock;

use shared::geometry::Rgb;
use shared::js::hypot;

use crate::tiles::{CityPlan, TileMeshBuilder};
use catalog::{CornerPart, CornerRow, IslandRow, Pattern, SideWall};
use matching::{Run, find_front, has_narrow_arch};
use painters::{Front, paint, paint_corner, paint_side_wall};
use pen::Point;

/// Материал фасада в сетке плитки.
const MATERIAL: i16 = 9;
/// С такого числа вершин номера в сетке перестают влезать в два байта, и одинаковые вершины сливаются.
const CROWDED_MESH: usize = 64500;

struct Catalog {
    rows: HashMap<usize, IslandRow>,
    /// Дома каждой плитки, часть граней которых рисует улица.
    detailed: HashMap<usize, Vec<usize>>,
    corners: Vec<CornerRow>,
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    let rows = catalog::read_island();
    let mut detailed = HashMap::<_, Vec<_>>::new();
    for row in rows.iter().filter(|row| !row.sides.is_empty() || row.street_details.is_some()) {
        detailed.entry(row.tile).or_default().push(row.building);
    }
    Catalog { rows: rows.into_iter().map(|row| (row.building, row)).collect(), detailed, corners: catalog::read_corners() }
});

/// Чем нарисован кусок фасада.
#[derive(Clone, Copy)]
enum Drawing {
    /// Главный фасад. Второе: низкая часть, обмеренная заново.
    Front(&'static IslandRow, Option<&'static CornerRow>),
    Side(&'static SideWall),
    Corner(&'static CornerRow),
}

#[derive(Clone)]
struct Part {
    run: Run,
    drawing: Drawing,
    /// Этот кусок рисует соседний дом.
    is_hidden: bool,
}

/// Обмеренный фасад одного дома. Рёбра внешнего контура по номерам.
pub struct HouseFacade {
    /// Главный фасад первым.
    parts: Vec<Part>,
    edges: Vec<usize>,
    /// Угловой дом рисуется весь сразу, с первого ребра.
    is_corner: bool,
}

/// Фасад дома, если он обмерен и дом с тех пор не изменился.
pub fn of_house(plan: &CityPlan, building: usize) -> Option<HouseFacade> {
    add_corner_walls(plan, building, measured(plan, building))
}

/// Рисует в сетку улицы мелкие грани фасадов плитки: в сетке плитки их нет.
pub fn add_close_details(plan: &CityPlan, tile: usize, mesh: &mut TileMeshBuilder, origin: [f64; 2]) {
    for &building in CATALOG.detailed.get(&tile).into_iter().flatten() {
        let Some(facade) = measured(plan, building) else { continue };
        let row = &CATALOG.rows[&building];
        for part in &facade.parts {
            match (part.drawing, row.street_details) {
                (Drawing::Side(wall), _) => part.draw(mesh, origin, row.height, |detail| detail < wall.far_detail),
                (_, Some([from, to])) => part.draw(mesh, origin, row.height, |detail| (from..to).contains(&detail)),
                _ => continue,
            };
        }
    }
}

/// Сливает одинаковые вершины на переполненных плитках с подробными фасадами.
pub fn compact(tile: usize, mesh: &mut TileMeshBuilder) {
    if CATALOG.detailed.contains_key(&tile) && mesh.vertex_count() > CROWDED_MESH {
        mesh.merge_equal_vertices();
    }
}

impl HouseFacade {
    /// Закрывает ли фасад это ребро.
    pub fn covers(&self, edge: usize) -> bool {
        self.edges.contains(&edge)
    }

    /// Дом надстроен: под фасадом остаётся и обычная стена.
    pub fn keeps_wall(&self) -> bool {
        matches!(self.parts.first(), Some(Part { drawing: Drawing::Front(row, _), .. }) if row.house.stock_rise.is_some())
    }

    /// Рисует то, что начинается на этом ребре, и возвращает высоту верха. `height`: высота карниза.
    pub fn draw_from(&self, edge: usize, mesh: &mut TileMeshBuilder, origin: [f64; 2], height: f64) -> Option<f64> {
        if self.is_corner {
            let is_first = self.edges.first() == Some(&edge);
            return is_first.then(|| self.parts.iter().fold(height, |top, part| top.max(part.draw_far(mesh, origin, height))));
        }
        let part = self.parts.iter().find(|part| part.run.edges[0] == edge)?;
        Some(part.draw_far(mesh, origin, height))
    }

    /// Места для лепнины. Их нет там, где обмеренный фасад уже нарисован целиком.
    pub fn trim_slots(&self, edge: usize) -> Option<TrimSlots<'_>> {
        let part = self.parts.iter().find(|part| part.run.edges.contains(&edge))?;
        let Drawing::Front(row, _) = part.drawing else { return None };
        row.house.trim_tiers.is_some().then_some(TrimSlots { house: &row.house, run: &part.run })
    }
}

impl IslandRow {
    fn find(&self, plan: &CityPlan) -> Option<Run> {
        let height = f64::from(plan.city.buildings.height_quarters[self.building]) / 4.0;
        if !plan.buildings_in(self.tile).contains(&self.building) || height != self.height {
            return None;
        }
        find_front(plan, self.building, self.house.front, self.house.portal).filter(|run| {
            run.width == self.width
                && run.passage == self.passage
                && self.is_narrow.is_none_or(|is_narrow| is_narrow == has_narrow_arch(plan, self.building, run))
        })
    }
}

impl SideWall {
    fn find(&self, plan: &CityPlan, building: usize, taken: &[usize]) -> Option<Run> {
        find_front(plan, building, self.house.front, self.house.portal).filter(|run| {
            run.width == self.width
                && run.passage == self.passage
                && run.edges.iter().map(|edge| edge * 2).eq(self.edges.iter().copied())
                && !run.edges.iter().any(|edge| taken.contains(edge))
                && has_narrow_arch(plan, building, run) == self.is_narrow
        })
    }
}

/// Фасад дома без угловых стен.
fn measured(plan: &CityPlan, building: usize) -> Option<HouseFacade> {
    let row = CATALOG.rows.get(&building)?;
    let run = row.find(plan)?;
    // если изменился хоть один из двух домов с общим фасадом, обычными становятся оба
    if let Some(partner) = row.partner {
        CATALOG.rows[&partner].find(plan)?;
    }
    let mut edges = run.edges.clone();
    let mut parts = vec![Part { run, drawing: Drawing::Front(row, None), is_hidden: row.is_covered }];
    for side in &row.sides {
        if let Some(run) = side.find(plan, building, &edges) {
            edges.extend(&run.edges);
            parts.push(Part { run, drawing: Drawing::Side(side), is_hidden: false });
        }
    }
    Some(HouseFacade { parts, edges, is_corner: false })
}

/// Дополняет фасад стенами угловых домов. Не сошлась хоть одна: остаётся то, что было.
fn add_corner_walls(plan: &CityPlan, building: usize, facade: Option<HouseFacade>) -> Option<HouseFacade> {
    for row in &CATALOG.corners {
        let Some(cap) = row.cap.as_ref().filter(|cap| building == cap.building || building == row.host.building) else { continue };
        let is_in_place = cap.is_in_place(plan) && row.host.find(plan, row.house.front, row.house.portal).is_some();
        if facade.is_some() || !is_in_place {
            return facade;
        }
        if building == cap.building {
            return Some(HouseFacade { parts: vec![], edges: vec![cap.edge], is_corner: true });
        }
    }
    match corner_parts(plan, building, facade.as_ref()) {
        Some(parts) => {
            let mut edges = facade.map_or(vec![], |facade| facade.edges);
            edges.extend(parts.iter().filter(|part| matches!(part.drawing, Drawing::Corner(_))).flat_map(|part| &part.run.edges));
            Some(HouseFacade { parts, edges, is_corner: true })
        }
        None => facade,
    }
}

/// Главный фасад и угловые стены дома. `None`, если угловых нет или карта изменилась.
fn corner_parts(plan: &CityPlan, building: usize, facade: Option<&HouseFacade>) -> Option<Vec<Part>> {
    let line = CATALOG.corners.iter().find(|row| row.house.part == CornerPart::Line)?;
    let mut parts: Vec<Part> = facade.and_then(|facade| facade.parts.first()).cloned().into_iter().collect();
    let main_count = parts.len();
    // стена, обмеренная не целиком, не самостоятельна: она только уточняет соседнюю
    for row in CATALOG.corners.iter().filter(|row| row.fraction == 1.0) {
        let members = [Some(&row.host), row.low.as_ref()].into_iter().flatten();
        for member in members.filter(|member| member.building == building) {
            let run = member.find(plan, row.house.front, row.house.portal)?;
            if facade.is_some_and(|facade| facade.covers(member.edge)) {
                return None;
            }
            let is_host = std::ptr::eq(member, &row.host);
            if let Some(low) = &row.low {
                let partner = if is_host { low } else { &row.host };
                let other = measured(plan, partner.building)?;
                let own = facade?;
                let high = if is_host { own } else { &other };
                let are_halves = [own, &other].into_iter().all(HouseFacade::is_makovkina_house);
                let is_joined = high.parts[0].is_line_of(line, low.height) && high.parts[0].run.start == run.end;
                if !are_halves || !is_joined || line.host.building != row.host.building {
                    return None;
                }
                partner.find(plan, row.house.front, row.house.portal)?;
                if is_host && let Drawing::Front(front, _) = parts[0].drawing {
                    parts[0].drawing = Drawing::Front(front, Some(line));
                }
            }
            parts.push(Part { run, drawing: Drawing::Corner(row), is_hidden: !is_host });
        }
    }
    (parts.len() > main_count).then_some(parts)
}

impl HouseFacade {
    fn is_makovkina_house(&self) -> bool {
        matches!(self.parts[0].drawing, Drawing::Front(row, _) if row.house.address == "8-19")
    }
}

impl Part {
    /// Тот ли это фасад, низкую часть которого уточняет `line`.
    fn is_line_of(&self, line: &CornerRow, low_height: f64) -> bool {
        let Drawing::Front(row, _) = self.drawing else { return false };
        row.house.pattern == Pattern::Makovkina
            && row.house.low_height == Some(low_height)
            && (self.run.width - line.host.width).abs() <= 0.001
            && self.run.passage == line.host.passage
            && self.run.edges == [line.host.edge]
    }

    /// Грани, которые рисует плитка.
    fn draw_far(&self, mesh: &mut TileMeshBuilder, origin: [f64; 2], height: f64) -> f64 {
        if self.is_hidden {
            return height;
        }
        let far_detail = match self.drawing {
            Drawing::Front(row, _) => row.far_detail(),
            Drawing::Side(wall) => Some(wall.far_detail),
            Drawing::Corner(row) => Some(row.far_detail),
        };
        self.draw(mesh, origin, height, |detail| far_detail.is_some_and(|far| detail >= far))
    }

    /// Рисует грани, чья подробность нужна, и возвращает высоту верха.
    fn draw(&self, mesh: &mut TileMeshBuilder, origin: [f64; 2], height: f64, is_wanted: impl Fn(u8) -> bool) -> f64 {
        let Run { start, end, width, passage, .. } = self.run;
        let along = [(end[0] - start[0]) / width, (end[1] - start[1]) / width];
        let corner = [start[0] - origin[0], origin[1] - start[1]];
        let mut emit = |points: &[Point], color: Rgb, detail: u8| {
            if is_wanted(detail) {
                add_face(mesh, corner, along, points, color, detail);
            }
        };
        match self.drawing {
            Drawing::Front(row, low_part) => {
                paint(&Front { house: &row.house, width, height, passage, low_part }, row.is_special, &mut emit)
            }
            Drawing::Side(wall) => paint_side_wall(&wall.house, [width, height], passage, &mut emit),
            Drawing::Corner(row) => paint_corner(&row.house, [width, height], passage, &mut emit),
        }
    }
}

/// Ставит грань фасада в сетку. `corner`: начало фасада в сетке, `along`: куда он идёт.
fn add_face(mesh: &mut TileMeshBuilder, corner: [f64; 2], [dx, dy]: [f64; 2], points: &[Point], color: Rgb, detail: u8) {
    let (a, b, c) = (points[0], points[1], points[2]);
    let cross = |u: usize, v: usize| (b[u] - a[u]) * (c[v] - a[v]) - (b[v] - a[v]) * (c[u] - a[u]);
    let (p, q, r) = (cross(1, 2), cross(2, 0), cross(0, 1));
    let length = hypot(&[p, q, r]);
    if length < 1e-6 {
        return;
    }
    let normal = [(dx * p + dy * r) / length, q / length, (dx * r - dy * p) / length];
    let first = mesh.vertex_count() as u32;
    for &[u, y, z] in points {
        let at = [corner[0] + dx * u + dy * z, y, corner[1] - dy * u + dx * z];
        mesh.add_vertex(at, MATERIAL, normal, color, [0.0, 0.0]);
    }
    for i in 2..points.len() as u32 {
        mesh.size_classes.push((mesh.indices.len() / 3, detail));
        mesh.add_triangle(first, first + i - 1, first + i);
    }
}
