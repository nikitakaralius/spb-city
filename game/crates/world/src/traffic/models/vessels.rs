//! Суда: катер, теплоходы, «Метеор», буксир, баржа, яхта и лодка.

use std::f64::consts::PI;

use shared::geometry::PropMesh;
use shared::js::{self, cos, exp, max, min, pow, sin};
use shared::math::{clamp, lerp};

use super::car_body::SIDES;
use super::kit::{CHROME, Color, DARK_TRIM, Finish, Model, Point, Sheet, Shift, steps};

const WHITE: Color = [0.6, 0.61, 0.6, 0.451];
const DECK_WOOD: Color = [0.2, 0.13, 0.075, 0.5];
const MAST: Color = [0.55, 0.56, 0.57, 0.5];
const BOTTOM_RED: Color = [0.3, 0.03, 0.022, 0.451];

const fn glow(r: f64, g: f64, b: f64) -> Color {
    [r, g, b, 0.7]
}

/// Полоса под палубой: верх и низ от края палубы, цвет.
#[derive(Clone, Copy)]
struct Band {
    top: f64,
    bottom: f64,
    color: Color,
}

/// Леер: число стоек и где начинается.
#[derive(Clone, Copy)]
struct Rail {
    posts: u32,
    start: f64,
}

/// Корпус. Место вдоль него u идёт от кормы (-1) к носу (1).
#[derive(Clone, Copy)]
struct Hull {
    length: f64,
    beam: f64,
    freeboard: f64,
    color: Color,
    bow: f64,
    bow_rake: f64,
    stern_width: f64,
    sheer: f64,
    band: Option<Band>,
    rim: Color,
    rail: Option<Rail>,
    bottom: Color,
    deck: Color,
}

impl Hull {
    const BASE: Self = Self {
        length: 0.0,
        beam: 0.0,
        freeboard: 0.0,
        color: WHITE,
        bow: 2.4,
        bow_rake: 0.12,
        stern_width: 0.8,
        sheer: 0.8,
        band: None,
        rim: DARK_TRIM,
        rail: None,
        bottom: BOTTOM_RED,
        deck: DECK_WOOD,
    };

    fn half_beam(&self, u: f64) -> f64 {
        let share = if u > 0.0 { max(0.015, 1.0 - pow(u, self.bow)) } else { 1.0 - (1.0 - self.stern_width) * pow(-u, 3.0) };
        (self.beam / 2.0) * share
    }

    fn deck_height(&self, u: f64) -> f64 {
        self.freeboard + if u > 0.0 { self.sheer * pow(u, 2.2) } else { 0.2 * u * u }
    }

    fn z(&self, u: f64, height: f64) -> f64 {
        let rake = if u > 0.0 { self.bow_rake * pow(u, 3.0) * (1.0 - height) } else { -0.03 * (1.0 - height) };
        ((u * self.length) / 2.0) * (1.0 - rake)
    }

    fn side(&self, side: f64, u: f64, y: f64) -> Point {
        let height = clamp((y + 0.7) / (self.deck_height(u) + 0.7), 0.0, 1.0);
        let flare = if u > 0.6 { lerp(1.0, 0.55 + 0.45 * height, (u - 0.6) / 0.4) } else { 1.0 };
        [side * self.half_beam(u) * (0.72 + 0.28 * pow(height, 0.55)) * flare, y, self.z(u, height)]
    }

    fn build(&self, model: &mut Model, is_low: bool) {
        let stations = if is_low {
            vec![-1.0, -0.4, 0.3, 0.75, 1.0]
        } else {
            [steps(-1.0, 0.2, 6), vec![0.4, 0.56, 0.7, 0.8, 0.88, 0.94, 0.98, 1.0]].concat()
        };
        let rows: &[f64] = if is_low { &[0.0, 1.0] } else { &[0.0, 0.5, 1.0] };
        let deck = |u: f64| self.deck_height(u);
        for side in SIDES {
            // пояс обшивки между двумя высотами
            let mut add_strake = |heights: &dyn Fn(f64) -> [f64; 2], color: Color, inflate: f64| {
                let sheet = Sheet { us: &stations, vs: rows, finish: color.into(), center: [0.0; 3], inflate };
                model.sheet(sheet, |u, v| {
                    let [from, to] = heights(u);
                    self.side(side, u, lerp(from, to, v))
                });
            };
            add_strake(&|_| [-0.7, 0.16], self.bottom, 0.0);
            add_strake(&|u| [0.16, deck(u)], self.color, 0.0);
            if is_low {
                continue;
            }
            if let Some(Band { top, bottom, color }) = self.band {
                add_strake(&|u| [deck(u) - bottom, deck(u) - top], color, 0.012);
            }
            add_strake(&|u| [deck(u) - 0.1, deck(u) + 0.06], self.rim, 0.03);
            if let Some(rail) = self.rail {
                self.add_rail(model, side, rail);
            }
        }
        let sheet = Sheet { us: &stations, vs: &[-1.0, 1.0], finish: self.deck.into(), center: [0.0, -5.0, 0.0], inflate: 0.0 };
        model.sheet(sheet, |u, v| [v * self.half_beam(u) * 0.985, deck(u) - 0.04, self.z(u, 1.0)]);
        let transom = Sheet { us: &[-1.0, 1.0], vs: &[-0.7, 0.16, deck(-1.0)], finish: self.color.into(), center: [0.0; 3], inflate: 0.0 };
        model.sheet(transom, |x, y| {
            let point = self.side(1.0, -1.0, y);
            [point[0] * x, y, point[2]]
        });
    }

