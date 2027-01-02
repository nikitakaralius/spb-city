//! Паспорта легковых: размеры, профили и что у каждой спереди, сзади и по бокам.

use super::cabin::{Cab, Mirror};
use super::car_body::{CarBody, CarSpec, End, SIDES, look};
use super::faces::{FrontFace, GRILLE, Grille, RearFace, door_seam};
use super::kit::{CHROME, CLADDING, Color, Finish, GLASS_SEAL, SEAM, SuperEllipsoid, UNDERBODY};

pub(super) const LIGHT_GRAY: Color = [0.62, 0.63, 0.63, 0.451];
const TAXI_YELLOW: Color = [0.86, 0.52, 0.02, 0.451];
const TURN_ORANGE: Color = [0.55, 0.24, 0.03, 0.5];
/// Высота молдинга с ручками дверей.
const BELT: f64 = 0.83;
/// Круглая фара.
pub(super) const LAMP: Finish = Finish::picture(0.93, 1.0);

pub const SEDAN: CarSpec = CarSpec {
    half_width: 0.872,
    rear_z: -2.21,
    front_z: 2.21,
    rear_overhang: 0.36,
    front_overhang: 0.47,
    axles: &[-1.25, 1.37],
    wheel_radius: 0.318,
    floor: 0.2,
    shoulder: &[[-2.2, 0.985], [-1.75, 1.01], [-1.0, 0.985], [0.0, 0.955], [0.9, 0.93], [1.4, 0.9], [1.75, 0.862], [2.2, 0.77]],
    deck_crown: 0.045,
    squareness: 2.6,
    front_top: 0.745,
    rear_top: 1.0,
    widths: &[[-2.21, 0.94], [-1.6, 0.985], [-0.6, 1.0], [0.8, 1.0], [1.5, 0.98], [2.2, 0.93]],
    front_bulge: &[[0.2, -0.1], [0.26, -0.015], [0.38, 0.0], [0.5, -0.005], [0.62, -0.03], [0.7, -0.07], [0.76, -0.13]],
    rear_bulge: &[[0.2, -0.11], [0.27, -0.015], [0.4, 0.0], [0.57, -0.012], [0.6, -0.04], [0.8, -0.05], [0.95, -0.035], [1.0, -0.06]],
    cab: Cab {
        hood_base: [1.02, 0.935],
        roof_front: [0.2, 1.43],
        roof_rear: [-0.92, 1.405],
        trunk_base: [-1.62, 1.045],
        belt_half_width: 0.8,
        roof_half_width: 0.625,
        seat_z: -0.08,
        top: 1.475,
        arc: 0.03,
        windows: &[[0.66, 0.06, -0.1, -0.1], [-0.17, -0.17, -1.21, -0.86]],
        merged_windows: &[[0.66, 0.06, -1.21, -0.86]],
        ..Cab::BASE
    },
    details: sedan_details,
    ..CarSpec::BASE
};

fn sedan_details(body: &mut CarBody) {
    body.add_front(&FrontFace {
        lamp_x: [0.36, 0.99],
        lamp_y: [0.645, 0.655],
        lens: 0.25,
        top_gap: 0.014,
        grille: Grille { half_width: 0.33, y: [0.6, 0.7], shine: 0.5, frame: CHROME },
        air_intake: [0.6, 0.24, 0.4],
        fog_light_x: [0.68, 0.86],
        fog_light_y: [0.28, 0.42],
        plate_y: 0.45,
        cladding_top: 0.235,
    });
    body.add_rear(&RearFace {
        lamp_x: [0.48, 0.99],
        lamp_y: [|x| 0.79 - 0.04 * (x - 0.5), |x| 0.955 + 0.01 * x],
        glow: 0.0,
        plate_y: 0.66,
        trunk_edge: 0.585,
        trunk_seam_x: 0.42,
        trunk_handle: [0.3, 0.79, 0.815],
        reflector_y: 0.42,
        cladding_top: 0.31,
    });
    body.add_doors(&[0.84, -0.13], Some(&door_seam(-0.86, -1.07)), &[-0.36, -1.03 + 0.03], BELT);
    body.add_antenna(-0.78);
}

