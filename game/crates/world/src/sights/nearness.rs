use shared::js;
use shared::math::length2;

/// Откуда смотрит игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewer {
    pub x: f64,
    pub y: f64,
    pub eye_height: f64,
    pub yaw: f64,
}

/// Куда игрок сейчас перенесётся и в каком круге там нужны подробные виды.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Aim {
    pub at: [f64; 2],
    pub radius: f64,
}

/// От и до по x, по высоте, по z.
pub(super) type Bounds = [f64; 6];

pub(super) fn ground_distance([min_x, max_x, _, _, min_z, max_z]: &Bounds, [x, y]: [f64; 2]) -> f64 {
    distance_to_rectangle(&[*min_x, *max_x, *min_z, *max_z], [x, y])
}

/// Прямоугольник: от и до по x, от и до по z.
pub(super) fn distance_to_rectangle([min_x, max_x, min_z, max_z]: &[f64; 4], [x, y]: [f64; 2]) -> f64 {
    length2(js::max(js::max(0.0, min_x - x), x - max_x), js::max(js::max(0.0, min_z + y), -y - max_z))
}

impl Viewer {
    pub(super) fn distance_to(&self, [min_x, max_x, min_y, max_y, min_z, max_z]: &Bounds) -> f64 {
        let outside = |min: f64, max: f64, value: f64| js::max(js::max(0.0, min - value), value - max);
        shared::math::length3(
            outside(*min_x, *max_x, self.x),
            outside(*min_y, *max_y, self.eye_height),
            js::max(js::max(0.0, min_z + self.y), -self.y - max_z),
        )
    }
}

/// Насколько памятники близко к игроку или к месту, куда он переносится.
#[derive(Debug, Default)]
pub(super) struct Nearness {
    pub viewer: Viewer,
    pub aim: Option<Aim>,
    /// где и когда мерили скорость
    last: Option<([f64; 2], f64)>,
    velocity: [f64; 2],
}

impl Nearness {
    pub fn distance_to(&self, bounds: &Bounds) -> f64 {
        let distance = self.viewer.distance_to(bounds);
        self.aim.map_or(distance, |aim| js::min(distance, ground_distance(bounds, aim.at)))
    }

    /// То, что за спиной, подождёт.
    pub fn behind_penalty(&self, bounds: &Bounds) -> f64 {
        if self.aim.is_some() {
            return 0.0;
        }
        let dx = (bounds[0] + bounds[1]) / 2.0 - self.viewer.x;
        let dy = -(bounds[4] + bounds[5]) / 2.0 - self.viewer.y;
        if dx * js::sin(self.viewer.yaw) + dy * js::cos(self.viewer.yaw) < -20.0 { 150.0 } else { 0.0 }
    }

    pub fn is_rectangle_near(&self, rectangle: &[f64; 4], radius: f64) -> bool {
        let is_near = |at| distance_to_rectangle(rectangle, at) < radius;
        is_near([self.viewer.x, self.viewer.y]) || self.aim.is_some_and(|aim| is_near(aim.at))
    }

    /// Расстояние через четыре секунды при нынешней скорости или сейчас, если оно меньше.
    pub fn soon_distance(&self, bounds: &Bounds) -> f64 {
        const AHEAD: f64 = 4.0;
        let soon = [self.viewer.x + self.velocity[0] * AHEAD, self.viewer.y + self.velocity[1] * AHEAD];
        js::min(self.distance_to(bounds), ground_distance(bounds, soon))
    }

    /// now: миллисекунды.
    pub fn track_velocity(&mut self, now: f64) {
        let at = [self.viewer.x, self.viewer.y];
        if let Some((last, moment)) = self.last {
            if now - moment < 150.0 {
                return;
            }
            let seconds = (now - moment) / 1000.0;
            let [dx, dy] = [at[0] - last[0], at[1] - last[1]];
            let has_jumped = length2(dx, dy) > 120.0 * js::max(1.0, seconds);
            self.velocity = if has_jumped || seconds > 3.0 { [0.0; 2] } else { [dx / seconds, dy / seconds] };
        }
        self.last = Some((at, now));
    }
}