    fn add_rail(&self, model: &mut Model, side: f64, Rail { posts, start }: Rail) {
        let edge = |u: f64| self.side(side, u, self.deck_height(u));
        for i in 0..=posts {
            let point = edge(lerp(start, 0.95, f64::from(i) / f64::from(posts)));
            model.block([point[0] * 0.96, point[1], point[2] * 0.99], [0.03, 0.85, 0.03], MAST);
        }
        for height in [0.45, 0.84] {
            let sheet = Sheet { us: &steps(start, 0.95, posts), vs: &[0.0, 1.0], finish: MAST.into(), center: [0.0; 3], inflate: 0.0 };
            model.sheet(sheet, |u, v| {
                let point = edge(u);
                [point[0] * 0.96, point[1] + height + v * 0.03, point[2] * 0.99]
            });
        }
    }
}

/// Стекло: место на рисунке окон одно на весь лист.
const fn ship_glass(u: f64, v: f64) -> Color {
    [u / 40.0, v / 4.0, 0.85, 0.3]
}

/// Рубка: середина, низ, ширина, высота, длина, наклон носа и окна в долях высоты.
#[derive(Clone, Copy)]
struct Deckhouse {
    z: f64,
    y: f64,
    width: f64,
    height: f64,
    length: f64,
    color: Color,
    rake: f64,
    windows: [f64; 2],
    window_offset: f64,
    top: Option<Color>,
}

impl Deckhouse {
    const BASE: Self = Self {
        z: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
        length: 0.0,
        color: WHITE,
        rake: 0.25,
        windows: [0.38, 0.86],
        window_offset: 0.0,
        top: None,
    };

    fn build(&self, model: &mut Model, is_low: bool) {
        let Self { z, y, width, height, length, rake, windows, .. } = *self;
        let half = length / 2.0;
        let glass = ship_glass(half, y - 0.95 + self.window_offset).into();
        let center = [0.0, y, z];
        let side_x = |side: f64, t: f64| ((side * width) / 2.0) * (1.0 - 0.05 * t);
        let slope = |is_front: bool, t: f64| if is_front { rake * height * t } else { -0.08 * height * t };
        for side in SIDES {
            let wall = Sheet { us: &[-half, half], vs: &[0.0, 1.0], finish: self.color.into(), center, inflate: 0.0 };
            model.sheet(wall, |offset, t| [side_x(side, t), y + height * t, z + offset - slope(offset > 0.0, t)]);
            let panes = if is_low { 1.0 } else { max(1.0, js::round(length / 1.7)) };
            let glazed = length - 0.5 - rake * height * 0.6;
            for i in 0..panes as u32 {
                let edge = |share: f64| -half + 0.18 + (glazed * (f64::from(i) + share)) / panes;
                let pane = Sheet { us: &[edge(0.05), edge(0.95)], vs: &windows, finish: glass, center, inflate: 0.014 };
                model.sheet(pane, |offset, t| [side_x(side, t), y + height * t, z + offset]);
            }
        }
        for end in SIDES {
            let wall_point = |x: f64, t: f64| [x * (1.0 - 0.05 * t), y + height * t, z + end * half - slope(end > 0.0, t)];
            let wall = Sheet { us: &[-width / 2.0, width / 2.0], vs: &[0.0, 1.0], finish: self.color.into(), center, inflate: 0.0 };
            model.sheet(wall, wall_point);
            let panes: &[[f64; 2]] = if is_low { &[[-0.92, 0.92]] } else { &[[-0.93, -0.34], [-0.3, 0.3], [0.34, 0.93]] };
            for [x0, x1] in panes {
                let across = [(x0 * width) / 2.0, (x1 * width) / 2.0];
                model.sheet(Sheet { us: &across, vs: &windows, finish: glass, center, inflate: 0.014 }, wall_point);
            }
        }
        model.block(
            [0.0, y + height, z - rake * height * 0.35],
            [width + 0.25, 0.09, length + 0.2 - rake * height * 0.6],
            self.top.unwrap_or(self.color),
        );
    }
}

