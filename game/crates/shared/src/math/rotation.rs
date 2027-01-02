use std::ops::Mul;

use super::{Mat4, Vec3};
use crate::js;

/// Порядок осей при повороте.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EulerOrder {
    #[default]
    XYZ,
    YXZ,
    ZXY,
    ZYX,
    YZX,
    XZY,
}

/// Поворот тремя углами в радианах.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Euler {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub order: EulerOrder,
}

impl Euler {
    pub const fn new(x: f64, y: f64, z: f64, order: EulerOrder) -> Self {
        Self { x, y, z, order }
    }

    /// Углы из матрицы без масштаба.
    pub fn from_matrix(m: &Mat4, order: EulerOrder) -> Self {
        let te = &m.elements;
        let (m11, m12, m13) = (te[0], te[4], te[8]);
        let (m21, m22, m23) = (te[1], te[5], te[9]);
        let (m31, m32, m33) = (te[2], te[6], te[10]);
        let unit = |value: f64| js::max(-1.0, js::min(1.0, value));
        let is_free = |value: f64| value.abs() < 0.9999999;
        let (x, y, z) = match order {
            EulerOrder::XYZ => {
                let y = js::asin(unit(m13));
                if is_free(m13) { (js::atan2(-m23, m33), y, js::atan2(-m12, m11)) } else { (js::atan2(m32, m22), y, 0.0) }
            }
            EulerOrder::YXZ => {
                let x = js::asin(-unit(m23));
                if is_free(m23) { (x, js::atan2(m13, m33), js::atan2(m21, m22)) } else { (x, js::atan2(-m31, m11), 0.0) }
            }
            EulerOrder::ZXY => {
                let x = js::asin(unit(m32));
                if is_free(m32) { (x, js::atan2(-m31, m33), js::atan2(-m12, m22)) } else { (x, 0.0, js::atan2(m21, m11)) }
            }
            EulerOrder::ZYX => {
                let y = js::asin(-unit(m31));
                if is_free(m31) { (js::atan2(m32, m33), y, js::atan2(m21, m11)) } else { (0.0, y, js::atan2(-m12, m22)) }
            }
            EulerOrder::YZX => {
                let z = js::asin(unit(m21));
                if is_free(m21) { (js::atan2(-m23, m22), js::atan2(-m31, m11), z) } else { (0.0, js::atan2(m13, m33), z) }
            }
            EulerOrder::XZY => {
                let z = js::asin(-unit(m12));
                if is_free(m12) { (js::atan2(m32, m22), js::atan2(m13, m11), z) } else { (js::atan2(-m23, m33), 0.0, z) }
            }
        };
        Self { x, y, z, order }
    }

    pub fn from_quat(q: Quat, order: EulerOrder) -> Self {
        Self::from_matrix(&Mat4::from(q), order)
    }
}

/// Поворот кватернионом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Default for Quat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl From<Euler> for Quat {
    fn from(euler: Euler) -> Self {
        let Euler { x, y, z, order } = euler;
        let (c1, c2, c3) = (js::cos(x / 2.0), js::cos(y / 2.0), js::cos(z / 2.0));
        let (s1, s2, s3) = (js::sin(x / 2.0), js::sin(y / 2.0), js::sin(z / 2.0));
        let (x, other_x) = (s1 * c2 * c3, c1 * s2 * s3);
        let (y, other_y) = (c1 * s2 * c3, s1 * c2 * s3);
        let (z, other_z) = (c1 * c2 * s3, s1 * s2 * c3);
        let (w, other_w) = (c1 * c2 * c3, s1 * s2 * s3);
        match order {
            EulerOrder::XYZ => Self::new(x + other_x, y - other_y, z + other_z, w - other_w),
            EulerOrder::YXZ => Self::new(x + other_x, y - other_y, z - other_z, w + other_w),
            EulerOrder::ZXY => Self::new(x - other_x, y + other_y, z + other_z, w - other_w),
            EulerOrder::ZYX => Self::new(x - other_x, y + other_y, z - other_z, w + other_w),
            EulerOrder::YZX => Self::new(x + other_x, y + other_y, z - other_z, w - other_w),
            EulerOrder::XZY => Self::new(x - other_x, y - other_y, z + other_z, w + other_w),
        }
    }
}

