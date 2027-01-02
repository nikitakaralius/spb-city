use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, Rgb};
use shared::js;

use super::kit::{PLINTH_GRANITE, WHITE_STONE, add_church_window};
use super::portico::{PorticoSpec, add_portico};

#[derive(Clone, Copy, Debug, PartialEq)]
struct SteepleChurchSpec {
    wall_color: Rgb,
    wall_height: f64,
    /// Ширина каждой из двух башен.
    twin_tower_width: Option<f64>,
    /// Ноль: башни нет.
    tower_height: f64,
    tower_width: f64,
    /// Шпиль вместо главки.
    has_spire: bool,
}

impl SteepleChurchSpec {
    const PLAIN: Self =
        Self { wall_color: WHITE_STONE, wall_height: 0.0, twin_tower_width: None, tower_height: 0.0, tower_width: 0.0, has_spire: false };
}

/// Башня у западной стены: со шпилем или с главкой
fn add_tower(mesh: &mut MeshBuilder, z: f64, size: f64, body_length: f64, church: &SteepleChurchSpec) {
    let &SteepleChurchSpec { wall_color, wall_height, tower_height, has_spire, .. } = church;
    let x = -body_length / 2.0 + size / 2.0 - 0.4;
    mesh.block(x, 0.0, z, size, tower_height, size, 15.0, wall_color)
        .block(x, wall_height, z, size + 0.8, 0.7, size + 0.8, 15.0, WHITE_STONE)
        .block(x, tower_height - 0.8, z, size + 1.0, 0.8, size + 1.0, 15.0, WHITE_STONE);
    for y in [wall_height * 0.22, wall_height * 0.62, wall_height + 2.4] {
        if y < tower_height - 4.0 {
            for side in [1.0, -1.0] {
                add_church_window(
                    mesh,
                    [x, y, z + side * (size / 2.0 + 0.02)],
                    size * 0.26,
                    js::min(5.0, tower_height * 0.16),
                    false,
                    WHITE_STONE,
                    true,
                );
                add_church_window(
                    mesh,
                    [x - size / 2.0 - 0.02, y, z],
                    size * 0.26,
                    js::min(5.0, tower_height * 0.16),
                    true,
                    WHITE_STONE,
                    true,
                );
            }
        }
    }
    if has_spire {
        mesh.lathe(
            x,
            tower_height,
            z,
            &[[size * 0.6, 0.0], [0.08, size * 2.4]],
            17.0,
            [92.0, 118.0, 108.0],
            LatheOptions { flat: true, start_angle: PI / 4.0, ..LatheOptions::segments(4) },
        )
        .cross(x, tower_height + size * 2.4, z, 1.2);
    } else {
        mesh.lathe(
            x,
            tower_height,
            z,
            &[
                [size * 0.55, 0.0],
                [size * 0.5, size * 0.3],
                [size * 0.3, size * 0.55],
                [size * 0.2, size * 0.62],
                [size * 0.2, size * 1.0],
                [0.06, size * 1.4],
            ],
            17.0,
            [92.0, 118.0, 108.0],
            LatheOptions { flat: true, start_angle: PI / 4.0, ..LatheOptions::segments(4) },
        )
        .cross(x, tower_height + size * 1.4, z, 1.1);
    }
}

