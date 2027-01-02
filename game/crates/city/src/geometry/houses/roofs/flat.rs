use shared::city::hash01;
use shared::geometry::Rgb;
use shared::js::or;
use shared::math::length2;

use super::super::shapes::{Boxed, add_box, corners_around};
use super::super::{OutlineMetrics, Ring, outline_metrics};
use super::band::{Band, add_band};
use super::spots::{Spot, scatter_along_edges, scatter_over_roof};
use super::{RoofItem, RoofParts, RoofPlan, add_flat_top, area_in_meters, shrink};
use crate::geometry::clip::Path;
use crate::geometry::is_inside_rings;
use crate::tiles::{TileMeshBuilder, Wall};

const PARAPET_DEPTH: f64 = 0.6;

/// Плоская крыша за бортиком и всё, что на ней стоит.
#[expect(clippy::too_many_arguments, reason = "крыша уже разобрана на контуры и цвета")]
pub(super) fn add_parapet_roof(
    mesh: &mut TileMeshBuilder,
    parts: &mut RoofParts,
    plan: &RoofPlan<'_>,
    paths: &[Path],
    parapet: &[Path],
    style: u8,
    color: Rgb,
    material: i16,
) {
    const PARAPET: Rgb = [178.0, 174.0, 166.0];
    let RoofPlan { house, eave, origin, split_rings, .. } = *plan;
    let floor = eave - PARAPET_DEPTH;
    add_ring_walls(mesh, parapet, [floor, eave], PARAPET, true);
    add_band(mesh, paths, parapet, Band { low: eave, high: eave, color: PARAPET, material: 9, is_smooth: false });
    add_flat_top(mesh, parapet, floor, material, color, 255.0);

    let area = area_in_meters(&paths[0]);
    let kind = house.facade_kind();
    let mut add_items = |spots: &[Spot], kind: u8| {
        let item = |spot: &Spot| RoofItem { at: [spot.at[0] - origin[0], floor, -(spot.at[1] - origin[1])], kind, angle: spot.angle };
        parts.items.extend(spots.iter().map(item));
    };
    if matches!(style, 4 | 5) {
        FlatRoof::new(plan, floor).add_details(mesh, style);
    } else if kind > 0 {
        if kind == 7 && area > 260.0 && house.roll(71.0) < 0.65 && house.raised_neighbours().is_empty() {
            let mut penthouse = shrink(paths, 3.4);
            penthouse.retain(|path| area_in_meters(path) > 70.0);
            if !penthouse.is_empty() {
                const HEIGHT: f64 = 3.1;
                add_ring_walls(mesh, &penthouse, [floor, floor + HEIGHT], [168.0, 166.0, 160.0], false);
                add_flat_top(mesh, &penthouse, floor + HEIGHT, 4, color, 255.0);
                return;
            }
        }
        let wanted = if kind < 3 { 0 } else { ((1.0 + area / 420.0) as usize).min(8) };
        let spots = scatter_over_roof(house, split_rings, wanted);
        add_items(&spots, if kind == 6 { 4 } else { 5 });
        add_items(&scatter_along_edges(split_rings, &spots), if matches!(kind, 2 | 6) { 7 } else { 6 });
    } else if style != 11 {
        add_items(&scatter_over_roof(house, split_rings, ((1.0 + area / 500.0) as usize).min(8)), 4);
    }
}

/// Стенки по контурам. `faces_inside`: лицом внутрь.
fn add_ring_walls(mesh: &mut TileMeshBuilder, paths: &[Path], [low, high]: [f64; 2], color: Rgb, faces_inside: bool) {
    for path in paths {
        for (i, &start) in path.iter().enumerate() {
            let end = path[(i + 1) % path.len()];
            let (dx, dy) = ((end.x - start.x) as f64, (end.y - start.y) as f64);
            let length = or(length2(dx, dy), 1.0);
            let (from, to, side) = if faces_inside { (end, start, -1.0) } else { (start, end, 1.0) };
            let normal = [side * dy / length, 0.0, side * dx / length];
            let [a, b, c, d] = [(from, low), (to, low), (to, high), (from, high)].map(|(point, height)| {
                let [x, y] = point.to_meters();
                mesh.add_vertex([x, height, -y], 9, normal, color, [0.0, 0.0])
            });
            mesh.add_quad(a, b, c, d);
        }
    }
}

