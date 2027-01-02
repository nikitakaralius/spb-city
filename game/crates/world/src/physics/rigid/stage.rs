//! Поиск касаний: с землёй, стенами, парапетами, машинами, людьми и между телами.

use std::sync::Arc;

use shared::math::{Vec3, clamp};

use super::body::{RigidBody, TouchPoint};
use super::contact::{Contact, point_velocity, tangents};
use super::{Environment, Impact, KinematicPerson, KinematicVehicle, Now, TIME_STEP};

const MAX_CONTACTS: usize = 1400;
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// Найденное касание до расчёта масс.
struct Touch {
    a: usize,
    b: Option<usize>,
    normal: Vec3,
    at: Vec3,
    /// меньше нуля: тело внутри
    depth: f64,
    surface: Vec3,
    restitution: f64,
    friction: f64,
}

impl Touch {
    /// Касание с неподвижным.
    fn still(a: usize, normal: Vec3, at: Vec3, depth: f64, restitution: f64, friction: f64) -> Self {
        Self { a, b: None, normal, at, depth, surface: Vec3::ZERO, restitution, friction }
    }
}

pub(super) struct Stage<'a, E> {
    pub bodies: &'a mut [RigidBody],
    pub contacts: &'a mut Vec<Contact>,
    pub points: &'a mut Vec<TouchPoint>,
    pub environment: &'a mut E,
    pub now: Now<'a>,
}

