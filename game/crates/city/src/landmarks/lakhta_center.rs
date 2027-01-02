use shared::geometry::{MeshBuilder, Rgb};
use shared::js::{hypot, min, or, pow};
use shared::math::clamp01;

use crate::geometry::triangulate;

/// Стеклянный корпус. Стены расходятся кверху от середины, `flare` это насколько.
struct Podium {
    outline: &'static [[f64; 2]],
    center: [f64; 2],
    flare: f64,
    /// Высота кровли над точкой: x, y и расстояние от середины.
    height_at: fn(f64, f64, f64) -> f64,
}

const PODIUMS: [Podium; 3] = [
    Podium {
        outline: &[
            [-7899.4, 5297.8],
            [-7788.4, 5313.0],
            [-7780.8, 5315.2],
            [-7771.0, 5319.2],
            [-7764.0, 5323.6],
            [-7757.2, 5328.8],
            [-7681.2, 5446.0],
            [-7707.2, 5452.4],
            [-7751.0, 5455.6],
            [-7792.8, 5377.8],
            [-7795.8, 5374.6],
            [-7801.2, 5371.8],
            [-7808.4, 5371.4],
            [-7890.6, 5386.8],
        ],
        center: [-7775.0, 5345.0],
        flare: 9.0,
        height_at: |_, _, distance| 24.0 + 20.0 * pow(distance / 115.0, 1.35),
    },
    Podium {
        outline: &[
            [-8216.6, 5269.6],
            [-8091.4, 5276.8],
            [-8097.2, 5320.8],
            [-8096.2, 5326.6],
            [-8092.8, 5331.2],
            [-8085.8, 5334.8],
            [-7971.4, 5330.6],
            [-7954.4, 5391.2],
            [-8151.0, 5420.4],
            [-8172.2, 5422.4],
            [-8189.4, 5418.8],
            [-8201.6, 5412.2],
            [-8211.2, 5400.8],
            [-8217.2, 5382.4],
        ],
        center: [-8180.0, 5385.0],
        flare: 7.0,
        height_at: |x, y, _| 21.0 + 25.0 * pow(clamp01((5395.0 - y) / 125.0), 1.2) + 13.0 * clamp01((x + 8170.0) / 215.0),
    },
    Podium {
        outline: &[
            [-7579.6, 5265.8],
            [-7605.2, 5340.6],
            [-7607.6, 5349.8],
            [-7609.4, 5360.2],
            [-7609.6, 5366.2],
            [-7608.8, 5376.4],
            [-7606.4, 5384.0],
            [-7586.4, 5435.6],
            [-7568.2, 5477.2],
            [-7625.2, 5456.8],
            [-7629.8, 5435.6],
            [-7640.6, 5378.8],
            [-7642.0, 5365.2],
            [-7641.6, 5351.8],
            [-7640.4, 5339.4],
            [-7630.2, 5285.2],
        ],
        center: [-7612.0, 5368.0],
        flare: 0.0,
        height_at: |_, y, _| 17.0 - 11.0 * pow(clamp01((y - 5368.0).abs() / 108.0), 1.3),
    },
];

const GLASS_COLOR: Rgb = [84.0, 100.0, 110.0];
const WHITE_COLOR: Rgb = [214.0, 218.0, 220.0];
const ROOF_COLOR: Rgb = [168.0, 174.0, 178.0];

/// Контур против часовой стрелки с точками не реже чем через шестнадцать метров.
fn dense_outline(outline: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let next_of = |i: usize| outline[(i + 1) % outline.len()];
    let mut signed_area = 0.0;
    let mut points = Vec::new();
    for (i, &from) in outline.iter().enumerate() {
        let to = next_of(i);
        signed_area += from[0] * to[1] - to[0] * from[1];
        let steps = (hypot(&[to[0] - from[0], to[1] - from[1]]) / 16.0).ceil();
        for k in (0..steps as u32).map(f64::from) {
            points.push([from[0] + ((to[0] - from[0]) * k) / steps, from[1] + ((to[1] - from[1]) * k) / steps]);
        }
    }
    if signed_area < 0.0 {
        points.reverse();
    }
    points
}

