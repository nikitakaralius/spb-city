use std::ops::Mul;

use super::{Euler, EulerOrder, Quat, Vec3, Vec4};
use crate::js;

/// Матрица 4 на 4 по столбцам, как `elements` в three: сдвиг лежит в 12, 13, 14.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    pub elements: [f64; 16],
}

/// Какой глубине учит матрица проекции.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// От -1 до 1, так в WebGL и по умолчанию в three.
    Symmetric,
    /// От 0 до 1, так в WebGPU.
    Unit,
    /// От 1 до 0: дальнее точнее.
    Reversed,
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl From<[f64; 16]> for Mat4 {
    fn from(elements: [f64; 16]) -> Self {
        Self { elements }
    }
}

impl From<Quat> for Mat4 {
    fn from(quat: Quat) -> Self {
        Self::compose(Vec3::ZERO, quat, Vec3::ONE)
    }
}

impl From<Euler> for Mat4 {
    fn from(euler: Euler) -> Self {
        let (a, b) = (js::cos(euler.x), js::sin(euler.x));
        let (c, d) = (js::cos(euler.y), js::sin(euler.y));
        let (e, f) = (js::cos(euler.z), js::sin(euler.z));
        let [x, y, z] = match euler.order {
            EulerOrder::XYZ => {
                let (ae, af, be, bf) = (a * e, a * f, b * e, b * f);
                [[c * e, af + be * d, bf - ae * d], [-c * f, ae - bf * d, be + af * d], [d, -b * c, a * c]]
            }
            EulerOrder::YXZ => {
                let (ce, cf, de, df) = (c * e, c * f, d * e, d * f);
                [[ce + df * b, a * f, cf * b - de], [de * b - cf, a * e, df + ce * b], [a * d, -b, a * c]]
            }
            EulerOrder::ZXY => {
                let (ce, cf, de, df) = (c * e, c * f, d * e, d * f);
                [[ce - df * b, cf + de * b, -a * d], [-a * f, a * e, b], [de + cf * b, df - ce * b, a * c]]
            }
            EulerOrder::ZYX => {
                let (ae, af, be, bf) = (a * e, a * f, b * e, b * f);
                [[c * e, c * f, -d], [be * d - af, bf * d + ae, b * c], [ae * d + bf, af * d - be, a * c]]
            }
            EulerOrder::YZX => {
                let (ac, ad, bc, bd) = (a * c, a * d, b * c, b * d);
                [[c * e, f, -d * e], [bd - ac * f, a * e, ad * f + bc], [bc * f + ad, -b * e, ac - bd * f]]
            }
            EulerOrder::XZY => {
                let (ac, ad, bc, bd) = (a * c, a * d, b * c, b * d);
                [[c * e, ac * f + bd, bc * f - ad], [-f, a * e, b * e], [d * e, ad * f - bc, bd * f + ac]]
            }
        };
        Self::from_axes(x.into(), y.into(), z.into(), Vec3::ZERO)
    }
}

impl Mat4 {
    pub const IDENTITY: Self = Self::scaling(1.0, 1.0, 1.0);

    /// По строкам, как пишут на бумаге: `Matrix4.set`.
    pub const fn from_rows([x, y, z, w]: [[f64; 4]; 4]) -> Self {
        Self { elements: [x[0], y[0], z[0], w[0], x[1], y[1], z[1], w[1], x[2], y[2], z[2], w[2], x[3], y[3], z[3], w[3]] }
    }

    /// Оси и начало системы координат: `makeBasis` со сдвигом.
    pub const fn from_axes(x: Vec3, y: Vec3, z: Vec3, origin: Vec3) -> Self {
        Self { elements: [x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, origin.x, origin.y, origin.z, 1.0] }
    }

    pub const fn translation(x: f64, y: f64, z: f64) -> Self {
        Self::from_axes(Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(x, y, z))
    }

    pub const fn scaling(x: f64, y: f64, z: f64) -> Self {
        Self::from_axes(Vec3::new(x, 0.0, 0.0), Vec3::new(0.0, y, 0.0), Vec3::new(0.0, 0.0, z), Vec3::ZERO)
    }

