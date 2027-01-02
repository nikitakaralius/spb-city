//! Полиция, скорая и надписи на них.

use shared::geometry::PropMesh;
use shared::math::length2;

use super::cabin::{Cab, Mirror, Screen};
use super::car_body::{CarBody, CarSpec, End, SIDES, build_car_body, look};
use super::car_specs::{CARGO_VAN, CROSSOVER, LAMP, LIGHT_GRAY, SEDAN, cargo_van_details};
use super::kit::{Color, Detail, Finish, Model, Point, Sheet, UNDERBODY};

const POLICE_PAINT: Color = [0.6, 0.61, 0.62, 0.451];
const POLICE_BLUE: Color = [0.012, 0.075, 0.36, 0.451];
const LAMP_HOUSING: Color = [0.3, 0.31, 0.32, 0.5];
const BEACON_BLUE: Color = [0.03, 0.16, 1.0, 0.8];
const BEACON_RED: Color = [1.0, 0.03, 0.02, 0.8];
const AMBULANCE_RED: Color = [0.55, 0.012, 0.015, 0.451];

/// Штрихи буквы: отрезки в долях её ширины и высоты.
fn strokes(letter: char) -> &'static [[f64; 4]] {
    match letter {
        'П' => &[[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 1.0, 1.0]],
        'О' => &[[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 1.0, 1.0], [0.0, 0.0, 1.0, 0.0]],
        'Л' => &[[0.1, 0.0, 0.35, 1.0], [1.0, 0.0, 1.0, 1.0], [0.3, 1.0, 1.0, 1.0]],
        'И' => &[[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 1.0, 1.0], [0.0, 0.1, 1.0, 0.9]],
        'Ц' => &[[0.0, 0.15, 0.0, 1.0], [0.85, 0.15, 0.85, 1.0], [0.0, 0.15, 1.05, 0.15], [1.05, 0.15, 1.05, -0.1]],
        'С' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 1.0, 1.0], [0.0, 0.0, 1.0, 0.0]],
        'К' => &[[0.0, 0.0, 0.0, 1.0], [0.05, 0.5, 1.0, 1.0], [0.05, 0.5, 1.0, 0.0]],
        'Р' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 1.0, 1.0], [1.0, 0.5, 1.0, 1.0], [0.0, 0.5, 1.0, 0.5]],
        'А' => &[[0.0, 0.0, 0.45, 1.0], [1.0, 0.0, 0.55, 1.0], [0.2, 0.35, 0.8, 0.35]],
        'М' => &[[0.0, 0.0, 0.0, 1.0], [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.5, 0.45], [1.0, 1.0, 0.5, 0.45]],
        'Щ' => {
            &[[0.0, 0.12, 0.0, 1.0], [0.45, 0.12, 0.45, 1.0], [0.9, 0.12, 0.9, 1.0], [0.0, 0.12, 1.05, 0.12], [1.05, 0.12, 1.05, -0.12]]
        }
        'Ь' => &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.5, 1.0, 0.5], [1.0, 0.0, 1.0, 0.5]],
        'Я' => &[[1.0, 0.0, 1.0, 1.0], [0.1, 1.0, 1.0, 1.0], [0.1, 0.5, 1.0, 0.5], [0.1, 0.5, 0.1, 1.0], [0.5, 0.5, 0.0, 0.0]],
        _ => &[],
    }
}

/// Надпись на кузове: где начинается, размер буквы, куда смотрит, на сколько частей делить длинные штрихи.
struct Lettering {
    text: &'static str,
    start: [f64; 2],
    letter: [f64; 2],
    normal: Point,
    color: Color,
    pieces: u32,
}

