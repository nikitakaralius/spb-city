use shared::math::Vec3;

use super::body::RigidBody;

/// Касание двух тел или тела с неподвижным.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Contact {
    pub a: usize,
    pub b: Option<usize>,
    pub normal: Vec3,
    pub offset_a: Vec3,
    pub offset_b: Vec3,
    /// две оси трения: вдоль скольжения и поперёк
    pub tangents: [Vec3; 2],
    /// скорость того, чего тело касается
    pub surface: Vec3,
    pub normal_mass: f64,
    pub tangent_masses: [f64; 2],
    pub normal_impulse: f64,
    pub tangent_impulses: [f64; 2],
    pub push_impulse: f64,
    /// скорость отскока
    pub bounce: f64,
    /// с какой скоростью выталкивать из глубины
    pub bias: f64,
    pub friction: f64,
}

/// Скорость точки тела; порядок сложения как в старой игре.
pub(super) fn point_velocity(velocity: Vec3, spin: Vec3, offset: Vec3) -> Vec3 {
    Vec3::new(
        velocity.x + spin.y * offset.z - spin.z * offset.y,
        velocity.y + spin.z * offset.x - spin.x * offset.z,
        velocity.z + spin.x * offset.y - spin.y * offset.x,
    )
}

impl Contact {
    /// Масса, которую чувствует толчок вдоль оси.
    pub fn effective_mass(&self, bodies: &[RigidBody], axis: Vec3) -> f64 {
        let a = &bodies[self.a];
        let cross = self.offset_a.cross(axis);
        let mut inverse = a.inverse_mass + cross.dot(a.resist(cross));
        if let Some(b) = self.b {
            let b = &bodies[b];
            let cross = self.offset_b.cross(axis);
            let felt = b.resist(cross);
            inverse += b.inverse_mass + cross.x * felt.x + cross.y * felt.y + cross.z * felt.z;
        }
        1.0 / inverse
    }

    /// Скорость сближения вдоль оси.
    pub fn relative_speed(&self, bodies: &[RigidBody], axis: Vec3) -> f64 {
        let a = &bodies[self.a];
        let mut relative = point_velocity(a.velocity, a.spin, self.offset_a) - self.surface;
        if let Some(b) = self.b {
            let b = &bodies[b];
            relative -= point_velocity(b.velocity, b.spin, self.offset_b);
        }
        relative.dot(axis)
    }

    /// Толкает оба тела в разные стороны.
    pub fn apply(&self, bodies: &mut [RigidBody], magnitude: f64, axis: Vec3) {
        kick(&mut bodies[self.a], magnitude, axis, self.offset_a);
        if let Some(b) = self.b {
            kick(&mut bodies[b], -magnitude, axis, self.offset_b);
        }
    }

    pub fn push_apart(&self, bodies: &mut [RigidBody], magnitude: f64) {
        nudge(&mut bodies[self.a], magnitude, self.normal, self.offset_a);
        if let Some(b) = self.b {
            nudge(&mut bodies[b], -magnitude, self.normal, self.offset_b);
        }
    }

    pub fn push_speed(&self, bodies: &[RigidBody]) -> f64 {
        let a = &bodies[self.a];
        let mut speed = point_velocity(a.push_velocity, a.push_spin, self.offset_a).dot(self.normal);
        if let Some(b) = self.b {
            let b = &bodies[b];
            speed -= point_velocity(b.push_velocity, b.push_spin, self.offset_b).dot(self.normal);
        }
        speed
    }
}

fn kick(body: &mut RigidBody, magnitude: f64, axis: Vec3, offset: Vec3) {
    body.velocity += axis * body.inverse_mass * magnitude;
    body.spin += body.resist(offset.cross(axis) * magnitude);
}

fn nudge(body: &mut RigidBody, magnitude: f64, axis: Vec3, offset: Vec3) {
    body.push_velocity += axis * body.inverse_mass * magnitude;
    body.push_spin += body.resist(offset.cross(axis) * magnitude);
}

/// Оси трения: первая вдоль скольжения, у неподвижного касания любая поперёк нормали.
pub(super) fn tangents(normal: Vec3, slide: Vec3) -> [Vec3; 2] {
    let speed = slide.length();
    let first = if speed > 0.001 {
        slide.map(|part| part / speed)
    } else if normal.x.abs() < 0.7 {
        let scale = 1.0 / (normal.y * normal.y + normal.z * normal.z).sqrt();
        Vec3::new(0.0, normal.z * scale, -normal.y * scale)
    } else {
        let scale = 1.0 / (normal.x * normal.x + normal.y * normal.y).sqrt();
        Vec3::new(-normal.y * scale, normal.x * scale, 0.0)
    };
    [first, normal.cross(first)]
}