    pub fn rotation_x(angle: f64) -> Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        Self::from_axes(Vec3::X, Vec3::new(0.0, c, s), Vec3::new(0.0, -s, c), Vec3::ZERO)
    }

    pub fn rotation_y(angle: f64) -> Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        Self::from_axes(Vec3::new(c, 0.0, -s), Vec3::Y, Vec3::new(s, 0.0, c), Vec3::ZERO)
    }

    pub fn rotation_z(angle: f64) -> Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        Self::from_axes(Vec3::new(c, s, 0.0), Vec3::new(-s, c, 0.0), Vec3::Z, Vec3::ZERO)
    }

    /// Ось единичной длины.
    pub fn rotation_axis(axis: Vec3, angle: f64) -> Self {
        let (c, s) = (js::cos(angle), js::sin(angle));
        let t = 1.0 - c;
        let Vec3 { x, y, z } = axis;
        let (tx, ty) = (t * x, t * y);
        Self::from_axes(
            Vec3::new(tx * x + c, tx * y + s * z, tx * z - s * y),
            Vec3::new(tx * y - s * z, ty * y + c, ty * z + s * x),
            Vec3::new(tx * z + s * y, ty * z - s * x, t * z * z + c),
            Vec3::ZERO,
        )
    }

    pub fn compose(position: Vec3, quat: Quat, scale: Vec3) -> Self {
        let Quat { x, y, z, w } = quat;
        let (x2, y2, z2) = (x + x, y + y, z + z);
        let (xx, xy, xz) = (x * x2, x * y2, x * z2);
        let (yy, yz, zz) = (y * y2, y * z2, z * z2);
        let (wx, wy, wz) = (w * x2, w * y2, w * z2);
        Self::from_axes(
            Vec3::new(1.0 - (yy + zz), xy + wz, xz - wy) * scale.x,
            Vec3::new(xy - wz, 1.0 - (xx + zz), yz + wx) * scale.y,
            Vec3::new(xz + wy, yz - wx, 1.0 - (xx + yy)) * scale.z,
            position,
        )
    }

    /// Место, поворот и масштаб.
    pub fn decompose(&self) -> (Vec3, Quat, Vec3) {
        let det = self.determinant_affine();
        if det == 0.0 {
            return (self.position(), Quat::IDENTITY, Vec3::ONE);
        }
        let [x, y, z] = [0, 1, 2].map(|index| self.axis(index));
        let scale = Vec3::new(if det < 0.0 { -x.length() } else { x.length() }, y.length(), z.length());
        let turn = Self::from_axes(x / scale.x, y / scale.y, z / scale.z, Vec3::ZERO);
        (self.position(), Quat::from_matrix(&turn), scale)
    }

    /// Поворот, у которого ось Z смотрит от `target` на `eye`.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let mut z = eye - target;
        if z.length_squared() == 0.0 {
            z.z = 1.0;
        }
        z = z.normalized();
        let mut x = up.cross(z);
        if x.length_squared() == 0.0 {
            if up.z.abs() == 1.0 {
                z.x += 0.0001;
            } else {
                z.z += 0.0001;
            }
            z = z.normalized();
            x = up.cross(z);
        }
        x = x.normalized();
        Self::from_axes(x, z.cross(x), z, Vec3::ZERO)
    }

    pub fn perspective([left, right, top, bottom]: [f64; 4], near: f64, far: f64, depth: Depth) -> Self {
        let (c, d) = match depth {
            Depth::Symmetric => (-(far + near) / (far - near), (-2.0 * far * near) / (far - near)),
            Depth::Unit => (-far / (far - near), (-far * near) / (far - near)),
            Depth::Reversed => (near / (far - near), (far * near) / (far - near)),
        };
        Self::from_rows([
            [2.0 * near / (right - left), 0.0, (right + left) / (right - left), 0.0],
            [0.0, 2.0 * near / (top - bottom), (top + bottom) / (top - bottom), 0.0],
            [0.0, 0.0, c, d],
            [0.0, 0.0, -1.0, 0.0],
        ])
    }

    pub fn orthographic([left, right, top, bottom]: [f64; 4], near: f64, far: f64, depth: Depth) -> Self {
        let (c, d) = match depth {
            Depth::Symmetric => (-2.0 / (far - near), -(far + near) / (far - near)),
            Depth::Unit => (-1.0 / (far - near), -near / (far - near)),
            Depth::Reversed => (1.0 / (far - near), far / (far - near)),
        };
        Self::from_rows([
            [2.0 / (right - left), 0.0, 0.0, -(right + left) / (right - left)],
            [0.0, 2.0 / (top - bottom), 0.0, -(top + bottom) / (top - bottom)],
            [0.0, 0.0, c, d],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// Столбец поворота: 0 это X, 1 это Y, 2 это Z.
    pub fn axis(&self, index: usize) -> Vec3 {
        Vec3::from_slice(&self.elements[index * 4..])
    }

    pub fn position(&self) -> Vec3 {
        self.axis(3)
    }

    pub fn with_position(mut self, position: Vec3) -> Self {
        self.elements[12..15].copy_from_slice(&position.to_array());
        self
    }

    /// Растягивает оси: `Matrix4.scale`.
    pub fn scaled(mut self, scale: Vec3) -> Self {
        for (column, scale) in self.elements.chunks_mut(4).zip(scale.to_array()) {
            column.iter_mut().for_each(|cell| *cell *= scale);
        }
        self
    }

    /// Место в мире с делением на w.
    pub fn transform_point(&self, point: Vec3) -> Vec3 {
        let e = &self.elements;
        let Vec3 { x, y, z } = point;
        let w = 1.0 / (e[3] * x + e[7] * y + e[11] * z + e[15]);
        Vec3::new(
            (e[0] * x + e[4] * y + e[8] * z + e[12]) * w,
            (e[1] * x + e[5] * y + e[9] * z + e[13]) * w,
            (e[2] * x + e[6] * y + e[10] * z + e[14]) * w,
        )
    }

    /// Направление без сдвига, единичной длины.
    pub fn transform_direction(&self, direction: Vec3) -> Vec3 {
        let e = &self.elements;
        let Vec3 { x, y, z } = direction;
        Vec3::new(e[0] * x + e[4] * y + e[8] * z, e[1] * x + e[5] * y + e[9] * z, e[2] * x + e[6] * y + e[10] * z).normalized()
    }

    pub fn max_scale(&self) -> f64 {
        let [x, y, z] = [0, 1, 2].map(|index| self.axis(index).length_squared());
        js::max(js::max(x, y), z).sqrt()
    }

    pub fn transposed(&self) -> Self {
        Self { elements: std::array::from_fn(|i| self.elements[i % 4 * 4 + i / 4]) }
    }

    fn determinant_affine(&self) -> f64 {
        let te = &self.elements;
        te[0] * (te[5] * te[10] - te[9] * te[6]) - te[4] * (te[1] * te[10] - te[9] * te[2]) + te[8] * (te[1] * te[6] - te[5] * te[2])
    }

    pub fn determinant(&self) -> f64 {
        let te = &self.elements;
        let n11 = te[0];
        let n12 = te[4];
        let n13 = te[8];
        let n14 = te[12];
        let n21 = te[1];
        let n22 = te[5];
        let n23 = te[9];
        let n24 = te[13];
        let n31 = te[2];
        let n32 = te[6];
        let n33 = te[10];
        let n34 = te[14];
        let n41 = te[3];
        let n42 = te[7];
        let n43 = te[11];
        let n44 = te[15];
        let t11 = n23 * n34 - n24 * n33;
        let t12 = n22 * n34 - n24 * n32;
        let t13 = n22 * n33 - n23 * n32;
        let t21 = n21 * n34 - n24 * n31;
        let t22 = n21 * n33 - n23 * n31;
        let t23 = n21 * n32 - n22 * n31;
        n11 * (n42 * t11 - n43 * t12 + n44 * t13) - n12 * (n41 * t11 - n43 * t21 + n44 * t22) + n13 * (n41 * t12 - n42 * t21 + n44 * t23)
            - n14 * (n41 * t13 - n42 * t22 + n43 * t23)
    }

    /// Обратная. Если её нет, все нули.
    pub fn inverse(&self) -> Self {
        let te = &self.elements;
        let n11 = te[0];
        let n21 = te[1];
        let n31 = te[2];
        let n41 = te[3];
        let n12 = te[4];
        let n22 = te[5];
        let n32 = te[6];
        let n42 = te[7];
        let n13 = te[8];
        let n23 = te[9];
        let n33 = te[10];
        let n43 = te[11];
        let n14 = te[12];
        let n24 = te[13];
        let n34 = te[14];
        let n44 = te[15];
        let t1 = n11 * n22 - n21 * n12;
        let t2 = n11 * n32 - n31 * n12;
        let t3 = n11 * n42 - n41 * n12;
        let t4 = n21 * n32 - n31 * n22;
        let t5 = n21 * n42 - n41 * n22;
        let t6 = n31 * n42 - n41 * n32;
        let t7 = n13 * n24 - n23 * n14;
        let t8 = n13 * n34 - n33 * n14;
        let t9 = n13 * n44 - n43 * n14;
        let t10 = n23 * n34 - n33 * n24;
        let t11 = n23 * n44 - n43 * n24;
        let t12 = n33 * n44 - n43 * n34;
        let det = t1 * t12 - t2 * t11 + t3 * t10 + t4 * t9 - t5 * t8 + t6 * t7;
        if det == 0.0 {
            return Self { elements: [0.0; 16] };
        }
        let inverse = 1.0 / det;
        let elements = [
            n22 * t12 - n32 * t11 + n42 * t10,
            n31 * t11 - n21 * t12 - n41 * t10,
            n24 * t6 - n34 * t5 + n44 * t4,
            n33 * t5 - n23 * t6 - n43 * t4,
            n32 * t9 - n12 * t12 - n42 * t8,
            n11 * t12 - n31 * t9 + n41 * t8,
            n34 * t3 - n14 * t6 - n44 * t2,
            n13 * t6 - n33 * t3 + n43 * t2,
            n12 * t11 - n22 * t9 + n42 * t7,
            n21 * t9 - n11 * t11 - n41 * t7,
            n14 * t5 - n24 * t3 + n44 * t1,
            n23 * t3 - n13 * t5 - n43 * t1,
            n22 * t8 - n12 * t10 - n32 * t7,
            n11 * t10 - n21 * t8 + n31 * t7,
            n24 * t2 - n14 * t4 - n34 * t1,
            n13 * t4 - n23 * t2 + n33 * t1,
        ];
        Self { elements: elements.map(|cell| cell * inverse) }
    }
}

/// `a * b`: сначала действует `b`.
impl Mul for Mat4 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let (a, b) = (&self.elements, &other.elements);
        let cell = |i: usize| {
            let (row, column) = (i % 4, i / 4 * 4);
            a[row] * b[column] + a[row + 4] * b[column + 1] + a[row + 8] * b[column + 2] + a[row + 12] * b[column + 3]
        };
        Self { elements: std::array::from_fn(cell) }
    }
}

