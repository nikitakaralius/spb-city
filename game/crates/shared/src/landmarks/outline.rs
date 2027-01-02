use crate::geometry::{MeshBuilder, Polygon, Rgb, add_flat_polygon};
use crate::js;

/// Выдавливает выпуклый контур от `back` до `front`.
pub fn extrude_outline(builder: &mut MeshBuilder, outline: &[[f64; 2]], [back, front]: [f64; 2], material: f64, color: Rgb) {
    add_flat_polygon(builder, Polygon { material, ..Polygon::new(outline, front, color) });
    let back_side: Vec<u32> =
        outline.iter().map(|&[x, y]| builder.add_vertex([x, y, back], [0.0, 0.0, -1.0], material, color, [x, y])).collect();
    for pair in back_side[1..].windows(2) {
        builder.add_indices(&[back_side[0], pair[1], pair[0]]);
    }
    for (i, &[x0, y0]) in outline.iter().enumerate() {
        let [x1, y1] = outline[(i + 1) % outline.len()];
        let length = js::or(js::hypot(&[x1 - x0, y1 - y0]), 1.0);
        let normal = [(y1 - y0) / length, (x0 - x1) / length, 0.0];
        let side = [(x0, y0, front), (x0, y0, back), (x1, y1, back), (x1, y1, front)]
            .map(|(x, y, z)| builder.add_vertex([x, y, z], normal, material, color, [x, z]));
        builder.add_quad(side);
    }
}
