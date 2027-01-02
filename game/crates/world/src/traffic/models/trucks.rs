//! Грузовики: одна кабина и разный кузов.

use std::f64::consts::PI;

use shared::js::{cos, pow, sin};

use super::cabin::{Cab, Mirror};
use super::car_body::{CarBody, CarSpec, End, SIDES, look};
use super::car_specs::LIGHT_GRAY;
use super::faces::GRILLE;
use super::kit::{CHROME, CLADDING, Color, DARK_TRIM, Finish, GLASS_SEAL, SEAM, Sheet, UNDERBODY, WheelPair, steps};

const TRUCK: CarSpec = CarSpec {
    half_width: 1.06,
    rear_z: 0.92,
    front_z: 3.0,
    rear_overhang: 0.1,
    front_overhang: 0.34,
    squareness: 5.0,
    axles: &[1.95],
    wheel_radius: 0.45,
    arch_gap: 0.08,
    has_steel_wheels: true,
    floor: 0.52,
    wheel_x: Some(1.05),
    tyre_width: 0.26,
    shoulder: &[[0.9, 1.42], [2.4, 1.41], [3.0, 1.36]],
    deck_crown: 0.02,
    hood_bulge: 0.0,
    front_top: 1.33,
    rear_top: 1.42,
    widths: &[[0.9, 1.0], [2.4, 1.0], [3.0, 0.97]],
    paint: LIGHT_GRAY,
    flare_width: 0.02,
    lower: &[[0.0, 0.96], [0.1, 0.985], [0.4, 1.0], [0.6, 1.0]],
    upper: &[[0.6, 1.0], [0.85, 0.992], [0.95, 0.985], [1.0, 0.965]],
    front_bulge: &[[0.52, -0.05], [0.6, -0.01], [0.75, 0.0], [0.95, -0.005], [1.0, -0.03], [1.36, -0.06]],
    rear_bulge: &[[0.5, 0.0], [1.42, 0.0]],
    cab: Cab {
        hood_base: [2.9, 1.4],
        roof_front: [2.56, 2.32],
        roof_rear: [1.1, 2.36],
        trunk_base: [1.0, 1.42],
        belt_half_width: 1.02,
        roof_half_width: 0.95,
        front_pillar: [0.18, 0.13],
        rear_pillar: [0.02, 0.02],
        seat_z: 1.7,
        interior: 1.0,
        is_blind: true,
        windshield_width: 0.92,
        glass_bottom: 0.06,
        glass_top: 0.76,
        windows: &[[2.5, 2.4, 1.5, 1.5]],
        window_frames: Some(&[[2.55, 2.44, 1.46, 1.46]]),
        top: 2.46,
        crown: 0.06,
        side_rounding: 0.06,
        bow: 0.03,
        wipers: [[-0.65, 0.0], [0.0, 0.65]],
        mirror: Mirror { x: Some(1.2), y: Some(1.85), scale: 2.8, z: Some(2.68), paint: Some(UNDERBODY) },
        ..Cab::BASE
    },
    ..CarSpec::BASE
};

pub const BOX_TRUCK: CarSpec = CarSpec { details: box_truck_details, ..TRUCK };

/// Оранжевая уборочная машина с цистерной и отвалом.
pub const UTILITY_TRUCK: CarSpec = CarSpec { paint: [0.78, 0.24, 0.02, 0.451], details: utility_truck_details, ..TRUCK };

const REAR_AXLE_Z: f64 = -2.05;

