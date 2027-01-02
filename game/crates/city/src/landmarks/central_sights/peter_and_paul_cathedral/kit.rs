use shared::geometry::{MeshBuilder, Rgb};

pub const YELLOW: Rgb = [232.0, 196.0, 120.0];
pub const WHITE: Rgb = [232.0, 228.0, 214.0];
pub const BASE_YAW: f64 = 25.7;
pub const ROOF_COLOR: Rgb = [128.0, 140.0, 150.0];
/// Середина колокольни вдоль оси собора.
pub const TOWER_X: f64 = -25.0;
/// Лепной картуш с крыльями.
pub fn add_winged_ornament(builder: &mut MeshBuilder, x: f64, y: f64, z: f64, scale: f64, color: Rgb, material: f64) {
    builder.ball(x, y, z + 0.12 * scale, [0.2 * scale, 0.24 * scale, 0.18 * scale], material, color, 8);
    for side in [1.0, -1.0] {
        for [y2, rise, span] in [[0.12, 0.1, 0.62], [-0.12, -0.06, 0.5]] {
            let vertex = |builder: &mut MeshBuilder, dx: f64, dy: f64, dz: f64| {
                builder.add_vertex(
                    [x + side * dx * scale, y + dy * scale, z + dz * scale],
                    [side * 0.2, 0.3, 1.0],
                    material,
                    color,
                    [dx, dy],
                )
            };
            let points = [
                vertex(builder, 0.12, y2 + 0.06, 0.1),
                vertex(builder, span * 0.7, y2 + rise + 0.2, 0.14),
                vertex(builder, span, y2 + rise * 1.6, 0.03),
                vertex(builder, span * 0.75, y2 - 0.1, 0.08),
                vertex(builder, 0.14, y2 - 0.12, 0.1),
            ];
            for i in 1..4 {
                if side > 0.0 {
                    builder.add_indices(&[points[0], points[i + 1], points[i]]);
                } else {
                    builder.add_indices(&[points[0], points[i], points[i + 1]]);
                }
            }
        }
    }
}
