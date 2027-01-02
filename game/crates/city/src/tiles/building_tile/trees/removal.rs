use shared::city::TILE_SIZE;
use shared::driving::obstacles::{Corridor, Footprint};
use shared::js::{max, min, or};
use shared::landmarks::Clearing;
use shared::math::length2;

use super::Planting;
use crate::geometry::is_inside_rings;
use crate::landmarks::outer_landmarks::moscow_square::Plant;
use crate::tiles::ground_mask::points_of;
use crate::tiles::{is_on_bridge_approach, touches_bridge_approach};

/// Кусок моста от угла плитки: концы и высоты на них.
struct Span {
    from: [f64; 2],
    to: [f64; 2],
    heights: [f64; 2],
    reach: f64,
}

impl Span {
    /// Проткнуло бы дерево полотно.
    fn is_pierced_by(&self, plant: &Plant) -> bool {
        let ([ax, ay], [bx, by]) = (self.from, self.to);
        let (dx, dy) = (bx - ax, by - ay);
        let t = max(0.0, min(1.0, ((plant.x - ax) * dx + (plant.z - ay) * dy) / or(dx * dx + dy * dy, 1.0)));
        length2(ax + dx * t - plant.x, ay + dy * t - plant.z) < self.reach
            && self.heights[0] + (self.heights[1] - self.heights[0]) * t < plant.height + 1.0
    }
}

impl Planting<'_> {
    /// Убирает деревья у памятников, на съездах, в воде, под мостами и на проезжей части.
    pub(super) fn remove_misplaced(&mut self) {
        let [left, bottom] = self.origin;
        let on_map = |plant: &Plant| [plant.x + left, bottom - plant.z];
        let is_near = |spot: &&Clearing| {
            let r = spot.radius;
            spot.x > left - r && spot.y > bottom - r && spot.x < left + TILE_SIZE + r && spot.y < bottom + TILE_SIZE + r
        };
        let spots: Vec<&Clearing> = self.plan.clear_spots.iter().filter(is_near).collect();
        let has_approach = touches_bridge_approach(self.origin);
        let ponds: Vec<Vec<[f64; 2]>> =
            self.plan.city.water.get(&self.tile).into_iter().flatten().map(|pond| points_of(&pond.outline).collect()).collect();
        let spans = self.bridge_spans();
        let lanes = Corridor::new(self.plan.roads_in(self.tile));
        self.plants.retain(|plant| {
            let [x, y] = on_map(plant);
            !(spots.iter().any(|spot| length2(x - spot.x, y - spot.y) < spot.radius)
                || (has_approach && is_on_bridge_approach([x, y], 2.5))
                || is_inside_rings(&ponds, [x, y])
                || spans.iter().any(|span| span.is_pierced_by(plant))
                || lanes.overlaps(Footprint::point(x, y)))
        });
    }

    fn bridge_spans(&self) -> Vec<Span> {
        let [left, bottom] = self.origin;
        let bridges = self.plan.roads_in(self.tile).filter(|road| road.heights.is_some() && road.track_lift == 0.0);
        let spans = bridges.flat_map(|road| {
            (1..road.point_count()).map(move |i| {
                let [from, to] = [i - 1, i].map(|i| road.point(i)).map(|[x, y]| [x - left, bottom - y]);
                Span { from, to, heights: [road.height(i - 1), road.height(i)], reach: road.width / 2.0 + 0.8 }
            })
        });
        spans.filter(|span| span.heights.iter().any(|&height| height > 0.1)).collect()
    }
}
