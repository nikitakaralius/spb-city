use super::edge::{Edge, flags};
use super::shape::Shape;
use super::walls::WallWriter;
use crate::geometry::FacadeGrid;
use crate::geometry::houses::balcony_columns;
use crate::tiles::{CityPlan, TileMeshBuilder};

/// Лоджии панельного дома: три стенки и плиты сверху и снизу.
pub(super) fn add_loggias(
    mesh: &mut TileMeshBuilder,
    plan: &CityPlan,
    tile: usize,
    shape: &Shape<'_>,
    edge: &Edge,
    walls: &WallWriter<'_>,
) {
    let grid = FacadeGrid::new(edge.width, shape.eave - shape.base, shape.base_style, shape.roll, shape.facade_kind);
    let depth = if shape.facade_kind == 5 { 1.2 } else { 1.0 };
    let low = grid.first_floor + grid.floor_height;
    let high = grid.first_floor + f64::from(grid.floor_count) * grid.floor_height;
    let open_ends = [edge.flags & flags::TURNS_LEFT != 0, edge.flags & flags::TURNS_RIGHT != 0];
    for column in balcony_columns(shape.facade_kind, edge.flags & flags::DOORS != 0, &grid, shape.roll, open_ends) {
        let start = f64::from(column.first_bay) * grid.bay_width + 0.07;
        let span = f64::from(column.span) * grid.bay_width - 0.14;
        let meets_arch = edge.arch != 0 && (f64::from((edge.arch - 1) >> 1) / 5.0 - start - span / 2.0).abs() < span / 2.0 + 2.0;
        let is_blocked = |along: f64| plan.is_inside_neighbour(tile, shape.house.number, edge.point(along, depth + 0.4), low, high);
        if meets_arch || [start, start + span / 2.0, start + span].into_iter().any(is_blocked) {
            continue;
        }
        let corners = [edge.point(start, 0.0), edge.point(start, depth), edge.point(start + span, depth), edge.point(start + span, 0.0)];
        for (i, flags) in [1, 3, 2].into_iter().enumerate() {
            walls.add_loggia_side(mesh, [corners[i], corners[i + 1]], [low, high], flags);
        }
        let mut slab = |corners: [[f64; 2]; 4], y: f64, up: f64| {
            let [a, b, c, d] = corners.map(|[along, out]| {
                let [x, z] = edge.point(along, out);
                let at = [x - walls.origin[0], y, -(z - walls.origin[1])];
                mesh.add_vertex(at, 9, [0.0, up, 0.0], [186.0, 184.0, 178.0], [0.0; 2])
            });
            mesh.add_quad(a, b, c, d);
        };
        let (left, right, front) = (start - 0.08, start + span + 0.08, depth + 0.08);
        slab([[left, front], [right, front], [right, -0.05], [left, -0.05]], high + 0.05, 1.0);
        slab([[start, -0.05], [start + span, -0.05], [start + span, depth], [start, depth]], low, -1.0);
    }
}