fn add_truck_parts(body: &mut CarBody) {
    let is_low = body.is_low();
    let frame = [body.shape.end_share(0.56), body.shape.end_share(0.975)];
    let lamp = [body.shape.end_share(0.58), body.shape.end_share(0.965)];
    for side in SIDES {
        if !is_low {
            body.end_panel(End::Front, frame.map(|x| side * x), |_, _| [0.7, 0.92], look(GLASS_SEAL, 0.006, 3));
        }
        body.end_panel(End::Front, lamp.map(|x| side * x), |_, _| [0.715, 0.905], look(Finish::picture(0.93, 0.25), 0.012, 3));
    }
    let half_width = body.shape.end_share(0.8);
    body.end_panel(End::Front, [-half_width, half_width], |_, _| [1.05, 1.25], look(Finish::picture(GRILLE, 0.5), 0.012, 4));
    body.plate(End::Front, 0.6);
    body.end_panel(End::Front, [-0.95, 0.95], |_, _| [0.52, 0.67], look(CLADDING, 0.012, 2));
    if !is_low {
        body.end_panel(End::Front, [-0.96, 0.96], |_, _| [0.985, 0.995], look(SEAM, 0.004, 1));
        body.end_panel(
            End::Front,
            [-0.96, 0.96],
            |shape, x| [shape.end_top(End::Front, x) - 0.02, shape.end_top(End::Front, x) - 0.008],
            look(SEAM, 0.004, 1),
        );
    }
    body.model.block([0.0, 0.52, -0.75], [0.9, 0.2, 5.2], UNDERBODY);
    body.model.wheels(WheelPair { x: 1.05, radius: 0.45, z: REAR_AXLE_Z, tyre_width: 0.5, is_steel: true }, body.shape.detail);
    for side in SIDES {
        if !is_low {
            let guard = Sheet {
                us: &steps(-0.2, PI + 0.2, 8),
                vs: &[0.62, 1.08],
                finish: UNDERBODY.into(),
                center: [0.0, 0.45, REAR_AXLE_Z],
                inflate: 0.0,
            };
            body.model.sheet(guard, |angle, x| [side * x, 0.45 + sin(angle) * 0.54, REAR_AXLE_Z + cos(angle) * 0.56]);
            for z in [2.5, 1.44] {
                body.plain_seam(side, z);
                body.cabin_seam(side, [z - 0.004, z + 0.004], 0.86, SEAM, [0.0, 1.6, 0.0], 0.004);
            }
            body.strip(side, [1.5, 1.68], [0.82, 0.87], UNDERBODY, 0.02, 1);
            body.model.block([side * 0.98, 0.56, 1.36], [0.16, 0.07, 0.34], CLADDING);
        }
        let lamp = [[0.62, 0.62], [1.0, 0.62], [1.0, 0.78], [0.62, 0.78]].map(|[x, y]| [side * x, y, -3.4]);
        body.model.quad(lamp, [0.0, 0.0, -1.0], Finish::picture(0.96, 0.0));
    }
}

/// Грузовик с будкой.
fn box_truck_details(body: &mut CarBody) {
    const BOX: Color = [0.66, 0.67, 0.67, 0.451];
    const FRAME: Color = [0.4, 0.41, 0.42, 0.5];
    add_truck_parts(body);
    let is_low = body.is_low();
    let model = &mut body.model;
    model.block([0.0, 0.86, -1.25], [2.2, 2.05, 4.1], BOX);
    if !is_low {
        for y in [0.86, 2.86] {
            model.block([0.0, y, -1.25], [2.23, 0.05, 4.13], FRAME);
        }
        for x in [1.105, -1.105] {
            for z in [-3.28, 0.78] {
                model.block([x, 0.86, z], [0.03, 2.05, 0.05], FRAME);
            }
        }
        model.block([0.0, 0.9, -3.31], [0.02, 1.95, 0.02], UNDERBODY);
        for side in SIDES {
            model.block([side * 0.2, 1.1, -3.32], [0.03, 1.5, 0.03], CHROME);
            model.block([side * 1.0, 0.55, -0.9], [0.05, 0.26, 1.6], CLADDING);
            model.block([side * 0.95, 0.5, -3.38], [0.24, 0.08, 0.05], CLADDING);
        }
    }
    model.tapered_block([0.0, 2.52, 1.7], [1.7, 0.36, 0.05], BOX, [0.9, 1.0]);
    for side in SIDES {
        let stripe = [[-2.6, 1.3], [-0.4, 1.3], [-0.1, 2.5], [-2.3, 2.5]].map(|[z, y]| [side * 1.106, y, z]);
        model.quad(stripe, [side, 0.0, 0.0], [0.02, 0.2, 0.42, 0.451]);
    }
}

fn utility_truck_details(body: &mut CarBody) {
    add_truck_parts(body);
    add_tank(body);
    add_plough(body);
}