pub const LARGE_SEDAN: CarSpec = CarSpec {
    half_width: 0.92,
    rear_z: -2.44,
    front_z: 2.44,
    rear_overhang: 0.4,
    front_overhang: 0.52,
    axles: &[-1.38, 1.46],
    wheel_radius: 0.338,
    shoulder: &[[-2.4, 0.99], [-1.9, 1.015], [-1.0, 0.985], [0.0, 0.955], [1.0, 0.93], [1.5, 0.9], [1.95, 0.86], [2.44, 0.76]],
    front_top: 0.735,
    rear_top: 1.005,
    widths: &[[-2.44, 0.93], [-1.7, 0.985], [-0.6, 1.0], [0.9, 1.0], [1.6, 0.98], [2.44, 0.92]],
    tyre_width: 0.23,
    cab: Cab {
        hood_base: [1.1, 0.94],
        roof_front: [0.2, 1.415],
        roof_rear: [-1.04, 1.385],
        trunk_base: [-1.86, 1.035],
        belt_half_width: 0.845,
        roof_half_width: 0.63,
        top: 1.46,
        arc: 0.035,
        has_chrome: true,
        windows: &[[0.72, 0.05, -0.12, -0.12], [-0.19, -0.19, -1.4, -0.94]],
        merged_windows: &[[0.72, 0.05, -1.4, -0.94]],
        ..SEDAN.cab
    },
    details: large_sedan_details,
    ..SEDAN
};

fn large_sedan_details(body: &mut CarBody) {
    body.add_front(&FrontFace {
        lamp_x: [0.42, 0.99],
        lamp_y: [0.63, 0.645],
        lens: 0.35,
        top_gap: 0.014,
        grille: Grille { half_width: 0.36, y: [0.45, 0.7], shine: 0.3, frame: CHROME },
        air_intake: [0.5, 0.22, 0.31],
        fog_light_x: [0.62, 0.9],
        fog_light_y: [0.24, 0.36],
        plate_y: 0.335,
        cladding_top: 0.215,
    });
    body.add_rear(&RearFace {
        lamp_x: [0.3, 0.99],
        lamp_y: [|x| 0.83 - 0.05 * (x - 0.5), |x| 0.955 + 0.008 * x],
        glow: 0.1,
        plate_y: 0.64,
        trunk_edge: 0.56,
        trunk_seam_x: 0.5,
        trunk_handle: [0.28, 0.77, 0.79],
        reflector_y: 0.4,
        cladding_top: 0.29,
    });
    body.add_doors(&[0.9, -0.15], Some(&door_seam(-0.96, -1.18)), &[-0.4, -1.1], BELT);
    body.add_antenna(-0.86);
    if !body.is_low() {
        for side in SIDES {
            body.strip(side, [-0.95, 0.95], [0.06, 0.085], CHROME, 0.006, 6);
        }
    }
}

pub const CROSSOVER: CarSpec = CarSpec {
    half_width: 0.93,
    rear_z: -2.24,
    front_z: 2.25,
    rear_overhang: 0.34,
    front_overhang: 0.46,
    axles: &[-1.3, 1.37],
    wheel_radius: 0.36,
    arch_gap: 0.055,
    floor: 0.27,
    tyre_width: 0.235,
    has_cladding: true,
    shoulder: &[[-2.2, 1.1], [-1.6, 1.125], [-0.6, 1.095], [0.5, 1.06], [1.1, 1.03], [1.6, 0.98], [2.2, 0.89]],
    deck_crown: 0.055,
    front_top: 0.875,
    rear_top: 1.1,
    squareness: 2.9,
    widths: &[[-2.24, 0.93], [-1.6, 0.985], [-0.6, 1.0], [0.8, 1.0], [1.5, 0.985], [2.25, 0.925]],
    front_bulge: &[[0.27, -0.12], [0.34, -0.03], [0.46, 0.0], [0.6, -0.005], [0.74, -0.02], [0.84, -0.06], [0.89, -0.12]],
    rear_bulge: &[[0.27, -0.13], [0.34, -0.02], [0.48, 0.0], [0.64, -0.01], [0.67, -0.045], [0.9, -0.06], [1.1, -0.07]],
    cab: Cab {
        hood_base: [1.02, 1.055],
        roof_front: [0.26, 1.645],
        roof_rear: [-1.5, 1.625],
        trunk_base: [-1.98, 1.13],
        belt_half_width: 0.86,
        roof_half_width: 0.69,
        front_pillar: [0.2, 0.12],
        rear_pillar: [0.12, 0.1],
        seat_z: -0.1,
        top: 1.68,
        arc: 0.045,
        rear_glass: [0.06, 0.9],
        rear_screen_width: 0.86,
        windows: &[[0.64, 0.1, -0.1, -0.1], [-0.18, -0.18, -1.05, -1.0], [-1.13, -1.08, -1.66, -1.4]],
        merged_windows: &[[0.64, 0.1, -1.66, -1.4]],
        ..Cab::BASE
    },
    details: crossover_details,
    ..CarSpec::BASE
};

