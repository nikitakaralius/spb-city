use shared::city::{Fountain, fountains};
use shared::geometry::{LatheOptions, MeshBuilder};
use shared::js;
use shared::math::length2;

pub fn add_fountain_basins(mesh: &mut MeshBuilder) {
    let stone_color = [156.0, 148.0, 140.0];
    let water_color = [96.0, 122.0, 134.0];
    for Fountain { x, y, radius, outline, .. } in fountains() {
        let (x, y, radius) = (*x, *y, *radius);
        let Some(outline) = outline else {
            let sides = if radius > 4.0 { 28 } else { 18 };
            mesh.at(x, y, 0.0)
                .lathe(
                    0.0,
                    0.0,
                    0.0,
                    &[[radius + 0.45, 0.0], [radius + 0.45, 0.5], [radius + 0.3, 0.62], [radius + 0.05, 0.62], [radius - 0.05, 0.3]],
                    16.0,
                    stone_color,
                    LatheOptions::segments(sides),
                )
                .lathe(0.0, 0.42, 0.0, &[[radius - 0.02, 0.0], [0.01, 0.02]], 18.0, water_color, LatheOptions::segments(sides))
                .lathe(0.0, 0.3, 0.0, &[[0.5, 0.0], [0.34, 0.5], [0.2, 0.9], [0.05, 1.0]], 16.0, stone_color, LatheOptions::segments(10))
                .solid(0.0, 0.0, radius * 1.6, radius * 1.6);
            continue;
        };
        let corner_count = outline.len();
        mesh.at(x, y, 0.0);
        let center_vertex = mesh.add_vertex([0.0, 0.42, 0.0], [0.0, 1.0, 0.0], 18.0, water_color, [0.0, 0.0]);
        let ring_vertices = outline
            .iter()
            .map(|&[px, py]| mesh.add_vertex([px, 0.42, -py], [0.0, 1.0, 0.0], 18.0, water_color, [px, py]))
            .collect::<Vec<_>>();
        for i in 0..corner_count {
            mesh.add_indices(&[center_vertex, ring_vertices[i], ring_vertices[(i + 1) % corner_count]]);
        }
        for i in 0..corner_count {
            let [ax, ay] = outline[i];
            let [bx, by] = outline[(i + 1) % corner_count];
            let edge_length = length2(bx - ax, by - ay);
            mesh.at(x + (ax + bx) / 2.0, y + (ay + by) / 2.0, js::atan2(by - ay, bx - ax) * 57.29578).block(
                0.0,
                0.0,
                0.0,
                edge_length + 0.4,
                0.55,
                0.42,
                16.0,
                stone_color,
            );
            mesh.solids.push([x + ax, y + ay, x + bx, y + by]);
        }
    }
}
