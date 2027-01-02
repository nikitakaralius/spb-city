use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{Medallion, MeshBuilder, Polygon, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::js;

/// Контур стрельчатой арки
fn pointed_arch(x: f64, y: f64, width: f64, height: f64, arch_rise: f64) -> Vec<[f64; 2]> {
    let mut outline = vec![[x - width / 2.0, y], [x + width / 2.0, y], [x + width / 2.0, y + height - arch_rise]];
    for i in 1..=6 {
        let t = i as f64 / 6.0;
        outline.push([x + width / 2.0 * (1.0 - js::pow(t, 1.7)), y + height - arch_rise + arch_rise * js::sin(t * 1.5708)]);
    }
    for i in (0..=5).rev() {
        let t = i as f64 / 6.0;
        outline.push([x - width / 2.0 * (1.0 - js::pow(t, 1.7)), y + height - arch_rise + arch_rise * js::sin(t * 1.5708)]);
    }
    outline
}

/// Майоликовый портал мечети со стрельчатой аркой
pub fn add_mosque_portal(mesh: &mut MeshBuilder) {
    let turquoise = [72.0, 160.0, 176.0];
    let light_turquoise = [118.0, 196.0, 200.0];
    let deep_blue = [34.0, 74.0, 86.0];
    let cream_color = [214.0, 214.0, 200.0];
    mesh.at(448.4, 1816.7, 195.7);
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.0, 11.8, 21.4, 0.0, 6), 4.2, turquoise));
    add_flat_polygon(mesh, Polygon::new(&pointed_arch(0.0, 0.0, 9.0, 15.6, 6.6), 4.24, cream_color));
    add_flat_polygon(mesh, Polygon::new(&pointed_arch(0.0, 0.0, 8.2, 15.0, 6.3), 4.28, deep_blue));
    for row in 0..5 {
        let row_y = 8.6 + row as f64 * 1.15;
        let row_width = 7.4 * (1.0 - js::pow(row as f64 / 5.6, 1.8));
        let count = js::max(1.0, js::round(row_width / 1.25));
        for i in 0..count as usize {
            add_medallion(
                mesh,
                [(i as f64 - (count - 1.0) / 2.0) * row_width / count, row_y, 4.3],
                [0.56, 0.62],
                Medallion::Oval(if row % 2 != 0 { turquoise } else { light_turquoise }),
                0.35,
                6,
            );
        }
    }
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.0, 3.4, 5.6, 0.0, 6), 4.34, turquoise));
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.0, 2.6, 5.0, 0.0, 6), 4.38, [74.0, 50.0, 36.0]));
    for side in [1.0, -1.0] {
        add_flat_polygon(mesh, Polygon::new(&arch_outline(side * 2.9, 1.0, 1.3, 5.0, 0.65, 6), 4.34, light_turquoise));
        add_flat_polygon(mesh, Polygon::new(&arch_outline(side * 2.9, 1.3, 0.8, 4.3, 0.4, 6), 4.38, turquoise));
    }
    for side in [1.0, -1.0] {
        add_wall_slab(mesh, WallSlab::new(side * 4.75, 0.0, 0.14, 18.2, 4.2, 4.32, cream_color));
        add_wall_slab(mesh, WallSlab::new(side * 5.85, 0.0, 0.18, 21.4, 4.2, 4.34, cream_color));
        for i in 0..11 {
            add_medallion(
                mesh,
                [side * 5.3, 1.2 + i as f64 * 1.72, 4.22],
                [0.36, 0.62],
                Medallion::Oval(if i % 2 != 0 { cream_color } else { light_turquoise }),
                0.1,
                6,
            );
        }
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 18.1, 11.8, 0.16, 4.2, 4.32, cream_color));
    add_wall_slab(mesh, WallSlab::new(0.0, 21.2, 11.8, 0.2, 4.2, 4.34, cream_color));
    for i in 0..9 {
        add_medallion(
            mesh,
            [(i as f64 - 4.0) * 1.28, 19.7, 4.22],
            [0.5, 0.85],
            Medallion::Oval(if i % 2 != 0 { cream_color } else { light_turquoise }),
            0.12,
            6,
        );
    }
    for i in 0..12 {
        let u = i as f64 / 11.0 * 2.0 - 1.0;
        if u.abs() >= 0.2 {
            add_medallion(mesh, [u * 4.1, 15.2 + u.abs() * 1.4, 4.22], [0.3, 0.45], Medallion::Oval(cream_color), 0.08, 6);
        }
    }
}