fn crossover_details(body: &mut CarBody) {
    body.add_cladding(0.17);
    body.add_front(&FrontFace {
        lamp_x: [0.44, 0.99],
        lamp_y: [0.76, 0.775],
        lens: 0.35,
        top_gap: 0.016,
        grille: Grille { half_width: 0.41, y: [0.64, 0.8], shine: 0.1, frame: CHROME },
        air_intake: [0.6, 0.35, 0.47],
        fog_light_x: [0.7, 0.9],
        fog_light_y: [0.38, 0.54],
        plate_y: 0.51,
        cladding_top: 0.345,
    });
    body.add_rear(&RearFace {
        lamp_x: [0.52, 0.99],
        lamp_y: [|x| 0.88 - 0.05 * (x - 0.5), |x| 1.04 + 0.02 * x],
        glow: 0.0,
        plate_y: 0.76,
        trunk_edge: 0.655,
        trunk_seam_x: 0.46,
        trunk_handle: [0.3, 0.89, 0.915],
        reflector_y: 0.5,
        cladding_top: 0.44,
    });
    body.add_doors(&[0.86, -0.13], Some(&door_seam(-0.88, -1.12)), &[-0.37, -1.08], 0.84);
    body.add_roof_rails([-1.35, 0.08], 0.63, CHROME);
    if !body.is_low() {
        body.add_spoiler(0.03);
        body.add_rear_wiper();
    }
}

pub const BOXY_CROSSOVER: CarSpec = CarSpec {
    half_width: 0.91,
    rear_z: -2.16,
    front_z: 2.17,
    rear_overhang: 0.32,
    front_overhang: 0.42,
    axles: &[-1.27, 1.4],
    wheel_radius: 0.35,
    floor: 0.28,
    shoulder: &[[-2.16, 1.09], [-1.5, 1.1], [0.0, 1.06], [1.0, 1.05], [1.6, 1.02], [2.17, 0.95]],
    front_top: 0.95,
    rear_top: 1.07,
    squareness: 4.0,
    widths: &[[-2.16, 0.95], [-1.5, 0.99], [-0.5, 1.0], [0.9, 1.0], [1.6, 0.99], [2.17, 0.95]],
    front_bulge: &[[0.28, -0.1], [0.35, -0.02], [0.48, 0.0], [0.62, -0.005], [0.8, -0.012], [0.9, -0.035], [0.96, -0.08]],
    rear_bulge: &[[0.28, -0.1], [0.35, -0.02], [0.5, 0.0], [0.64, -0.008], [0.67, -0.04], [0.9, -0.05], [1.07, -0.05]],
    flare_width: 0.028,
    cab: Cab {
        hood_base: [0.98, 1.08],
        roof_front: [0.32, 1.6],
        roof_rear: [-1.62, 1.6],
        trunk_base: [-1.98, 1.12],
        belt_half_width: 0.84,
        roof_half_width: 0.7,
        front_pillar: [0.18, 0.11],
        rear_pillar: [0.1, 0.08],
        seat_z: -0.08,
        top: 1.67,
        arc: 0.04,
        rear_glass: [0.06, 0.92],
        windows: &[[0.66, 0.18, -0.1, -0.1], [-0.18, -0.18, -1.02, -1.0], [-1.12, -1.1, -1.7, -1.5]],
        merged_windows: &[[0.66, 0.18, -1.7, -1.5]],
        ..CROSSOVER.cab
    },
    details: boxy_crossover_details,
    ..CROSSOVER
};

fn boxy_crossover_details(body: &mut CarBody) {
    body.add_cladding(0.2);
    body.add_front(&FrontFace {
        lamp_x: [0.52, 0.985],
        lamp_y: [0.76, 0.78],
        lens: 0.25,
        top_gap: 0.022,
        grille: Grille { half_width: 0.49, y: [0.74, 0.89], shine: 0.5, frame: CHROME },
        air_intake: [0.7, 0.34, 0.5],
        fog_light_x: [0.76, 0.92],
        fog_light_y: [0.4, 0.56],
        plate_y: 0.57,
        cladding_top: 0.35,
    });
    body.add_rear(&RearFace {
        lamp_x: [0.72, 0.99],
        lamp_y: [|_| 0.78, |_| 1.03],
        glow: 0.3,
        plate_y: 0.79,
        trunk_edge: 0.655,
        trunk_seam_x: 0.62,
        trunk_handle: [0.32, 0.92, 0.945],
        reflector_y: 0.5,
        cladding_top: 0.44,
    });
    body.add_doors(&[0.86, -0.13], Some(&door_seam(-0.86, -1.08)), &[-0.37, -1.04], 0.84);
    body.add_roof_rails([-1.4, 0.1], 0.64, CLADDING);
    if !body.is_low() {
        body.add_spoiler(0.02);
        body.add_rear_wiper();
    }
}