fn add_lettering(model: &mut Model, lettering: Lettering, surface: impl Fn(f64, f64) -> Point) {
    let Lettering { text, start, letter: [width, height], normal, color, pieces } = lettering;
    let half_thickness = height * 0.11;
    for (index, letter) in text.chars().enumerate() {
        let left = start[0] + index as f64 * width * 1.42;
        for &[ax, ay, bx, by] in strokes(letter) {
            let (x0, y0) = (left + ax * width, start[1] + ay * height);
            let (x1, y1) = (left + bx * width, start[1] + by * height);
            let span = length2(x1 - x0, y1 - y0);
            let ex = ((x1 - x0) / span) * half_thickness;
            let ey = ((y1 - y0) / span) * half_thickness;
            let (sx, sy, tx, ty) = (x0 - ex, y0 - ey, x1 + ex, y1 + ey);
            let pieces = if (ty - sy).abs() > height * 0.4 { pieces } else { 1 };
            let at = |t: f64| [sx + (tx - sx) * t, sy + (ty - sy) * t];
            for i in 0..pieces {
                let [px, py] = at(f64::from(i) / f64::from(pieces));
                let [qx, qy] = at(f64::from(i + 1) / f64::from(pieces));
                let corners = [[px + ey, py - ex], [qx + ey, qy - ex], [qx - ey, qy + ex], [px - ey, py + ex]];
                model.quad(corners.map(|[x, y]| surface(x, y)), normal, color);
            }
        }
    }
}

fn add_light_bar(model: &mut Model, y: f64, z: f64, width: f64, second: Color) {
    model.block([0.0, y, z], [width + 0.06, 0.045, 0.26], UNDERBODY);
    model.tapered_block([width * 0.27, y + 0.045, z], [width * 0.44, 0.11, 0.21], BEACON_BLUE, [0.8, 0.96]);
    model.tapered_block([-width * 0.27, y + 0.045, z], [width * 0.44, 0.11, 0.21], second, [0.8, 0.96]);
    model.block([0.0, y + 0.045, z], [width * 0.09, 0.08, 0.16], LAMP_HOUSING);
}

/// Какая легковая у патруля.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Patrol {
    Sedan,
    Crossover,
}

pub fn build_patrol_car(patrol: Patrol, detail: Detail) -> PropMesh {
    let (spec, stripe_bottom, bar_z, hood_z) = match patrol {
        Patrol::Sedan => (SEDAN, 0.3, -0.3, 1.4),
        Patrol::Crossover => (CROSSOVER, 0.38, -0.35, 1.35),
    };
    const STRIPE_TOP: f64 = 0.72;
    let mut body = build_car_body(CarSpec { paint: POLICE_PAINT, ..spec }, detail);
    for side in SIDES {
        body.strip(side, [-1.75, 1.5], [stripe_bottom, STRIPE_TOP], POLICE_BLUE, 0.012, 8);
    }
    let bar_y = body.cabin.roof_y(bar_z) - 0.015;
    add_light_bar(&mut body.model, bar_y, bar_z, 1.08, BEACON_RED);
    if detail.is_low() {
        return body.model.mesh;
    }
    let CarBody { model, shape, .. } = &mut body;
    let (low, high) = (shape.side(0.0, stripe_bottom)[1], shape.side(0.0, STRIPE_TOP)[1]);
    for side in SIDES {
        let lettering = Lettering {
            text: "ПОЛИЦИЯ",
            start: [-0.72, low + 0.05],
            letter: [0.145, high - low - 0.1],
            normal: [side, 0.0, 0.0],
            color: POLICE_PAINT,
            pieces: detail.pick(5, 3, 1),
        };
        add_lettering(model, lettering, |u, y| {
            let t = ((y - low) / (high - low)) * (STRIPE_TOP - stripe_bottom) + stripe_bottom;
            [side * (shape.side(-side * u + 0.02, t)[0] + 0.02), y, -side * u + 0.02]
        });
    }
    let hood =
        Lettering {
            text: "ПОЛИЦИЯ", start: [-0.5, 0.0], letter: [0.105, 0.2], normal: [0.0, 1.0, 0.1], color: POLICE_BLUE, pieces: 1
        };
    add_lettering(model, hood, |x, z| [x, shape.top(hood_z + z, x)[1] + 0.02, hood_z + z]);
    body.model.mesh
}