/// Продольный храм с одной или двумя башнями
fn add_steeple_church(mesh: &mut MeshBuilder, x: f64, y: f64, heading: f64, body_length: f64, width: f64, church: &SteepleChurchSpec) {
    mesh.at(x, y, heading);
    let &SteepleChurchSpec { wall_color, wall_height, twin_tower_width, tower_height, .. } = church;
    mesh.block(0.0, 0.0, 0.0, body_length, wall_height, width, 15.0, wall_color)
        .block(0.0, 0.0, 0.0, body_length + 0.3, 1.2, width + 0.4, 2.0, PLINTH_GRANITE)
        .block(0.0, wall_height, 0.0, body_length + 0.6, 0.8, width + 0.8, 15.0, WHITE_STONE)
        .pediment(
            if twin_tower_width.is_some() { 5.0 } else { 0.0 },
            wall_height + 0.8,
            0.0,
            width + 1.0,
            width * 0.3,
            if twin_tower_width.is_some() { body_length - 10.0 } else { body_length },
            3.0,
            [104.0, 108.0, 112.0],
            PI / 2.0,
        );
    let bay_count = js::round(body_length / 5.5);
    for i in 0..bay_count as usize {
        for side in [1.0, -1.0] {
            add_church_window(
                mesh,
                [-body_length / 2.0 + (i as f64 + 0.5) * body_length / bay_count, wall_height * 0.22, side * (width / 2.0 + 0.02)],
                1.7,
                wall_height * 0.55,
                false,
                WHITE_STONE,
                true,
            );
        }
    }
    if let Some(twin_tower_width) = twin_tower_width {
        for side in [1.0, -1.0] {
            add_tower(mesh, side * (width / 2.0 - twin_tower_width / 2.0), twin_tower_width, body_length, church);
        }
        let gap = width - twin_tower_width * 2.0;
        mesh.block(-body_length / 2.0 - 0.2, 0.0, 0.0, 1.6, wall_height + 1.0, gap, 15.0, wall_color)
            .block(-body_length / 2.0 - 1.05, 0.4, 0.0, 0.2, 5.4, 3.0, 18.0, [60.0, 46.0, 38.0])
            .pediment(-body_length / 2.0 + 1.0, wall_height + 1.0, 0.0, gap + 1.0, 4.0, 4.0, 15.0, WHITE_STONE, PI / 2.0);
        add_church_window(mesh, [-body_length / 2.0 - 1.02, wall_height * 0.55, 0.0], 3.4, wall_height * 0.34, true, WHITE_STONE, true);
        for side in [1.0, -1.0] {
            mesh.block(-body_length / 2.0 - 1.1, 1.2, side * (gap / 2.0 - 0.6), 0.6, wall_height - 1.4, 0.9, 15.0, WHITE_STONE);
        }
    } else if tower_height != 0.0 {
        add_tower(mesh, 0.0, church.tower_width, body_length, church);
    }
    mesh.solid(0.0, 0.0, body_length, width);
}

const STEEPLE_CHURCHES: [(f64, f64, f64, f64, f64, SteepleChurchSpec); 5] = [
    (
        451.7,
        -245.0,
        77.0,
        57.0,
        30.0,
        SteepleChurchSpec {
            wall_color: [226.0, 214.0, 184.0],
            wall_height: 19.0,
            twin_tower_width: Some(8.4),
            tower_height: 33.0,
            ..SteepleChurchSpec::PLAIN
        },
    ),
    (
        532.8,
        -63.2,
        -13.4,
        43.0,
        24.0,
        SteepleChurchSpec { wall_color: [222.0, 206.0, 172.0], wall_height: 16.0, tower_height: 0.0, ..SteepleChurchSpec::PLAIN },
    ),
    (
        -1628.6,
        -1673.5,
        -65.7,
        34.0,
        17.0,
        SteepleChurchSpec {
            wall_color: [206.0, 186.0, 158.0],
            wall_height: 13.0,
            tower_height: 26.0,
            tower_width: 6.6,
            has_spire: true,
            ..SteepleChurchSpec::PLAIN
        },
    ),
    (
        -1794.4,
        579.3,
        -59.7,
        35.0,
        16.0,
        SteepleChurchSpec {
            wall_color: [186.0, 176.0, 160.0],
            wall_height: 15.0,
            tower_height: 30.0,
            tower_width: 6.4,
            has_spire: true,
            ..SteepleChurchSpec::PLAIN
        },
    ),
    (
        -1473.7,
        303.7,
        120.3,
        45.0,
        25.0,
        SteepleChurchSpec { wall_color: [232.0, 204.0, 140.0], wall_height: 14.0, tower_height: 0.0, ..SteepleChurchSpec::PLAIN },
    ),
];

/// Лютеранские и католические храмы, у последнего в списке портик
pub fn add_steeple_churches(mesh: &mut MeshBuilder) {
    for (x, y, heading, body_length, width, church) in &STEEPLE_CHURCHES {
        add_steeple_church(mesh, *x, *y, *heading, *body_length, *width, church);
    }
    add_portico(
        mesh,
        -1472.7 + 20.5 * js::cos(-59.7 * (PI / 180.0)),
        302.0 + 20.5 * js::sin(-59.7 * (PI / 180.0)),
        -59.7,
        PorticoSpec { column_count: 4, width: 15.0, column_height: 11.5, wall_color: [232.0, 204.0, 140.0], ..PorticoSpec::PLAIN },
    );
}