pub const HATCHBACK: CarSpec = CarSpec {
    half_width: 0.852,
    rear_z: -1.98,
    front_z: 2.04,
    rear_overhang: 0.32,
    front_overhang: 0.45,
    axles: &[-1.22, 1.26],
    wheel_radius: 0.31,
    floor: 0.2,
    shoulder: &[[-1.95, 0.99], [-1.4, 1.0], [-0.4, 0.975], [0.6, 0.945], [1.2, 0.905], [1.6, 0.862], [2.04, 0.765]],
    deck_crown: 0.05,
    squareness: 2.6,
    front_top: 0.745,
    rear_top: 0.99,
    widths: &[[-1.98, 0.93], [-1.4, 0.985], [-0.5, 1.0], [0.7, 1.0], [1.35, 0.98], [2.04, 0.92]],
    front_bulge: &[[0.2, -0.1], [0.26, -0.015], [0.38, 0.0], [0.5, -0.005], [0.62, -0.03], [0.7, -0.07], [0.76, -0.13]],
    rear_bulge: &[[0.2, -0.1], [0.27, -0.015], [0.4, 0.0], [0.56, -0.01], [0.59, -0.04], [0.8, -0.05], [0.99, -0.06]],
    cab: Cab {
        hood_base: [1.04, 0.94],
        roof_front: [0.24, 1.45],
        roof_rear: [-1.3, 1.43],
        trunk_base: [-1.78, 1.015],
        belt_half_width: 0.785,
        roof_half_width: 0.62,
        rear_pillar: [0.14, 0.1],
        seat_z: -0.05,
        top: 1.5,
        arc: 0.04,
        rear_glass: [0.05, 0.92],
        rear_screen_width: 0.85,
        windows: &[[0.68, 0.1, -0.13, -0.13], [-0.2, -0.2, -1.24, -1.12]],
        merged_windows: &[[0.68, 0.1, -1.24, -1.12]],
        ..Cab::BASE
    },
    details: hatchback_details,
    ..CarSpec::BASE
};

fn hatchback_details(body: &mut CarBody) {
    body.add_front(&FrontFace {
        lamp_x: [0.38, 0.99],
        lamp_y: [0.64, 0.65],
        lens: 0.25,
        top_gap: 0.014,
        grille: Grille { half_width: 0.35, y: [0.655, 0.705], shine: 0.5, frame: GLASS_SEAL },
        air_intake: [0.6, 0.24, 0.43],
        fog_light_x: [0.69, 0.88],
        fog_light_y: [0.28, 0.44],
        plate_y: 0.47,
        cladding_top: 0.235,
    });
    body.add_rear(&RearFace {
        lamp_x: [0.66, 0.99],
        lamp_y: [|_| 0.72, |x| 0.93 + 0.02 * x],
        glow: 0.3,
        plate_y: 0.68,
        trunk_edge: 0.575,
        trunk_seam_x: 0.6,
        trunk_handle: [0.3, 0.8, 0.822],
        reflector_y: 0.41,
        cladding_top: 0.32,
    });
    body.add_doors(&[0.86, -0.165], Some(&door_seam(-0.83, -1.06)), &[-0.39, -1.02], BELT);
    body.add_antenna(-1.05);
    if !body.is_low() {
        body.add_spoiler(0.05);
        body.add_rear_wiper();
    }
}

pub const WAGON: CarSpec = CarSpec {
    half_width: 0.88,
    rear_z: -2.36,
    front_z: 2.2,
    rear_overhang: 0.36,
    axles: &[-1.3, 1.38],
    wheel_radius: 0.32,
    shoulder: &[[-2.3, 0.985], [-1.7, 1.0], [-0.8, 0.98], [0.3, 0.955], [1.0, 0.92], [1.5, 0.885], [2.2, 0.77]],
    squareness: 2.7,
    widths: &[[-2.36, 0.93], [-1.7, 0.985], [-0.5, 1.0], [0.8, 1.0], [1.5, 0.98], [2.2, 0.92]],
    cab: Cab {
        hood_base: [1.04, 0.935],
        roof_front: [0.2, 1.435],
        roof_rear: [-1.72, 1.42],
        trunk_base: [-2.16, 1.015],
        belt_half_width: 0.81,
        roof_half_width: 0.635,
        seat_z: -0.08,
        top: 1.49,
        arc: 0.045,
        rear_glass: [0.05, 0.93],
        rear_screen_width: 0.86,
        windows: &[[0.68, 0.06, -0.12, -0.12], [-0.19, -0.19, -1.06, -1.04], [-1.14, -1.12, -1.82, -1.56]],
        merged_windows: &[[0.68, 0.06, -1.82, -1.56]],
        ..HATCHBACK.cab
    },
    details: wagon_details,
    ..HATCHBACK
};