fn add_tank(body: &mut CarBody) {
    const TANK: Color = [0.72, 0.3, 0.03, 0.451];
    let is_low = body.is_low();
    let around = steps(0.0, 2.0 * PI, body.detail().pick(20, 14, 8));
    let model = &mut body.model;
    model.sheet(tank_sheet(&around, &[-3.1, 0.6], TANK), |angle, z| [cos(angle) * 0.98, 1.72 + sin(angle) * 0.72, z]);
    for side in SIDES {
        let rows: &[f64] = if is_low { &[0.0, 1.0] } else { &[0.0, 0.4, 0.75, 0.95, 1.0] };
        model.sheet(tank_sheet(&around, rows, TANK), |angle, t| {
            let shrink = cos((t * PI) / 2.0);
            let base = if side > 0.0 { 0.6 } else { -3.1 };
            [cos(angle) * 0.98 * shrink, 1.72 + sin(angle) * 0.72 * shrink, base + side * 0.22 * sin((t * PI) / 2.0)]
        });
    }
    model.block([0.0, 0.62, -1.3], [1.5, 0.42, 4.2], UNDERBODY);
    model.block([0.0, 0.56, -3.36], [2.05, 0.3, 0.08], DARK_TRIM);
    for side in SIDES {
        model.block([side * 0.98, 0.72, -0.35], [0.16, 0.5, 1.3], DARK_TRIM);
        if !is_low {
            model.block([side * 0.42, 1.05, -3.42], [0.03, 1.35, 0.03], CHROME);
        }
    }
    if !is_low {
        for i in 0..5 {
            model.block([0.0, 1.1 + f64::from(i) * 0.28, -3.42], [0.84, 0.03, 0.03], CHROME);
        }
    }
    model.block([0.0, 2.4, -1.2], [0.7, 0.08, 1.6], DARK_TRIM);
    model.block([0.0, 2.46, 1.7], [0.9, 0.05, 0.2], UNDERBODY);
    for side in SIDES {
        model.tapered_block([side * 0.32, 2.5, 1.7], [0.24, 0.13, 0.18], [1.0, 0.42, 0.02, 0.8], [0.8, 0.9]);
    }
    if !is_low {
        for z in [-2.6, -1.2, 0.1] {
            model.sheet(tank_sheet(&around, &[z, z + 0.05], DARK_TRIM), |angle, z| [cos(angle) * 0.995, 1.72 + sin(angle) * 0.735, z]);
        }
    }
}

fn tank_sheet<'a>(us: &'a [f64], vs: &'a [f64], color: Color) -> Sheet<'a> {
    Sheet { us, vs, finish: color.into(), center: [0.0, 1.72, -1.2], inflate: 0.0 }
}

fn add_plough(body: &mut CarBody) {
    const STEEL: Color = [0.06, 0.06, 0.065, 0.57];
    const MOUNT: Color = [0.05, 0.05, 0.055, 0.575];
    let rows = if body.is_low() { vec![0.0, 1.0] } else { steps(0.0, 1.0, 5) };
    let model = &mut body.model;
    let sheet = |vs, color: Color, inflate| Sheet { us: &[-1.35, 1.35], vs, finish: color.into(), center: [0.0, 0.5, 2.0], inflate };
    model.sheet(sheet(&rows, [0.8, 0.3, 0.02, 0.57], 0.02), |x, t| [x, 0.06 + t * 0.85, 3.45 + 0.22 * pow(2.0 * t - 1.0, 2.0) + x * 0.18]);
    model.sheet(sheet(&[0.0, 0.12], [0.05, 0.05, 0.055, 0.57], 0.05), |x, t| [x, 0.03 + t * 0.85, 3.64 + x * 0.18]);
    for side in SIDES {
        model.block([side * 0.4, 0.42, 3.14], [0.09, 0.1, 0.5], STEEL);
    }
    model.cylinder([0.0, 0.0, 0.0], &[[0.001, 0.0], [0.001, 0.001]], UNDERBODY, 3);
    model.block([0.0, 0.42, 3.12], [1.9, 0.09, 0.09], [0.06, 0.06, 0.065, 0.575]);
    for side in SIDES {
        model.block([side * 0.88, 0.36, 3.15], [0.1, 0.07, 0.13], MOUNT);
        model.block([side * 0.4, 0.42, 3.02], [0.07, 0.08, 0.2], MOUNT);
    }
}
