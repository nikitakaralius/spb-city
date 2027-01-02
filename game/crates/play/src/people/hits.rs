use shared::js::{max, min};
use shared::math::{clamp, length3};

/// Стоящий человек для пуль: середина, низ, рост и толщина.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cylinder {
    pub x: f64,
    pub z: f64,
    pub bottom: f64,
    pub height: f64,
    pub radius: f64,
}

const PARALLEL: f64 = 1e-6;

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

/// Расстояние вдоль луча до стоящего цилиндра. Строго вертикальный луч считается промахом.
pub fn hit_cylinder(from: [f64; 3], dir: [f64; 3], Cylinder { x, z, bottom, height, radius }: Cylinder) -> Option<f64> {
    let (dx, dz) = (from[0] - x, from[2] - z);
    let steep = dir[0] * dir[0] + dir[2] * dir[2];
    let approach = dx * dir[0] + dz * dir[2];
    let outside = dx * dx + dz * dz - radius * radius;
    let root = approach * approach - steep * outside;
    if steep < PARALLEL || root < 0.0 {
        return None;
    }
    let near = max(0.0, (-approach - root.sqrt()) / steep);
    let far = (-approach + root.sqrt()) / steep;
    if far < 0.0 {
        return None;
    }
    let [enter, leave] = [near, far].map(|distance| from[1] + dir[1] * distance);
    let (low, high) = (min(enter, leave), max(enter, leave));
    (high >= bottom && low <= bottom + height).then_some(near)
}

/// Расстояние вдоль луча до капсулы, натянутой от ног к голове.
pub fn hit_capsule(from: [f64; 3], dir: [f64; 3], foot: [f64; 3], head: [f64; 3], radius: f64) -> Option<f64> {
    let axis: [f64; 3] = std::array::from_fn(|i| head[i] - foot[i]);
    let gap: [f64; 3] = std::array::from_fn(|i| from[i] - foot[i]);
    let (axis_axis, axis_dir, axis_gap, dir_gap) = (dot(axis, axis), dot(axis, dir), dot(axis, gap), dot(dir, gap));
    let flat = axis_axis - axis_dir * axis_dir;
    let along = clamp(if flat > PARALLEL { (axis_gap - axis_dir * dir_gap) / flat } else { 0.0 }, 0.0, 1.0);
    let distance = along * axis_dir - dir_gap;
    if distance < 0.0 {
        return None;
    }
    let [x, y, z]: [f64; 3] = std::array::from_fn(|i| gap[i] + dir[i] * distance - axis[i] * along);
    let miss = length3(x, y, z);
    (miss < radius).then(|| max(0.0, distance - (radius * radius - miss * miss).sqrt()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: Cylinder = Cylinder { x: 0.0, z: 0.0, bottom: 0.0, height: 2.0, radius: 0.5 };
    const EAST: [f64; 3] = [1.0, 0.0, 0.0];
    const SOUTH: [f64; 3] = [0.0, 0.0, 1.0];

    #[test]
    fn hit_cylinder_from_every_side_returns_distance() {
        for (name, from, dir, expected) in [
            ("straight", [-3.0, 1.0, 0.0], EAST, Some(2.5)),
            ("from inside", [0.0, 1.0, 0.0], EAST, Some(0.0)),
            ("aside", [-3.0, 1.0, 0.6], EAST, None),
            ("above", [-3.0, 2.1, 0.0], EAST, None),
            ("below", [-3.0, -0.1, 0.0], EAST, None),
            ("away", [3.0, 1.0, 0.0], EAST, None),
            ("straight down", [0.0, 5.0, 0.0], [0.0, -1.0, 0.0], None),
        ] {
            // Act
            let distance = hit_cylinder(from, dir, POST);

            // Assert
            assert_eq!(distance, expected, "{name}");
        }
    }

    #[test]
    fn hit_capsule_from_every_side_returns_distance() {
        for (name, from, dir, expected) in [
            ("across", [1.0, 0.0, -3.0], SOUTH, Some(2.5)),
            ("along axis", [-3.0, 0.0, 0.0], EAST, Some(2.5)),
            ("past head", [2.6, 0.0, -3.0], SOUTH, None),
            ("away", [1.0, 0.0, 3.0], SOUTH, None),
            ("from inside", [1.0, 0.0, -0.1], SOUTH, Some(0.0)),
        ] {
            // Act
            let distance = hit_capsule(from, dir, [0.0; 3], [2.0, 0.0, 0.0], 0.5);

            // Assert
            assert_eq!(distance, expected, "{name}");
        }
    }
}