fn add_passenger(model: &mut Model, [x, y, z]: Point, seed: usize, is_seated: bool) {
    const COATS: [[f64; 3]; 6] =
        [[0.05, 0.09, 0.2], [0.3, 0.06, 0.05], [0.4, 0.36, 0.28], [0.07, 0.2, 0.13], [0.2, 0.21, 0.23], [0.42, 0.28, 0.06]];
    let [r, g, b] = COATS[seed % 6];
    let height = if is_seated { 0.55 } else { 0.95 };
    let torso = [[0.13, 0.0], [0.17, height * 0.55], [0.2, height], [0.07, height + 0.12]];
    model.stretched_cylinder([x, y, z], &torso, [r, g, b, 0.5], 6, 0.7);
    model.ellipsoid([x, y + height + 0.25, z], [0.1, 0.13, 0.11], [0.42, 0.27, 0.19, 0.5], [6, 4]);
    let hair = if seed.is_multiple_of(3) { [0.25, 0.16, 0.07, 0.5] } else { [0.05, 0.035, 0.025, 0.5] };
    model.ellipsoid([x, y + height + 0.31, z - 0.02], [0.11, 0.1, 0.115], hair, [6, 3]);
}

fn add_flagstaff(model: &mut Model, base: Point, scale: f64) {
    model.block(base, [0.03, 1.25 * scale, 0.03], MAST);
}

const PORT_RED: Color = glow(1.0, 0.03, 0.02);
const STARBOARD_GREEN: Color = glow(0.03, 1.0, 0.25);

/// Бортовые огни и топовый: его высота и место.
fn add_navigation_lights(model: &mut Model, [x, y, z]: Point, mast: Option<[f64; 2]>) {
    model.block([x, y, z], [0.1, 0.12, 0.2], PORT_RED);
    model.block([-x, y, z], [0.1, 0.12, 0.2], STARBOARD_GREEN);
    if let Some([y, z]) = mast {
        model.block([0.0, y, z], [0.14, 0.14, 0.14], glow(1.0, 0.95, 0.8));
    }
}

fn add_tyre_fender(model: &mut Model, [x, y, z]: Point) {
    for i in 0..8 {
        let angle = (f64::from(i) / 8.0) * 2.0 * PI;
        model.block([x, y + sin(angle) * 0.3 - 0.08, z + cos(angle) * 0.3], [0.16, 0.17, 0.2], [0.02, 0.02, 0.022, 0.5]);
    }
}

fn add_string_lights(model: &mut Model, [x, y]: [f64; 2], [from, to]: [f64; 2], count: u32) {
    for i in 0..count {
        for side in SIDES {
            let z = lerp(from, to, f64::from(i) / f64::from(count - 1));
            model.block([side * x, y, z], [0.07, 0.07, 0.07], glow(1.0, 0.72, 0.38));
        }
    }
}

/// Какое судно строить.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vessel {
    ExcursionBoat,
    CruiseShip,
    Hydrofoil,
    Tugboat,
    SandBarge,
    Sailboat,
    /// Яхта с убранными парусами.
    FurledSailboat,
    Rowboat,
    /// Весло лодки, отдельной моделью.
    Oar,
}

pub fn build_vessel(vessel: Vessel, is_low: bool) -> PropMesh {
    let mut model = Model::default();
    match vessel {
        Vessel::ExcursionBoat => build_excursion_boat(&mut model, is_low),
        Vessel::CruiseShip => build_cruise_ship(&mut model, is_low),
        Vessel::Hydrofoil => build_hydrofoil(&mut model, is_low),
        Vessel::Tugboat => build_tugboat(&mut model, is_low),
        Vessel::SandBarge => build_sand_barge(&mut model, is_low),
        Vessel::Sailboat => build_sailboat(&mut model, is_low, false),
        Vessel::FurledSailboat => build_sailboat(&mut model, is_low, true),
        Vessel::Rowboat => build_rowboat(&mut model, is_low),
        Vessel::Oar => {
            const WOOD: Color = [0.42, 0.27, 0.13, 0.5];
            model.block([0.62, -0.02, 0.0], [2.9, 0.04, 0.045], WOOD);
            model.block([2.25, -0.03, 0.0], [0.62, 0.035, 0.15], WHITE);
        }
    }
    model.mesh
}

