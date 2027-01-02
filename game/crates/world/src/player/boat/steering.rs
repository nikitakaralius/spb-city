use shared::js::{atan2, cos, exp, max, min, pow, sin};
use shared::math::{clamp, length2, lerp};

use super::hull::BoatBody;
use super::shore::{Pose, Shore};
use super::spots::free_water_ahead;
use crate::player::camera::{Bounce, ease};
use crate::player::{Moment, Player};

const CRUISE: f64 = 9.0;
const FULL: f64 = 17.0;
/// Сколько секунд жать вперёд и стоять на месте, чтобы катер сам пошёл к открытой воде.
const STUCK: f64 = 1.2;
const ESCAPE: f64 = 3.5;
const TURN_TO_ESCAPE: f64 = 1.7;
/// Круги корпуса, которыми он касается судов: вперёд и радиус.
const CIRCLES: [[f64; 2]; 3] = [[2.5, 1.15], [0.0, 1.45], [-2.1, 1.4]];

/// Курс к открытой воде и сколько секунд его держать.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Escape {
    heading: f64,
    left: f64,
}

/// Катер игрока.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boat {
    pub speed: f64,
    pub body: BoatBody,
    turn_rate: f64,
    hit_pause: f64,
    pub(super) shore: Shore,
    escape: Option<Escape>,
    /// Откуда следим, стоит ли катер на месте. Пусто, пока игрок ни разу не отпустил газ: старая игра считает,
    /// что до этого катер не сдвинулся.
    checked: Option<[f64; 2]>,
    stuck: f64,
}

impl Boat {
    /// Садится в катер на этом месте.
    pub(crate) fn board(&mut self) {
        self.speed = 0.0;
        self.escape = None;
        self.checked = self.checked.map(|_| [f64::INFINITY; 2]);
    }

    fn notice_stuck(&mut self, player: &Player, moment: &Moment<'_>, heading: f64) {
        let has_moved = self.checked.is_some_and(|[x, y]| length2(player.x - x, player.y - y) > 2.5);
        if moment.input.forward == 0.0 || has_moved {
            self.checked = Some([player.x, player.y]);
            self.stuck = 0.0;
            return;
        }
        self.stuck += moment.dt;
        if self.stuck > STUCK {
            self.stuck = 0.0;
            self.escape = Some(Escape { heading: open_heading(player, moment, heading), left: ESCAPE });
        }
    }

    /// Разворачивает застрявший катер к открытой воде. Отвечает, на сколько повернул.
    fn escape(&mut self, player: &mut Player, moment: &Moment<'_>, heading: f64, mut escape: Escape) -> f64 {
        let dt = moment.dt;
        let rest = atan2(sin(escape.heading - heading), cos(escape.heading - heading));
        escape.left -= dt;
        self.escape = (escape.left >= 0.0 && moment.input.forward != 0.0).then_some(escape);
        if self.escape.is_some() {
            if rest.abs() < 0.5 {
                let ahead = [player.x + sin(heading) * dt * 4.0, player.y + cos(heading) * dt * 4.0];
                let around = moment.around;
                if around.can_boat_be_at(player.ground, ahead) && !around.ground.is_inside_building(ahead[0], ahead[1]) {
                    [player.x, player.y] = ahead;
                }
                self.speed = max(self.speed, 2.0);
            } else {
                self.speed *= exp(-dt * 4.0);
            }
        }
        clamp(rest, -dt * TURN_TO_ESCAPE, dt * TURN_TO_ESCAPE)
    }