fn wagon_details(body: &mut CarBody) {
    body.add_front(&FrontFace {
        lamp_x: [0.4, 0.99],
        lamp_y: [0.64, 0.655],
        lens: 0.35,
        top_gap: 0.014,
        grille: Grille { half_width: 0.37, y: [0.57, 0.7], shine: 0.1, frame: CHROME },
        air_intake: [0.62, 0.24, 0.38],
        fog_light_x: [0.7, 0.88],
        fog_light_y: [0.27, 0.41],
        plate_y: 0.42,
        cladding_top: 0.235,
    });
    body.add_rear(&RearFace {
        lamp_x: [0.58, 0.99],
        lamp_y: [|_| 0.78, |x| 0.94 + 0.01 * x],
        glow: 0.1,
        plate_y: 0.66,
        trunk_edge: 0.57,
        trunk_seam_x: 0.54,
        trunk_handle: [0.3, 0.78, 0.8],
        reflector_y: 0.4,
        cladding_top: 0.31,
    });
    body.add_doors(&[0.86, -0.155], Some(&door_seam(-0.9, -1.12)), &[-0.38, -1.08], BELT);
    body.add_roof_rails([-1.55, 0.02], 0.575, CHROME);
    if !body.is_low() {
        body.add_spoiler(0.04);
        body.add_rear_wiper();
    }
}

pub const CARGO_VAN: CarSpec = CarSpec {
    half_width: 1.0,
    rear_z: -2.78,
    front_z: 2.74,
    rear_overhang: 0.16,
    front_overhang: 0.56,
    axles: &[-1.72, 1.78],
    wheel_radius: 0.352,
    floor: 0.32,
    tyre_width: 0.215,
    has_steel_wheels: true,
    squareness: 4.0,
    deck_crown: 0.05,
    front_top: 1.0,
    rear_top: 1.24,
    flare_width: 0.02,
    shoulder: &[[-2.7, 1.24], [0.8, 1.24], [1.4, 1.21], [1.9, 1.15], [2.7, 1.0]],
    widths: &[[-2.78, 0.985], [-1.8, 1.0], [1.2, 1.0], [2.0, 0.98], [2.74, 0.93]],
    lower: &[[0.0, 0.95], [0.06, 0.972], [0.12, 0.98], [0.22, 0.976], [0.45, 0.99], [0.6, 1.0]],
    upper: &[[0.6, 1.0], [0.8, 0.994], [0.92, 0.985], [1.0, 0.972]],
    front_bulge: &[[0.32, -0.12], [0.4, -0.02], [0.55, 0.0], [0.68, -0.01], [0.8, -0.05], [0.92, -0.1], [1.02, -0.16]],
    rear_bulge: &[[0.3, -0.05], [0.4, 0.0], [0.6, 0.0], [0.66, -0.035], [1.24, -0.04]],
    cab: Cab {
        hood_base: [1.86, 1.24],
        roof_front: [1.1, 2.16],
        roof_rear: [-2.62, 2.2],
        trunk_base: [-2.74, 1.2],
        belt_half_width: 0.965,
        roof_half_width: 0.865,
        front_pillar: [0.26, 0.17],
        rear_pillar: [0.03, 0.03],
        arc: 0.04,
        crown: 0.07,
        side_rounding: 0.06,
        bow: 0.035,
        seat_z: 0.6,
        interior: 1.0,
        is_blind: true,
        windshield_width: 0.9,
        glass_bottom: 0.07,
        glass_top: 0.7,
        windows: &[[1.42, 0.98, 0.56, 0.56]],
        window_frames: Some(&[[1.46, 1.02, 0.54, 0.54]]),
        top: 2.32,
        wipers: [[-0.7, 0.0], [-0.05, 0.75]],
        mirror: Mirror { x: Some(1.14), y: Some(1.5), scale: 2.1, z: Some(1.52), paint: Some(CLADDING) },
        ..Cab::BASE
    },
    details: cargo_van_details,
    ..CarSpec::BASE
};

pub(super) fn cargo_van_details(body: &mut CarBody) {
    body.add_front(&FrontFace {
        lamp_x: [0.56, 0.985],
        lamp_y: [0.8, 0.88],
        lens: 0.25,
        top_gap: 0.022,
        grille: Grille { half_width: 0.52, y: [0.68, 0.92], shine: 0.5, frame: CLADDING },
        air_intake: [0.62, 0.42, 0.58],
        fog_light_x: [0.74, 0.9],
        fog_light_y: [0.44, 0.56],
        plate_y: 0.5,
        cladding_top: 0.58,
    });
    for side in SIDES {
        if !body.is_low() {
            body.end_panel(End::Rear, [side * 0.9, side * 0.998], |_, _| [0.72, 1.2], look(GLASS_SEAL, 0.003, 2));
        }
        let glow = Finish::Turned { amount: 0.6, code: 0.96 };
        body.end_panel(End::Rear, [side * 0.905, side * 0.996], |_, _| [0.74, 1.18], look(glow, 0.008, 2));
    }
    body.add_van_doors();
}