fn build_excursion_boat(model: &mut Model, is_low: bool) {
    const BENCH: Color = [0.24, 0.13, 0.06, 0.5];
    let hull = Hull {
        length: 16.0,
        beam: 4.1,
        freeboard: 0.95,
        color: [0.5, 0.51, 0.5, 0.451],
        band: Some(Band { top: 0.14, bottom: 0.42, color: [0.02, 0.09, 0.24, 0.451] }),
        stern_width: 0.86,
        sheer: 0.45,
        bow: 2.6,
        ..Hull::BASE
    };
    hull.build(model, is_low);
    let house = Deckhouse {
        z: 1.2,
        y: 0.9,
        width: 3.3,
        height: 1.25,
        length: 7.4,
        window_offset: -0.62,
        windows: [0.2, 0.88],
        rake: 0.7,
        ..Deckhouse::BASE
    };
    house.build(model, is_low);
    if !is_low {
        for row in 0..5 {
            for side in SIDES {
                let z = -3.2 - row as f64 * 0.95;
                model.block([side * 0.82, 0.92, z], [1.1, 0.42, 0.42], BENCH);
                model.block([side * 0.82, 1.3, z - 0.2], [1.1, 0.4, 0.06], BENCH);
                for (x, is_outer) in [(0.55, 0), (1.08, 1)] {
                    let is_left = side > 0.0;
                    let chance: usize = row * 7 + if is_left { 3 } else { 0 } + is_outer;
                    if !chance.is_multiple_of(4) {
                        let seed = row * 3 + if is_left { 1 } else { 4 } + is_outer * 2;
                        add_passenger(model, [side * x, 1.32, z], seed, true);
                    }
                }
            }
        }
        add_passenger(model, [0.75, 1.0, -7.3], 5, false);
        add_flagstaff(model, [0.0, 1.0, -7.8], 0.9);
        add_string_lights(model, [1.62, 2.24], [-2.2, 4.0], 9);
        model.block([0.0, 1.0, 7.0], [0.5, 0.12, 0.3], DARK_TRIM);
    }
    add_navigation_lights(model, [1.5, 2.26, 2.6], Some([2.3, 0.5]));
}

fn build_cruise_ship(model: &mut Model, is_low: bool) {
    const DECK: f64 = 1.5;
    let hull = Hull {
        length: 36.0,
        beam: 6.6,
        freeboard: DECK,
        band: Some(Band { top: 0.3, bottom: 0.62, color: [0.02, 0.1, 0.3, 0.451] }),
        stern_width: 0.84,
        sheer: 1.0,
        bow: 2.8,
        rail: Some(Rail { posts: 22, start: 0.62 }),
        ..Hull::BASE
    };
    hull.build(model, is_low);
    let lower = Deckhouse { z: -2.2, y: DECK, width: 5.7, height: 2.35, length: 25.0, rake: 0.35, windows: [0.26, 0.8], ..Deckhouse::BASE };
    lower.build(model, is_low);
    let upper =
        Deckhouse { z: 5.2, y: DECK + 2.44, width: 4.2, height: 2.1, length: 7.0, rake: 0.45, windows: [0.38, 0.85], ..Deckhouse::BASE };
    upper.build(model, is_low);
    model.block([0.0, DECK + 2.44, -2.6], [6.3, 0.1, 25.4], [0.42, 0.43, 0.43, 0.5]);
    model.block([0.0, DECK + 4.6, -7.6], [5.9, 0.1, 15.6], [0.5, 0.5, 0.48, 0.5]);
    if !is_low {
        for i in 0..8 {
            for side in SIDES {
                model.block([side * 2.85, DECK + 2.5, -15.0 + f64::from(i) * 2.15], [0.07, 2.1, 0.07], MAST);
            }
        }
        for side in SIDES {
            for y in [0.45, 0.95] {
                model.block([side * 3.02, DECK + 2.5 + y, -6.7], [0.035, 0.035, 17.2], MAST);
            }
        }
        for i in 0..15_usize {
            let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
            let place = [side * (1.1 + ((i * 37) % 10) as f64 / 8.0), DECK + 2.54, -14.6 + i as f64 * 0.98];
            add_passenger(model, place, i, !i.is_multiple_of(3));
        }
        model.block([0.0, DECK + 4.7, 3.6], [0.09, 2.6, 0.09], MAST);
        model.block([0.0, DECK + 6.4, 3.6], [1.5, 0.05, 0.05], MAST);
        model.block([0.0, DECK + 5.6, 3.8], [1.0, 0.1, 0.18], CHROME);
        add_flagstaff(model, [0.0, DECK + 0.2, -17.6], 1.4);
        add_string_lights(model, [2.9, DECK + 4.52], [-15.2, 0.0], 14);
        add_string_lights(model, [2.9, DECK + 2.36], [-14.0, 9.6], 18);
        for side in SIDES {
            for i in 0..3 {
                add_tyre_fender(model, [side * 3.36, 0.85, -12.0 + f64::from(i) * 8.5]);
            }
        }
        for side in SIDES {
            let profile = [[0.3, 0.0], [0.32, 0.5], [0.05, 0.52]];
            model.cylinder([side * 2.2, DECK + 0.05, 11.5], &profile, [0.6, 0.12, 0.02, 0.5], 8);
        }
    }
    add_navigation_lights(model, [1.9, DECK + 4.66, 6.4], Some([DECK + 7.3, 3.6]));
}

