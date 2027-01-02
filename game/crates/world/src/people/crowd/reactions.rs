use shared::js::{atan2, exp, min, or};
use shared::math::{clamp, length2, lerp, wrap_angle};
use shared::random::Random;

use super::appearance::Appearance;
use super::pedestrians::PedestrianKind;
use super::person::{Act, Gaze, People, Person, PersonId};
use super::stance::has_busy_hands;
use crate::people::clips::Clip;

const fn sight(longitude: f64, latitude: f64, radius: f64) -> [f64; 3] {
    [(longitude - 30.3158) * 55762.0, (latitude - 59.93905) * 111420.0, radius]
}

/// Что в городе фотографируют: x, y и радиус.
const PHOTO_SIGHTS: [[f64; 3]; 12] = [
    [0.0, 0.0, 95.0],
    sight(30.3022, 59.9364, 80.0),
    sight(30.3084, 59.9326, 80.0),
    sight(30.3246, 59.9342, 90.0),
    sight(30.3287, 59.9401, 90.0),
    sight(30.337, 59.9331, 70.0),
    sight(30.3061, 59.9341, 110.0),
    sight(30.3128, 59.9405, 80.0),
    sight(30.3435, 59.9333, 45.0),
    sight(30.3258, 59.9357, 40.0),
    sight(30.3316, 59.9377, 50.0),
    sight(30.3165, 59.9502, 120.0),
];

/// Чьими глазами видна толпа: игрок на улице или в метро.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viewer {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub eye_height: f64,
    /// Из машины никого не пугают.
    pub is_driving: bool,
}

/// Как прохожие замечают игрока: помнит, куда и как быстро он бежит.
#[derive(Clone, Debug, Default)]
pub struct Reactions {
    last_position: Option<[f64; 2]>,
    speed: f64,
    direction: [f64; 2],
}

/// Отшатнувшегося сносит в сторону с затуханием.
fn slide_aside(person: &mut Person, dt: f64) {
    let shove = &mut person.shove;
    if shove.speed[0] == 0.0 {
        return;
    }
    let decay = exp(-dt * 5.0);
    shove.step = shove.speed.map(|speed| speed * dt);
    shove.speed = shove.speed.map(|speed| speed * decay);
    if shove.speed[0].abs() + shove.speed[1].abs() < 0.1 {
        *shove = Default::default();
    }
}

/// Игрок относительно человека.
struct Meeting {
    dx: f64,
    dy: f64,
    distance: f64,
    now: f64,
}

/// Поворачивает голову: к игроку, к спутнику, по сторонам.
fn turn_head(person: &mut Person, companion: Option<[f64; 2]>, eye_height: f64, meeting: &Meeting, dt: f64, random: &mut dyn Random) {
    let &Meeting { dx, dy, distance, now } = meeting;
    let heading = person.heading();
    let bearing = wrap_angle(atan2(dx, dy) - heading);
    let timer = person.gaze.glance_timer.unwrap_or_else(|| random.unit() * 3.0) - dt;
    if timer < 0.0 {
        let timer = 1.2 + random.unit() * 3.5;
        let glance_yaw = if random.unit() < 0.45 { (random.unit() - 0.5) * 1.3 } else { 0.0 };
        let is_at_player = distance < 9.0 && bearing.abs() < 1.9 && random.unit() < 0.5;
        person.gaze = Gaze { glance_timer: Some(timer), glance_yaw, is_at_player, ..person.gaze };
    } else {
        person.gaze.glance_timer = Some(timer);
    }
    let gaze = person.gaze;
    let is_looking_at_device = person.act.is_some_and(|act| matches!(act.clip, Clip::Photo | Clip::PhoneStand | Clip::TextStand))
        || (person.steps.walk_clip == Some(Clip::PhoneWalk) && person.steps.amount > 0.5);
    let (mut yaw, mut pitch) = (gaze.glance_yaw, 0.0);
    let is_follower = person.following.is_some();
    if now < gaze.is_at_player_until || (gaze.is_at_player && distance < 10.0 && !is_looking_at_device) {
        yaw = bearing;
        pitch = clamp(atan2(eye_height - 1.62 - person.z, distance), -0.4, 0.4);
    } else if is_looking_at_device {
        yaw *= 0.15;
    } else if (is_follower && !gaze.is_at_player && gaze.glance_yaw > 0.1) || (person.mate.is_some() && gaze.glance_yaw < -0.1) {
        yaw = companion.map_or(yaw, |[x, y]| wrap_angle(atan2(x - person.x, y - person.y) - heading));
    }
    let ease = min(1.0, dt * 6.0);
    person.gaze.yaw = lerp(or(gaze.yaw, 0.0), -clamp(yaw, -1.25, 1.25), ease);
    person.gaze.pitch = lerp(or(gaze.pitch, 0.0), -pitch, ease);
}

