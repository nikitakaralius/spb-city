use shared::math::{Vec3, clamp};

use super::TIME_STEP;
use super::body::RigidBody;
use super::contact::Contact;

const ITERATIONS: usize = 8;

/// Соединение двух тел: точка крепления в осях каждого.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub a: usize,
    pub b: usize,
    pub anchor_a: Vec3,
    pub anchor_b: Vec3,
    /// предел сгиба: косинус наибольшего угла между телами
    pub min_alignment: Option<f64>,
    /// дальше этого расстояния соединение рвётся
    pub break_distance: Option<f64>,
    pub is_on: bool,
}

/// Гасит скорости сближения: несколько проходов по соединениям и касаниям в порядке их появления.
pub(super) fn solve(bodies: &mut [RigidBody], contacts: &mut [Contact], joints: &mut [Joint]) {
    for _ in 0..ITERATIONS {
        for joint in joints.iter_mut().filter(|joint| joint.is_on) {
            solve_joint(bodies, joint);
        }
        for contact in contacts.iter_mut() {
            solve_normal(bodies, contact);
            solve_friction(bodies, contact);
            if contact.bias > 0.0 {
                solve_push(bodies, contact);
            }
        }
    }
}

fn solve_normal(bodies: &mut [RigidBody], contact: &mut Contact) {
    let wanted = (contact.bounce - contact.relative_speed(bodies, contact.normal)) * contact.normal_mass;
    let previous = contact.normal_impulse;
    contact.normal_impulse = (previous + wanted).max(0.0);
    contact.apply(bodies, contact.normal_impulse - previous, contact.normal);
}

fn solve_friction(bodies: &mut [RigidBody], contact: &mut Contact) {
    let most = contact.friction * contact.normal_impulse;
    for side in 0..2 {
        let axis = contact.tangents[side];
        let wanted = -contact.relative_speed(bodies, axis) * contact.tangent_masses[side];
        let previous = contact.tangent_impulses[side];
        contact.tangent_impulses[side] = clamp(previous + wanted, -most, most);
        contact.apply(bodies, contact.tangent_impulses[side] - previous, axis);
    }
}

fn solve_push(bodies: &mut [RigidBody], contact: &mut Contact) {
    let wanted = (contact.bias - contact.push_speed(bodies)) * contact.normal_mass;
    let previous = contact.push_impulse;
    contact.push_impulse = (previous + wanted).max(0.0);
    contact.push_apart(bodies, contact.push_impulse - previous);
}

fn solve_joint(bodies: &mut [RigidBody], joint: &mut Joint) {
    const CORRECTION: f64 = 0.2 / TIME_STEP;
    let (a, b) = (&bodies[joint.a], &bodies[joint.b]);
    if !a.is_awake && !b.is_awake {
        return;
    }
    let link = Contact {
        a: joint.a,
        b: Some(joint.b),
        offset_a: a.turned(joint.anchor_a),
        offset_b: b.turned(joint.anchor_b),
        ..Default::default()
    };
    let gap = a.place + link.offset_a - b.place - link.offset_b;
    let (up_a, up_b) = (a.up(), b.up());
    if joint.break_distance.is_some_and(|most| gap.length_squared() > most * most) {
        joint.is_on = false;
        bodies[joint.a].collision_group = 0;
        bodies[joint.b].collision_group = 0;
        return;
    }
    for (axis, gap) in [(Vec3::new(1.0, 0.0, 0.0), gap.x), (Vec3::new(0.0, 1.0, 0.0), gap.y), (Vec3::new(0.0, 0.0, 1.0), gap.z)] {
        let impulse = (-link.relative_speed(bodies, axis) - gap * CORRECTION) * link.effective_mass(bodies, axis);
        link.apply(bodies, impulse, axis);
    }
    if let Some(least) = joint.min_alignment {
        let alignment = up_a.dot(up_b);
        if alignment < least {
            let turn = up_a.cross(up_b) * ((least - alignment) * 1.6);
            bodies[joint.a].spin += turn;
            bodies[joint.b].spin -= turn;
        }
    }
}
