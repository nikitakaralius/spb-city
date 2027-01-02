use shared::js::{cos, exp, min, or, sign, sin};
use shared::math::{length2, lerp};

use super::steering::Boat;
use crate::player::{Moment, Player};

/// Точки корпуса, по которым видно берег: вперёд и вбок.
const HULL: [[f64; 2]; 6] = [[0.0, 0.0], [3.6, 0.0], [-3.0, 1.2], [-3.0, -1.2], [1.0, 1.3], [1.0, -1.3]];
const PROBE_RADII: [f64; 4] = [0.5, 1.0, 2.0, 4.0];
const PROBES: i32 = 12;

/// Корпус на новом месте: сколько его точек на суше.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    pub sin: f64,
    pub cos: f64,
    pub at: [f64; 2],
    pub blocked: usize,
}

/// Как катер идёт вдоль берега.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Shore {
    /// В какую сторону отворачивает нос: -1 или 1, 0 берега нет.
    pub side: f64,
    /// Куда от берега вода.
    normal: Option<[f64; 2]>,
}

impl Pose {
    pub fn new(heading: f64) -> Self {
        Self { sin: sin(heading), cos: cos(heading), at: [0.0; 2], blocked: 0 }
    }

    fn points(&self, [x, y]: [f64; 2]) -> [[f64; 2]; 6] {
        HULL.map(|[ahead, aside]| [x + self.sin * ahead + self.cos * aside, y + self.cos * ahead - self.sin * aside])
    }

    /// Сколько точек корпуса окажется на суше, если поставить катер сюда.
    pub fn blocked_at(&self, player: &Player, moment: &Moment<'_>, at: [f64; 2]) -> usize {
        self.points(at).into_iter().filter(|&point| !moment.around.can_boat_be_at(player.ground, point)).count()
    }

    fn shifted(&self, [dx, dy]: [f64; 2], share: f64) -> [f64; 2] {
        [self.at[0] + dx * share, self.at[1] + dy * share]
    }

    fn towards_water(&self, player: &Player, moment: &Moment<'_>) -> [f64; 2] {
        let is_open = |point: [f64; 2]| moment.around.can_boat_be_at(player.ground, point);
        let way = |[x, y]: [f64; 2]| {
            let around = |radius: f64| {
                (0..PROBES).map(move |probe| [cos(f64::from(probe) * 0.5236) * radius, sin(f64::from(probe) * 0.5236) * radius])
            };
            PROBE_RADII.into_iter().flat_map(around).find(|[dx, dy]| is_open([x + dx, y + dy]))
        };
        let ways = self.points(self.at).into_iter().filter(|&point| !is_open(point)).filter_map(way);
        ways.fold([0.0; 2], |[x, y], [dx, dy]| [x + dx, y + dy])
    }
}

impl Boat {
    /// В наводнение катер ходит по улицам: отталкивает корпус от стен.
    pub(super) fn push_off_walls(&mut self, player: &Player, moment: &Moment<'_>, pose: &mut Pose) {
        let ground = moment.around.ground;
        let mut push = [0.0; 2];
        for [x, y] in pose.points(pose.at) {
            let pushed = ground.push_out_of_walls(x, y, 0.56, player.ground, f64::NEG_INFINITY);
            push = [push[0] + (pushed.x - x), push[1] + (pushed.y - y)];
        }
        let length = length2(push[0], push[1]);
        let to = pose.shifted(push, if length > 0.25 { 0.25 / length } else { 1.0 });
        if length <= 0.0001 || ground.is_inside_building(to[0], to[1]) {
            return;
        }
        let blocked = pose.blocked_at(player, moment, to);
        if blocked <= pose.blocked {
            (pose.at, pose.blocked) = (to, blocked);
            self.speed *= 1.0 - min(1.0, moment.dt * 1.5);
        }
    }

    /// Ведёт катер вдоль берега: убирает ход в берег, доворачивает нос, отталкивает корпус. `heading` поворачивается вместе со взглядом.
    pub(super) fn slide_along_shore(&mut self, player: &mut Player, moment: &Moment<'_>, pose: &mut Pose, heading: &mut f64) {
        let dt = moment.dt;
        let way = pose.towards_water(player, moment);
        let length = length2(way[0], way[1]);
        if length <= 0.001 {
            return;
        }
        let before = self.shore.normal.unwrap_or([0.0; 2]);
        let smoothing = if self.shore.side != 0.0 && self.shore.normal.is_some() { exp(-dt * 9.0) } else { 0.0 };
        let normal = [0, 1].map(|axis| lerp(way[axis] / length, before[axis], smoothing));
        let size = or(length2(normal[0], normal[1]), 1.0);
        let normal = normal.map(|part| part / size);
        self.shore.normal = Some(normal);

        let into = (pose.at[0] - player.x) * normal[0] + (pose.at[1] - player.y) * normal[1];
        if into < 0.0 {
            pose.at = pose.shifted(normal, -into);
        }
        let facing = pose.sin * normal[0] + pose.cos * normal[1];
        let turn =
            (pose.sin - normal[0] * facing + normal[0] * 0.5) * pose.cos - (pose.cos - normal[1] * facing + normal[1] * 0.5) * pose.sin;
        if self.shore.side == 0.0 {
            self.shore.side = if turn.abs() > 0.12 { sign(turn) } else { or(sign(moment.input.side), 1.0) };
        }
        if self.speed > 0.0 && facing < 0.1 {
            let step = self.shore.side * dt * 1.3;
            *heading += step;
            player.yaw += step;
        }
        pose.blocked = pose.blocked_at(player, moment, pose.at);
        let off = pose.shifted(normal, min(dt * 1.1, length));
        if pose.blocked > 0 {
            let blocked = pose.blocked_at(player, moment, off);
            if blocked <= pose.blocked {
                (pose.at, pose.blocked) = (off, blocked);
            }
        }
        if facing < 0.0 {
            self.speed *= exp(-dt * 2.2 * -facing);
        }
    }
}