/// Занятый прямоугольник крыши: середина вдоль и поперёк, половины сторон.
#[derive(Clone, Copy, Debug)]
struct Claim {
    along: f64,
    across: f64,
    half_length: f64,
    half_width: f64,
}

/// Крыша торгового центра, завода или офиса.
struct FlatRoof<'a> {
    plan: &'a RoofPlan<'a>,
    floor: f64,
    metrics: OutlineMetrics,
    raised: Vec<Vec<Ring>>,
    taken: Vec<Claim>,
}

impl<'a> FlatRoof<'a> {
    fn new(plan: &'a RoofPlan<'a>, floor: f64) -> Self {
        let raised = plan.house.raised_neighbours().iter().map(|other| other.rings()).collect();
        Self { plan, floor, metrics: outline_metrics(&plan.split_rings[0]), raised, taken: vec![] }
    }

    /// Фонари, техблоки и вентиляция.
    fn add_details(mut self, mesh: &mut TileMeshBuilder, style: u8) {
        let OutlineMetrics { area, width, half_length, half_width, .. } = self.metrics;
        let house = self.plan.house;
        if area < 220.0 {
            return;
        }
        let is_plant = style == 5;
        let variant = self.metrics.style_variant(style, house.top() - house.base(), house.roll(1.0), 0.0, false);
        if (is_plant && area > 1300.0 && width > 7.0) || (!is_plant && variant == 1 && area > 5000.0) {
            self.add_skylights(mesh, is_plant, variant);
        }
        if !is_plant && variant == 2 && area > 350.0 {
            let place = |attempt: u32| Claim {
                along: (house.roll(f64::from(attempt) + 500.0) - 0.5) * half_length,
                across: (house.roll(f64::from(attempt) + 510.0) - 0.5) * half_width,
                half_length: (half_length * 0.34).min(9.0),
                half_width: (half_width * 0.34).min(4.5),
            };
            if let Some(claim) = (0..6).map(place).find(|&claim| self.is_free(claim, 1.2)) {
                self.add_unit(mesh, claim, 2.9, [112.0, 116.0, 120.0]);
            }
        }
        let (share, limit) = if is_plant { (900.0, 7) } else { (480.0, 12) };
        let wanted = ((1.0 + area / share) as u32).min(limit);
        let number = house.number as f64;
        let mut placed = 0;
        for attempt in 0..wanted * 6 {
            if placed == wanted {
                break;
            }
            let attempt = f64::from(attempt);
            let roll = hash01(number * 3.0, attempt + 520.0);
            let claim = Claim {
                along: (hash01(number * 5.0, attempt + 540.0) * 2.0 - 1.0) * half_length,
                across: (hash01(number * 7.0, attempt + 560.0) * 2.0 - 1.0) * half_width,
                half_length: if is_plant { 0.6 } else { 0.9 + roll * 1.1 },
                half_width: if is_plant { 0.6 } else { 0.8 + roll * 0.4 },
            };
            if self.is_free(claim, 1.2) {
                let color = if roll < 0.5 { [176.0, 180.0, 182.0] } else { [142.0, 146.0, 148.0] };
                self.add_unit(mesh, claim, if is_plant { 1.1 } else { 1.1 + roll * 0.7 }, color);
                placed += 1;
            }
        }
    }