/// «Метеор»: корпус поднят над водой на крыльях.
fn build_hydrofoil(model: &mut Model, is_low: bool) {
    model.shift = Shift::Up(1.15);
    let hull = Hull {
        length: 34.0,
        beam: 4.9,
        freeboard: 1.45,
        band: Some(Band { top: 0.55, bottom: 0.85, color: [0.02, 0.12, 0.4, 0.451] }),
        stern_width: 0.74,
        sheer: 0.75,
        bow: 1.9,
        bow_rake: 0.3,
        rim: WHITE,
        deck: WHITE,
        bottom: [0.35, 0.36, 0.37, 0.451],
        ..Hull::BASE
    };
    hull.build(model, is_low);
    let roof =
        |u: f64| 1.5 + 1.45 * pow(max(0.0, 1.0 - pow(((u + 0.12) / 0.92).abs(), 4.0)), 0.6) + 0.95 * exp(-pow((u - 0.36) / 0.13, 2.0));
    let half_width = |u: f64| 2.15 * pow(max(0.0, 1.0 - pow(((u + 0.08) / 0.98).abs(), 5.0)), 0.5);
    let cabin = |side: f64, u: f64, v: f64| {
        let angle = (v * PI) / 2.0;
        [side * half_width(u) * pow(cos(angle), 0.45), 1.4 + (roof(u) - 1.4) * pow(sin(angle), 0.8), u * 16.6]
    };
    let stations = if is_low { vec![-0.98, -0.6, 0.1, 0.36, 0.6, 0.88] } else { steps(-0.98, 0.88, 26) };
    let rows = if is_low { vec![0.0, 0.5, 1.0] } else { steps(0.0, 1.0, 6) };
    let glass = Finish::Plain(ship_glass(15.0, 1.55));
    for side in SIDES {
        model.sheet(hydrofoil_sheet(&stations, &rows, WHITE.into(), 0.0), |u, v| cabin(side, u, v));
        for (from, to, count) in [(-0.86, -0.42, 6), (-0.36, 0.2, 8), (0.5, 0.74, 3)] {
            let panes = if is_low { 1 } else { count };
            for i in 0..panes {
                let edge = |share: f64| lerp(from, to, (f64::from(i) + share) / f64::from(panes));
                model.sheet(hydrofoil_sheet(&[edge(0.08), edge(0.92)], &[0.26, 0.42, 0.52], glass, 0.02), |u, v| cabin(side, u, v));
            }
        }
        let windshield = Finish::Plain([0.012, 0.013, 0.015, 0.451]);
        model.sheet(hydrofoil_sheet(&steps(0.4, 0.5, 3), &[0.56, 0.7, 0.84], windshield, 0.02), |u, v| cabin(side, u, v));
        if !is_low {
            let stripe = Finish::Plain([0.3, 0.03, 0.03, 0.451]);
            model.sheet(hydrofoil_sheet(&steps(-0.9, 0.8, 12), &[0.1, 0.16], stripe, 0.012), |u, v| cabin(side, u, v));
        }
    }
    model.shift = Shift::None;
    for z in [10.5, -11.5] {
        for side in SIDES {
            model.block([side * 1.75, -0.5, z], [0.16, 1.9, 0.9], DARK_TRIM);
            let root = [[-0.52, z - 0.5], [-0.4, z - 0.5], [-0.4, z + 0.5], [-0.52, z + 0.5]].map(|[y, z]| [0.0 + side * 0.1, y, z]);
            let tip = [[-0.3, z - 0.4], [-0.2, z - 0.4], [-0.2, z + 0.4], [-0.3, z + 0.4]].map(|[y, z]| [side * 3.5, y, z]);
            model.rod([root, tip], DARK_TRIM, true);
        }
    }
    model.shift = Shift::Up(1.15);
    if !is_low {
        model.block([0.0, 3.95, 5.0], [0.07, 1.7, 0.07], MAST);
        model.block([0.0, 5.1, 5.0], [1.1, 0.05, 0.05], MAST);
        add_flagstaff(model, [0.0, 1.6, -16.2], 1.2);
    }
    add_navigation_lights(model, [2.0, 3.0, 7.0], Some([5.7, 5.0]));
}

