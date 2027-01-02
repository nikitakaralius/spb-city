//! Векторы, матрицы, повороты и цвет. Порядок действий тот же, что в three 0.188: последний бит совпадает.

mod bounds;
mod color;
mod inertia;
mod matrix;
mod rotation;
mod scalar;
mod vector;

pub use bounds::{Box3, Frustum, Plane, Sphere};
pub use color::{Color, linear_to_srgb, srgb_to_linear};
pub use inertia::{Inertia, Spring};
pub use matrix::{Depth, Mat3, Mat4};
pub use rotation::{Euler, EulerOrder, Quat};
pub use scalar::{clamp, clamp01, fract, length2, length3, lerp, lerp_degrees, wrap_angle, wrap_degrees};
pub use vector::{Vec2, Vec3, Vec4};