impl<E: Environment> Stage<'_, E> {
    pub fn find_contacts(&mut self) {
        self.contacts.clear();
        for body in 0..self.bodies.len() {
            if self.bodies[body].is_active() {
                self.each_point(body, |stage, point| stage.collide_with_world(body, point));
                for person in self.now.people {
                    self.collide_with_person(body, person);
                }
            }
        }
        self.find_body_contacts();
    }

    fn add(&mut self, touch: Touch) {
        if self.contacts.len() >= MAX_CONTACTS {
            return;
        }
        let Touch { a, b: other, normal, at, depth, surface, restitution, friction } = touch;
        let body = &self.bodies[a];
        let mut contact = Contact { a, b: other, normal, surface, friction, offset_a: at - body.place, ..Default::default() };
        let mut relative = point_velocity(body.velocity, body.spin, contact.offset_a) - surface;
        if let Some(b) = other {
            let b = &self.bodies[b];
            contact.offset_b = at - b.place;
            relative -= point_velocity(b.velocity, b.spin, contact.offset_b);
        }
        let speed = relative.dot(normal);
        if let Some(b) = other
            && !self.bodies[b].is_awake
        {
            if speed < -0.14 || body.kind.mass * speed.abs() > 0.5 * self.bodies[b].kind.mass {
                self.bodies[b].wake();
            } else {
                contact.b = None;
            }
        }
        contact.tangents = tangents(normal, relative - normal * speed);
        contact.normal_mass = contact.effective_mass(self.bodies, normal);
        contact.tangent_masses = contact.tangents.map(|axis| contact.effective_mass(self.bodies, axis));
        contact.bounce = if speed < -0.5 { -restitution * speed } else { 0.0 };
        contact.bias = if depth < -0.004 { f64::min(2.2, (-depth - 0.004) * 0.22 / TIME_STEP) } else { 0.0 };
        self.contacts.push(contact);
        if speed < -0.7 {
            self.environment.hit(self.now, &mut self.bodies[a], Impact { body: a, other: contact.b, at, normal, speed: -speed });
        }
    }

    /// Обходит точки, которыми тело касается других: углы и нижний край каждого торца цилиндра.
    fn each_point(&mut self, body: usize, mut run: impl FnMut(&mut Self, TouchPoint)) {
        let mut points = std::mem::take(self.points);
        points.clear();
        let owner = &self.bodies[body];
        points.extend(owner.kind.points.iter().map(|point| TouchPoint { at: owner.to_world(point.at), radius: point.radius }));
        if !owner.kind.rings.is_empty() {
            let axis = owner.up();
            let down = Vec3::new(axis.x * axis.y, axis.y * axis.y - 1.0, axis.z * axis.y);
            let length = down.length();
            if length > 0.05 {
                let down = down.map(|part| part / length);
                let edge = |ring: &super::Ring| owner.place + axis * ring.height + down * ring.radius;
                points.extend(owner.kind.rings.iter().map(|ring| TouchPoint { at: edge(ring), radius: 0.0 }));
            }
        }
        for &point in &points {
            run(self, point);
        }
        *self.points = points;
    }

    fn collide_with_world(&mut self, body: usize, point: TouchPoint) {
        self.collide_with_ground(body, point);
        self.collide_with_walls(body, point);
        self.collide_with_parapets(body, point);
        self.collide_with_vehicles(body, point);
    }

    fn collide_with_ground(&mut self, body: usize, TouchPoint { at, radius }: TouchPoint) {
        let RigidBody { kind, around, .. } = &self.bodies[body];
        let ground = around
            .sidewalk
            .filter(|edge| at.x * edge.normal[0] + at.z * edge.normal[1] - edge.offset > 0.0)
            .map_or(around.ground, |edge| edge.height);
        let depth = at.y - radius - ground;
        if depth < 0.0 && depth > -1.2 && !around.is_over_water {
            let low = Vec3::new(at.x, at.y - radius, at.z);
            let friction = kind.friction * self.environment.friction_scale();
            self.add(Touch::still(body, UP, low, depth, kind.restitution, friction));
        }
    }

    fn collide_with_walls(&mut self, body: usize, TouchPoint { at, radius }: TouchPoint) {
        for index in 0..self.bodies[body].around.walls.len() {
            let RigidBody { kind, around, place, .. } = &self.bodies[body];
            let [x0, z0, x1, z1] = around.walls[index];
            let (dx, dz) = (x1 - x0, z1 - z0);
            let length = (dx * dx + dz * dz).sqrt();
            if length < 0.02 {
                continue;
            }
            let (nx, nz) = (-dz / length, dx / length);
            let along = ((at.x - x0) * dx + (at.z - z0) * dz) / length;
            if along < 0.0 || along > length {
                continue;
            }
            let side = if (place.x - x0) * nx + (place.z - z0) * nz < 0.0 { -1.0 } else { 1.0 };
            let (nx, nz) = (nx * side, nz * side);
            let depth = (at.x - x0) * nx + (at.z - z0) * nz - radius;
            if depth < 0.0 && depth > -1.0 {
                let near = Vec3::new(at.x - nx * radius, at.y, at.z - nz * radius);
                let (restitution, friction) = (kind.restitution * 0.85, kind.friction * 0.7);
                self.add(Touch::still(body, Vec3::new(nx, 0.0, nz), near, depth, restitution, friction));
            }
        }
    }

    fn collide_with_parapets(&mut self, body: usize, TouchPoint { at, radius }: TouchPoint) {
        for index in 0..self.bodies[body].around.parapets.len() {
            let RigidBody { kind, around, .. } = &self.bodies[body];
            let parapet = around.parapets[index];
            if at.y - radius > parapet.top || (around.is_over_water && at.y < 0.0) {
                continue;
            }
            let (dx, dz) = (parapet.to[0] - parapet.from[0], parapet.to[1] - parapet.from[1]);
            let length = (dx * dx + dz * dz).sqrt();
            let (ux, uz) = (dx / length, dz / length);
            let (x, z) = (at.x - parapet.from[0], at.z - parapet.from[1]);
            let along = x * ux + z * uz;
            if along < 0.0 || along > length {
                continue;
            }
            let (nx, nz) = (-uz, ux);
            let across = x * nx + z * nz;
            let side_depth = across.abs() - parapet.thickness / 2.0 - radius;
            let top_depth = at.y - radius - parapet.top;
            if side_depth > 0.0 {
                continue;
            }
            let touch = if top_depth > side_depth && top_depth > -0.35 {
                Touch::still(body, UP, Vec3::new(at.x, at.y - radius, at.z), top_depth, kind.restitution, kind.friction)
            } else {
                let side = if across < 0.0 { -1.0 } else { 1.0 };
                let near = Vec3::new(at.x - nx * side * radius, at.y, at.z - nz * side * radius);
                let normal = Vec3::new(nx * side, 0.0, nz * side);
                Touch::still(body, normal, near, side_depth, kind.restitution, kind.friction * 0.7)
            };
            self.add(touch);
        }
    }

    fn collide_with_vehicles(&mut self, body: usize, TouchPoint { at, radius }: TouchPoint) {
        for vehicle in self.now.vehicles {
            let (dx, dz) = (at.x - vehicle.x, at.z - vehicle.z);
            if dx * dx + dz * dz > vehicle.reach_sq {
                continue;
            }
            let KinematicVehicle { sin, cos, .. } = *vehicle;
            let along = dx * sin - dz * cos;
            let across = dx * cos + dz * sin;
            let is_at_cabin = along < vehicle.cabin_front && along > vehicle.cabin_rear;
            let top = vehicle.y + if is_at_cabin { vehicle.cabin_height } else { vehicle.body_height };
            if at.y - radius > top || (at.y + radius < vehicle.y + 0.12 && !vehicle.is_big) {
                continue;
            }
            let along_depth = along.abs() - vehicle.half_length - radius;
            let across_depth = across.abs() - vehicle.half_width - radius;
            let top_depth = at.y - radius - top;
            if along_depth > 0.0 || across_depth > 0.0 {
                continue;
            }
            let kind = &self.bodies[body].kind;
            let mut touch = if top_depth > along_depth && top_depth > across_depth {
                Touch::still(body, UP, Vec3::new(at.x, at.y - radius, at.z), top_depth, kind.restitution, kind.friction * 0.6)
            } else if along_depth > across_depth {
                let side = if along < 0.0 { -1.0 } else { 1.0 };
                let near = Vec3::new(at.x - sin * side * radius, at.y, at.z + cos * side * radius);
                Touch::still(body, Vec3::new(sin * side, 0.08, -cos * side), near, along_depth, kind.restitution + 0.1, 0.35)
            } else {
                let side = if across < 0.0 { -1.0 } else { 1.0 };
                let near = Vec3::new(at.x - cos * side * radius, at.y, at.z - sin * side * radius);
                Touch::still(body, Vec3::new(cos * side, 0.0, sin * side), near, across_depth, kind.restitution, 0.35)
            };
            touch.surface = Vec3::new(vehicle.velocity[0], 0.0, vehicle.velocity[1]);
            self.add(touch);
        }
    }

    fn collide_with_person(&mut self, body: usize, person: &KinematicPerson) {
        let RigidBody { kind, place, .. } = &self.bodies[body];
        let (dx, dz) = (place.x - person.x, place.z - person.z);
        let reach = kind.bounding_radius + person.radius;
        if dx * dx + dz * dz > reach * reach
            || place.y - kind.bounding_radius > person.y + person.height
            || place.y + kind.bounding_radius < person.y
        {
            return;
        }
        let [vx, vz] = person.velocity;
        let speed = (vx * vx + vz * vz).sqrt();
        let is_touched = if kind.is_ball {
            self.kick_ball(body, person, [dx, dz], speed) && speed > 1.0
        } else {
            self.shove_boxes(body, person, [dx, dz])
        };
        if is_touched && person.is_player {
            self.environment.touch(self.now, body, &mut self.bodies[body], speed);
        }
    }

    /// Мяч игрок подбивает вверх.
    fn kick_ball(&mut self, body: usize, person: &KinematicPerson, [dx, dz]: [f64; 2], speed: f64) -> bool {
        let RigidBody { kind, place, is_shattered, .. } = &self.bodies[body];
        let near_y = clamp(place.y, person.y + 0.12, person.y + person.height - person.radius);
        let away = Vec3::new(dx, place.y - near_y, dz);
        let distance = shared::js::or(away.length(), 1.0);
        let depth = distance - person.radius - kind.bounding_radius;
        if depth >= 0.0 {
            return false;
        }
        let mut normal = away.map(|part| part / distance);
        if person.is_player && !is_shattered {
            let lift = if kind.mass > 3.0 { 0.04 } else { f64::min(0.55, 0.1 + speed * 0.05) };
            normal.y = normal.y.max(lift);
            let scale = ((1.0 - normal.y * normal.y) / (normal.x * normal.x + normal.z * normal.z + 1e-9)).sqrt();
            normal.x *= scale;
            normal.z *= scale;
        }
        let [vx, vz] = person.velocity;
        let surface = Vec3::new(vx * 1.15, 0.0, vz * 1.15);
        let at = *place - normal * kind.bounding_radius;
        let restitution = kind.restitution;
        self.add(Touch { surface, ..Touch::still(body, normal, at, depth, restitution, 0.3) });
        true
    }

    /// Остальное человек отодвигает.
    fn shove_boxes(&mut self, body: usize, person: &KinematicPerson, away: [f64; 2]) -> bool {
        let owner = &self.bodies[body];
        let mut deepest = 0.0;
        let mut at = Vec3::ZERO;
        let mut height = person.radius;
        while height <= person.height - 0.1 {
            let local = owner.unturned(Vec3::new(person.x, person.y + height, person.z) - owner.place);
            for part in &owner.kind.boxes {
                let inside = |value: f64, center: f64, half: f64| clamp(value, center - half, center + half);
                let near = Vec3::new(
                    inside(local.x, part.center.x, part.half.x),
                    inside(local.y, part.center.y, part.half.y),
                    inside(local.z, part.center.z, part.half.z),
                );
                let depth = (near - local).length() - person.radius;
                if depth < deepest {
                    deepest = depth;
                    at = owner.to_world(near);
                }
            }
            height += 0.36;
        }
        if deepest >= 0.0 {
            return false;
        }
        let mut out = [at.x - person.x, at.z - person.z];
        let mut length = (out[0] * out[0] + out[1] * out[1]).sqrt();
        if length < 0.05 {
            out = away;
            length = shared::js::or((out[0] * out[0] + out[1] * out[1]).sqrt(), 1.0);
        }
        let lift: f64 = if owner.kind.mass < 3.0 { 0.25 } else { 0.04 };
        let scale = 1.0 / (1.0 + lift * lift).sqrt();
        let normal = Vec3::new(out[0] / length * scale, lift * scale, out[1] / length * scale);
        let surface = Vec3::new(person.velocity[0], 0.0, person.velocity[1]);
        self.add(Touch { surface, ..Touch::still(body, normal, at, deepest, 0.05, 0.25) });
        true
    }

    fn find_body_contacts(&mut self) {
        for first in 0..self.bodies.len() {
            if !self.bodies[first].is_present {
                continue;
            }
            for second in first + 1..self.bodies.len() {
                let (a, b) = (&self.bodies[first], &self.bodies[second]);
                let is_same_group = a.collision_group != 0 && a.collision_group == b.collision_group;
                if !b.is_present || (!a.is_awake && !b.is_awake) || is_same_group {
                    continue;
                }
                let dx = a.place.x - b.place.x;
                let reach = a.kind.bounding_radius + b.kind.bounding_radius;
                if dx > reach || dx < -reach {
                    continue;
                }
                let gap = a.place - b.place;
                if gap.length_squared() > reach * reach {
                    continue;
                }
                if a.kind.is_ball && b.kind.is_ball {
                    self.collide_balls(first, second, gap, reach);
                } else {
                    self.collide_shapes(first, second);
                    self.collide_shapes(second, first);
                }
            }
        }
    }

    /// Точки одного против коробок другого. Если это тело спит, а другое нет, касание считается за второе.
    fn collide_shapes(&mut self, body: usize, other: usize) {
        if self.bodies[body].is_awake {
            self.each_point(body, |stage, point| stage.collide_point(body, point, other));
        } else if self.bodies[other].is_awake {
            self.each_point(body, |stage, point| stage.collide_point_reversed(body, point, other));
        }
    }

    fn pair_restitution(&self, a: usize, b: usize) -> f64 {
        self.bodies[a].kind.restitution.max(self.bodies[b].kind.restitution)
    }

    fn pair_friction(&self, a: usize, b: usize) -> f64 {
        (self.bodies[a].kind.friction * self.bodies[b].kind.friction).sqrt()
    }

    fn collide_point(&mut self, body: usize, TouchPoint { at, radius }: TouchPoint, other: usize) {
        let kind = Arc::clone(&self.bodies[other].kind);
        let local = self.bodies[other].unturned(at - self.bodies[other].place);
        for part in &kind.boxes {
            let Some((normal, depth)) = sink(local - part.center, part.half, radius) else { continue };
            self.add(Touch {
                a: body,
                b: Some(other),
                normal: self.bodies[other].turned(normal),
                at,
                depth,
                surface: Vec3::ZERO,
                restitution: self.pair_restitution(body, other),
                friction: self.pair_friction(body, other),
            });
        }
    }

    fn collide_point_reversed(&mut self, body: usize, point: TouchPoint, other: usize) {
        let first = self.contacts.len();
        let was_awake = std::mem::replace(&mut self.bodies[body].is_awake, true);
        self.collide_point(body, point, other);
        self.bodies[body].is_awake = was_awake;
        let found: Vec<Contact> = self.contacts.drain(first..).collect();
        for Contact { normal, bias, .. } in found {
            let depth = if bias > 0.0 { -(bias * TIME_STEP / 0.22 + 0.004) } else { -0.001 };
            self.add(Touch {
                a: other,
                b: Some(body),
                normal: -normal,
                at: point.at,
                depth,
                surface: Vec3::ZERO,
                restitution: self.pair_restitution(body, other),
                friction: self.pair_friction(body, other),
            });
        }
    }

    fn collide_balls(&mut self, first: usize, second: usize, gap: Vec3, reach: f64) {
        let distance = shared::js::or(gap.length(), 1.0);
        let (moving, target, sign) = if self.bodies[first].is_awake { (first, second, 1.0) } else { (second, first, -1.0) };
        let normal = gap.map(|part| part / distance * sign);
        let body = &self.bodies[moving];
        self.add(Touch {
            a: moving,
            b: Some(target),
            normal,
            at: body.place - normal * body.kind.bounding_radius,
            depth: distance - reach,
            surface: Vec3::ZERO,
            restitution: self.bodies[first].kind.restitution.min(self.bodies[second].kind.restitution),
            friction: 0.3,
        });
    }
}