impl Mul<Vec4> for Mat4 {
    type Output = Vec4;
    fn mul(self, v: Vec4) -> Vec4 {
        let e = &self.elements;
        let row = |i: usize| e[i] * v.x + e[i + 4] * v.y + e[i + 8] * v.z + e[i + 12] * v.w;
        Vec4::new(row(0), row(1), row(2), row(3))
    }
}

/// Матрица 3 на 3 по столбцам.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub elements: [f64; 9],
}

impl Default for Mat3 {
    fn default() -> Self {
        Self { elements: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] }
    }
}

impl From<&Mat4> for Mat3 {
    fn from(m: &Mat4) -> Self {
        let e = &m.elements;
        Self { elements: [e[0], e[1], e[2], e[4], e[5], e[6], e[8], e[9], e[10]] }
    }
}

impl Mat3 {
    /// Матрица для нормалей: они верны и при неравном масштабе.
    pub fn for_normals(m: &Mat4) -> Self {
        Self::from(m).inverse().transposed()
    }

    pub fn inverse(&self) -> Self {
        let [n11, n21, n31, n12, n22, n32, n13, n23, n33] = self.elements;
        let t11 = n33 * n22 - n32 * n23;
        let t12 = n32 * n13 - n33 * n12;
        let t13 = n23 * n12 - n22 * n13;
        let det = n11 * t11 + n21 * t12 + n31 * t13;
        if det == 0.0 {
            return Self { elements: [0.0; 9] };
        }
        let inverse = 1.0 / det;
        let elements = [
            t11,
            n31 * n23 - n33 * n21,
            n32 * n21 - n31 * n22,
            t12,
            n33 * n11 - n31 * n13,
            n31 * n12 - n32 * n11,
            t13,
            n21 * n13 - n23 * n11,
            n22 * n11 - n21 * n12,
        ];
        Self { elements: elements.map(|cell| cell * inverse) }
    }

    pub fn transposed(&self) -> Self {
        Self { elements: std::array::from_fn(|i| self.elements[i % 3 * 3 + i / 3]) }
    }
}

impl Mul for Mat3 {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        let (a, b) = (&self.elements, &other.elements);
        let cell = |i: usize| {
            let (row, column) = (i % 3, i / 3 * 3);
            a[row] * b[column] + a[row + 3] * b[column + 1] + a[row + 6] * b[column + 2]
        };
        Self { elements: std::array::from_fn(cell) }
    }
}

impl Mul<Vec3> for Mat3 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        let e = &self.elements;
        let row = |i: usize| e[i] * v.x + e[i + 3] * v.y + e[i + 6] * v.z;
        Vec3::new(row(0), row(1), row(2))
    }
}
