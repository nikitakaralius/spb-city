use super::{Depth, Mat4, Vec3};
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box3 {
    pub min: Vec3,
    pub max: Vec3,
}

impl Default for Box3 {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl FromIterator<Vec3> for Box3 {
    fn from_iter<Points: IntoIterator<Item = Vec3>>(points: Points) -> Self {
        points.into_iter().fold(Self::EMPTY, Self::with_point)
    }
}

impl Box3 {
    pub const EMPTY: Self = Self { min: Vec3::splat(f64::INFINITY), max: Vec3::splat(f64::NEG_INFINITY) };

    pub fn is_empty(&self) -> bool {
        self.max.x < self.min.x || self.max.y < self.min.y || self.max.z < self.min.z
    }

    pub fn with_point(self, point: Vec3) -> Self {
        Self { min: self.min.min(point), max: self.max.max(point) }
    }

    pub fn union(self, other: Self) -> Self {
        Self { min: self.min.min(other.min), max: self.max.max(other.max) }
    }

    pub fn center(&self) -> Vec3 {
        if self.is_empty() { Vec3::ZERO } else { (self.min + self.max) * 0.5 }
    }

    pub fn size(&self) -> Vec3 {
        if self.is_empty() { Vec3::ZERO } else { self.max - self.min }
    }

    pub fn contains(&self, point: Vec3) -> bool {
        (0..3).all(|axis| point[axis] >= self.min[axis] && point[axis] <= self.max[axis])
    }

    pub fn intersects(&self, other: &Self) -> bool {
        (0..3).all(|axis| other.max[axis] >= self.min[axis] && other.min[axis] <= self.max[axis])
    }

    /// Рамка вокруг повёрнутой рамки.
    pub fn transformed(&self, matrix: &Mat4) -> Self {
        if self.is_empty() {
            return *self;
        }
        let side = |bit: usize, axis: usize| if bit == 0 { self.min[axis] } else { self.max[axis] };
        (0..8).map(|i| matrix.transform_point(Vec3::new(side(i >> 2, 0), side(i >> 1 & 1, 1), side(i & 1, 2)))).collect()
    }

    /// Шар вокруг рамки.
    pub fn bounding_sphere(&self) -> Sphere {
        if self.is_empty() { Sphere::EMPTY } else { Sphere { center: self.center(), radius: self.size().length() * 0.5 } }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
}

impl Sphere {
    pub const EMPTY: Self = Self { center: Vec3::ZERO, radius: -1.0 };

    pub const fn new(center: Vec3, radius: f64) -> Self {
        Self { center, radius }
    }

    /// Шар вокруг точек с серединой в середине их рамки: `computeBoundingSphere`.
    pub fn around(points: impl Iterator<Item = Vec3> + Clone) -> Self {
        let center = points.clone().collect::<Box3>().center();
        let most = points.fold(0.0, |most, point| js::max(most, center.distance_squared(point)));
        Self { center, radius: most.sqrt() }
    }

    pub fn is_empty(&self) -> bool {
        self.radius < 0.0
    }

    pub fn contains(&self, point: Vec3) -> bool {
        self.radius >= 0.0 && point.distance_squared(self.center) <= self.radius * self.radius
    }

    pub fn intersects(&self, other: &Self) -> bool {
        let reach = self.radius + other.radius;
        !self.is_empty() && !other.is_empty() && other.center.distance_squared(self.center) <= reach * reach
    }

    pub fn transformed(&self, matrix: &Mat4) -> Self {
        Self { center: matrix.transform_point(self.center), radius: self.radius * matrix.max_scale() }
    }
}

/// Плоскость: `normal · точка + constant = 0`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub constant: f64,
}

impl Plane {
    pub fn through(normal: Vec3, point: Vec3) -> Self {
        Self { normal, constant: -point.dot(normal) }
    }

    pub fn normalized(self) -> Self {
        let inverse = 1.0 / self.normal.length();
        Self { normal: self.normal * inverse, constant: self.constant * inverse }
    }

    pub fn distance_to(&self, point: Vec3) -> f64 {
        self.normal.dot(point) + self.constant
    }
}

/// Пирамида взгляда: шесть плоскостей внутрь. Порядок: правая, левая, нижняя, верхняя, дальняя, ближняя.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frustum {
    pub planes: [Plane; 6],
}

impl Frustum {
    /// Из матрицы проекции, умноженной на обратную матрицу камеры.
    pub fn from_matrix(m: &Mat4, depth: Depth) -> Self {
        let row = |i: usize| -> [f64; 4] { std::array::from_fn(|column| m.elements[column * 4 + i]) };
        let [x, y, z, w] = [0, 1, 2, 3].map(row);
        let plane = |[a, b, c, d]: [f64; 4]| Plane { normal: Vec3::new(a, b, c), constant: d }.normalized();
        let plus = |other: [f64; 4]| plane(std::array::from_fn(|i| w[i] + other[i]));
        let minus = |other: [f64; 4]| plane(std::array::from_fn(|i| w[i] - other[i]));
        let (far, near) = match depth {
            Depth::Symmetric => (minus(z), plus(z)),
            Depth::Unit => (minus(z), plane(z)),
            Depth::Reversed => (plane(z), minus(z)),
        };
        Self { planes: [minus(x), plus(x), plus(y), minus(y), far, near] }
    }

    pub fn intersects_sphere(&self, sphere: &Sphere) -> bool {
        !self.planes.iter().any(|plane| plane.distance_to(sphere.center) < -sphere.radius)
    }

    pub fn intersects_box(&self, bounds: &Box3) -> bool {
        let farthest = |normal: Vec3, axis: usize| if normal[axis] > 0.0 { bounds.max[axis] } else { bounds.min[axis] };
        !self.planes.iter().any(|plane| {
            let corner = Vec3::new(farthest(plane.normal, 0), farthest(plane.normal, 1), farthest(plane.normal, 2));
            plane.distance_to(corner) < 0.0
        })
    }

    pub fn contains(&self, point: Vec3) -> bool {
        !self.planes.iter().any(|plane| plane.distance_to(point) < 0.0)
    }
}
