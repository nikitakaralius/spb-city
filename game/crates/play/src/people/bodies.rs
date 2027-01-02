use std::f64::consts::PI;

use shared::js::{cos, max, min, or, sin};
use shared::math::length2;
use shared::people::Pose;
use world::people::clips::Clip;
use world::people::crowd::person::{Act, Following, People};
use world::people::stage::Stage;

use super::hits::Cylinder;
use super::targets::{Man, Target};
use super::{Street, TownPeople, blood};

pub const FALL_TIME: f64 = 0.45;
const SLIDE: f64 = 0.2;
const BODY_TIME: f64 = 40.0;
const BODY_TIME_LIMIT: f64 = 90.0;
const BODY_COUNT: usize = 20;
const BODY_FAR: f64 = 45.0;

pub fn fall_amount(age: f64) -> f64 {
    let part = min(1.0, age / FALL_TIME);
    part * part
}

/// Как стоял полицейский, когда в него попали.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Script {
    pose: Pose,
    height: f64,
    heading: f64,
}

/// Упавший человек.
#[derive(Clone, Debug)]
pub struct Fallen {
    pub man: Man,
    /// Каким он был, пока стоял.
    pub body: Cylinder,
    /// Куда человек смотрел, x и z.
    forward: [f64; 2],
    /// Когда упал, секунды.
    pub since: f64,
    /// Насколько уже лежит, от 0 до 1.
    pub amount: f64,
    /// Сумма толчков, x и z.
    push: [f64; 2],
    toss: f64,
    /// 1 падает вперёд, -1 назад.
    sign: f64,
    /// Где лёг прохожий: x, y, курс.
    place: Option<[f64; 3]>,
    script: Option<Script>,
    is_expired: bool,
    /// Убран под землю.
    pub is_buried: bool,
    pub has_bled: bool,
}

impl Fallen {
    /// Где сейчас стоят ноги упавшего с учётом толчков, x и z.
    fn spot(&self, people: &People) -> [f64; 2] {
        let Cylinder { x, z, .. } = self.body;
        match self.man {
            Man::Walker(id) => people.get(id).map_or([x, z], |man| [man.x, -man.y]),
            Man::Cop(_) => [x + self.push[0] * SLIDE * self.amount, z + self.push[1] * SLIDE * self.amount],
        }
    }

    /// Точка на земле на заданном расстоянии от ног в сторону падения.
    pub fn point_along(&self, people: &People, distance: f64) -> [f64; 2] {
        let [x, z] = self.spot(people);
        let reach = (self.sign * distance) / or(length2(self.forward[0], self.forward[1]), 1.0);
        [x + self.forward[0] * reach, z + self.forward[1] * reach]
    }

    /// Ноги и голова.
    pub fn line(&self, people: &People) -> [[f64; 3]; 2] {
        let [x, z] = self.spot(people);
        let lean = (self.amount * PI) / 2.0;
        let [head_x, head_z] = self.point_along(people, self.body.height * sin(lean));
        let bottom = self.body.bottom + 0.13;
        [[x, bottom, z], [head_x, bottom + self.body.height * cos(lean), head_z]]
    }

    fn is_in_view(&self, [eye_x, eye_y, yaw]: [f64; 3]) -> bool {
        let (dx, dy) = (self.body.x - eye_x, -self.body.z - eye_y);
        let distance = length2(dx, dy);
        distance < BODY_FAR && dx * sin(yaw) + dy * cos(yaw) > distance * 0.4
    }

    /// Кладёт полицейского в позу падения.
    fn lay_cop(&self, stage: &mut Stage, people: &People) {
        let (Man::Cop(id), Some(script)) = (self.man, &self.script) else { return };
        if stage.person(id).is_some() {
            let [spot_x, spot_z] = self.spot(people);
            let [x, z] = stage.at(spot_x, -spot_z);
            let pose = lying_pose(&script.pose, self.sign, self.amount, self.is_buried);
            stage.lay(id.slot, [x, script.height, z], script.heading, &pose);
        }
    }

    /// Прохожий лежит, где упал, что бы ни делала с ним улица.
    fn hold_walker(&mut self, people: &mut People, age: f64) {
        let Man::Walker(id) = self.man else { return };
        let Some(man) = people.get_mut(id) else { return };
        let part = min(1.0, age / FALL_TIME);
        man.hop_height = self.toss * 4.0 * part * (1.0 - part);
        if man.act.is_none_or(|act| act.ends_at != f64::INFINITY) {
            man.act = Some(SCARED_FOREVER);
        }
        if age >= FALL_TIME {
            let [x, y, yaw] = *self.place.get_or_insert([man.x, man.y, man.heading()]);
            (man.x, man.y, man.yaw) = (x, y, Some(yaw));
        }
        man.fall = self.sign * 90.0 * self.amount;
    }
}

pub(super) const SCARED_FOREVER: Act = Act::new(Clip::Fear, f64::INFINITY);

/// Поза упавшего: руки и ноги раскинуты, тело наклонено на долю падения.
pub fn lying_pose(pose: &Pose, sign: f64, amount: f64, is_buried: bool) -> Pose {
    Pose {
        left_grip: None,
        right_grip: None,
        free: Some(true),
        left_arm: Some([20.0, 35.0, 0.0]),
        right_arm: Some([10.0, 50.0, 0.0]),
        left_elbow: Some(35.0),
        right_elbow: Some(25.0),
        left_leg: Some([4.0, 9.0]),
        right_leg: Some([-2.0, 7.0]),
        left_knee: Some(8.0),
        right_knee: Some(14.0),
        torso: Some([0.0; 3]),
        head: Some([0.0, 12.0, 0.0]),
        tilt: Some(sign * 90.0 * amount + pose.tilt.unwrap_or(0.0) * (1.0 - amount)),
        dy: Some(if is_buried { -5.0 } else { pose.dy.unwrap_or(0.0) * (1.0 - amount) + 0.13 * amount }),
        ..*pose
    }
}

