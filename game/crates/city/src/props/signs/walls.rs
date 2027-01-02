use shared::js::clamp;
use shared::math::length2;

use crate::geometry::houses::{CORNER_TURRET_MARGIN, House, NeighbourCover, bay_windows, turret_corner};
use crate::tiles::{BuildingHits, CityPlan, RoadSegment, nearest_road};

/// Стена дома: начало, единичное направление и длина.
#[derive(Clone, Copy, Debug)]
pub(super) struct LitWall {
    pub start: [f64; 2],
    pub direction: [f64; 2],
    pub length: f64,
}

impl LitWall {
    pub fn point(&self, along: f64) -> [f64; 2] {
        [self.start[0] + self.direction[0] * along, self.start[1] + self.direction[1] * along]
    }

    /// Место на расстоянии `out` от стены.
    pub fn outside(&self, along: f64, out: f64) -> [f64; 2] {
        let ([x, y], [nx, ny]) = (self.point(along), self.normal());
        [x + nx * out, y + ny * out]
    }

    pub fn normal(&self) -> [f64; 2] {
        [self.direction[1], -self.direction[0]]
    }

    /// Закрыт ли участок стены соседним домом.
    pub fn is_blocked(&self, hits: &BuildingHits, along: f64, width: f64) -> bool {
        [-0.5, 0.0, 0.5].iter().any(|offset| hits.is_inside(self.outside(along + width * offset, 0.42), 20))
    }

    /// Есть ли место для двери или вывески поперёк стены.
    pub fn has_room_outside(&self, hits: &BuildingHits, along: f64, width: f64) -> bool {
        !self.is_blocked(hits, along, width) && !hits.is_inside(self.outside(along, 0.95), 20)
    }
}

/// Стена, на которую можно повесить вывеску.
#[derive(Clone, Debug)]
pub(super) struct SignWall {
    pub line: LitWall,
    pub building: usize,
    /// Номер ребра внешнего контура.
    pub edge: usize,
    pub style: u8,
    /// Верх дома над землёй.
    pub height: f64,
    /// Занятые участки, от и до.
    pub occupied: Vec<[f64; 2]>,
    /// Ничего, пока не проверили.
    faces_street: Option<bool>,
    /// Фасад дома обмерен и рисуется отдельно, вывески на нём свои.
    pub has_own_facade: bool,
}

impl SignWall {
    pub fn is_old(&self) -> bool {
        matches!(self.style, 0 | 1 | 6)
    }

    /// Пересекает ли участок шириной `width` что-нибудь занятое.
    pub fn is_occupied(&self, center: f64, width: f64) -> bool {
        self.occupied.iter().any(|[from, to]| center - width / 2.0 < *to && center + width / 2.0 > *from)
    }

    pub fn occupy(&mut self, center: f64, half: f64) {
        self.occupied.push([center - half, center + half]);
    }
}

/// Стены домов плитки с арками и подъездами.
pub(super) fn collect_walls(plan: &CityPlan, tile: usize, has_own_facade: impl Fn(usize, usize) -> bool) -> Vec<SignWall> {
    const ENTRANCE: u8 = 4;
    let buildings = &plan.city.buildings;
    let mut walls = vec![];
    for building in plan.buildings_in(tile) {
        if buildings.base_height_quarters[building] > 9 || buildings.height_quarters[building] < 18 || buildings.no_shops[building] {
            continue;
        }
        let outline: Vec<_> = buildings.outline_of(building).map(|point| buildings.point(point)).collect();
        let arches = buildings.arches.get(&building).map_or(&[][..], Vec::as_slice);
        for (edge, (from, to)) in outline.iter().zip(outline.iter().cycle().skip(1)).enumerate() {
            let length = length2(to[0] - from[0], to[1] - from[1]);
            if length <= 2.6 {
                continue;
            }
            let arch_span = |offset: f64, is_narrow: bool| {
                let half = if is_narrow { 1.4 } else { 2.0 };
                [offset - half, offset + half]
            };
            walls.push(SignWall {
                line: LitWall { start: *from, direction: [(to[0] - from[0]) / length, (to[1] - from[1]) / length], length },
                building,
                edge,
                style: buildings.style[building],
                height: f64::from(buildings.height_quarters[building]) / 4.0,
                occupied: arches.iter().filter(|arch| arch.edge == edge).map(|arch| arch_span(arch.offset, arch.is_narrow)).collect(),
                faces_street: None,
                has_own_facade: has_own_facade(building, edge),
            });
        }
    }
    for node in plan.street_nodes.in_tile(tile).filter(|node| node.kind == ENTRANCE) {
        for wall in &mut walls {
            let LitWall { start, direction: [dx, dy], length } = wall.line;
            let (x, y) = (node.x - start[0], node.y - start[1]);
            let along = x * dx + y * dy;
            if along > -2.0 && along < length + 2.0 && (x * dy - y * dx).abs() < 1.2 {
                wall.occupy(along, 3.2);
            }
        }
    }
    walls
}

