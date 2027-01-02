use shared::geometry::{MeshBuilder, Rgb, TubeOptions};

/// Нос корабля для ростральной колонны.
pub fn add_rostrum(builder: &mut MeshBuilder, y: f64, scale: f64, color: Rgb) {
    let levels = [1.2, 2.1, 2.9, 3.6, 4.1, 4.35];
    let half_widths = [0.86, 0.86, 0.74, 0.48, 0.2, 0.04];
    let back_offsets = [-0.72, -0.74, -0.62, -0.36, 0.0, 0.4];
    let front_offsets = [0.42, 0.46, 0.56, 0.78, 1.08, 1.4];
    let hull_point = |level: usize, side: f64, ring_index: usize| {
        let ring = ([[0.06, 0.0], [0.62, 0.22], [0.94, 0.6], [1.0, 1.0], [0.82, 1.0], [0.78, 0.86]])[ring_index];
        [
            side * half_widths[level] * ring[0] * scale,
            y + (back_offsets[level] + (front_offsets[level] - back_offsets[level]) * ring[1]) * scale,
            levels[level] * (if scale > 1.0 { scale * 0.92 } else { 1.0 }),
        ]
    };
    for side in [1.0, -1.0] {
        for segment in 0..5 {
            let mut previous: Option<[u32; 2]> = None;
            for level in 0..6 {
                let normal = if segment < 3 {
                    [
                        side * (if segment != 0 { 1.0 } else { 0.5 }),
                        ([-0.8, -0.35, -0.05])[segment],
                        ([0.0, 0.0, 0.15, 0.4, 0.6, 0.8])[level],
                    ]
                } else if segment == 3 {
                    [0.0, 1.0, 0.0]
                } else {
                    [-side, 0.2, 0.0]
                };
                let pair = [segment, segment + 1].map(|segment_end| {
                    builder.add_vertex(hull_point(level, side, segment_end), normal, 23.0, color, [levels[level], segment_end as f64 * 0.3])
                });
                if let Some(previous) = previous {
                    if side > 0.0 {
                        builder.add_quad([previous[0], pair[0], pair[1], previous[1]]);
                    } else {
                        builder.add_quad([pair[0], previous[0], previous[1], pair[1]]);
                    }
                }
                previous = Some(pair);
            }
        }
    }
    {
        let mut previous: Option<[u32; 2]> = None;
        for (level, along) in levels.into_iter().enumerate() {
            let pair = [1.0, -1.0].map(|end| builder.add_vertex(hull_point(level, end, 5), [0.0, 1.0, 0.0], 23.0, color, [end, along]));
            if let Some(previous) = previous {
                builder.add_quad([previous[1], pair[1], pair[0], previous[0]]);
            }
            previous = Some(pair);
        }
    }
    for side in [1.0, -1.0] {
        for (ring_index, thickness) in [(3, 0.07), (2, 0.05)] {
            builder.tube(
                &[0, 1, 2, 3, 4, 5].map(|level| {
                    let point = hull_point(level, side, ring_index);
                    [point[0] * 1.02, point[1], point[2], thickness * scale]
                }),
                23.0,
                color,
                TubeOptions { segments: Some(5), steps: Some(1), ..TubeOptions::default() },
            );
        }
    }
    let z_scale = if scale > 1.0 { scale * 0.92 } else { 1.0 };
    for [offset_y, top_z] in [[-0.42, 4.75], [-0.2, 4.95], [0.02, 4.8]] {
        builder.tapered_bar(
            [0.0, y + offset_y * scale, 3.4 * z_scale],
            [0.0, y + (offset_y + 0.04) * scale, top_z * z_scale],
            [0.13 * scale, 0.05 * scale],
            23.0,
            color,
        );
    }
    builder.tube(
        &[
            [0.0, y + 0.7 * scale, 4.2 * z_scale, 0.13 * scale],
            [0.0, y + 1.4 * scale, 4.42 * z_scale, 0.12 * scale],
            [0.0, y + 1.95 * scale, 4.4 * z_scale, 0.11 * scale],
            [0.0, y + 2.25 * scale, 4.1 * z_scale, 0.09 * scale],
            [0.0, y + 2.1 * scale, 3.8 * z_scale, 0.075 * scale],
            [0.0, y + 1.85 * scale, 3.86 * z_scale, 0.06 * scale],
            [0.0, y + 1.9 * scale, 4.05 * z_scale, 0.045 * scale],
        ],
        23.0,
        color,
        TubeOptions { segments: Some(7), steps: Some(2), ..TubeOptions::default() },
    );
    for side in [1.0, -1.0] {
        let eye_point = hull_point(2, side, 2);
        builder.ball(eye_point[0], eye_point[1], eye_point[2] + 0.05, [0.05 * scale, 0.17 * scale, 0.17 * scale], 23.0, color, 8);
        for i in 0..3 {
            let z = (1.5 + f64::from(i) * 0.42) * z_scale;
            builder.bar(
                [side * 0.84 * scale, y + 0.05 * scale, z],
                [side * 1.25 * scale, y - 0.42 * scale, z - 0.1],
                0.035 * scale,
                23.0,
                color,
            );
        }
    }
}