fn fall_sign(gait: Option<Clip>, forward: [f64; 2], dir: [f64; 3]) -> f64 {
    match gait {
        Some(Clip::PramWalk) => -1.0,
        Some(Clip::CartWalk) => 1.0,
        _ if forward[0] * dir[0] + forward[1] * dir[2] > 0.0 => 1.0,
        _ => -1.0,
    }
}

impl TownPeople {
    /// Роняет человека. `gait`: его походка, пока он не испугался.
    pub(super) fn lay(street: &mut Street<'_>, man: Man, target: &Target, dir: [f64; 3], gait: Option<Clip>) -> Fallen {
        let (forward, script) = match man {
            Man::Walker(id) => {
                let yaw = street.people.get(id).map_or(0.0, |man| man.heading());
                ([sin(yaw), -cos(yaw)], None)
            }
            Man::Cop(id) => {
                let stage = &mut *street.stage;
                let person = &stage.people()[id.slot];
                let (figure, pose) = (&person.figure, person.pose);
                let chest = &figure.bones[0].elements;
                let here = stage.world(figure.x, figure.z);
                let ahead = stage.world(figure.x + chest[8], figure.z + chest[10]);
                let script = Script { pose, height: figure.y, heading: figure.heading };
                stage.hold(id.slot);
                ([ahead[0] - here[0], here[1] - ahead[1]], Some(script))
            }
        };
        Fallen {
            man,
            body: target.body,
            forward,
            since: street.now,
            amount: 0.0,
            push: [0.0; 2],
            toss: 0.0,
            sign: fall_sign(gait, forward, dir),
            place: None,
            script,
            is_expired: false,
            is_buried: false,
            has_bled: false,
        }
    }

    pub(super) fn shove(street: &mut Street<'_>, state: &mut Fallen, dir: [f64; 3], force: f64) {
        state.push = [state.push[0] + dir[0] * force, state.push[1] + dir[2] * force];
        state.toss = min(0.6, state.toss + max(0.0, force - 2.0) * 0.1);
        let Man::Walker(id) = state.man else { return };
        match &mut state.place {
            None => {
                if let Some(man) = street.people.get_mut(id) {
                    man.shove.speed = [state.push[0], -state.push[1]];
                }
            }
            Some([x, y, _]) => {
                let (next_x, next_y) = (*x + dir[0] * force * 0.02, *y - dir[2] * force * 0.02);
                if !street.world.is_inside_building(next_x, next_y) {
                    (*x, *y) = (next_x, next_y);
                }
            }
        }
    }

    fn expire_oldest(&mut self) {
        let lying = self.fallen.values().filter(|state| !state.is_buried).count();
        let extra = lying.saturating_sub(BODY_COUNT);
        self.fallen.values_mut().filter(|state| !state.is_buried).take(extra).for_each(|state| state.is_expired = true);
    }

    fn bleed(street: &mut Street<'_>, state: &mut Fallen, age: f64) {
        if let Man::Walker(id) = state.man
            && street.people.get(id).is_some_and(|man| man.is_passenger)
        {
            return;
        }
        if let Some(puff) = blood::spurt(state, street.people, age) {
            street.world.emit(&puff, street.random);
        }
        if blood::is_puddle_due(state, age) {
            state.has_bled = true;
            let puddle = blood::puddle(state, street.people, street.random.unit());
            street.world.spill(puddle, street.random);
        }
    }

    fn vanish(street: &mut Street<'_>, state: &mut Fallen) {
        match state.man {
            Man::Cop(_) => {
                state.is_buried = true;
                state.lay_cop(street.stage, street.people);
            }
            Man::Walker(id) => {
                let Some(man) = street.people.get_mut(id) else { return };
                man.is_hidden = true;
                if man.route.is_some() || man.stroll.target.is_some() {
                    man.following = Some(Following::NOBODY);
                }
            }
        }
    }

    /// Двигает упавших. Отдаёт, остаётся ли этот в списке.
    fn step_body(street: &mut Street<'_>, state: &mut Fallen) -> bool {
        if state.is_buried {
            return true;
        }
        let age = max(0.0, street.now - state.since);
        let was_settled = state.amount == 1.0;
        state.amount = fall_amount(age);
        state.hold_walker(street.people, age);
        if !was_settled {
            state.lay_cop(street.stage, street.people);
        }
        Self::bleed(street, state, age);
        let is_expired = state.is_expired || age > BODY_TIME_LIMIT || (age > BODY_TIME && !state.is_in_view(street.viewer));
        if is_expired {
            Self::vanish(street, state);
        }
        match state.man {
            Man::Walker(id) => !is_expired && street.people.get(id).is_some() && street.crowd.contains(&id),
            Man::Cop(id) => street.stage.person(id).is_some(),
        }
    }

    /// Упавшие падают, лежат, сдвигаются от новых попаданий и со временем исчезают.
    pub(super) fn step_bodies(&mut self, street: &mut Street<'_>) {
        self.expire_oldest();
        self.fallen.retain(|_, state| Self::step_body(street, state));
    }

    /// Поднимает полицейского: место на площадке снова свободно.
    pub fn revive(&mut self, stage: &mut Stage, slot: usize) {
        self.fallen.shift_remove(&Man::Cop(stage.person_id(slot)));
        stage.release(slot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fall_amount_over_time_speeds_up_to_full() {
        assert_eq!([0.0, 0.225, 0.45, 3.0].map(fall_amount), [0.0, 0.25, 1.0, 1.0]);
    }
}
