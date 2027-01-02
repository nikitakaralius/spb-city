use crate::js;

/// Ограничивает число отрезком. NaN остаётся NaN.
pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

pub fn clamp01(x: f64) -> f64 {
    clamp(x, 0.0, 1.0)
}

/// Число между `from` и `to`: 0 даёт `from`, 1 даёт `to`.
pub fn lerp(from: f64, to: f64, t: f64) -> f64 {
    from + (to - from) * t
}

/// Дробная часть, у отрицательных тоже от 0 до 1.
pub fn fract(x: f64) -> f64 {
    x - x.floor()
}

/// Угол в градусах от -180 до 180.
pub fn wrap_degrees(angle: f64) -> f64 {
    (((angle + 180.0) % 360.0) + 360.0) % 360.0 - 180.0
}

/// Угол в радианах от -π до π.
pub fn wrap_angle(angle: f64) -> f64 {
    js::atan2(js::sin(angle), js::cos(angle))
}

/// Поворот из `from` в `to` в градусах по короткой дуге.
pub fn lerp_degrees(from: f64, to: f64, t: f64) -> f64 {
    from + (((to - from) % 360.0 + 540.0) % 360.0 - 180.0) * t
}

/// `vectorLength(x, y)`: не то же, что `js::hypot`.
pub fn length2(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

pub fn length3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}
