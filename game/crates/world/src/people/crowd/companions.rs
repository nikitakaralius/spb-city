use shared::js::{cos, min, sin};
use shared::math::{length2, wrap_angle};
use shared::random::Random;

use super::person::{Following, People, Person, PersonId};
use crate::people::clips::HandSide;

/// Спутник держится рядом с ведущим и обходит непроходимое.
pub fn follow_leader(people: &mut People, id: PersonId, dt: f64, is_walkable: &dyn Fn(f64, f64) -> bool) {
    let Some(mut following) = people.get(id).and_then(|person| person.following) else { return };
    let Some(leader) = people.get(following.leader) else { return };
    let (leader_sin, leader_cos) = (sin(leader.heading()), cos(leader.heading()));
    let (leader_x, leader_y, leader_z, leader_yaw) = (leader.x, leader.y, leader.z, leader.yaw);
    let (is_leader_busy, is_on_road, speed) = (leader.act.is_some(), leader.is_on_road, leader.speed);
    let (leader_phase, holds_leader) = (leader.steps.phase, leader.hand_companion == Some(id));
    let Some(person) = people.get_mut(id) else { return };

    let mut target = [
        leader_x + leader_cos * following.aside - leader_sin * following.behind,
        leader_y - leader_sin * following.aside - leader_cos * following.behind,
    ];
    following.is_tight = !is_walkable(target[0], target[1]);
    if following.is_tight {
        target = [leader_x - leader_sin * 0.95, leader_y - leader_cos * 0.95];
        if !is_walkable(target[0], target[1]) {
            target = [leader_x - leader_sin * 0.35, leader_y - leader_cos * 0.35];
        }
    }
    if !person.is_placed() {
        [person.x, person.y] = target;
        person.yaw = leader_yaw;
    }
    let share = min(1.0, dt * if following.is_tight { 2.5 } else { 4.5 });
    let next = [person.x + (target[0] - person.x) * share, person.y + (target[1] - person.y) * share];
    if is_walkable(next[0], next[1]) || !is_walkable(person.x, person.y) || length2(target[0] - person.x, target[1] - person.y) > 2.4 {
        [person.x, person.y] = next;
    } else if is_walkable(next[0], person.y) {
        person.x = next[0];
    } else if is_walkable(person.x, next[1]) {
        person.y = next[1];
    }
    person.z = leader_z;
    let heading = person.act.and_then(|act| act.yaw).unwrap_or(leader_yaw.unwrap_or(0.0));
    let own = person.heading();
    person.yaw = Some(own + wrap_angle(heading - own) * min(1.0, dt * 5.0));
    person.is_on_road = is_on_road;
    person.speed = speed;
    let hand = following.hand.filter(|_| !following.is_tight && person.act.is_none() && !is_leader_busy);
    person.hand = hand;
    if hand.is_some() && leader_phase.is_some() && person.steps.amount > 0.3 {
        person.steps.phase = leader_phase;
    }
    person.following = Some(following);
    if holds_leader && let Some(leader) = people.get_mut(following.leader) {
        leader.hand = hand.map(HandSide::other);
    }
}

/// С кем идёт прохожий: ребёнок, пара или друзья, чаще никого. Отдаёт спутников в порядке появления.
pub fn make_companions(people: &mut People, leader_id: PersonId, random: &mut dyn Random) -> Vec<PersonId> {
    let roll = random.unit();
    if roll > 0.4 {
        return Vec::new();
    }
    let is_woman = random.unit() < 0.5;
    let is_with_child = roll < 0.05;
    // с ребёнком идут как пара: жребиев столько же
    let is_couple = roll < 0.21;
    let count = if roll < 0.31 { 1 } else { 2 };
    let Some(leader) = people.get_mut(leader_id) else { return Vec::new() };
    if is_with_child {
        leader.is_female = Some(true);
        leader.leads_child = true;
    } else if is_couple {
        leader.is_female = Some(is_woman);
    }
    let (height_scale, speed, walk_speed, route) = (leader.height_scale, leader.speed, leader.walk_speed, leader.route.clone());
    let mut companions = Vec::with_capacity(count);
    for i in 0..count {
        let side = if i > 0 || random.unit() >= 0.5 { -1.0 } else { 1.0 };
        let gap = if is_with_child {
            0.44
        } else if is_couple {
            0.58
        } else {
            0.74
        };
        let behind = if is_with_child || is_couple { 0.0 } else { 0.12 + random.unit() * 0.35 };
        let seed = random.unit();
        let height_scale = if is_with_child { 0.6 + random.unit() * 0.14 } else { height_scale };
        let holds_hand = (is_couple && random.unit() < 0.75) || is_with_child;
        let hand = holds_hand.then_some(if side > 0.0 { HandSide::Left } else { HandSide::Right });
        let companion = people.add(Person {
            speed,
            walk_speed,
            is_female: is_couple.then_some(!is_woman),
            is_kid: is_with_child,
            following: Some(Following { leader: leader_id, aside: side * gap, behind, hand, is_tight: false }),
            route: route.clone(),
            ..Person::new(seed, height_scale)
        });
        companions.push(companion);
        if let Some(leader) = people.get_mut(leader_id) {
            if hand.is_some() {
                leader.hand_companion = Some(companion);
            }
            if i == 0 {
                leader.mate = Some(companion);
            }
        }
    }
    companions
}
