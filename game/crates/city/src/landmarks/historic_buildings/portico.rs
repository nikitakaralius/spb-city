use shared::geometry::{ArchOptions, MeshBuilder, Rgb};
use shared::js;

use super::kit::{PLINTH_GRANITE, WHITE_STONE};

/// Портик. Остальное берётся из [`PorticoSpec::PLAIN`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PorticoSpec {
    pub column_count: u32,
    pub width: f64,
    /// Ноль: колонны стоят на низком цоколе, без аркады.
    pub arcade_height: f64,
    /// Сколько арок под колоннами, без числа по числу колонн.
    pub arch_count: Option<u32>,
    pub column_height: f64,
    pub depth: f64,
    pub column_radius: f64,
    pub wall_color: Rgb,
    pub pediment_height: f64,
}

impl PorticoSpec {
    pub const PLAIN: Self = Self {
        column_count: 4,
        width: 0.0,
        arcade_height: 0.0,
        arch_count: None,
        column_height: 0.0,
        depth: 3.6,
        column_radius: 0.55,
        wall_color: [232.0, 206.0, 130.0],
        pediment_height: 3.4,
    };
}

/// Портик с колоннами, антаблементом и фронтоном
pub fn add_portico(mesh: &mut MeshBuilder, x: f64, y: f64, heading: f64, spec: PorticoSpec) {
    let PorticoSpec { column_count, width, arcade_height, arch_count, column_height, depth, column_radius, wall_color, pediment_height } =
        spec;
    mesh.at(x, y, heading + 90.0);
    if arcade_height != 0.0 {
        let arch_count = f64::from(arch_count.unwrap_or((column_count >> 1).max(3)));
        let arch_width = width / arch_count;
        for i in 0..arch_count as usize {
            mesh.arch(
                -width / 2.0 + arch_width * (i as f64 + 0.5),
                0.0,
                depth / 2.0,
                [arch_width, arcade_height, depth],
                [arch_width * 0.56, arcade_height * 0.8],
                15.0,
                wall_color,
                ArchOptions::default(),
            );
        }
    } else {
        mesh.block(0.0, 0.0, depth / 2.0, width + 1.0, 0.5, depth + 1.0, 2.0, PLINTH_GRANITE);
    }
    let base_y = js::or(arcade_height, 0.5);
    mesh.columns(
        [-width / 2.0 + column_radius * 1.6, depth - column_radius * 1.5],
        [width / 2.0 - column_radius * 1.6, depth - column_radius * 1.5],
        column_count,
        base_y,
        column_radius,
        column_height,
        15.0,
        WHITE_STONE,
    );
    mesh.block(0.0, base_y + column_height, depth / 2.0 - 0.1, width, 1.5, depth + 0.2, 15.0, WHITE_STONE).block(
        0.0,
        base_y + column_height + 1.5,
        depth / 2.0,
        width + 0.9,
        0.4,
        depth + 0.9,
        15.0,
        WHITE_STONE,
    );
    {
        mesh.pediment(
            0.0,
            base_y + column_height + 1.9,
            depth / 2.0 - 0.4,
            width + 0.9,
            pediment_height,
            depth + 1.6,
            15.0,
            wall_color,
            0.0,
        );
    }
    if arcade_height == 0.0 {
        mesh.solid(0.0, depth / 2.0, width, depth);
    }
}
