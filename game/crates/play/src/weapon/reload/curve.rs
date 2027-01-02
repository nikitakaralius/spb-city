//! Плавная кривая через ключи без перелётов за их значения.

use shared::js;
use shared::math::Vec3;

use crate::weapon::projection::Placing;

pub type Key = (f64, Placing);

const AXES: usize = 6;
type Point = [f64; AXES];

#[derive(Clone, Debug)]
pub struct Curve {
    times: Vec<f64>,
    points: Vec<Point>,
    slopes: Vec<Point>,
}

fn slope_between(before: f64, after: f64, left: f64, right: f64) -> f64 {
    if before * after <= 0.0 {
        return 0.0;
    }
    let (before_weight, after_weight) = (2.0 * right + left, right + 2.0 * left);
    (before_weight + after_weight) / (before_weight / before + after_weight / after)
}

const fn placing([x, y, z, pitch, yaw, roll]: Point) -> Placing {
    Placing { shift: Vec3::new(x, y, z), turn: Vec3::new(pitch, yaw, roll) }
}

impl Curve {
    pub fn new(keys: &[Key]) -> Self {
        let times: Vec<f64> = keys.iter().map(|(time, _)| *time).collect();
        let points: Vec<Point> =
            keys.iter().map(|(_, Placing { shift, turn })| [shift.x, shift.y, shift.z, turn.x, turn.y, turn.z]).collect();
        let gap = |i: usize| times[i + 1] - times[i];
        let rate = |i: usize, axis: usize| (points[i + 1][axis] - points[i][axis]) / gap(i);
        let slopes = (0..points.len())
            .map(|i| {
                std::array::from_fn(|axis| {
                    if i == 0 || i == points.len() - 1 { 0.0 } else { slope_between(rate(i - 1, axis), rate(i, axis), gap(i - 1), gap(i)) }
                })
            })
            .collect();
        Self { times, points, slopes }
    }

    pub fn at(&self, time: f64) -> Placing {
        if time <= self.times[0] {
            return placing(self.points[0]);
        }
        let Some(next) = self.times.iter().position(|&at| at > time) else { return placing(self.points[self.points.len() - 1]) };
        let last = next - 1;
        let gap = self.times[next] - self.times[last];
        let part = (time - self.times[last]) / gap;
        let from = (1.0 + 2.0 * part) * js::pow(1.0 - part, 2.0);
        let leaving = part * js::pow(1.0 - part, 2.0) * gap;
        let to = part * part * (3.0 - 2.0 * part);
        let arriving = part * part * (part - 1.0) * gap;
        placing(std::array::from_fn(|axis| {
            from * self.points[last][axis]
                + leaving * self.slopes[last][axis]
                + to * self.points[next][axis]
                + arriving * self.slopes[next][axis]
        }))
    }
}

pub const fn key(time: f64, shift: Vec3, turn: Vec3) -> Key {
    (time, Placing { shift, turn })
}