fn add_podium(mesh: &mut MeshBuilder, podium: &Podium) {
    let points = dense_outline(podium.outline);
    let count = points.len();
    let roof_rim: Vec<[f64; 3]> = points
        .iter()
        .map(|&[x, y]| {
            let (dx, dy) = (x - podium.center[0], y - podium.center[1]);
            let distance = or(hypot(&[dx, dy]), 1.0);
            let push = podium.flare * pow(min(distance, 130.0) / 115.0, 2.4);
            [x + (dx / distance) * push, y + (dy / distance) * push, (podium.height_at)(x, y, distance)]
        })
        .collect();
    let mut run = 0.0;
    for i in 0..count {
        let next = (i + 1) % count;
        let (foot, next_foot) = (points[i], points[next]);
        let (top, next_top) = (roof_rim[i], roof_rim[next]);
        let length = hypot(&[next_foot[0] - foot[0], next_foot[1] - foot[1]]);
        let normal = [(next_foot[1] - foot[1]) / length, -(next_foot[0] - foot[0]) / length];
        let quad = [
            (foot, 0.0, run),
            (next_foot, 0.0, run + length),
            ([next_top[0], next_top[1]], next_top[2], run + length),
            ([top[0], top[1]], top[2], run),
        ]
        .map(|([x, y], height, along)| {
            mesh.add_vertex_with_alpha([x, height, -y], [normal[0], 0.04, -normal[1]], 18.0, GLASS_COLOR, [along, height], 191.0)
        });
        mesh.add_quad(quad);
        run += length;
        mesh.bar([top[0], top[2], -top[1]], [next_top[0], next_top[2], -next_top[1]], 0.55, 15.0, WHITE_COLOR);
        mesh.solids.push([foot[0], foot[1], next_foot[0], next_foot[1]]);
    }
    let roof_vertices: Vec<u32> =
        roof_rim.iter().map(|&[x, y, height]| mesh.add_vertex([x, height, -y], [0.0, 1.0, 0.0], 17.0, ROOF_COLOR, [x, y])).collect();
    let rim: Vec<[f64; 2]> = roof_rim.iter().map(|&[x, y, _]| [x, y]).collect();
    for triangle in triangulate(&rim, &[]).chunks_exact(3) {
        mesh.add_indices(&[triangle[0], triangle[1], triangle[2]].map(|corner| roof_vertices[corner as usize]));
    }
    if podium.flare != 0.0 {
        add_canopy(mesh, &roof_rim);
    }
}

/// Козырёк из белых труб в восьми метрах от края кровли
fn add_canopy(mesh: &mut MeshBuilder, roof_rim: &[[f64; 3]]) {
    let count = roof_rim.len();
    let canopy: Vec<[f64; 3]> = (0..count)
        .map(|i| {
            let (before, after, point) = (roof_rim[(i + count - 1) % count], roof_rim[(i + 1) % count], roof_rim[i]);
            let along = [after[0] - before[0], after[1] - before[1]];
            let span = or(hypot(&[along[0], along[1]]), 1.0);
            [point[0] - (along[1] / span) * 8.0, point[1] + (along[0] / span) * 8.0, point[2] + 1.6]
        })
        .collect();
    let lifted = |[x, y, height]: [f64; 3], lift: f64| [x, height + lift, -y];
    for i in 0..count {
        let next = (i + 1) % count;
        mesh.bar(lifted(canopy[i], 0.0), lifted(canopy[next], 0.0), 0.4, 15.0, WHITE_COLOR)
            .bar(lifted(roof_rim[i], 1.0), lifted(canopy[next], 0.0), 0.28, 15.0, WHITE_COLOR)
            .bar(lifted(roof_rim[next], 1.0), lifted(canopy[i], 0.0), 0.28, 15.0, WHITE_COLOR);
    }
}

/// Изогнутые стеклянные корпуса Лахта-центра с волнистой кровлей и консолями
pub fn add_lakhta_podiums(mesh: &mut MeshBuilder) {
    mesh.at(0.0, 0.0, 0.0);
    for podium in &PODIUMS {
        add_podium(mesh, podium);
    }
}