/// Выбирает занятие: сфотографировать вид или достать телефон. Отдаёт занятие спутника.
fn choose_act(person: &mut Person, look: &Appearance, now: f64, dt: f64, random: &mut dyn Random) -> Option<Act> {
    if person.following.is_some() || person.is_sitting || person.is_stationary {
        return None;
    }
    let wait = person.next_act_in.unwrap_or_else(|| 2.0 + random.unit() * 9.0) - dt;
    person.next_act_in = Some(wait);
    if wait >= 0.0 || person.act.is_some() {
        return None;
    }
    person.next_act_in = Some(5.0 + random.unit() * 9.0);
    if person.is_on_road || person.is_road_ahead || person.wait_time > 0.0 || person.walk_speed == 0.0 {
        return None;
    }
    let chance = if look.kind == PedestrianKind::Tourist { 0.75 } else { 0.16 };
    let sight = PHOTO_SIGHTS.iter().find(|[x, y, radius]| length2(x - person.x, y - person.y) < *radius);
    if let Some([x, y, _]) = sight.filter(|_| !has_busy_hands(look.walk_clip) && random.unit() < chance) {
        let clip = if random.unit() < 0.7 { Clip::Photo } else { Clip::LookUp };
        let ends_at = now + 4.0 + random.unit() * 5.0;
        let act = Act { clip, ends_at, yaw: Some(atan2(x - person.x, y - person.y)) };
        person.act = Some(act);
        return person.mate.map(|_| Act { clip: if random.unit() < 0.5 { Clip::Point } else { Clip::LookUp }, ..act });
    }
    if !look.kind.is_busy() && random.unit() < 0.05 {
        person.act = Some(Act::new(Clip::PhoneStand, now + 5.0 + random.unit() * 7.0));
    }
    None
}

impl Reactions {
    /// Запоминает, как движется игрок. `is_counted`: он идёт пешком.
    pub fn track_player(&mut self, viewer: &Viewer, dt: f64, is_counted: bool) {
        if let Some([x, y]) = self.last_position.filter(|_| dt > 0.0001) {
            let velocity = [(viewer.x - x) / dt, (viewer.y - y) / dt];
            let speed = length2(velocity[0], velocity[1]);
            if speed < 30.0 {
                self.speed = lerp(self.speed, if is_counted { speed } else { 0.0 }, min(1.0, dt * 8.0));
                self.direction = velocity.map(|part| part / or(speed, 1.0));
            }
        }
        self.last_position = Some([viewer.x, viewer.y]);
    }

    /// Пугается бегущего на него игрока.
    fn take_fright(&self, person: &mut Person, viewer: &Viewer, meeting: &Meeting) {
        let &Meeting { dx, dy, distance, now } = meeting;
        let [direction_x, direction_y] = self.direction;
        let approach = -(dx * direction_x + dy * direction_y) / distance;
        let is_scared = person.act.is_some_and(|act| act.clip == Clip::Fear) || person.next_scare_at > now;
        if viewer.is_driving || self.speed <= 3.4 || distance >= 3.4 || approach.is_nan() || approach <= 0.55 || is_scared {
            return;
        }
        person.act = Some(Act::new(Clip::Fear, now + 0.75));
        person.next_scare_at = now + 4.0;
        person.gaze.is_at_player_until = now + 3.6;
        let side = if dx * direction_y - dy * direction_x > 0.0 { -1.0 } else { 1.0 };
        person.shove.speed = [-direction_y * -side * 2.6, direction_x * -side * 2.6];
    }

    /// Шаг человека: испуг, взгляд, занятие. Дальше шестидесяти метров только заканчивает начатое.
    pub fn update_person(&self, people: &mut People, id: PersonId, viewer: &Viewer, now: f64, dt: f64, random: &mut dyn Random) {
        let Some(person) = people.get(id) else { return };
        let companion = person.following.map(|following| following.leader).or(person.mate);
        let companion = companion.and_then(|id| people.get(id)).map(|companion| [companion.x, companion.y]);
        let Some(person) = people.get_mut(id) else { return };
        let (dx, dy) = (viewer.x - person.x, viewer.y - person.y);
        let meeting = Meeting { dx, dy, distance: or(length2(dx, dy), 1.0), now };
        if person.act.is_some_and(|act| now > act.ends_at) {
            person.act = None;
            person.next_act_in = Some(4.0 + random.unit() * 8.0);
        }
        if meeting.distance > 60.0 {
            return;
        }
        let look = person.look;
        if let Some(look) = look.filter(|_| !person.has_own_pace) {
            person.has_own_pace = true;
            person.walk_speed *= look.speed_factor;
        }
        self.take_fright(person, viewer, &meeting);
        slide_aside(person, dt);
        turn_head(person, companion, viewer.eye_height, &meeting, dt, random);
        let mate_act = look.and_then(|look| choose_act(person, &look, now, dt, random));
        if let (Some(act), Some(mate)) = (mate_act, person.mate)
            && let Some(mate) = people.get_mut(mate)
        {
            mate.act = Some(act);
        }
    }
}