pub const MINIBUS: CarSpec = CarSpec {
    cab: Cab {
        interior: 0.5,
        is_blind: false,
        windows: &[[1.42, 0.98, 0.56, 0.56], [0.44, 0.44, -0.5, -0.5], [-0.58, -0.58, -1.5, -1.5], [-1.58, -1.58, -2.5, -2.5]],
        window_frames: Some(&[[1.46, 1.02, 0.54, 0.54], [0.48, 0.48, -2.54, -2.54]]),
        rear_glass: [0.3, 0.9],
        rear_screen_width: 0.8,
        merged_windows: &[[1.42, 0.98, 0.56, 0.56], [0.48, 0.48, -2.54, -2.54]],
        ..CARGO_VAN.cab
    },
    ..CARGO_VAN
};

pub const CLASSIC: CarSpec = CarSpec {
    half_width: 0.81,
    rear_z: -2.0,
    front_z: 2.0,
    rear_overhang: 0.14,
    front_overhang: 0.14,
    squareness: 9.0,
    axles: &[-1.2, 1.22],
    wheel_radius: 0.298,
    arch_gap: 0.04,
    arch_flatten: 0.86,
    floor: 0.25,
    tyre_width: 0.17,
    flare_width: 0.004,
    has_steel_wheels: true,
    is_old: true,
    has_chrome_handles: true,
    hood_bulge: 0.01,
    shoulder: &[[-2.0, 0.905], [-1.0, 0.925], [0.6, 0.93], [1.4, 0.905], [2.0, 0.875]],
    deck_crown: 0.022,
    front_top: 0.865,
    rear_top: 0.9,
    widths: &[[-2.0, 0.955], [-1.2, 1.0], [1.2, 1.0], [2.0, 0.96]],
    lower: &[[0.0, 0.93], [0.08, 0.965], [0.2, 0.985], [0.45, 0.998], [0.74, 1.0]],
    upper: &[[0.74, 1.0], [0.78, 0.985], [0.9, 0.975], [0.97, 0.965], [1.0, 0.945]],
    front_bulge: &[[0.25, -0.06], [0.4, -0.01], [0.6, 0.0], [0.875, -0.02]],
    rear_bulge: &[[0.25, -0.06], [0.4, -0.01], [0.6, 0.0], [0.9, -0.03]],
    cab: Cab {
        hood_base: [0.86, 0.925],
        roof_front: [0.3, 1.405],
        roof_rear: [-0.92, 1.4],
        trunk_base: [-1.36, 0.935],
        belt_half_width: 0.745,
        roof_half_width: 0.635,
        front_pillar: [0.08, 0.06],
        rear_pillar: [0.06, 0.05],
        seat_z: -0.12,
        has_chrome: true,
        top: 1.44,
        crown: 0.03,
        arc: 0.012,
        windshield_width: 0.93,
        rear_screen_width: 0.9,
        side_rounding: 0.02,
        bow: 0.008,
        glass_bottom: 0.1,
        glass_top: 0.9,
        windows: &[[0.68, 0.22, -0.16, -0.16], [-0.22, -0.22, -1.12, -0.88]],
        merged_windows: &[[0.68, 0.22, -1.12, -0.88]],
        wipers: [[-0.5, 0.02], [0.05, 0.55]],
        mirror: Mirror { paint: Some(UNDERBODY), scale: 0.8, ..Mirror::BASE },
        ..Cab::BASE
    },
    details: classic_details,
    ..CarSpec::BASE
};

fn classic_details(body: &mut CarBody) {
    let is_low = body.is_low();
    let half_width = body.shape.end_share(0.95);
    body.end_panel(End::Front, [-half_width, half_width], |_, _| [0.56, 0.81], look(Finish::picture(GRILLE, 0.3), 0.006, 2));
    if !is_low {
        for y in [0.55, 0.81] {
            body.end_panel(End::Front, [-half_width, half_width], |_, _| [y - 0.008, y + 0.008], look(CHROME, 0.014, 1));
        }
        let (inner, outer) = (body.shape.end_share(0.9), body.shape.end_share(0.975));
        for side in SIDES {
            body.end_panel(End::Front, [side * inner, side * outer], |_, _| [0.46, 0.52], look(TURN_ORANGE, 0.012, 2));
        }
    }
    let (inner, outer) = (body.shape.end_share(0.6), body.shape.end_share(0.97));
    for side in SIDES {
        for x in [0.8, 0.53] {
            if !is_low {
                body.disc(End::Front, [side * x, 0.685], 0.108, CHROME, 0.022);
            }
            body.disc(End::Front, [side * x, 0.685], 0.096, LAMP, 0.026);
        }
        body.end_panel(End::Rear, [side * inner, side * outer], |_, _| [0.61, 0.8], look(Finish::picture(0.96, 0.0), 0.012, 2));
    }
    body.add_metal_bumpers(CHROME);
    body.plate(End::Front, 0.27);
    body.plate(End::Rear, 0.64);
    body.add_doors(&[0.76, -0.19], Some(&door_seam(-0.84, -1.0)), &[-0.38, -0.92], 0.86);
    if !is_low {
        for side in SIDES {
            body.strip(side, [-1.85, 1.85], [0.6, 0.625], CHROME, 0.008, 12);
        }
        body.add_old_seams();
    }
}