const POLICE_VAN: CarSpec = CarSpec {
    half_width: 0.97,
    rear_z: -2.18,
    front_z: 2.14,
    rear_overhang: 0.12,
    front_overhang: 0.2,
    squareness: 5.0,
    axles: &[-1.12, 1.18],
    wheel_radius: 0.375,
    arch_gap: 0.06,
    arch_flatten: 0.92,
    floor: 0.4,
    wheel_x: Some(0.9),
    tyre_width: 0.2,
    flare_width: 0.012,
    has_steel_wheels: true,
    is_old: true,
    deck_crown: 0.02,
    hood_bulge: 0.0,
    front_top: 1.17,
    rear_top: 1.2,
    shoulder: &[[-2.18, 1.2], [1.5, 1.2], [2.14, 1.19]],
    widths: &[[-2.18, 0.97], [-1.9, 1.0], [1.5, 1.0], [2.14, 0.95]],
    paint: POLICE_PAINT,
    lower: &[[0.0, 0.93], [0.1, 0.97], [0.25, 0.985], [0.6, 1.0]],
    upper: &[[0.6, 1.0], [0.9, 1.0], [1.0, 0.985]],
    front_bulge: &[[0.4, -0.05], [0.5, 0.0], [0.85, -0.005], [1.17, -0.05]],
    rear_bulge: &[[0.4, -0.04], [0.5, 0.0], [1.2, -0.02]],
    cab: Cab {
        hood_base: [2.02, 1.2],
        roof_front: [1.8, 1.9],
        roof_rear: [-2.02, 1.93],
        trunk_base: [-2.1, 1.2],
        belt_half_width: 0.955,
        roof_half_width: 0.8,
        front_pillar: [0.12, 0.1],
        rear_pillar: [0.04, 0.04],
        seat_z: 0.95,
        interior: 0.5,
        top: 2.1,
        crown: 0.075,
        arc: 0.02,
        side_rounding: 0.07,
        bow: 0.03,
        windshield_width: 0.84,
        rear_screen_width: 0.7,
        rear_glass: [0.12, 0.72],
        glass_bottom: 0.12,
        glass_top: 0.72,
        windows: &[[1.62, 1.5, 1.02, 1.02], [0.6, 0.6, 0.04, 0.04], [-0.12, -0.12, -0.76, -0.76], [-1.05, -1.05, -1.9, -1.9]],
        window_frames: Some(&[]),
        merged_windows: &[[1.62, 1.5, 1.02, 1.02], [0.6, 0.6, -0.76, -0.76], [-1.05, -1.05, -1.9, -1.9]],
        wipers: [[-0.6, -0.12], [0.1, 0.6]],
        mirror: Mirror { paint: Some(UNDERBODY), x: Some(1.1), y: Some(1.42), scale: 1.5, z: Some(1.72) },
        ..Cab::BASE
    },
    details: police_van_details,
    ..CarSpec::BASE
};

pub fn build_police_van(detail: Detail) -> PropMesh {
    super::car_body::build_car(POLICE_VAN, detail)
}

fn police_van_details(body: &mut CarBody) {
    let detail = body.detail();
    let lamp = [body.shape.end_share(0.78), body.shape.end_share(0.92)];
    for side in SIDES {
        body.strip(side, [-2.02, 1.9], [0.6, 0.86], POLICE_BLUE, 0.008, detail.pick(12, 8, 2));
        if !detail.is_low() {
            body.disc(End::Front, [side * 0.62, 0.84], 0.135, LAMP_HOUSING, 0.014);
        }
        body.disc(End::Front, [side * 0.62, 0.84], 0.115, LAMP, 0.022);
        if !detail.is_low() {
            body.disc(End::Front, [side * 0.62, 0.63], 0.045, [0.55, 0.24, 0.03, 0.5], 0.014);
        }
        body.end_panel(End::Rear, lamp.map(|x| side * x), |_, _| [0.7, 0.96], look(Finish::picture(0.96, 0.3), 0.012, 2));
    }
    body.plate(End::Rear, 0.6);
    body.plate(End::Front, 0.52);
    let bar_y = body.cabin.roof_y(0.95) - 0.02;
    add_light_bar(&mut body.model, bar_y, 0.95, 1.15, BEACON_RED);
    for (z, direction) in [(2.2, 1.0), (-2.24, -1.0)] {
        body.model.block([0.0, 0.38, z], [1.8, 0.12, 0.07], UNDERBODY);
        if !detail.is_low() {
            for side in SIDES {
                body.model.block([side * 0.9, 0.385, z - direction * 0.12], [0.06, 0.11, 0.26], UNDERBODY);
            }
        }
    }
    if !detail.is_low() {
        add_police_van_trim(body);
    }
}