fn hydrofoil_sheet<'a>(us: &'a [f64], vs: &'a [f64], finish: Finish, inflate: f64) -> Sheet<'a> {
    Sheet { us, vs, finish, center: [0.0, 1.0, 0.0], inflate }
}

fn build_tugboat(model: &mut Model, is_low: bool) {
    const ORANGE: Color = [0.52, 0.17, 0.03, 0.451];
    let hull = Hull {
        length: 19.0,
        beam: 6.0,
        freeboard: 1.25,
        color: [0.02, 0.022, 0.026, 0.451],
        band: Some(Band { top: 0.02, bottom: 0.2, color: [0.5, 0.5, 0.48, 0.451] }),
        stern_width: 0.86,
        sheer: 1.3,
        bow: 2.6,
        rail: Some(Rail { posts: 10, start: -0.96 }),
        deck: [0.16, 0.05, 0.035, 0.5],
        ..Hull::BASE
    };
    hull.build(model, is_low);
    let lower = Deckhouse {
        z: 1.0,
        y: 1.2,
        width: 4.2,
        height: 2.2,
        length: 8.0,
        color: ORANGE,
        rake: 0.06,
        windows: [0.5, 0.84],
        top: Some(WHITE),
        ..Deckhouse::BASE
    };
    lower.build(model, is_low);
    let bridge = Deckhouse {
        z: 2.4,
        y: 3.5,
        width: 3.3,
        height: 2.15,
        length: 3.6,
        rake: -0.12,
        windows: [0.42, 0.88],
        top: Some(ORANGE),
        ..Deckhouse::BASE
    };
    bridge.build(model, is_low);
    let segments = if is_low { 6 } else { 14 };
    model.stretched_cylinder([0.0, 3.5, -1.3], &[[0.62, 0.0], [0.55, 1.7], [0.55, 1.72]], ORANGE, segments, 1.3);
    model.stretched_cylinder([0.0, 4.55, -1.3], &[[0.6, 0.0], [0.58, 0.4]], [0.02, 0.02, 0.022, 0.5], segments, 1.3);
    if !is_low {
        model.block([0.0, 5.7, 2.0], [0.1, 3.0, 0.1], ORANGE);
        model.block([0.0, 7.6, 2.0], [1.7, 0.07, 0.07], ORANGE);
        model.block([0.0, 6.4, 2.2], [1.1, 0.12, 0.2], WHITE);
        for i in 0..5 {
            for side in SIDES {
                let inset = if i > 3 { 0.5 } else { 0.0 };
                add_tyre_fender(model, [side * (2.98 - inset), 0.85, -7.0 + f64::from(i) * 3.0]);
            }
        }
        for i in 0..3 {
            add_tyre_fender(model, [(f64::from(i) - 1.0) * 1.1, 1.6, 8.6]);
        }
        model.block([0.0, 1.2, -5.2], [1.1, 0.9, 0.8], [0.05, 0.055, 0.06, 0.5]);
        add_flagstaff(model, [0.0, 1.4, -9.0], 1.1);
        add_passenger(model, [1.5, 1.2, -6.6], 1, false);
    }
    add_navigation_lights(model, [1.6, 5.76, 3.2], Some([8.6, 2.0]));
}

