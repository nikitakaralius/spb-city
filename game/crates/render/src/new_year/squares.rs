//! Украшения площадей: шатёр и тоннель на Дворцовой, ёлки, скульптуры.

use super::garland::{BulbColor, BulbMode, DARK_METAL, GarlandBuilder, METAL, Point, Strand, THIN_WIRE, sag_line};
use shared::geometry::LatheOptions;
use shared::js;
use std::f64::consts::{PI, TAU};

/// Ёлка: место и высота.
pub(super) const FIR_TREES: [([f64; 2], f64); 10] = [
    ([-450., -655.], 13.),
    ([585., -452.], 11.),
    ([1235., -690.], 12.),
    ([-425., 470.], 13.),
    ([2590., -885.], 11.),
    ([1000., -560.], 9.),
    ([120., 1180.], 11.),
    ([-1990., -1750.], 10.),
    ([2880., 1210.], 11.),
    ([250., -9860.], 14.),
];

pub(super) const SCULPTURES: [[f64; 2]; 6] = [[-60., -120.], [-400., 440.], [-430., -610.], [-95., 20.], [1255., -660.], [100., 1210.]];

/// Хвоя.
const NEEDLES: f64 = 15.;

/// Шатёр из гирлянд и огненные спирали вокруг ёлки на Дворцовой.
pub(super) fn add_palace_tent(garland: &mut GarlandBuilder) {
    const RADIUS: f64 = 21.;
    const POLES: u32 = 20;
    garland.set_origin([-20.5, -24.3], 0.);
    for i in 0..POLES {
        let angle = |step: f64| (f64::from(i) + step) / f64::from(POLES) * TAU;
        let (cos, sin) = (js::cos(angle(0.5)), js::sin(angle(0.5)));
        let (x, z) = (cos * RADIUS, sin * RADIUS);
        garland.mesh.bar([x, 0., z], [x, 4.6, z], 0.09, METAL, DARK_METAL);
        garland.mesh.ball(x, 4.7, z, [0.2; 3], 11., [230., 180., 80.], 8);
        let ray = sag_line([x, 4.6, z], [cos * 0.6, 23.2, sin * 0.6], 2.6, 12);
        garland.add_wire(&ray, THIN_WIRE);
        let color = if i % 5 == 0 { BulbColor::Gold } else { BulbColor::Warm };
        garland.hang(&ray, Strand::of(color).gap(0.42).running(-0.028).phase(f64::from(i % 2) * 0.5).size(0.6));
        if i % 5 != 2 {
            let next = [js::cos(angle(1.5)) * RADIUS, 4.6, js::sin(angle(1.5)) * RADIUS];
            let swag = sag_line([x, 4.6, z], next, 0.7, 6);
            garland.add_wire(&swag, THIN_WIRE);
            garland.hang(&swag, Strand::of(BulbColor::Cold).gap(0.36).mode(BulbMode::Blinking));
        }
    }
    for (i, color) in [BulbColor::Warm, BulbColor::Gold, BulbColor::Cold].into_iter().enumerate() {
        let spiral = (0..=240).map(|step| {
            let t = f64::from(step) / 240.;
            let angle = t * TAU * 5. + i as f64 * TAU / 3.;
            let radius = 6.45 * (1. - (1.9 + t * 20.4 - 1.6) / 22.5) + 0.15;
            [js::cos(angle) * radius, 1.9 + t * 20.4, js::sin(angle) * radius]
        });
        let strand = Strand { phase_per_meter: 0.02, ..Strand::of(color).gap(0.27).size(0.55) };
        let strand = strand.mode(if i == 1 { BulbMode::Running } else { BulbMode::Steady });
        garland.hang(&spiral.collect::<Vec<_>>(), strand);
    }
}