impl Quat {
    pub const IDENTITY: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    pub const fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }

    pub const fn to_array(self) -> [f64; 4] {
        [self.x, self.y, self.z, self.w]
    }

    /// Ось единичной длины, угол в радианах.
    pub fn from_axis_angle(axis: Vec3, angle: f64) -> Self {
        let half = angle / 2.0;
        let s = js::sin(half);
        Self::new(axis.x * s, axis.y * s, axis.z * s, js::cos(half))
    }

    /// Поворот из матрицы без масштаба.
    pub fn from_matrix(m: &Mat4) -> Self {
        let te = &m.elements;
        let (m11, m12, m13) = (te[0], te[4], te[8]);
        let (m21, m22, m23) = (te[1], te[5], te[9]);
        let (m31, m32, m33) = (te[2], te[6], te[10]);
        let trace = m11 + m22 + m33;
        if trace > 0.0 {
            let s = 0.5 / (trace + 1.0).sqrt();
            Self::new((m32 - m23) * s, (m13 - m31) * s, (m21 - m12) * s, 0.25 / s)
        } else if m11 > m22 && m11 > m33 {
            let s = 2.0 * (1.0 + m11 - m22 - m33).sqrt();
            Self::new(0.25 * s, (m12 + m21) / s, (m13 + m31) / s, (m32 - m23) / s)
        } else if m22 > m33 {
            let s = 2.0 * (1.0 + m22 - m11 - m33).sqrt();
            Self::new((m12 + m21) / s, 0.25 * s, (m23 + m32) / s, (m13 - m31) / s)
        } else {
            let s = 2.0 * (1.0 + m33 - m11 - m22).sqrt();
            Self::new((m13 + m31) / s, (m23 + m32) / s, 0.25 * s, (m21 - m12) / s)
        }
    }

    /// Кратчайший поворот из одного единичного направления в другое.
    pub fn between(from: Vec3, to: Vec3) -> Self {
        let r = from.dot(to) + 1.0;
        let axis = if r >= 1e-8 {
            return Self::from_parts(from.cross(to), r).normalized();
        } else if from.x.abs() > from.z.abs() {
            Vec3::new(-from.y, from.x, 0.0)
        } else {
            Vec3::new(0.0, -from.z, from.y)
        };
        Self::from_parts(axis, 0.0).normalized()
    }

    fn from_parts(axis: Vec3, w: f64) -> Self {
        Self::new(axis.x, axis.y, axis.z, w)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> Self {
        let length = self.length();
        if length == 0.0 {
            return Self::IDENTITY;
        }
        let scale = 1.0 / length;
        Self::new(self.x * scale, self.y * scale, self.z * scale, self.w * scale)
    }

    /// Обратный поворот для единичного кватерниона.
    pub fn inverse(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, self.w)
    }

    pub fn angle_to(self, other: Self) -> f64 {
        2.0 * js::acos(js::max(-1.0, js::min(1.0, self.dot(other))).abs())
    }

    pub fn slerp(self, other: Self, t: f64) -> Self {
        let mut dot = self.dot(other);
        let mut to = other;
        if dot < 0.0 {
            to = Self::new(-to.x, -to.y, -to.z, -to.w);
            dot = -dot;
        }
        let mix = |s: f64, t: f64| Self::new(self.x * s + to.x * t, self.y * s + to.y * t, self.z * s + to.z * t, self.w * s + to.w * t);
        let s = 1.0 - t;
        if dot < 0.9995 {
            let theta = js::acos(dot);
            let sin = js::sin(theta);
            mix(js::sin(s * theta) / sin, js::sin(t * theta) / sin)
        } else {
            mix(s, t).normalized()
        }
    }

    pub fn rotate(self, v: Vec3) -> Vec3 {
        let Self { x: qx, y: qy, z: qz, w: qw } = self;
        let Vec3 { x: vx, y: vy, z: vz } = v;
        let tx = 2.0 * (qy * vz - qz * vy);
        let ty = 2.0 * (qz * vx - qx * vz);
        let tz = 2.0 * (qx * vy - qy * vx);
        Vec3::new(vx + qw * tx + qy * tz - qz * ty, vy + qw * ty + qz * tx - qx * tz, vz + qw * tz + qx * ty - qy * tx)
    }
}

/// `a * b`: сначала поворот `b`, потом `a`.
impl Mul for Quat {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let a = self;
        Self::new(
            a.x * b.w + a.w * b.x + a.y * b.z - a.z * b.y,
            a.y * b.w + a.w * b.y + a.z * b.x - a.x * b.z,
            a.z * b.w + a.w * b.z + a.x * b.y - a.y * b.x,
            a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
        )
    }
}