/// Баржа с песком, сзади её толкает буксир.
fn build_sand_barge(model: &mut Model, is_low: bool) {
    const SIDEBOARD: Color = [0.24, 0.05, 0.03, 0.5];
    model.shift = Shift::Along(8.0);
    let hull = Hull {
        length: 46.0,
        beam: 9.4,
        freeboard: 1.5,
        color: [0.05, 0.075, 0.1, 0.451],
        stern_width: 1.0,
        bow: 9.0,
        sheer: 0.3,
        bow_rake: 0.07,
        deck: [0.1, 0.105, 0.11, 0.5],
        ..Hull::BASE
    };
    hull.build(model, is_low);
    for side in SIDES {
        model.block([side * 4.0, 1.45, -1.0], [0.14, 1.05, 39.0], SIDEBOARD);
    }
    for z in [-20.5, 18.5] {
        model.block([0.0, 1.45, z], [8.0, 1.05, 0.14], SIDEBOARD);
    }
    for heap in 0..4 {
        let heap = f64::from(heap);
        let sheet = Sheet {
            us: &steps(0.0, 2.0 * PI, if is_low { 6 } else { 14 }),
            vs: if is_low { &[0.0, 1.0] } else { &[0.0, 0.35, 0.7, 1.0] },
            finish: [0.3, 0.22, 0.12, 0.5].into(),
            center: [0.0, 0.0, -15.4 + heap * 9.6],
            inflate: 0.0,
        };
        model.sheet(sheet, |angle, t| {
            [
                cos(angle) * 3.85 * (1.0 - t) * (1.0 + 0.06 * sin(angle * 3.0 + heap)),
                1.5 + 2.5 * pow(t, 0.85) + 0.12 * sin(angle * 5.0 + heap * 2.0) * (1.0 - t) * t * 3.0,
                -15.4 + heap * 9.6 + sin(angle) * 4.7 * (1.0 - t),
            ]
        });
    }
    if !is_low {
        for side in SIDES {
            for z in [-22.0, 21.0] {
                let bollard = [[0.16, 0.0], [0.16, 0.5], [0.22, 0.52], [0.2, 0.62]];
                model.cylinder([side * 3.4, 1.5, z], &bollard, DARK_TRIM, 8);
            }
        }
    }
    model.shift = Shift::None;
    model.block([4.1, 2.5, 24.0], [0.12, 0.14, 0.14], PORT_RED);
    model.block([-4.1, 2.5, 24.0], [0.12, 0.14, 0.14], STARBOARD_GREEN);
    model.shift = Shift::Along(-25.0);
    build_tugboat(model, is_low);
}

/// Парус: передний нижний угол, задний нижний, верхний, цвет и насколько надут.
struct Sail {
    tack: Point,
    clew: Point,
    head: Point,
    color: Color,
    belly: f64,
}

fn add_sail(model: &mut Model, Sail { tack, clew, head, color, belly }: &Sail, is_low: bool) {
    for side in SIDES {
        let sheet = Sheet {
            us: &if is_low { vec![0.0, 1.0] } else { steps(0.0, 1.0, 7) },
            vs: &if is_low { vec![0.0, 1.0] } else { steps(0.0, 0.985, 7) },
            finish: (*color).into(),
            center: [if side > 0.0 { -30.0 } else { 30.0 }, 5.0, 0.0],
            inflate: 0.0,
        };
        model.sheet(sheet, |u, v| {
            let s = u * (1.0 - v);
            let mut point: Point = std::array::from_fn(|axis| tack[axis] + (clew[axis] - tack[axis]) * s + (head[axis] - tack[axis]) * v);
            let half = if is_low { 0.09 } else { 0.012 };
            point[0] += belly * sin(min(1.0, u + 0.05) * PI * 0.8) * (1.0 - v) * sin(v * 2.4 + 0.6) + side * half;
            point
        });
    }
}

