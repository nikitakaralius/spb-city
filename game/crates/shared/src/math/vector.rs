use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign};

use crate::js;

macro_rules! sum {
    ($first:expr $(, $rest:expr)*) => { $first $(+ $rest)* };
}

macro_rules! vector {
    ($(#[$doc:meta])* $name:ident, $size:literal, $($axis:ident $index:literal),+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
        pub struct $name {
            $(pub $axis: f64,)+
        }

        impl $name {
            pub const ZERO: Self = Self { $($axis: 0.0,)+ };
            pub const ONE: Self = Self { $($axis: 1.0,)+ };

            pub const fn new($($axis: f64),+) -> Self {
                Self { $($axis,)+ }
            }

            pub const fn splat(value: f64) -> Self {
                Self { $($axis: value,)+ }
            }

            pub const fn to_array(self) -> [f64; $size] {
                [$(self.$axis,)+]
            }

            /// Первые числа среза.
            pub fn from_slice(values: &[f64]) -> Self {
                Self { $($axis: values[$index],)+ }
            }

            pub fn map(self, run: impl Fn(f64) -> f64) -> Self {
                Self { $($axis: run(self.$axis),)+ }
            }

            pub fn dot(self, other: Self) -> f64 {
                sum!($(self.$axis * other.$axis),+)
            }

            pub fn length_squared(self) -> f64 {
                self.dot(self)
            }

            pub fn length(self) -> f64 {
                self.length_squared().sqrt()
            }

            /// Единичной длины. Нулевой остаётся нулевым.
            pub fn normalized(self) -> Self {
                self / js::or(self.length(), 1.0)
            }

            pub fn with_length(self, length: f64) -> Self {
                self.normalized() * length
            }

            pub fn lerp(self, other: Self, t: f64) -> Self {
                Self { $($axis: self.$axis + (other.$axis - self.$axis) * t,)+ }
            }

            pub fn distance_squared(self, other: Self) -> f64 {
                (self - other).length_squared()
            }

            pub fn distance(self, other: Self) -> f64 {
                self.distance_squared(other).sqrt()
            }

            pub fn min(self, other: Self) -> Self {
                Self { $($axis: js::min(self.$axis, other.$axis),)+ }
            }

            pub fn max(self, other: Self) -> Self {
                Self { $($axis: js::max(self.$axis, other.$axis),)+ }
            }

            pub fn clamp(self, low: Self, high: Self) -> Self {
                low.max(high.min(self))
            }
        }

        impl Add for $name {
            type Output = Self;
            fn add(self, other: Self) -> Self {
                Self { $($axis: self.$axis + other.$axis,)+ }
            }
        }

        impl Sub for $name {
            type Output = Self;
            fn sub(self, other: Self) -> Self {
                Self { $($axis: self.$axis - other.$axis,)+ }
            }
        }

        /// Покомпонентно.
        impl Mul for $name {
            type Output = Self;
            fn mul(self, other: Self) -> Self {
                Self { $($axis: self.$axis * other.$axis,)+ }
            }
        }

        impl Mul<f64> for $name {
            type Output = Self;
            fn mul(self, scalar: f64) -> Self {
                Self { $($axis: self.$axis * scalar,)+ }
            }
        }

        /// Как в three: умножение на обратное число, последний бит не тот, что у деления.
        impl Div<f64> for $name {
            type Output = Self;
            fn div(self, scalar: f64) -> Self {
                self * (1.0 / scalar)
            }
        }

        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self { $($axis: -self.$axis,)+ }
            }
        }

        impl AddAssign for $name {
            fn add_assign(&mut self, other: Self) {
                *self = *self + other;
            }
        }

        impl SubAssign for $name {
            fn sub_assign(&mut self, other: Self) {
                *self = *self - other;
            }
        }

        impl MulAssign<f64> for $name {
            fn mul_assign(&mut self, scalar: f64) {
                *self = *self * scalar;
            }
        }

        impl Index<usize> for $name {
            type Output = f64;
            fn index(&self, index: usize) -> &f64 {
                match index {
                    $($index => &self.$axis,)+
                    _ => panic!("у вектора нет оси {index}"),
                }
            }
        }

        impl IndexMut<usize> for $name {
            fn index_mut(&mut self, index: usize) -> &mut f64 {
                match index {
                    $($index => &mut self.$axis,)+
                    _ => panic!("у вектора нет оси {index}"),
                }
            }
        }

        impl From<[f64; $size]> for $name {
            fn from([$($axis),+]: [f64; $size]) -> Self {
                Self { $($axis,)+ }
            }
        }

        impl From<$name> for [f64; $size] {
            fn from(vector: $name) -> Self {
                vector.to_array()
            }
        }
    };
}

vector!(Vec2, 2, x 0, y 1);
vector!(Vec3, 3, x 0, y 1, z 2);
vector!(Vec4, 4, x 0, y 1, z 2, w 3);

impl Vec2 {
    /// Поворот вокруг точки против часовой стрелки.
    pub fn rotated_around(self, center: Self, angle: f64) -> Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        let (x, y) = (self.x - center.x, self.y - center.y);
        Self::new(x * c - y * s + center.x, x * s + y * c + center.y)
    }
}

impl Vec3 {
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    pub fn cross(self, other: Self) -> Self {
        Self::new(self.y * other.z - self.z * other.y, self.z * other.x - self.x * other.z, self.x * other.y - self.y * other.x)
    }

    pub const fn extend(self, w: f64) -> Vec4 {
        Vec4::new(self.x, self.y, self.z, w)
    }

    /// Угол между направлениями в радианах.
    pub fn angle_to(self, other: Self) -> f64 {
        let denominator = (self.length_squared() * other.length_squared()).sqrt();
        if denominator == 0.0 {
            return std::f64::consts::FRAC_PI_2;
        }
        js::acos(js::max(-1.0, js::min(1.0, self.dot(other) / denominator)))
    }

    /// Составляющая вдоль `other`.
    pub fn project_on(self, other: Self) -> Self {
        let denominator = other.length_squared();
        if denominator == 0.0 { Self::ZERO } else { other * (other.dot(self) / denominator) }
    }

    /// Отражение от плоскости с единичной нормалью.
    pub fn reflect(self, normal: Self) -> Self {
        self - normal * (2.0 * self.dot(normal))
    }
}

impl Vec4 {
    pub const fn truncate(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }
}