pub const OLD_LARGE_SEDAN: CarSpec = CarSpec {
    half_width: 0.9,
    rear_z: -2.33,
    front_z: 2.33,
    rear_overhang: 0.2,
    front_overhang: 0.22,
    squareness: 6.0,
    axles: &[-1.36, 1.44],
    wheel_radius: 0.33,
    arch_gap: 0.05,
    arch_flatten: 0.95,
    floor: 0.26,
    tyre_width: 0.19,
    flare_width: 0.006,
    shoulder: &[[-2.3, 0.93], [-1.5, 0.97], [0.0, 0.965], [1.0, 0.955], [1.8, 0.93], [2.33, 0.87]],
    deck_crown: 0.045,
    front_top: 0.86,
    widths: &[[-2.33, 0.94], [-1.5, 0.99], [0.0, 1.0], [1.3, 1.0], [2.33, 0.95]],
    front_bulge: &[[0.26, -0.08], [0.42, -0.02], [0.62, 0.0], [0.8, -0.015], [0.87, -0.05]],
    rear_bulge: &[[0.26, -0.08], [0.42, -0.02], [0.62, 0.0], [0.9, -0.05]],
    cab: Cab {
        hood_base: [0.98, 0.96],
        roof_front: [0.34, 1.445],
        roof_rear: [-1.06, 1.44],
        trunk_base: [-1.62, 0.965],
        belt_half_width: 0.815,
        roof_half_width: 0.67,
        front_pillar: [0.14, 0.1],
        rear_pillar: [0.12, 0.09],
        top: 1.5,
        crown: 0.05,
        arc: 0.025,
        side_rounding: 0.03,
        windows: &[[0.72, 0.2, -0.17, -0.17], [-0.23, -0.23, -1.2, -0.94]],
        merged_windows: &[[0.72, 0.2, -1.2, -0.94]],
        ..CLASSIC.cab
    },
    details: old_large_sedan_details,
    ..CLASSIC
};

fn old_large_sedan_details(body: &mut CarBody) {
    let is_low = body.is_low();
    let half_width = body.shape.end_share(0.72);
    if !is_low {
        body.end_panel(End::Front, [-half_width - 0.015, half_width + 0.015], |_, _| [0.5, 0.78], look(CHROME, 0.008, 2));
    }
    body.end_panel(End::Front, [-half_width, half_width], |_, _| [0.515, 0.765], look(Finish::picture(GRILLE, 0.3), 0.013, 2));
    let (inner, outer) = (body.shape.end_share(0.78), body.shape.end_share(0.95));
    for side in SIDES {
        if !is_low {
            body.disc(End::Front, [side * 0.84, 0.69], 0.125, CHROME, 0.02);
        }
        body.disc(End::Front, [side * 0.84, 0.69], 0.105, LAMP, 0.026);
        body.end_panel(End::Rear, [side * inner, side * outer], |_, _| [0.58, 0.84], look(Finish::picture(0.96, 0.3), 0.012, 2));
    }
    body.add_metal_bumpers(CHROME);
    body.plate(End::Front, 0.26);
    body.plate(End::Rear, 0.64);
    body.add_doors(&[0.86, -0.2], Some(&door_seam(-0.96, -1.12)), &[-0.4, -1.04], 0.86);
    if !is_low {
        for side in SIDES {
            body.strip(side, [-2.1, 2.1], [0.72, 0.742], CHROME, 0.008, 14);
            body.strip(side, [-0.95, 1.0], [0.02, 0.05], CHROME, 0.008, 4);
        }
        body.add_old_seams();
    }
}