    /// Отталкивает катер от судов. `true`: задел.
    fn push_off_ships(&mut self, player: &mut Player, moment: &Moment<'_>, heading: f64) -> bool {
        let (boat_sin, boat_cos) = (sin(heading), cos(heading));
        let mut has_hit = false;
        for hull in moment.around.hulls_near([player.x, player.y]) {
            let (sin, cos) = (sin(hull.heading), cos(hull.heading));
            for [offset, radius] in CIRCLES {
                let (dx, dy) = (player.x + boat_sin * offset - hull.x, player.y + boat_cos * offset - hull.y);
                let (along, across) = (dx * sin + dy * cos, dx * cos - dy * sin);
                let near_along = clamp(along, -hull.half_length, hull.half_length);
                let width = hull.half_width * (1.0 - pow(near_along.abs() / hull.half_length, 4.0) * 0.7);
                let gap = [along - near_along, across - clamp(across, -width, width)];
                let distance = length2(gap[0], gap[1]);
                if distance >= radius {
                    continue;
                }
                let [push_along, push_across] = if distance > 0.0001 {
                    gap.map(|part| part / distance * (radius - distance))
                } else {
                    [0.0, if across < 0.0 { -1.0 } else { 1.0 } * (hull.half_width + radius - across.abs())]
                };
                let share = min(1.0, 0.6 / shared::js::or(length2(push_along, push_across), 1.0));
                let to =
                    [player.x + (push_along * sin + push_across * cos) * share, player.y + (push_along * cos - push_across * sin) * share];
                has_hit = true;
                if moment.around.can_boat_be_at(player.ground, to) {
                    [player.x, player.y] = to;
                }
            }
        }
        if has_hit {
            self.speed *= exp(-moment.dt * 5.0);
        }
        has_hit
    }

    /// Кадр на катере: ход, поворот, берег, удары о суда, качка.
    pub(in crate::player) fn step(&mut self, player: &mut Player, moment: &mut Moment<'_>, bounce: &mut Bounce) {
        let (dt, input) = (moment.dt, moment.input);
        let is_flooded = moment.around.is_flooded();
        self.speed += (input.forward * if input.is_fast { FULL } else { CRUISE } - self.speed) * min(1.0, dt * 0.7);
        let speed_before = self.speed;
        let mut heading = player.boat_yaw.unwrap_or(player.yaw);
        let wanted = input.side * 0.85 * clamp(self.speed.abs() / 4.0, 0.6, 1.0);
        self.turn_rate = lerp(self.turn_rate, wanted, ease(dt, 8.0));
        self.notice_stuck(player, moment, heading);
        let turn = match self.escape {
            Some(escape) => self.escape(player, moment, heading, escape),
            None => dt * self.turn_rate,
        };
        heading += turn;
        player.yaw += turn;

        let mut pose = Pose::new(heading);
        pose.at = [player.x + pose.sin * self.speed * dt, player.y + pose.cos * self.speed * dt];
        pose.blocked = pose.blocked_at(player, moment, pose.at);
        if pose.blocked > 0 && is_flooded {
            self.push_off_walls(player, moment, &mut pose);
        }
        if pose.blocked > 0 && moment.around.water_level < 0.9 {
            self.slide_along_shore(player, moment, &mut pose, &mut heading);
        } else {
            self.shore.side = 0.0;
        }
        let is_better = |pose: &Pose, player: &Player| {
            pose.blocked <= pose.blocked_at(player, moment, [player.x, player.y])
                && !moment.around.ground.is_inside_building(pose.at[0], pose.at[1])
        };
        if pose.blocked == 0 || is_better(&pose, player) {
            [player.x, player.y] = pose.at;
        } else {
            self.speed *= if is_flooded { -0.35 } else { exp(-dt * 3.0) };
        }
        let is_hit = self.push_off_ships(player, moment, heading) || pose.blocked > 0;
        let impact = if is_hit && self.hit_pause == 0.0 { speed_before.abs() } else { 0.0 };
        self.hit_pause = if is_hit { 0.4 } else { max(0.0, self.hit_pause - dt) };
        if impact > 3.0 {
            self.speed = -speed_before * 0.22;
        }
        player.boat_yaw = Some(heading);
        self.body.sail(player, moment, bounce, heading, self.speed, impact);
    }
}

/// Курс, по которому впереди больше всего открытой воды.
fn open_heading(player: &Player, moment: &Moment<'_>, heading: f64) -> f64 {
    let mut best = (0.0, heading);
    for turn in 0..24 {
        let course = f64::from(turn) * 0.2618;
        let run = free_water_ahead(moment.around, player.ground, [player.x, player.y], course, 90.0) + 4.0 * cos(course - heading);
        if run > best.0 {
            best = (run, course);
        }
    }
    best.1
}
