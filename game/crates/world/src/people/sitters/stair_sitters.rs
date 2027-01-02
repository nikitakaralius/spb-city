use std::f64::consts::PI;
use std::sync::LazyLock;

use render::water::sin_hash;
use shared::js::{atan2, cos, round, sin};

use super::Sitter;
use crate::people::clips::Clip;
use crate::people::crowd::person::{Act, People, Person};

/// Место на ступенях.
struct StairSeat {
    place: [f64; 2],
    top: f64,
    yaw: f64,
    /// От 0 до 1: кто и как часто здесь сидит.
    variation: f64,
}

/// Лестница со своей серединой и поворотом.
struct Stairs {
    origin: [f64; 2],
    cosine: f64,
    sine: f64,
}

impl Stairs {
    fn new(x: f64, y: f64, degrees: f64) -> Self {
        let angle = (degrees * PI) / 180.0;
        Self { origin: [x, y], cosine: cos(angle), sine: sin(angle) }
    }

    fn seat(&self, [u, v]: [f64; 2], [face_u, face_v]: [f64; 2], top: f64, number: f64) -> StairSeat {
        let Self { origin: [x, y], cosine, sine } = *self;
        let variation = sin_hash(x + number * 7.3, number);
        StairSeat {
            place: [x + u * cosine + v * sine, y + u * sine - v * cosine],
            top,
            yaw: atan2(face_u * cosine + face_v * sine, face_u * sine - face_v * cosine) + (variation - 0.5) * 0.5,
            variation,
        }
    }
}

/// Ступени Исаакиевского и Казанского соборов.
static STAIR_SEATS: LazyLock<Vec<StairSeat>> = LazyLock::new(|| {
    let mut seats = Vec::new();
    let isaac = Stairs::new(-624.3, 494.2, 31.0);
    for side in [1.0, -1.0] {
        for i in 0..17 {
            let i = f64::from(i);
            let step = 3.0 + (sin_hash(i, side + 5.0) * 9.0).floor();
            let along = (i - 8.0) * 2.3 + (sin_hash(i, side) - 0.5);
            let number = seats.len() as f64;
            seats.push(isaac.seat([side * (48.1 + (13.0 - step) * 0.42), along], [side, 0.0], step * 0.2 + 0.22, number));
        }
    }
    let second = Stairs::new(-538.5, -552.3, 36.6);
    for side in [1.0, -1.0] {
        for slot in [-5.0, -4.8, -3.7, 3.4, 4.0, 4.2] {
            let number = seats.len() as f64;
            seats.push(second.seat([slot * 9.6, side * 45.98], [0.0, side], 0.5, number));
            seats.push(second.seat([side * 51.98, slot * 7.6], [side, 0.0], 0.5, number + 1.0));
        }
    }
    seats
});

/// Насколько человек ниже верха ступени.
const SEAT_DROP: f64 = 0.68;

fn stair_sitter(people: &mut People, seat: &StairSeat, threshold: f64) -> Sitter {
    let [x, y] = seat.place;
    let clip = [Clip::Stair, Clip::StairPhone, Clip::StairTalk, Clip::Stair][(seat.variation * 37.0).floor() as usize % 4];
    let person = Person { is_sitting: true, act: Some(Act::forever(clip)), ..Person::new(sin_hash(x, y), 0.94) };
    Sitter::new(people, person.at(x, y, seat.top - SEAT_DROP, seat.yaw), threshold)
}

/// Сидящие на лестницах и спусках рядом с точкой.
pub fn stair_sitters_near(people: &mut People, [x, y]: [f64; 2], stairs: &[&[f32]]) -> Vec<Sitter> {
    let is_near = |seat: &&StairSeat| (seat.place[0] - x).abs() < 130.0 && (seat.place[1] - y).abs() < 130.0 && seat.variation < 0.8;
    let mut sitters: Vec<Sitter> =
        STAIR_SEATS.iter().filter(is_near).map(|seat| stair_sitter(people, seat, seat.variation * 1.2)).collect();
    let descents = stairs.iter().flat_map(|stairs| stairs.as_chunks::<4>().0);
    for [foot_x, foot_y, direction_x, direction_y] in descents.map(|row| row.map(f64::from)) {
        let (base_x, base_y) = (foot_x - direction_x * 2.1, foot_y - direction_y * 2.1);
        let spot = sin_hash(round(base_x), round(base_y));
        for place in 0..4 {
            let number = f64::from(place);
            let variation = sin_hash(spot * 91.0 + number, number + 3.0);
            if variation > 0.62 {
                continue;
            }
            let side = if place % 2 == 1 { 1.0 } else { -1.0 };
            let step = f64::from(1 + place / 2 * 3);
            let across = side * (2.8 + step * 0.42 + 0.2);
            let out = 0.55 + variation * 2.6;
            let seat = StairSeat {
                place: [base_x - direction_y * across + direction_x * out, base_y + direction_x * across + direction_y * out],
                top: -0.02 - step * 0.19,
                yaw: atan2(-direction_y * side, direction_x * side) + (variation - 0.3) * 0.5,
                variation,
            };
            sitters.push(stair_sitter(people, &seat, variation * 1.4));
        }
    }
    sitters
}