    fn is_free(&self, claim: Claim, margin: f64) -> bool {
        let Claim { along, across, half_length, half_width } = claim;
        let meets = |other: &Claim| {
            (other.along - along).abs() < other.half_length + half_length + 1.0
                && (other.across - across).abs() < other.half_width + half_width + 1.0
        };
        if self.taken.iter().any(meets) {
            return false;
        }
        let (half_length, half_width) = (half_length + margin, half_width + margin);
        let (steps_u, steps_v) = ((half_length / 2.0).ceil(), (half_width / 2.0).ceil());
        let range = |steps: f64| -(steps as i32)..=steps as i32;
        range(steps_u).all(|i| {
            range(steps_v).all(|j| {
                let u = along + (half_length * f64::from(i)) / steps_u;
                let v = across + (half_width * f64::from(j)) / steps_v;
                let [x, y] = self.metrics.place(u, v);
                is_inside_rings(self.plan.split_rings, [x, y]) && !self.raised.iter().any(|rings| is_inside_rings(rings, [x, y]))
            })
        })
    }

    fn local_center(&self, claim: Claim) -> [f64; 2] {
        let [x, y] = self.metrics.place(claim.along, claim.across);
        [x - self.plan.origin[0], y - self.plan.origin[1]]
    }

    fn add_unit(&mut self, mesh: &mut TileMeshBuilder, claim: Claim, height: f64, color: Rgb) {
        self.taken.push(claim);
        let Claim { half_length, half_width, .. } = claim;
        let center = self.local_center(claim);
        let angle = self.metrics.angle;
        add_box(mesh, Boxed { center, base: self.floor, angle, half_length, half_width, height, color, material: 9 });
    }

    /// Ряды стеклянных фонарей вдоль крыши.
    fn add_skylights(&mut self, mesh: &mut TileMeshBuilder, is_plant: bool, variant: u8) {
        let OutlineMetrics { half_length, half_width, .. } = self.metrics;
        let (unit_width, height) = if is_plant { (1.6, 1.7) } else { (3.2, 1.9) };
        let spacing = if is_plant && variant != 2 { (half_width / 4.0).max(14.0) } else { 1000.0 };
        let rows = ((half_width * 2.0) / spacing).floor().clamp(1.0, 7.0);
        for row in 0..rows as u32 {
            let across = ((f64::from(row) + 0.5) / rows) * 2.0 * half_width - half_width;
            let piece = |along: f64| Claim { along: along + 1.5, across, half_length: 1.5, half_width: unit_width };
            let mut start = -half_length + 4.0;
            while start < half_length - 8.0 {
                let mut end = start + 3.0;
                if self.is_free(piece(start), 2.0) {
                    while end + 3.0 < half_length - 3.0 && end - start < 54.0 && self.is_free(piece(end), 2.0) {
                        end += 3.0;
                    }
                    if end - start > 8.0 {
                        let claim =
                            Claim { along: (start + end) / 2.0, across, half_length: (end - start) / 2.0, half_width: unit_width };
                        self.add_skylight(mesh, claim, height);
                    }
                }
                start = end + 5.0;
            }
        }
    }

    fn add_skylight(&mut self, mesh: &mut TileMeshBuilder, claim: Claim, height: f64) {
        self.taken.push(claim);
        let OutlineMetrics { angle, cos, sin, .. } = self.metrics;
        let house = self.plan.house;
        let center = self.local_center(claim);
        let corners = corners_around(center, [cos, sin], claim.half_length, claim.half_width);
        if let Some(walls) = &mut mesh.walls {
            walls.extend((0..4).map(|i| {
                let ([ax, ay], [bx, by]) = (corners[i], corners[(i + 1) % 4]);
                Wall {
                    from: [ax, -ay],
                    to: [bx, -by],
                    low: self.floor,
                    high: self.floor + height,
                    arch: 0.0,
                    building: house.number as u16,
                    color: [128, 132, 136],
                    style: 5.0,
                    flags: 32.0,
                    roll: (house.roll(1.0) * 255.0).trunc(),
                    details: [7.0, 0.0],
                }
            }));
        }
        let lid = Boxed {
            center,
            base: self.floor + height - 0.02,
            angle,
            half_length: claim.half_length + 0.25,
            half_width: claim.half_width + 0.25,
            height: 0.16,
            color: [150.0, 152.0, 152.0],
            material: 9,
        };
        add_box(mesh, lid);
    }
}
