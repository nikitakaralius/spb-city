use std::f64::consts::PI;

use shared::city::hash01;
use shared::js::{cos, round, sin};

use super::{Chair, Child, Sitter};
use crate::people::clips::Clip;
use crate::people::crowd::person::{Act, People, Person};

/// Мебель одной подробной плитки.
#[derive(Clone, Copy, Debug)]
pub struct SittingTile<'a> {
    pub index: usize,
    /// Меняется, когда плитку собрали заново или поменяли на ней вещи.
    pub revision: u64,
    pub origin: [f64; 2],
    /// Скамейки и площадки: по восемь чисел, место в сцене плитки и поворот.
    pub benches: &'a [f32],
    pub playgrounds: &'a [f32],
    /// Места в уличных кафе: x, y, высота, курс.
    pub seats: &'a [f32],
    /// Вещи, которые можно сдвинуть: вид, x, y, курс, жребий.
    pub loose: &'a [f32],
}

/// Сидящие и препятствия одной плитки.
#[derive(Clone, Debug)]
pub struct TileSitters {
    revision: u64,
    is_winter: bool,
    pub sitters: Vec<Sitter>,
    pub obstacles: Vec<[f64; 3]>,
}

/// Вид подвижной вещи: стул.
const CHAIR: usize = 3;
/// Радиус подвижных вещей по виду.
const LOOSE_RADII: [f64; 7] = [0.45, 0.4, 0.3, 0.5, 1.15, 0.0, 0.5];

fn rows<const SIZE: usize>(numbers: &[f32]) -> impl Iterator<Item = [f64; SIZE]> {
    numbers.as_chunks::<SIZE>().0.iter().map(|row| row.map(f64::from))
}

fn bench_sitters(people: &mut People, tile: &SittingTile<'_>, sitters: &mut Vec<Sitter>) {
    for [east, _, north, angle, ..] in rows::<8>(tile.benches) {
        let (x, y) = (tile.origin[0] + east, tile.origin[1] - north);
        let roll = hash01(round(x * 3.0), round(y * 3.0));
        let count = if roll > 0.36 {
            0
        } else if roll < 0.13 {
            2
        } else {
            1
        };
        for place in 0..count {
            let is_second = place == 1;
            let (along, turn) = match (count, is_second) {
                (2, true) => (0.46, -0.3),
                (2, false) => (-0.4, 0.3),
                _ => (((roll * 77.0) % 1.0) * 0.8 - 0.4, 0.0),
            };
            let seed = hash01(round(x * 5.0) + place as f64, round(y * 5.0) + 9.0);
            let person = Person { is_sitting: true, sits_in_pair: count > 1, ..Person::new(seed, 0.94) }.at(
                x + cos(angle) * along + sin(angle) * 0.02,
                y + sin(angle) * along - cos(angle) * 0.02,
                0.0,
                PI - angle + turn,
            );
            sitters.push(Sitter::new(people, person, roll / 0.36));
        }
    }
}

fn playing_children(people: &mut People, tile: &SittingTile<'_>, sitters: &mut Vec<Sitter>) {
    for [east, _, north, ..] in rows::<8>(tile.playgrounds) {
        let (x, y) = (tile.origin[0] + east, tile.origin[1] - north);
        let roll = hash01(round(x), round(y));
        if roll > 0.88 {
            continue;
        }
        for index in 0..if (roll * 9.0) % 1.0 > 0.5 { 3 } else { 2 } {
            let seed = (roll * 13.0 + index as f64 * 0.31) % 1.0;
            let person = Person { x, y, speed: 1.7, is_playing: true, ..Person::new(seed, 0.6 + 0.09 * index as f64) };
            let sitter = Sitter::new(people, person, 0.4 + roll * 0.5);
            sitters.push(Sitter { child: Some(Child { center: [x, y], index }), ..sitter });
        }
    }
}

fn cafe_sitter(people: &mut People, [x, y, z, yaw]: [f64; 4], roll: f64) -> Sitter {
    let clip = [Clip::SitTalk, Clip::SitPhone, Clip::Sit, Clip::SitTalk][((roll * 29.0) % 4.0) as usize];
    let seed = hash01(round(x * 9.0), round(y * 7.0));
    let person = Person { is_sitting: true, act: Some(Act::forever(clip)), ..Person::new(seed, 0.94) }.at(x, y, z, yaw);
    Sitter { is_in_cafe: true, ..Sitter::new(people, person, 0.2 + roll) }
}

impl TileSitters {
    pub(super) fn fits(&self, tile: &SittingTile<'_>, is_winter: bool) -> bool {
        (self.revision, self.is_winter) == (tile.revision, is_winter)
    }

    /// Люди на скамейках, площадках и в кафе одной плитки.
    pub(super) fn collect(people: &mut People, tile: &SittingTile<'_>, is_winter: bool) -> Self {
        let (mut sitters, mut obstacles) = (Vec::new(), Vec::new());
        bench_sitters(people, tile, &mut sitters);
        playing_children(people, tile, &mut sitters);
        for [east, north, height, yaw] in rows::<4>(if is_winter { &[] } else { tile.seats }) {
            let (x, y) = (tile.origin[0] + east, tile.origin[1] + north);
            let roll = hash01(round(x * 5.0), round(y * 5.0));
            obstacles.push([x, y, 0.5]);
            if roll <= 0.62 {
                sitters.push(cafe_sitter(people, [x, y, height - 0.14, yaw], roll));
            }
        }
        for (index, [kind, x, y, yaw, roll]) in rows::<5>(tile.loose).enumerate() {
            let kind = kind as usize;
            let is_put_away = is_winter && matches!(kind, 1 | 3 | 4);
            if (kind < 5 || kind == 6) && !is_put_away {
                obstacles.push([x, y, LOOSE_RADII[kind]]);
            }
            if kind == CHAIR && roll <= 0.45 {
                let chair = Some(Chair { tile: tile.index, index });
                sitters.push(Sitter { chair, ..cafe_sitter(people, [x, y, -0.14, yaw], roll) });
            }
        }
        Self { revision: tile.revision, is_winter, sitters, obstacles }
    }
}