fn faces_street(wall: &LitWall, roads: &[RoadSegment]) -> bool {
    let (start, [dx, dy]) = (wall.start, wall.direction);
    let x = start[0] + (dx * wall.length) / 2.0 + dy * 2.0;
    let y = start[1] + (dy * wall.length) / 2.0 - dx * 2.0;
    let Some(near) = nearest_road(roads, x, y, 30.0) else { return false };
    let farther = nearest_road(roads, x + dy * 5.0, y - dx * 5.0, 30.0);
    near.distance < 5.0 || farther.is_some_and(|farther| farther.distance < near.distance)
}

/// Участки стены, занятые арками, эркерами и угловыми башенками.
fn facade_details(house: House<'_>, edge: usize, length: f64, roads: &[RoadSegment]) -> Vec<[f64; 2]> {
    let arches = house.arches().iter().filter(|arch| arch.edge == edge);
    let mut spans: Vec<_> = arches.map(|arch| [arch.offset - 2.1, arch.offset + 2.1]).collect();
    let style = house.style();
    if !matches!(style, 0 | 1 | 6) || house.is_new_build() {
        return spans;
    }
    let (ring, height) = (house.outline(), house.top() - house.base());
    let cover = NeighbourCover::around(house);
    let is_covered = |x, y| cover.height_at(x, y) > 0.0;
    let windows = bay_windows(house, &ring, edge, [length, height], style, is_covered);
    spans.extend(windows.iter().map(|window| [window.start - 0.1, window.start + window.width + 0.1]));
    if let Some(turret) = turret_corner(house, &ring, height, roads, is_covered) {
        if edge == turret {
            spans.push([length - CORNER_TURRET_MARGIN - 0.2, length]);
        }
        if edge == (turret + 1) % ring.len() {
            spans.push([0.0, CORNER_TURRET_MARGIN + 0.2]);
        }
    }
    spans
}

/// Ближайшая к точке стена с видом на улицу и место на ней.
pub(super) fn find_street_wall<'a>(
    plan: &CityPlan,
    roads: &[RoadSegment],
    walls: &'a mut [SignWall],
    [x, y]: [f64; 2],
) -> Option<(&'a mut SignWall, f64)> {
    let mut best_distance = 22.0;
    let mut best = None;
    for (i, wall) in walls.iter_mut().enumerate() {
        let LitWall { start, direction: [dx, dy], length } = wall.line;
        let along = clamp((x - start[0]) * dx + (y - start[1]) * dy, 0.0, length);
        let distance = length2(start[0] + dx * along - x, start[1] + dy * along - y);
        if distance >= best_distance {
            continue;
        }
        let is_street = *wall.faces_street.get_or_insert_with(|| {
            let is_street = faces_street(&wall.line, roads);
            if is_street {
                wall.occupied.extend(facade_details(plan.house(wall.building), wall.edge, length, roads));
            }
            is_street
        });
        if is_street {
            best_distance = distance;
            best = Some((i, along));
        }
    }
    best.map(|(i, along)| (&mut walls[i], along))
}