fn build_sailboat(model: &mut Model, is_low: bool, is_furled: bool) {
    const DECK: f64 = 1.05;
    const SAIL: Color = [0.68, 0.67, 0.62, 0.5];
    let hull = Hull {
        length: 10.6,
        beam: 3.2,
        freeboard: DECK,
        band: Some(Band { top: 0.2, bottom: 0.3, color: [0.03, 0.08, 0.22, 0.451] }),
        stern_width: 0.62,
        sheer: 0.35,
        bow: 2.0,
        bow_rake: 0.16,
        rail: Some(Rail { posts: 7, start: -0.8 }),
        ..Hull::BASE
    };
    hull.build(model, is_low);
    let house = Deckhouse {
        z: 0.9,
        y: DECK - 0.1,
        width: 1.7,
        height: 0.55,
        length: 3.6,
        rake: 1.1,
        windows: [0.35, 0.75],
        window_offset: -1.3,
        ..Deckhouse::BASE
    };
    house.build(model, is_low);
    model.cylinder([0.0, DECK, 1.0], &[[0.075, 0.0], [0.05, 12.2]], MAST, if is_low { 4 } else { 8 });
    model.block([0.0, DECK + 1.05, -1.35], [0.09, 0.11, 4.5], MAST);
    model.block([0.0, DECK + 6.4, 1.0], [1.7, 0.04, 0.05], MAST);
    if is_furled {
        model.block([0.0, DECK + 1.13, -1.35], [0.3, 0.26, 4.3], [0.03, 0.07, 0.2, 0.5]);
        let ring = |half: f64, y: f64, [from, to]: [f64; 2]| [[-half, y, from], [half, y, from], [half, y, to], [-half, y, to]];
        model.rod([ring(0.09, DECK + 0.6, [4.9, 5.1]), ring(0.05, DECK + 10.5, [1.1, 1.2])], SAIL, false);
    } else {
        let main = Sail {
            tack: [0.0, DECK + 1.2, 0.9],
            clew: [0.85, DECK + 1.2, -3.5],
            head: [0.05, DECK + 12.0, 0.95],
            color: SAIL,
            belly: 0.75,
        };
        let jib = Sail {
            tack: [0.0, DECK + 0.5, 5.0],
            clew: [0.75, DECK + 0.75, 0.1],
            head: [0.0, DECK + 10.6, 1.1],
            color: [0.64, 0.64, 0.61, 0.5],
            belly: 0.8,
        };
        add_sail(model, &main, is_low);
        add_sail(model, &jib, is_low);
    }
    if !is_low {
        add_passenger(model, [0.5, DECK - 0.15, -2.4], 3, true);
        add_passenger(model, [-0.6, DECK - 0.15, -3.0], 0, true);
        add_flagstaff(model, [0.0, DECK, -5.0], 0.7);
        for side in SIDES {
            let low = [[side * 1.35, DECK, 0.9], [side * 1.35 + 0.015, DECK, 0.9], [side * 1.35, DECK, 0.915]];
            let high = [[0.0, DECK + 12.0, 1.0], [0.015, DECK + 12.0, 1.0], [0.0, DECK + 12.0, 1.015]];
            model.rod([low, high], MAST, false);
        }
    }
    add_navigation_lights(model, [0.5, DECK + 0.75, 4.6], None);
}

fn build_rowboat(model: &mut Model, is_low: bool) {
    const WOOD: Color = [0.34, 0.2, 0.09, 0.5];
    let hull = Hull {
        length: 5.9,
        beam: 1.75,
        freeboard: 0.42,
        band: Some(Band { top: 0.02, bottom: 0.12, color: [0.03, 0.16, 0.3, 0.451] }),
        stern_width: 0.62,
        sheer: 0.28,
        bow: 2.1,
        bow_rake: 0.14,
        rim: WOOD,
        deck: [0.24, 0.15, 0.075, 0.5],
        ..Hull::BASE
    };
    hull.build(model, is_low);
    for z in [1.25, 0.1, -1.15, -2.2] {
        model.block([0.0, 0.42, z], [if z < -2.0 { 0.95 } else { 1.5 }, 0.05, 0.26], WOOD);
    }
    if is_low {
        for z in [1.2, 0.05, -2.2] {
            model.block([0.0, 0.45, z], [0.42, 0.85, 0.3], [0.2, 0.1, 0.07, 0.5]);
        }
        return;
    }
    for (z, seed) in [(1.25, 1), (0.1, 4), (-2.2, 3)] {
        add_passenger(model, [0.0, 0.45, z], seed, true);
    }
    for (z, sleeve) in [(1.25, [0.3, 0.06, 0.05, 0.5]), (0.1, [0.2, 0.21, 0.23, 0.5])] {
        for side in SIDES {
            let shoulder = [[0.13, 0.9, z - 0.05], [0.21, 0.9, z - 0.05], [0.21, 0.98, z], [0.13, 0.98, z]];
            let hand = [[0.2, 0.76, z - 0.52], [0.27, 0.76, z - 0.52], [0.27, 0.82, z - 0.5], [0.2, 0.82, z - 0.5]];
            let mirror = |ring: [Point; 4]| ring.map(|[x, y, z]| [side * x, y, z]);
            model.rod([mirror(shoulder), mirror(hand)], sleeve, true);
        }
    }
    for z in [0.72, -0.43] {
        for side in SIDES {
            model.block([side * 0.84, 0.5, z], [0.05, 0.14, 0.07], DARK_TRIM);
        }
    }
}
