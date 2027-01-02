//! Числа как в JavaScript: `Math`, переводы в типизированные массивы, запись числа текстом.

mod bits;
mod fused;
#[allow(clippy::excessive_precision)]
mod ieee754;
mod text;
#[allow(clippy::excessive_precision)]
mod trig;

pub use ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log1p, log2, log10, pow, sin, sinh, tan, tanh,
};
pub use text::{to_fixed, to_text};

/// `Math.hypot`: с компенсацией ошибки, поэтому не равен `(x * x + y * y).sqrt()`.
pub fn hypot(values: &[f64]) -> f64 {
    if values.iter().any(|value| value.is_infinite()) {
        return f64::INFINITY;
    }
    let most = values.iter().fold(0.0, |most, value| max(most, value.abs()));
    if most == 0.0 || most.is_nan() {
        return most;
    }
    let (mut sum, mut compensation) = (0.0, 0.0);
    for value in values {
        let part = value.abs() / most;
        let summand = part * part - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    f64::sqrt(sum) * most
}

/// `Math.max`: NaN заразен, 0 больше -0.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || (a == b && b.is_sign_negative()) {
        a
    } else {
        b
    }
}

/// `Math.min(high, Math.max(low, value))`.
pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    min(high, max(low, value))
}

/// `Math.min`: NaN заразен, -0 меньше 0.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}

/// `Math.round`: половины вверх, знак нуля сохраняется.
pub fn round(x: f64) -> f64 {
    let up = x.ceil();
    if up - 0.5 > x { up - 1.0 } else { up }
}

/// `Math.sign`: у нуля и NaN возвращает их самих.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// `Math.fround` и запись в `Float32Array`.
pub fn fround(x: f64) -> f64 {
    f64::from(x as f32)
}

/// `x | 0` и запись в `Int32Array`.
pub fn int32(x: f64) -> i32 {
    if x.abs() < 9.2e18 { x as i64 as i32 } else { (x % 4294967296.0) as i64 as i32 }
}

/// `x >>> 0` и запись в `Uint32Array`.
pub fn uint32(x: f64) -> u32 {
    int32(x) as u32
}

/// `Math.imul` от двух дробных чисел. Если числа уже целые, хватает `wrapping_mul`.
pub fn imul(a: f64, b: f64) -> i32 {
    int32(a).wrapping_mul(int32(b))
}

/// Запись в `Int8Array`.
pub fn to_i8(x: f64) -> i8 {
    int32(x) as i8
}

/// Запись в `Uint8Array`.
pub fn to_u8(x: f64) -> u8 {
    int32(x) as u8
}

/// Запись в `Int16Array`.
pub fn to_i16(x: f64) -> i16 {
    int32(x) as i16
}

/// Запись в `Uint16Array`.
pub fn to_u16(x: f64) -> u16 {
    int32(x) as u16
}

/// Запись в `Uint8ClampedArray`: края прижимаются, половины к чётному.
pub fn clamped_u8(x: f64) -> u8 {
    x.round_ties_even() as u8
}

/// `value || spare` для числа: запасное берётся вместо нуля и NaN.
pub fn or(value: f64, spare: f64) -> f64 {
    if value == 0.0 || value.is_nan() { spare } else { value }
}