/// Насколько шарик утонул в коробке с серединой в нуле: нормаль наружу и глубина меньше нуля.
fn sink(offset: Vec3, half: Vec3, radius: f64) -> Option<(Vec3, f64)> {
    if offset.x.abs() > half.x + radius || offset.y.abs() > half.y + radius || offset.z.abs() > half.z + radius {
        return None;
    }
    let near = Vec3::new(clamp(offset.x, -half.x, half.x), clamp(offset.y, -half.y, half.y), clamp(offset.z, -half.z, half.z));
    let out = offset - near;
    let distance_sq = out.length_squared();
    if distance_sq > 1e-10 {
        let distance = distance_sq.sqrt();
        return (distance < radius).then(|| (out.map(|part| part / distance), distance - radius));
    }
    let gap = Vec3::new(half.x - offset.x.abs(), half.y - offset.y.abs(), half.z - offset.z.abs());
    let side = |value: f64| if value < 0.0 { -1.0 } else { 1.0 };
    Some(if gap.x < gap.y && gap.x < gap.z {
        (Vec3::new(side(offset.x), 0.0, 0.0), -gap.x - radius)
    } else if gap.y < gap.z {
        (Vec3::new(0.0, side(offset.y), 0.0), -gap.y - radius)
    } else {
        (Vec3::new(0.0, 0.0, side(offset.z)), -gap.z - radius)
    })
}
