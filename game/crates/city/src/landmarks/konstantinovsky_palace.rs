use std::f64::consts::PI;

use crate::landmarks::facade_kit::add_urn;
use crate::landmarks::facade_kit::{add_balustrade, add_pediment, arch_outline};
use shared::geometry::{ArchOptions, LatheOptions, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js::{cos, max, round, sin};

const STRELNA_WALL: Rgb = [214.0, 192.0, 146.0];

const STRELNA_TRIM: Rgb = [232.0, 224.0, 204.0];

const STRELNA_STONE: Rgb = [150.0, 146.0, 138.0];

const STRELNA_ROOF: Rgb = [66.0, 68.0, 76.0];

const STRELNA_GLASS: Rgb = [38.0, 44.0, 52.0];

const STRELNA_IRON: Rgb = [52.0, 54.0, 56.0];

const STRELNA_GOLD: Rgb = [214.0, 168.0, 72.0];

const STRELNA_ORIGIN: [f64; 2] = [-14355.0, -9486.0];

const STRELNA_HEADING: f64 = -4.31;

/// Вальмовая крыша над прямоугольником
#[allow(clippy::too_many_arguments)]
fn add_hip_roof(mesh: &mut MeshBuilder, x0: f64, x1: f64, z0: f64, z1: f64, y: f64, rise: f64, inset_x: f64, inset_z: f64) {
    let base = [[x0, z1], [x1, z1], [x1, z0], [x0, z0]];
    let ridge = [[x0 + inset_x, z1 - inset_z], [x1 - inset_x, z1 - inset_z], [x1 - inset_x, z0 + inset_z], [x0 + inset_x, z0 + inset_z]];
    let slope_normals = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
    for i in 0..4 {
        let next = (i + 1) & 3;
        mesh.face(
            [
                [base[i][0], y, base[i][1]],
                [base[next][0], y, base[next][1]],
                [ridge[next][0], y + rise, ridge[next][1]],
                [ridge[i][0], y + rise, ridge[i][1]],
            ],
            [slope_normals[i][0], 0.5, slope_normals[i][1]],
            3.0,
            STRELNA_ROOF,
        );
    }
    mesh.face(ridge.map(|point| [point[0], y + rise, point[1]]), [0.0, 1.0, 0.0], 3.0, STRELNA_ROOF);
}

#[allow(clippy::too_many_arguments)]
fn add_palace_window(mesh: &mut MeshBuilder, x: f64, y: f64, width: f64, height: f64, z: f64, [arch_rise, frame]: [f64; 2]) {
    mesh.mute(|mesh| {
        add_flat_polygon(
            mesh,
            Polygon::new(
                &arch_outline(
                    x,
                    y - frame * 0.6,
                    width + frame * 2.0,
                    height + frame * 1.6,
                    if arch_rise != 0.0 { arch_rise + frame } else { 0.0 },
                    5,
                ),
                z + 0.05,
                STRELNA_TRIM,
            ),
        );
        add_wall_slab(mesh, WallSlab::new(x, y - 0.32, width + frame * 2.0 + 0.2, 0.2, z, z + 0.22, STRELNA_TRIM));
    });
    add_flat_polygon(
        mesh,
        Polygon {
            material: 18.0,
            uv_size: Some([2.0, max(2.0, round(height / 0.7))]),
            alpha: 191.0,
            ..Polygon::new(&arch_outline(x, y, width, height, arch_rise, 5), z + 0.09, STRELNA_GLASS)
        },
    );
}

fn add_balcony(mesh: &mut MeshBuilder, x: f64, y: f64, width: f64, z: f64, depth: f64) {
    add_wall_slab(mesh, WallSlab::new(x, y - 0.3, width, 0.3, z, z + depth, STRELNA_TRIM));
    mesh.mute(|mesh| {
        for i in (0..=8).map(f64::from) {
            mesh.block(x - width / 2.0 + 0.08 + (i * (width - 0.16)) / 8.0, y, z + depth - 0.08, 0.05, 0.95, 0.05, 23.0, STRELNA_IRON);
        }
        for side in [-1.0, 1.0] {
            mesh.block(x + side * (width / 2.0 - 0.05), y + 0.9, z + depth / 2.0, 0.06, 0.06, depth, 23.0, STRELNA_IRON);
        }
    });
    mesh.block(x, y + 0.93, z + depth - 0.08, width, 0.08, 0.08, 23.0, STRELNA_IRON);
}

const WING_HEIGHT: f64 = 14.2;

/// На каких углах фасада нет пилястр: там стена продолжается.
#[derive(Clone, Copy, PartialEq)]
enum HiddenCorners {
    None,
    Right,
    Left,
    Both,
}

struct PalaceFacade {
    /// Середина фасада и поворот, в осях дворца.
    place: [f64; 3],
    width: f64,
    bays: u32,
    has_balcony: bool,
    hidden_corners: HiddenCorners,
}

const fn front(place: [f64; 3], width: f64, hidden_corners: HiddenCorners, bays: u32) -> PalaceFacade {
    PalaceFacade { place, width, bays, has_balcony: true, hidden_corners }
}

const fn side(place: [f64; 3], width: f64, bays: u32) -> PalaceFacade {
    PalaceFacade { place, width, bays, has_balcony: false, hidden_corners: HiddenCorners::None }
}

const FACADES: [PalaceFacade; 14] = [
    front([-24.45, 8.0, 0.0], 25.1, HiddenCorners::Both, 7),
    front([24.2, 8.0, 0.0], 24.6, HiddenCorners::Both, 7),
    front([-29.5, -7.6, 180.0], 35.2, HiddenCorners::Left, 9),
    front([29.65, -7.6, 180.0], 35.5, HiddenCorners::Right, 9),
    side([-47.1, -1.55, -90.0], 12.1, 3),
    side([47.4, 0.05, 90.0], 15.3, 4),
    front([-51.0, 26.0, 0.0], 28.0, HiddenCorners::None, 7),
    front([50.95, 26.0, 0.0], 28.9, HiddenCorners::None, 7),
    side([-65.0, 15.25, -90.0], 21.5, 5),
    side([65.4, 16.85, 90.0], 18.3, 5),
    side([-37.0, 17.0, 90.0], 18.0, 5),
    side([36.5, 17.0, -90.0], 18.0, 5),
    side([-56.05, 4.5, 180.0], 17.9, 4),
    side([56.4, 7.7, 180.0], 18.0, 4),
];

fn place_palace(mesh: &mut MeshBuilder) {
    mesh.at(STRELNA_ORIGIN[0], STRELNA_ORIGIN[1], STRELNA_HEADING);
}

/// Рисует от точки дворца с поворотом и возвращает сборщик к его середине.
fn at_local(mesh: &mut MeshBuilder, [x, z, turn]: [f64; 3], draw: impl FnOnce(&mut MeshBuilder)) {
    place_palace(mesh);
    let [world_x, world_z] = mesh.to_scene(x, z);
    mesh.at(world_x, -world_z, STRELNA_HEADING + turn);
    draw(mesh);
    place_palace(mesh);
}

fn add_ring(mesh: &mut MeshBuilder, points: u32, [x, y]: [f64; 2], [radius_x, radius_y]: [f64; 2], z: f64, color: Rgb) {
    let half = f64::from(points) / 2.0;
    let outline: Vec<[f64; 2]> =
        (0..points).map(f64::from).map(|i| [x + cos((i * PI) / half) * radius_x, y + sin((i * PI) / half) * radius_y]).collect();
    add_flat_polygon(mesh, Polygon::new(&outline, z, color));
}

/// Фасад: карнизы, пилястры и ряды окон
fn add_palace_facade(mesh: &mut MeshBuilder, facade: &PalaceFacade) {
    let &PalaceFacade { width, bays, has_balcony, hidden_corners, .. } = facade;
    let bay_width = (width - 1.6) / f64::from(bays);
    add_wall_slab(
        mesh,
        WallSlab { faces: SlabFaces::SIDES | SlabFaces::TOP, ..WallSlab::new(0.0, 0.0, width + 0.3, 0.5, 0.0, 0.2, STRELNA_STONE).of(2.0) },
    );
    for [course_y, course_height, projection] in
        [[2.15, 0.3, 0.16], [6.35, 0.35, 0.2], [11.15, 0.22, 0.12], [13.55, 0.3, 0.3], [13.85, 0.35, 0.7]]
    {
        add_wall_slab(mesh, WallSlab::new(0.0, course_y, width + projection * 2.0, course_height, -0.1, projection, STRELNA_TRIM));
    }
    for (side, hidden) in [(-1.0, HiddenCorners::Left), (1.0, HiddenCorners::Right)] {
        if hidden_corners != HiddenCorners::Both && hidden_corners != hidden {
            add_wall_slab(
                mesh,
                WallSlab { faces: SlabFaces::SIDES, ..WallSlab::new(side * (width / 2.0 - 0.45), 0.5, 0.9, 13.1, 0.0, 0.12, STRELNA_TRIM) },
            );
        }
    }
    for i in 0..bays {
        let x = -width / 2.0 + 0.8 + (f64::from(i) + 0.5) * bay_width;
        add_palace_window(mesh, x, 0.75, 1.0, 0.95, 0.0, [0.0, 0.24]);
        add_palace_window(mesh, x, 3.0, 1.25, 2.2, 0.0, [0.0, 0.24]);
        mesh.mute(|mesh| {
            add_pediment(mesh, x, 5.45, 2.0, 0.62, 0.0, 0.3, STRELNA_TRIM, false);
        });
        if has_balcony && i == bays / 2 {
            add_palace_window(mesh, x, 7.3, 1.5, 3.0, 0.0, [0.75, 0.24]);
            add_balcony(mesh, x, 7.05, 3.4, 0.0, 1.0);
        } else {
            add_palace_window(mesh, x, 7.45, 1.25, 2.6, 0.0, [0.0, 0.24]);
        }
        add_palace_window(mesh, x, 11.75, 1.15, 1.15, 0.0, [0.0, 0.24]);
    }
}

/// Константиновский дворец с тремя арками, бельведером и террасой
pub fn add_konstantinovsky_palace(mesh: &mut MeshBuilder) {
    place_palace(mesh);
    for [x0, x1, z0, z1] in [[-47.1, -11.9, -7.6, 8.0], [11.9, 47.4, -7.6, 8.0], [-65.0, -37.0, 4.5, 26.0], [36.5, 65.4, 7.7, 26.0]] {
        mesh.block((x0 + x1) / 2.0, 0.0, (z0 + z1) / 2.0, x1 - x0, WING_HEIGHT, z1 - z0, 15.0, STRELNA_WALL).solid(
            (x0 + x1) / 2.0,
            (z0 + z1) / 2.0,
            x1 - x0,
            z1 - z0,
        );
    }
    for facade in &FACADES {
        at_local(mesh, facade.place, |mesh| add_palace_facade(mesh, facade));
    }
    add_hip_roof(mesh, -47.8, 48.1, -8.3, 8.7, WING_HEIGHT, 2.8, 6.0, 8.0);
    add_hip_roof(mesh, -65.7, -36.3, 3.8, 26.7, WING_HEIGHT, 3.4, 8.0, 8.0);
    add_hip_roof(mesh, 35.8, 66.1, 7.0, 26.7, WING_HEIGHT, 3.4, 8.0, 7.5);
    for x in [-42.0, -33.0, -24.0, -16.0, 16.0, 24.0, 33.0, 42.0] {
        mesh.block(x, 15.6, 1.6, 1.3, 2.6, 0.9, 15.0, STRELNA_WALL).block(x, 18.2, 1.6, 1.6, 0.25, 1.2, 15.0, STRELNA_TRIM);
    }
    for [chimney_x, chimney_z] in [[-58.0, 12.0], [-44.0, 19.0], [43.0, 19.0], [58.0, 14.0]] {
        mesh.block(chimney_x, 16.4, chimney_z, 1.1, 3.0, 1.1, 15.0, STRELNA_WALL).block(
            chimney_x,
            19.4,
            chimney_z,
            1.4,
            0.25,
            1.4,
            15.0,
            STRELNA_TRIM,
        );
    }
    for x in [-37.0, -28.5, -20.0, 20.0, 28.5, 37.0] {
        for side in [-1.0, 1.0] {
            mesh.block(x, 14.7, side * 5.6, 1.5, 1.35, 2.0, 3.0, STRELNA_ROOF).block(
                x,
                14.85,
                side * 6.62,
                0.8,
                0.8,
                0.06,
                18.0,
                STRELNA_GLASS,
            );
        }
    }
    for i in [-1.0, 0.0, 1.0] {
        mesh.arch(
            i * 7.95,
            0.0,
            0.0,
            [7.95, 7.0, 18.9],
            [4.3, 6.1],
            15.0,
            [212.0, 198.0, 168.0],
            ArchOptions { inner: Some([136.0, 124.0, 102.0]), trim: STRELNA_TRIM },
        );
    }
    for side in [-1.0, 1.0] {
        for column_x in [-10.95, -3.98, 3.98, 10.95] {
            for pair_offset in [-0.62, 0.62] {
                mesh.column(column_x + pair_offset, 0.55, side * 10.1, 0.36, 5.35, 15.0, STRELNA_TRIM);
            }
            mesh.block(column_x, 0.0, side * 10.1, 2.5, 0.55, 1.25, 2.0, STRELNA_STONE).solid(column_x, side * 10.1, 2.5, 1.3);
        }
        mesh.block(0.0, 5.9, side * 10.05, 24.6, 1.1, 1.5, 15.0, STRELNA_TRIM);
    }
    mesh.block(0.0, 7.0, 0.0, 24.8, 0.35, 22.0, 15.0, STRELNA_TRIM).block(0.0, 7.35, 0.0, 23.85, 8.3, 18.9, 15.0, STRELNA_WALL);
    for turn in [0.0, 180.0] {
        at_local(mesh, [0.0, if turn != 0.0 { -9.45 } else { 9.45 }, turn], |mesh| {
            for x in [-7.95, 0.0, 7.95] {
                add_palace_window(mesh, x, 8.0, if x != 0.0 { 1.9 } else { 2.2 }, 3.9, 0.0, [if x != 0.0 { 0.95 } else { 1.1 }, 0.35]);
                if x != 0.0 {
                    add_ring(mesh, 14, [x, 13.6], [1.1, 0.62], 0.08, STRELNA_TRIM);
                }
            }
            for pilaster_x in [-11.3, -4.6, -3.3, 3.3, 4.6, 11.3] {
                add_wall_slab(
                    mesh,
                    WallSlab {
                        faces: SlabFaces::SIDES | SlabFaces::TOP,
                        ..WallSlab::new(pilaster_x, 7.35, 0.8, 7.5, 0.0, 0.22, STRELNA_TRIM)
                    },
                );
            }
            add_balustrade(mesh, -12.0, -2.2, 7.35, 1.25, STRELNA_TRIM, 1.0, 0.555);
            add_balustrade(mesh, 2.2, 12.0, 7.35, 1.25, STRELNA_TRIM, 1.0, 0.555);
            add_balustrade(mesh, -2.2, 2.2, 7.35, 1.25, STRELNA_TRIM, 1.0, 0.555);
            add_wall_slab(mesh, WallSlab::new(0.0, 14.85, 24.4, 0.35, -0.1, 0.35, STRELNA_TRIM));
            add_wall_slab(mesh, WallSlab::new(0.0, 15.2, 24.9, 0.45, -0.1, 0.75, STRELNA_TRIM));
            add_wall_slab(mesh, WallSlab::new(0.0, 15.65, 6.4, 2.0, -1.2, 0.3, STRELNA_WALL));
            add_pediment(mesh, 0.0, 17.65, 7.2, 1.15, -1.2, 0.6, STRELNA_TRIM, true);
            for (radius, depth, color) in [(1.25, 0.36, STRELNA_TRIM), (0.98, 0.42, [60.0, 64.0, 72.0])] {
                add_ring(mesh, 18, [0.0, 16.6], [radius, radius], depth, color);
            }
            mesh.bar([0.0, 16.6, 0.5], [0.0, 17.35, 0.5], 0.05, 11.0, STRELNA_GOLD).bar(
                [0.0, 16.6, 0.5],
                [0.45, 16.75, 0.5],
                0.06,
                11.0,
                STRELNA_GOLD,
            );
            for side in [-1.0, 1.0] {
                add_balustrade(
                    mesh,
                    if side > 0.0 { 4.0 } else { -11.4 },
                    if side > 0.0 { 11.4 } else { -4.0 },
                    15.65,
                    0.1,
                    STRELNA_TRIM,
                    1.0,
                    0.555,
                );
                for vase_x in [4.2, 11.5] {
                    mesh.block(side * vase_x, 15.65, 0.05, 0.75, 1.15, 0.75, 15.0, STRELNA_TRIM);
                    add_urn(mesh, side * vase_x, 16.8, 0.05, 0.75, STRELNA_TRIM);
                }
            }
        });
    }
    add_hip_roof(mesh, -11.4, 11.4, -8.9, 8.9, 15.65, 2.4, 5.2, 4.6);
    mesh.block(0.0, 17.2, 0.0, 12.0, 1.7, 8.4, 15.0, STRELNA_WALL).block(0.0, 18.9, 0.0, 12.7, 0.3, 9.1, 15.0, STRELNA_TRIM);
    add_hip_roof(mesh, -6.0, 6.0, -4.2, 4.2, 19.2, 1.0, 2.8, 1.4);
    for side in [-1.0, 1.0] {
        add_balustrade(mesh, -6.1, 6.1, 19.2, side * 4.3, STRELNA_TRIM, 0.9, 0.555);
        at_local(mesh, [side * 6.1, 0.0, 90.0 * side], |mesh| {
            add_balustrade(mesh, -4.2, 4.2, 19.2, 0.0, STRELNA_TRIM, 0.9, 0.555);
        });
    }
    mesh.lathe(
        0.0,
        19.6,
        0.0,
        &[[2.7, 0.0], [2.7, 1.1], [2.2, 1.1], [2.2, 4.6], [2.65, 4.75], [2.65, 5.1], [2.3, 5.2]],
        15.0,
        STRELNA_WALL,
        LatheOptions { start_angle: PI / 8.0, flat: true, ..LatheOptions::segments(8) },
    );
    for i in (0..8).map(f64::from) {
        at_local(mesh, [0.0, 0.0, i * 45.0], |mesh| {
            add_palace_window(mesh, 0.0, 21.1, 0.95, 2.4, 2.04, [0.47, 0.16]);
        });
    }
    mesh.dome(0.0, 24.75, 0.0, 2.4, 2.0, 3.0, STRELNA_ROOF, LatheOptions::segments(16))
        .ball(0.0, 27.0, 0.0, [0.3, 0.34, 0.3], 11.0, STRELNA_GOLD, 8)
        .tapered_bar([0.0, 27.0, 0.0], [0.0, 34.0, 0.0], [0.07, 0.04], 17.0, [222.0, 222.0, 220.0]);
    for [from_x, to_x] in [[-70.0, -6.0], [8.0, 75.0]] {
        mesh.block((from_x + to_x) / 2.0, 0.0, -25.6, to_x - from_x, 0.45, 0.7, 2.0, STRELNA_STONE).solid(
            (from_x + to_x) / 2.0,
            -25.6,
            to_x - from_x,
            0.7,
        );
        let spans = round((to_x - from_x) / 8.0);
        let span_width = (to_x - from_x) / spans;
        for i in (0..spans as i32).map(f64::from) {
            add_balustrade(
                mesh,
                from_x + i * span_width + 0.4,
                from_x + (i + 1.0) * span_width - 0.4,
                0.45,
                -25.6,
                STRELNA_TRIM,
                0.95,
                0.555,
            );
        }
        for i in 0..=spans as i32 {
            mesh.block(from_x + f64::from(i) * span_width, 0.45, -25.6, 0.8, 1.1, 0.8, 15.0, STRELNA_TRIM);
            if i % 2 == 0 || f64::from(i) == spans {
                add_urn(mesh, from_x + f64::from(i) * span_width, 1.55, -25.6, 0.7, STRELNA_TRIM);
            }
        }
    }
    mesh.at(-5115.0, -9800.8, 179.2);
    mesh.block(0.0, 0.0, 1.9, 19.0, 0.18, 3.8, 2.0, STRELNA_STONE)
        .block_with_alpha(0.0, 0.18, 0.12, 15.0, 3.6, 0.16, 18.0, [52.0, 62.0, 70.0], 191.0)
        .block(0.0, 3.9, 2.0, 18.0, 0.55, 4.2, 15.0, [214.0, 212.0, 204.0]);
    for porch_x in [-8.0, -4.0, 0.0, 4.0, 8.0] {
        mesh.block(porch_x, 0.18, 3.6, 0.4, 3.72, 0.4, 15.0, [196.0, 194.0, 186.0]).solid(porch_x, 3.6, 0.5, 0.5);
    }
    let mut mullion_x = -7.5;
    while mullion_x <= 7.5 {
        mesh.block(mullion_x, 0.18, 0.24, 0.08, 3.6, 0.1, 17.0, [206.0, 208.0, 208.0]);
        mullion_x += 1.5;
    }
    mesh.block(0.0, 2.6, 0.24, 15.0, 0.08, 0.1, 17.0, [206.0, 208.0, 208.0]);
}
