use std::collections::HashSet;

use shared::js::{atan2, cos, min, or, sign, sin};
use shared::math::{clamp, length2};
use world::people::clips::Clip;
use world::people::crowd::person::{Act, Person, PersonId};

use super::man::{can_stand, is_child, shift};
use super::targets::Man;
use super::{PeopleWorld, Street, TownPeople};

/// Машина игрока, от которой отбегают.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DangerousCar {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub speed: f64,
    /// Скорость вбок, вправо.
    pub side_speed: f64,
}

/// Прохожий отбегает от машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dodge {
    /// В какую сторону от машины: 1 вправо, -1 влево.
    side: f64,
    since: f64,
    speed: f64,
    limit: f64,
    /// Походка до испуга.
    walk: Option<Clip>,
}

impl Dodge {
    pub(super) fn walk(&self) -> Option<Clip> {
        self.walk
    }
}

const CAR_LENGTH: f64 = 2.45;
const CAR_WIDTH: f64 = 1.2;
const NOTICE_TIME: f64 = 1.7;
const RUN_ACCELERATION: f64 = 13.0;
const LONGEST_STEP: f64 = 0.05;
const STANDING: f64 = 0.5;
const FAR: f64 = 60.0;

/// Куда смотрит нос машины и куда она едет.
#[derive(Clone, Copy)]
struct CarMotion {
    pace: f64,
    nose: [f64; 2],
    course: [f64; 2],
}

impl From<&DangerousCar> for CarMotion {
    fn from(car: &DangerousCar) -> Self {
        let pace = length2(car.speed, car.side_speed);
        let nose = [sin(car.yaw), cos(car.yaw)];
        let course = [(nose[0] * car.speed + nose[1] * car.side_speed) / pace, (nose[1] * car.speed - nose[0] * car.side_speed) / pace];
        Self { pace, nose, course: if pace > STANDING { course } else { nose } }
    }
}

#[derive(Clone, Copy)]
struct Threat {
    is_danger: bool,
    is_passing: bool,
}

impl Threat {
    fn new(pace: f64, along: f64, across: f64, width: f64) -> Self {
        let is_approaching = pace > STANDING && along > -CAR_LENGTH && along < CAR_LENGTH + 1.0 + pace * NOTICE_TIME;
        Self { is_danger: is_approaching && across.abs() < width, is_passing: is_approaching && across.abs() < width + 2.5 }
    }
}

fn turn_towards(yaw: f64, target: f64, part: f64) -> f64 {
    yaw + atan2(sin(target - yaw), cos(target - yaw)) * part
}

/// Обходит стоящую машину, в которую упёрся.
fn walk_around(world: &dyn PeopleWorld, man: &mut Person, along: f64, across: f64, [sin, cos]: [f64; 2], dt: f64) {
    let depth = CAR_WIDTH - across.abs();
    if depth <= 0.0 || along.abs() >= CAR_LENGTH {
        return;
    }
    let out = sign(or(across, 1.0)) * min(depth, 2.6 * dt);
    let pass = sign(or(along, 1.0)) * 1.4 * dt;
    shift(world, man, cos * out + sin * pass, -sin * out + cos * pass);
}

fn start(street: &mut Street<'_>, id: PersonId, across: f64, [sin, cos]: [f64; 2]) -> Option<Dodge> {
    let man = street.people.get(id)?;
    let side = sign(if across == 0.0 { street.random.unit() - 0.5 } else { across });
    let is_free = |way: f64| can_stand(street.world, man.x + cos * way * 1.5, man.y - sin * way * 1.5);
    Some(Dodge {
        side: if is_free(side) || !is_free(-side) { side } else { -side },
        since: street.now + if is_child(man) { 0.0 } else { 0.08 + street.random.unit() * 0.34 },
        speed: 0.0,
        limit: 3.7 + street.random.unit() * 1.5,
        walk: man.look.map(|look| look.walk_clip),
    })
}

impl TownPeople {
    /// Человек больше не отбегает, походка прежняя.
    pub(super) fn stop_dodge(&mut self, street: &mut Street<'_>, id: PersonId) {
        let Some(dodge) = self.dodging.shift_remove(&id) else { return };
        let look = street.people.get_mut(id).and_then(|man| man.look.as_mut());
        if let (Some(look), Some(walk), false) = (look, dodge.walk, self.running.contains_key(&id)) {
            look.walk_clip = walk;
        }
    }