fn add_police_van_trim(body: &mut CarBody) {
    let cabin = body.cabin;
    let center = cabin.center();
    let sheet = Sheet { us: &[-0.022, 0.022], vs: &[0.0, 0.5, 1.0], finish: POLICE_PAINT.into(), center, inflate: 0.012 };
    body.model.sheet(sheet, |x, t| cabin.screen(Screen::Windshield, x, t));
    body.end_panel(End::Front, [-0.5, 0.5], |_, _| [0.72, 0.94], look(UNDERBODY, 0.008, 4));
    let middle = body.shape.end_share(0.005);
    body.end_panel(End::Rear, [-middle, middle], |_, _| [0.44, 1.19], look(UNDERBODY, 0.006, 4));
    for side in SIDES {
        for z in [1.68, 0.94, 0.7, -0.02] {
            body.plain_seam(side, z);
            body.cabin_seam(side, [z - 0.005, z + 0.005], 0.8, UNDERBODY, center, 0.008);
        }
        let CarBody { model, shape, .. } = &mut *body;
        let bottom = shape.side(0.0, 0.6)[1];
        let height = shape.side(0.0, 0.86)[1] - bottom;
        let lettering = Lettering {
            text: "ПОЛИЦИЯ",
            start: [-0.74, bottom + height * 0.17],
            letter: [0.15, height * 0.66],
            normal: [side, 0.0, 0.0],
            color: POLICE_PAINT,
            pieces: 1,
        };
        add_lettering(model, lettering, |u, y| {
            let z = -side * u + 0.03;
            [side * (shape.side(z, 0.6 + ((y - bottom) / height) * 0.26)[0] + 0.014), y, z]
        });
    }
    let CarBody { model, shape, .. } = body;
    let front =
        Lettering {
            text: "ПОЛИЦИЯ", start: [-0.3, 1.02], letter: [0.064, 0.08], normal: [0.0, 0.0, 1.0], color: POLICE_BLUE, pieces: 1
        };
    add_lettering(model, front, |x, y| [x, y, shape.end(End::Front, shape.end_share(x.abs() + 0.001), y)[2] + 0.012]);
}

const AMBULANCE: CarSpec = CarSpec {
    paint: LIGHT_GRAY,
    cab: Cab {
        roof_front: [1.02, 2.3],
        roof_rear: [-2.62, 2.42],
        glass_top: 0.62,
        windows: &[[1.42, 0.98, 0.56, 0.56], [0.36, 0.36, -0.76, -0.76]],
        window_frames: Some(&[[1.46, 1.02, 0.54, 0.54], [0.4, 0.4, -0.8, -0.8]]),
        top: 2.5,
        ..CARGO_VAN.cab
    },
    details: ambulance_details,
    ..CARGO_VAN
};

fn ambulance_details(body: &mut CarBody) {
    cargo_van_details(body);
    let detail = body.detail();
    for side in SIDES {
        let from = body.shape.z_rear + 0.02;
        body.strip(side, [from, 1.7], [0.42, 0.6], AMBULANCE_RED, 0.006, detail.pick(12, 8, 2));
        body.strip(side, [-2.6, 0.44], [0.86, 0.95], AMBULANCE_RED, 0.006, detail.pick(8, 5, 1));
    }
}

pub fn build_ambulance(detail: Detail) -> PropMesh {
    let mut body = build_car_body(AMBULANCE, detail);
    let cabin = body.cabin;
    add_light_bar(&mut body.model, cabin.roof_y(0.7) - 0.02, 0.7, 1.3, BEACON_BLUE);
    if detail.is_low() {
        return body.model.mesh;
    }
    for side in SIDES {
        let lettering = Lettering {
            text: "СКОРАЯ ПОМОЩЬ",
            start: [-0.8, 2.08],
            letter: [0.086, 0.14],
            normal: [side, 0.1, 0.0],
            color: AMBULANCE_RED,
            pieces: 1,
        };
        add_lettering(&mut body.model, lettering, |u, y| {
            let z = -side * u - 1.72;
            let along = cabin.along_for(z, 0.5);
            let (bottom, top) = (cabin.side(along, 0.0)[1], cabin.side(along, 1.0)[1]);
            [side * (cabin.side(along, (y - bottom) / (top - bottom))[0] + 0.012), y, z]
        });
    }
    body.model.mesh
}