/// Световой тоннель из арок, ведущий к шатру.
pub(super) fn add_light_tunnel(garland: &mut GarlandBuilder) {
    const ARCHES: u32 = 18;
    let (from, to) = ([-118., -88.], [-46., -41.]);
    let (dx, dy): (f64, f64) = (to[0] - from[0], to[1] - from[1]);
    let length = js::hypot(&[dx, dy]);
    garland.set_origin(from, js::atan2(dy, dx));
    for i in 0..ARCHES {
        let along = f64::from(i) * length / f64::from(ARCHES - 1);
        let arch: [Point; 19] = std::array::from_fn(|k| {
            let angle = k as f64 / 18. * PI;
            let lift = if k > 0 && k < 18 { 2.2 } else { 0. };
            [along, js::max(0., js::sin(angle)) * (5.6 - 2.2) + lift, -js::cos(angle) * 3.4]
        });
        garland.add_wire(&arch.map(|[x, y, z]| [x, y - 0.07, z * 0.982]), 0.03);
        let color = match i {
            0..6 => BulbColor::Blue,
            6..12 => BulbColor::Cyan,
            _ => BulbColor::Warm,
        };
        let phase = f64::from(i) / f64::from(ARCHES) * 2.;
        garland.hang(&arch, Strand::of(color).gap(0.3).running(0.).phase(phase).size(0.6));
        if i < ARCHES - 1 {
            for joint in [4, 9, 14] {
                let [x, y, z] = arch[joint];
                let strand = Strand::of(color).gap(0.5).running(1. / length * 2.).phase(phase).size(0.35);
                garland.hang(&[[x, y, z], [x + length / f64::from(ARCHES - 1), y, z]], strand);
            }
        }
    }
}

/// Ёлка с лампочками и звездой.
pub(super) fn add_fir_tree(garland: &mut GarlandBuilder, place: [f64; 2], height: f64) {
    garland.set_origin(place, 0.);
    garland.mesh.lathe(0., 0., 0., &[[0.28, 0.], [0.22, 1.2]], METAL, [70., 50., 34.], LatheOptions::segments(8));
    for tier in 0..7 {
        let y = 0.9 + f64::from(tier) * (height - 1.6) / 7.;
        let radius = height * 0.27 * (1. - (y - 0.9) / (height - 0.4));
        let step = (height - 1.6) / 7.;
        let profile = [[radius, 0.], [radius * 0.62, step * 0.75], [radius * 0.2, step * 1.55]];
        let color = if tier % 2 == 0 { [24., 66., 40.] } else { [30., 80., 48.] };
        garland.mesh.lathe(0., y, 0., &profile, NEEDLES, color, LatheOptions { flat: true, ..LatheOptions::segments(14) });
    }
    let count = (height * 28.) as u32;
    for i in 0..count {
        let t = f64::from(i) / f64::from(count);
        let y = 1. + t * (height - 1.7);
        let radius = height * 0.275 * (1. - (y - 0.9) / (height - 0.4)) + 0.12;
        let angle = f64::from(i) * 2.39996;
        let color = match i {
            _ if i % 7 == 0 => BulbColor::Red,
            _ if i % 5 == 0 => BulbColor::Blue,
            _ if i % 3 != 0 => BulbColor::Warm,
            _ => BulbColor::Gold,
        };
        let mode = if i % 4 == 0 { BulbMode::Blinking } else { BulbMode::Steady };
        garland.add_bulb([js::cos(angle) * radius, y, js::sin(angle) * radius], color, t * 3., mode, 0.6);
    }
    garland.add_star_with_gap([0., height - 0.3, 0.], 0.8, 10, BulbColor::Cold, 0.13);
    garland.mesh.round(0., 0., height * 0.27);
}

/// Световая скульптура: парусник и шар по очереди.
pub(super) fn add_sculpture(garland: &mut GarlandBuilder, place: [f64; 2], number: u32) {
    garland.set_origin(place, 0.);
    if number.is_multiple_of(2) { add_ship(garland) } else { add_ball(garland) }
}