    fn flee(&mut self, street: &mut Street<'_>, id: PersonId, threat: Threat, motion: &CarMotion, dt: f64) {
        let now = street.now;
        let (Some(dodge), Some(man)) = (self.dodging.get_mut(&id), street.people.get_mut(id)) else { return };
        if now < dodge.since {
            return;
        }
        let limit = if threat.is_danger { min(dodge.limit, 1.7 + motion.pace * 0.45) } else { 0.0 };
        let change = RUN_ACCELERATION * dt;
        dodge.speed += clamp(limit - dodge.speed, -change, change);
        if !threat.is_danger && dodge.speed < 0.2 {
            if threat.is_passing {
                man.act = Some(Act { clip: Clip::Fear, ends_at: now + 0.35, yaw: man.yaw });
            } else {
                self.stop_dodge(street, id);
            }
            return;
        }
        let [sin, cos] = motion.course;
        let (dx, dy) = (cos * dodge.side, -sin * dodge.side);
        let yaw = atan2(dx, dy);
        man.yaw = Some(turn_towards(man.heading(), yaw, min(1.0, dt * 11.0)));
        man.act = Some(Act { clip: Clip::Fear, ends_at: now + 0.35, yaw: Some(yaw) });
        man.gaze.is_at_player_until = now + 1.5;
        if let Some(look) = man.look.as_mut().filter(|look| !look.kind.is_busy() && dodge.speed > 2.0) {
            look.walk_clip = Clip::Run;
        }
        shift(street.world, man, dx * dodge.speed * dt, dy * dodge.speed * dt);
    }

    fn react(&mut self, street: &mut Street<'_>, id: PersonId, car: &DangerousCar, motion: &CarMotion, is_leader: bool, dt: f64) {
        let Some(man) = street.people.get_mut(id) else { return };
        let CarMotion { pace, nose, course } = *motion;
        let (dx, dy) = (man.x - car.x, man.y - car.y);
        let is_dodging = self.dodging.contains_key(&id);
        if dx * dx + dy * dy > FAR * FAR && !is_dodging {
            return;
        }
        let (along, across) = (dx * course[0] + dy * course[1], dx * course[1] - dy * course[0]);
        if pace <= STANDING && !is_dodging {
            walk_around(street.world, man, along, across, nose, dt);
            return;
        }
        let width = if is_dodging { 2.5 } else { 1.6 } + if is_leader { 0.7 } else { 0.0 };
        let threat = Threat::new(pace, along, across, width);
        if threat.is_danger && !is_dodging {
            self.dodging.extend(start(street, id, across, course).map(|dodge| (id, dodge)));
        }
        if self.dodging.contains_key(&id) {
            self.flee(street, id, threat, motion, dt);
        }
    }

    /// Прохожие замечают машину игрока и отбегают с её пути.
    pub(super) fn step_dodge(&mut self, street: &mut Street<'_>) {
        let dt = clamp(street.now - self.dodged_at, 0.0, LONGEST_STEP);
        self.dodged_at = street.now;
        if dt == 0.0 {
            return;
        }
        let crowd = if street.car.is_some() { street.crowd } else { &[] };
        let in_danger = |&id: &PersonId| {
            let is_up = street.people.get(id).is_some_and(|man| man.is_placed() && !man.is_hidden && !man.is_sitting);
            is_up && !self.fallen.contains_key(&Man::Walker(id))
        };
        let men: Vec<PersonId> = crowd.iter().copied().filter(in_danger).collect();
        let present: HashSet<PersonId> = men.iter().copied().collect();
        let left: Vec<PersonId> = self.dodging.keys().copied().filter(|id| !present.contains(id)).collect();
        for id in left {
            self.stop_dodge(street, id);
        }
        let Some(car) = street.car else { return };
        let leader_of = |street: &Street<'_>, id: PersonId| street.people.get(id)?.following.map(|following| following.leader);
        let leaders: HashSet<PersonId> = men.iter().filter_map(|&id| leader_of(street, id)).collect();
        let motion = CarMotion::from(&car);
        for id in men {
            if leader_of(street, id).is_none() {
                self.react(street, id, &car, &motion, leaders.contains(&id), dt);
            }
        }
    }
}