pub const OLD_OFFROADER: CarSpec = CarSpec {
    half_width: 0.84,
    rear_z: -1.84,
    front_z: 1.86,
    front_overhang: 0.2,
    squareness: 7.0,
    axles: &[-1.06, 1.14],
    wheel_radius: 0.345,
    arch_gap: 0.065,
    arch_flatten: 1.0,
    floor: 0.36,
    tyre_width: 0.18,
    flare_width: 0.02,
    has_chrome_handles: false,
    shoulder: &[[-1.84, 1.03], [-1.0, 1.05], [0.6, 1.045], [1.3, 1.02], [1.86, 0.98]],
    deck_crown: 0.03,
    front_top: 0.97,
    rear_top: 1.02,
    widths: &[[-1.84, 0.96], [-1.0, 1.0], [1.0, 1.0], [1.86, 0.96]],
    front_bulge: &[[0.36, -0.05], [0.5, 0.0], [0.7, 0.0], [0.9, -0.02], [0.98, -0.05]],
    rear_bulge: &[[0.36, -0.04], [0.5, 0.0], [0.8, -0.005], [1.02, -0.03]],
    cab: Cab {
        hood_base: [0.8, 1.05],
        roof_front: [0.32, 1.57],
        roof_rear: [-1.4, 1.57],
        trunk_base: [-1.68, 1.05],
        belt_half_width: 0.775,
        roof_half_width: 0.665,
        front_pillar: [0.08, 0.06],
        rear_pillar: [0.05, 0.04],
        seat_z: -0.14,
        top: 1.61,
        crown: 0.035,
        arc: 0.02,
        windshield_width: 0.92,
        rear_screen_width: 0.86,
        rear_glass: [0.08, 0.9],
        side_rounding: 0.025,
        bow: 0.01,
        glass_bottom: 0.1,
        glass_top: 0.86,
        windows: &[[0.62, 0.22, -0.42, -0.42], [-0.52, -0.52, -1.44, -1.3]],
        merged_windows: &[[0.62, 0.22, -1.44, -1.3]],
        wipers: [[-0.5, 0.02], [0.05, 0.55]],
        mirror: Mirror { paint: Some(UNDERBODY), scale: 1.0, ..Mirror::BASE },
        ..Cab::BASE
    },
    details: old_offroader_details,
    ..CLASSIC
};

fn old_offroader_details(body: &mut CarBody) {
    let is_low = body.is_low();
    let half_width = body.shape.end_share(0.93);
    body.end_panel(End::Front, [-half_width, half_width], |_, _| [0.66, 0.88], look(Finish::picture(GRILLE, 0.1), 0.008, 3));
    let turn_signal = [body.shape.end_share(0.72), body.shape.end_share(0.95)];
    let lamp = [body.shape.end_share(0.76), body.shape.end_share(0.94)];
    for side in SIDES {
        if !is_low {
            body.disc(End::Front, [side * 0.74, 0.77], 0.115, CLADDING, 0.018);
        }
        body.disc(End::Front, [side * 0.74, 0.77], 0.1, LAMP, 0.024);
        if !is_low {
            body.end_panel(End::Front, turn_signal.map(|x| side * x), |_, _| [0.905, 0.95], look(TURN_ORANGE, 0.01, 2));
        }
        body.end_panel(End::Rear, lamp.map(|x| side * x), |_, _| [0.66, 0.86], look(Finish::picture(0.96, 0.3), 0.012, 2));
    }
    body.add_metal_bumpers(CLADDING);
    body.plate(End::Front, 0.5);
    body.plate(End::Rear, 0.7);
    body.add_doors(&[0.74, -0.47], None, &[-0.36], 0.86);
    if !is_low {
        for side in SIDES {
            body.strip(side, [-1.7, 1.7], [0.42, 0.48], CLADDING, 0.008, 10);
        }
        body.add_rear_wiper();
        body.end_panel(End::Rear, [-0.8, 0.8], |_, _| [0.62, 0.627], look(SEAM, 0.004, 1));
    }
}

pub const TAXI: CarSpec = CarSpec { paint: TAXI_YELLOW, details: taxi_details, ..SEDAN };

fn taxi_details(body: &mut CarBody) {
    const SIGN: Color = [1.0, 0.82, 0.3, 0.7];
    sedan_details(body);
    let roof_y = body.cabin.roof_y(-0.3);
    if body.is_low() {
        body.model.block([0.0, roof_y, -0.3], [0.46, 0.14, 0.14], SIGN);
    } else {
        body.model.super_ellipsoid(SuperEllipsoid {
            center: [0.0, roof_y + 0.075, -0.3],
            radii: [0.24, 0.07, 0.075],
            color: SIGN,
            segments: [10, 5],
            exponent: 0.45,
            shear: 0.0,
        });
        body.model.block([0.0, roof_y - 0.005, -0.3], [0.52, 0.02, 0.18], UNDERBODY);
    }
    for side in SIDES {
        body.strip(side, [-0.98, 0.9], [0.45, 0.57], Finish::picture(0.59, 0.0), 0.005, body.detail().pick(8, 5, 1));
    }
}

pub const CAR_SHARING: CarSpec = CarSpec { paint: LIGHT_GRAY, details: car_sharing_details, ..HATCHBACK };

fn car_sharing_details(body: &mut CarBody) {
    const LIVERY: Color = [0.02, 0.42, 0.3, 0.451];
    hatchback_details(body);
    for side in SIDES {
        body.strip(side, [-0.78, 0.84], [0.1, 0.4], LIVERY, 0.004, body.detail().pick(8, 4, 1));
        if !body.is_low() {
            body.strip(side, [-0.78, -0.2], [0.4, 0.64], LIVERY, 0.004, 3);
        }
    }
}
