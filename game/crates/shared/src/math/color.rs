use std::ops::{Add, Mul};

use super::scalar::clamp;
use crate::js;

/// Цвет в линейном пространстве, как у three: именно в нём считают шейдеры.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl Default for Color {
    fn default() -> Self {
        Self::WHITE
    }
}

pub fn srgb_to_linear(c: f64) -> f64 {
    if c < 0.04045 { c * 0.0773993808 } else { js::pow(c * 0.9478672986 + 0.0521327014, 2.4) }
}

pub fn linear_to_srgb(c: f64) -> f64 {
    if c < 0.0031308 { c * 12.92 } else { 1.055 * js::pow(c, 0.41666) - 0.055 }
}

impl Color {
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0);

    /// Доли уже в линейном пространстве: `setRGB` без перевода.
    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    pub const fn to_array(self) -> [f64; 3] {
        [self.r, self.g, self.b]
    }

    pub fn map(self, run: impl Fn(f64) -> f64) -> Self {
        Self::new(run(self.r), run(self.g), run(self.b))
    }

    /// Доли в sRGB, как на экране.
    pub fn from_srgb(r: f64, g: f64, b: f64) -> Self {
        Self::new(r, g, b).map(srgb_to_linear)
    }

    /// Привычная запись 0xrrggbb: `new Color(0xffcc00)`.
    pub fn from_hex(hex: u32) -> Self {
        let share = |shift: u32| f64::from(hex >> shift & 255) / 255.0;
        Self::from_srgb(share(16), share(8), share(0))
    }

    pub fn to_srgb(self) -> Self {
        self.map(linear_to_srgb)
    }

    pub fn to_hex(self) -> u32 {
        let Self { r, g, b } = self.to_srgb();
        let byte = |share: f64| js::round(clamp(share * 255.0, 0.0, 255.0)) as u32;
        byte(r) << 16 | byte(g) << 8 | byte(b)
    }

    pub fn lerp(self, other: Self, t: f64) -> Self {
        let mix = |from: f64, to: f64| from + (to - from) * t;
        Self::new(mix(self.r, other.r), mix(self.g, other.g), mix(self.b, other.b))
    }
}

impl Mul for Color {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(self.r * other.r, self.g * other.g, self.b * other.b)
    }
}

impl Mul<f64> for Color {
    type Output = Self;
    fn mul(self, scalar: f64) -> Self {
        self.map(|share| share * scalar)
    }
}

impl Add for Color {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.r + other.r, self.g + other.g, self.b + other.b)
    }
}
