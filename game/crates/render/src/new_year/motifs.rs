use super::garland::{BulbColor, GarlandBuilder, Point, Strand};
use shared::js;
use std::f64::consts::{PI, TAU};

/// Фигура на перетяжке: мост, парусник или шпиль, по очереди.
pub(super) fn add_motif(garland: &mut GarlandBuilder, number: u32, height: f64) {
    match number % 3 {
        0 => add_drawbridge(garland, height),
        1 => add_ship(garland, height),
        _ => add_spire(garland, height),
    }
}

/// Волна поперёк улицы.
fn wave(points: u32, half_width: f64, height: impl Fn(f64) -> f64) -> Vec<Point> {
    let last = f64::from(points - 1);
    (0..points).map(f64::from).map(|i| [0., height(i), (i / last * 2. - 1.) * half_width]).collect()
}

/// Разведённый мост со звёздами.
fn add_drawbridge(garland: &mut GarlandBuilder, height: f64) {
    for side in [1., -1.] {
        let top = [[0., height, side * 10.5], [0., height, side * 6.6], [0., height + 4.6, side * 2.5]];
        garland.hang(&top, Strand::of(BulbColor::Gold).running(0.045));
        let bottom = [[0., height - 0.75, side * 10.5], [0., height - 0.75, side * 6.2], [0., height + 3.7, side * 2.2]];
        garland.hang(&bottom, Strand::default());
        let truss = (0..=12).map(|i| {
            let t = f64::from(i) / 12.;
            let (spread, rise) =
                if t < 0.45 { (10.5 - t / 0.45 * 3.9, 0.) } else { (6.6 - (t - 0.45) / 0.55 * 4.1, (t - 0.45) / 0.55 * 4.6) };
            [0., height + rise - if i % 2 == 1 { 0.75 } else { 0. }, side * spread]
        });
        garland.hang(&truss.collect::<Vec<_>>(), Strand::default().gap(0.42));
        garland.hang(&[[0., height + 0.05, side * 8.8], [0., height + 2.2, side * 8.8]], Strand::default());
        garland.add_star([0., height + 2.6, side * 8.8], 0.5, 6, BulbColor::Cold);
    }
    garland.add_star([0., height + 5.4, 0.], 1.35, 16, BulbColor::Cold);
    for (row, color) in [(0., BulbColor::Cyan), (1., BulbColor::Blue)] {
        let water = wave(41, 9.5 - row * 1.6, |i| height - 1.5 - row * 0.55 + 0.2 * js::sin(i * 0.9 + row * 2.));
        garland.hang(&water, Strand::of(color).running(0.09));
    }
}

/// Парусник на волнах.
fn add_ship(garland: &mut GarlandBuilder, height: f64) {
    let at = |rise: f64, z: f64| [0., height + rise, z];
    let gold = Strand::of(BulbColor::Gold).gap(0.22);
    garland.hang(&[at(1.2, -4.), at(0.2, -3.1), at(0., -1.5), at(0., 1.8), at(0.5, 3.2), at(1.5, 4.4)], gold);
    garland.hang(&[at(1.2, -4.), at(0.95, 0.), at(1.5, 4.4)], gold);
    for (mast, mast_height) in [(-2.2, 4.6), (0.2, 5.6), (2.3, 4.3)] {
        garland.hang(&[at(1., mast), at(mast_height, mast)], Strand::default().gap(0.3));
        for (level, scale) in [(0.42, 1.), (0.68, 0.78), (0.9, 0.5)] {
            let yard = height + 1. + (mast_height - 1.) * level;
            let half = 1.05 * scale;
            let sail = Strand::of(BulbColor::Cold).gap(0.2);
            garland.hang(&[[0., yard, mast - half], [0., yard + 0.05, mast + half]], sail);
            for z in [mast - half, mast + half] {
                garland.hang(&[[0., yard, z], [0., yard - 0.45, z - 0.3], [0., yard - scale, z]], sail);
            }
        }
        let flag = [[0., height + mast_height, mast], [0., height + mast_height + 0.25, mast - 0.9]];
        garland.hang(&flag, Strand::of(BulbColor::Red).gap(0.16));
    }
    for (row, color) in [(0., BulbColor::Blue), (1., BulbColor::Cyan), (2., BulbColor::Blue)] {
        let water = wave(37, 8.5 - row * 1.5, |i| height - 0.45 - row * 0.45 + 0.17 * js::sin(i * 1.05 + row * 1.7));
        garland.hang(&water, Strand::of(color).running(0.1));
    }
    for side in [1., -1.] {
        garland.add_star(at(2.6, side * 7.6), 0.9, 12, BulbColor::Cold);
        garland.add_star(at(1., side * 9.8), 0.55, 8, BulbColor::Warm);
    }
}

/// Шпиль и снежинки по бокам.
fn add_spire(garland: &mut GarlandBuilder, height: f64) {
    let at = |rise: f64, z: f64| [0., height + rise, z];
    let gold = Strand::of(BulbColor::Gold).gap(0.2);
    let outline = [at(0., -0.9), at(1.6, -0.8), at(2., -0.35), at(6.4, 0.), at(2., 0.35), at(1.6, 0.8), at(0., 0.9)];
    garland.hang(&outline, gold.running(0.12));
    garland.hang(&[at(0., -0.9), at(0., 0.9)], gold);
    garland.hang(&[at(1.6, -0.8), at(1.6, 0.8)], gold);
    for side in [1., -1.] {
        for (along, rise, radius) in [(3.6, 2.1, 1.7), (7.4, 1.2, 1.15), (10.2, 0.6, 0.75)] {
            for ray in (0..6).map(f64::from) {
                let angle = ray / 6. * TAU + PI / 6.;
                let point = |distance: f64, shift: f64| {
                    [0., height + rise + js::sin(angle + shift) * distance, side * along + js::cos(angle + shift) * distance]
                };
                garland.hang(&[point(0.1, 0.), point(radius, 0.)], Strand::of(BulbColor::Cold).gap(0.2).falling(0.5 / radius));
                let fork = [point(radius * 0.95, 0.32), point(radius * 0.62, 0.), point(radius * 0.95, -0.32)];
                garland.hang(&fork, Strand::of(BulbColor::Blue).gap(0.2));
            }
        }
    }
}
