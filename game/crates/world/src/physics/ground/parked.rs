use shared::js;

/// Стоящая у тротуара машина: место от угла плитки, поворот и номер кузова с цветом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParkedCar {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub look: f64,
}

/// Стоящие машины плитки. `z` у них смотрит на юг, как в сцене.
#[derive(Clone, Debug, Default)]
pub struct ParkedCars {
    pub origin: [f64; 2],
    pub cars: Vec<ParkedCar>,
}

impl ParkedCars {
    /// Из ответа строителя плиток: по четыре числа на машину.
    pub fn new(origin: [f64; 2], packed: &[f32]) -> Self {
        let car = |numbers: &[f32; 4]| {
            let [x, z, yaw, look] = numbers.map(f64::from);
            ParkedCar { x, z, yaw, look }
        };
        Self { origin, cars: packed.as_chunks::<4>().0.iter().map(car).collect() }
    }

    /// Не пускает шаг сквозь машины. Кто уже внутри, выйти может.
    pub fn push(&self, previous: [f64; 2], to: [f64; 2]) -> [f64; 2] {
        let local = |[x, y]: [f64; 2]| [x - self.origin[0], self.origin[1] - y];
        let (at, before) = (local(to), local(previous));
        for car in &self.cars {
            let (dx, dz) = (at[0] - car.x, at[1] - car.z);
            if dx * dx + dz * dz > 8.0 {
                continue;
            }
            let (sin, cos) = (js::sin(car.yaw), js::cos(car.yaw));
            let turned = |dx: f64, dz: f64| [dx * sin + dz * cos, dx * cos - dz * sin];
            let [along, across] = turned(dx, dz);
            if along.abs() > 2.55 || across.abs() > 1.22 {
                continue;
            }
            let [was_along, was_across] = turned(before[0] - car.x, before[1] - car.z);
            if was_along.abs() < 2.54 && was_across.abs() < 1.21 {
                continue;
            }
            let [along, across] =
                if was_across.abs() >= 1.21 { [along, js::sign(was_across) * 1.23] } else { [js::sign(was_along) * 2.56, across] };
            return [self.origin[0] + car.x + along * sin + across * cos, self.origin[1] - (car.z + along * cos - across * sin)];
        }
        to
    }
}
