use std::f64::consts::PI;

use crate::landmarks::facade_kit::{FacadeBelt, FacadeSpec, FloorRow, PorticoStyle, WindowOrnament, add_portico, build_facade};
use shared::geometry::{MeshBuilder, Rgb};
use shared::js::atan2;
use shared::math::length2;

/// Жёлтая штукатурка, общая с башней
pub const ADMIRALTY_YELLOW: Rgb = [226.0, 184.0, 104.0];

const WING_HEIGHT: f64 = 13.6;

const WING_FLOORS: [FloorRow; 2] =
    [FloorRow::new(2.2, 1.6, 3.0).arched(0.5).under(WindowOrnament::Keystone), FloorRow::new(7.6, 1.7, 3.5).under(WindowOrnament::Shelf)];

const WING_BELTS: [FacadeBelt; 4] = [
    FacadeBelt::new(6.0, 0.4, 0.14),
    FacadeBelt::new(11.9, 0.6, 0.12),
    FacadeBelt::new(12.5, 0.35, 0.45),
    FacadeBelt::new(12.85, 0.75, 0.75),
];

const WEST_PATH: [[f64; 2]; 21] = [
    [-659.4, -175.0],
    [-645.8, -192.6],
    [-643.2, -190.6],
    [-616.8, -224.8],
    [-621.4, -228.4],
    [-598.4, -258.6],
    [-593.8, -255.0],
    [-567.8, -288.0],
    [-570.2, -290.0],
    [-557.4, -306.6],
    [-542.8, -295.2],
    [-544.0, -293.6],
    [-529.4, -282.4],
    [-524.8, -288.4],
    [-495.8, -265.4],
    [-500.2, -259.6],
    [-484.8, -247.8],
    [-483.2, -249.8],
    [-468.6, -238.6],
    [-470.4, -236.6],
    [-409.2, -189.2],
];

const EAST_PATH: [[f64; 2]; 19] = [
    [-385.4, -170.8],
    [-323.6, -123.0],
    [-322.4, -124.6],
    [-308.2, -113.6],
    [-309.4, -112.0],
    [-294.6, -100.6],
    [-290.2, -106.2],
    [-260.4, -83.0],
    [-265.0, -77.2],
    [-250.4, -65.8],
    [-249.0, -67.4],
    [-236.2, -57.6],
    [-276.0, -6.2],
    [-271.2, -2.6],
    [-293.8, 27.0],
    [-298.8, 23.0],
    [-323.4, 54.8],
    [-320.6, 57.0],
    [-332.6, 72.4],
];

/// Портик на выступе крыла
fn add_wing_portico(mesh: &mut MeshBuilder, start: [f64; 2], end: [f64; 2], column_count: u32) {
    let segment_length = length2(end[0] - start[0], end[1] - start[1]);
    mesh.at((start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0, (atan2(end[1] - start[1], end[0] - start[0]) * 180.0) / PI);
    add_portico(
        mesh,
        0.0,
        segment_length - 1.2,
        column_count,
        1.2,
        10.7,
        0.62,
        PorticoStyle {
            wall: 0.4,
            projection: 1.5,
            tympanum: Some(ADMIRALTY_YELLOW),
            entablature_height: 1.9,
            roof_depth: 5.0,
            ..PorticoStyle::default()
        },
    );
    mesh.solid(0.0, 1.9, segment_length, 3.6);
}

/// Два длинных крыла с портиками
pub fn add_wings(mesh: &mut MeshBuilder) {
    let wing = FacadeSpec {
        wall_height: WING_HEIGHT,
        depth: 0.4,
        wall_color: ADMIRALTY_YELLOW,
        back: 8.0,
        roof: Some([126.0, 132.0, 132.0]),
        bay_width: 4.2,
        start_margin: 1.0,
        end_margin: 1.0,
        plinth: Some((1.2, [150.0, 142.0, 134.0])),
        floor_rows: &WING_FLOORS,
        belts: &WING_BELTS,
        ..FacadeSpec::default()
    };
    build_facade(mesh, &WEST_PATH, &wing);
    build_facade(mesh, &EAST_PATH, &wing);
    for (start, end, column_count) in [
        (WEST_PATH[4], WEST_PATH[5], 12),
        (WEST_PATH[9], WEST_PATH[10], 6),
        (WEST_PATH[13], WEST_PATH[14], 12),
        (WEST_PATH[17], WEST_PATH[18], 6),
        (EAST_PATH[2], EAST_PATH[3], 6),
        (EAST_PATH[6], EAST_PATH[7], 12),
        (EAST_PATH[10], EAST_PATH[11], 6),
        (EAST_PATH[13], EAST_PATH[14], 12),
    ] {
        add_wing_portico(mesh, start, end, column_count);
    }
}