/// Светящийся парусник на подставке.
fn add_ship(garland: &mut GarlandBuilder) {
    garland.turn_origin(0.6);
    let gold = Strand::of(BulbColor::Gold).gap(0.2).size(0.7);
    garland.hang(&[[-6., 1.6, 0.], [-5., 0.5, 0.], [-2., 0.2, 0.], [3., 0.2, 0.], [5., 0.8, 0.], [6.6, 2.6, 0.]], gold);
    garland.hang(&[[-6., 1.6, 0.], [0., 1.4, 0.], [6.6, 2.6, 0.]], gold);
    for (mast, height) in [(-3.2, 7.), (0.3, 8.6), (3.4, 6.6)] {
        garland.add_wire(&[[mast, 0.2, 0.], [mast, height, 0.]], 0.06);
        garland.hang(&[[mast, 1., 0.], [mast, height, 0.]], Strand::default().gap(0.25));
        for (level, half) in [(0.38, 1.55), (0.64, 1.2), (0.88, 0.8)] {
            let yard = 1. + (height - 1.) * level;
            let drop = (height - 1.) * 0.2;
            let (left, right) = (mast - half, mast + half);
            let sail = [
                [left, yard, 0.],
                [right, yard, 0.],
                [right + 0.35, yard - drop * 0.6, 0.],
                [right, yard - drop, 0.],
                [left, yard - drop, 0.],
                [left + 0.35, yard - drop * 0.6, 0.],
                [left, yard, 0.],
            ];
            garland.hang(&sail, Strand::of(BulbColor::Cold).gap(0.17).size(0.6));
        }
        garland.hang(&[[mast, height, 0.], [mast - 1.3, height + 0.3, 0.]], Strand::of(BulbColor::Red).gap(0.13));
    }
    for (row, z) in [(0., -0.9), (1., 0.9)] {
        let wave = |i: u32| {
            let i = f64::from(i);
            [(i / 40. * 2. - 1.) * 7.5, 0.16 + 0.14 * js::sin(i * 1.1 + row * 2.), z]
        };
        garland.hang(&(0..41).map(wave).collect::<Vec<_>>(), Strand::of(BulbColor::Blue).gap(0.22).running(0.12));
    }
    garland.mesh.block(0., 0., 0., 11., 0.14, 0.9, METAL, DARK_METAL);
}

/// Шар из лампочек, в который можно войти.
fn add_ball(garland: &mut GarlandBuilder) {
    const RADIUS: f64 = 3.1;
    let center = 2.8830000000000005;
    for meridian in 0..10 {
        let angle = f64::from(meridian) / 10. * PI;
        let mut arc: Vec<Point> = Vec::new();
        for turn in (0..=28).map(|k| f64::from(k) / 28. * TAU) {
            let radial = js::cos(turn) * RADIUS;
            let rise = js::sin(turn);
            if rise * RADIUS + center < 0.05 {
                garland.hang(&arc, Strand::default().gap(0.24).size(0.6));
                arc.clear();
                continue;
            }
            let is_door = radial.abs() < 1.15 && meridian == 0 && rise < 0.;
            if !is_door {
                arc.push([radial * js::cos(angle), center + rise * RADIUS, radial * js::sin(angle)]);
            }
        }
        let color = if meridian % 2 == 1 { BulbColor::Warm } else { BulbColor::Gold };
        garland.hang(&arc, Strand::of(color).gap(0.24).running(0.05).size(0.6));
    }
    for latitude in [-0.6, -0.2, 0.2, 0.6] {
        let ring = (0..33).map(|i| {
            let turn = f64::from(i) / 32. * TAU;
            let width = js::cos(latitude * 1.2);
            [js::cos(turn) * RADIUS * width, center + RADIUS * js::sin(latitude * 1.2), js::sin(turn) * RADIUS * width]
        });
        garland.hang(&ring.collect::<Vec<_>>(), Strand::default().gap(0.3).mode(BulbMode::Blinking));
    }
    garland.add_star_with_gap([0., center + RADIUS + 0.8, 0.], 0.8, 10, BulbColor::Cold, 0.12);
    garland.mesh.lathe(0., 0., 0., &[[RADIUS * 0.5, 0.], [RADIUS * 0.5, 0.1]], METAL, DARK_METAL, LatheOptions::segments(20));
}
