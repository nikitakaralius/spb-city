use shared::js::hypot;

use super::catalog::{MeasuredWall, Portal};
use crate::tiles::CityPlan;

/// Насколько точка карты может отойти от обмера, в метрах.
const TOLERANCE: f64 = 0.24;
/// Дом ищется не дальше этого от обмеренного фасада.
const REACH: f64 = 110.0;

/// Фасад, найденный на контуре дома.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Run {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub width: f64,
    /// Рёбра контура, которые он закрывает.
    pub edges: Vec<usize>,
    pub passage: Option<f64>,
}

fn distance([x, y]: [f64; 2], [u, v]: [f64; 2]) -> f64 {
    hypot(&[x - u, y - v])
}

/// Ищет обмеренный фасад на внешнем контуре дома. Дом должен стоять на земле.
pub(super) fn find_front(plan: &CityPlan, building: usize, front: [[f64; 2]; 2], portal: Portal) -> Option<Run> {
    let buildings = &plan.city.buildings;
    let is_standing =
        buildings.base_height_quarters[building] == 0 && buildings.height_quarters[building] != 0 && buildings.flags[building] & 2 == 0;
    let first = buildings.first_point_of(building);
    let is_near = (0..2).all(|axis| {
        let [low, high] = [front[0][axis].min(front[1][axis]), front[0][axis].max(front[1][axis])];
        first[axis] >= low - REACH && first[axis] <= high + REACH
    });
    if !is_standing || !is_near {
        return None;
    }
    let outline = plan.house(building).outline();
    let mut runs = (0..outline.len()).filter_map(|edge| follow_front(plan, building, &outline, edge, front, portal));
    let run = runs.next()?;
    runs.next().is_none().then_some(run)
}

/// Идёт по контуру от ребра `first`, пока не дойдёт до другого конца фасада.
fn follow_front(
    plan: &CityPlan,
    building: usize,
    outline: &[[f64; 2]],
    first: usize,
    [from, to]: [[f64; 2]; 2],
    portal: Portal,
) -> Option<Run> {
    let start = outline[first];
    if distance(start, from) >= TOLERANCE {
        return None;
    }
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let length = hypot(&[dx, dy]);
    let (mut edges, mut point, mut along) = (Vec::new(), first, 0.0);
    let end = loop {
        edges.push(point);
        point = (point + 1) % outline.len();
        let (x, y) = (outline[point][0] - from[0], outline[point][1] - from[1]);
        let next = (x * dx + y * dy) / length;
        if next <= along || next > length + TOLERANCE || (x * dy - y * dx).abs() / length > TOLERANCE {
            return None;
        }
        along = next;
        if distance(outline[point], to) < TOLERANCE {
            break outline[point];
        }
        if point == first {
            return None;
        }
    };
    let width = distance(end, start);
    let arches = plan.city.buildings.arches.get(&building).map_or(&[][..], Vec::as_slice);
    let passages: Vec<f64> =
        arches.iter().filter(|arch| edges.contains(&arch.edge)).map(|arch| arch.offset + distance(outline[arch.edge], start)).collect();
    let passage = passages.first().copied();
    let has_room = passage.is_none_or(|at| at >= 1.8 && at <= width - 1.8);
    let is_found = passages.len() == usize::from(!portal.is_gate()) && has_room;
    is_found.then_some(Run { start, end, width, edges, passage })
}

/// Есть ли на фасаде узкая арка.
pub(super) fn has_narrow_arch(plan: &CityPlan, building: usize, run: &Run) -> bool {
    let arches = plan.city.buildings.arches.get(&building);
    arches.is_some_and(|arches| arches.iter().any(|arch| arch.is_narrow && run.edges.contains(&arch.edge)))
}

impl MeasuredWall {
    fn is_same_building(&self, plan: &CityPlan) -> bool {
        let buildings = &plan.city.buildings;
        plan.buildings_in(self.tile).contains(&self.building)
            && f64::from(buildings.height_quarters[self.building]) / 4.0 == self.height
            && buildings.flags[self.building] == self.flags
            && buildings.style[self.building] == self.style
    }

    /// Эта же стена на нынешней карте, если с обмера ничего не поменялось.
    pub fn find(&self, plan: &CityPlan, front: [[f64; 2]; 2], portal: Portal) -> Option<Run> {
        if !self.is_same_building(plan) {
            return None;
        }
        find_front(plan, self.building, front, portal)
            .filter(|run| run.edges == [self.edge] && (run.width - self.width).abs() <= 0.001 && run.passage == self.passage)
    }

    /// Стоит ли на месте часть дома, которая висит над землёй.
    pub fn is_in_place(&self, plan: &CityPlan) -> bool {
        let buildings = &plan.city.buildings;
        let outline = plan.house(self.building).outline();
        self.is_same_building(plan)
            && Some(f64::from(buildings.base_height_quarters[self.building]) / 4.0) == self.base
            && buildings.arches.get(&self.building).is_none_or(Vec::is_empty)
            && self.points.iter().enumerate().all(|(i, point)| outline[(self.edge + i) % outline.len()] == *point)
    }
}
