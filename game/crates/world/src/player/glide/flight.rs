use shared::js::{cos, exp, max, min, or, sign, sin};
use shared::math::{clamp01, lerp, wrap_angle};
use shared::motion::smooth;

use super::steering::{FallPull, bank_for_look, bank_for_turn, fall_for, limit_bank, sink_for, trim_for, turn_rate};
use super::walls::{slide_along_walls, turn_from_walls, way_off_sight};
use crate::physics::ground::{Surface, SurfaceKind};
use crate::player::GRAVITY;
use crate::player::around::Around;
use crate::player::camera::ease;
use crate::player::ride::Place;

/// Сильнее этого из пике не выйти: перегрузка.
const PULL_OUT: f64 = 30.0;
const CLOSING: f64 = 0.4;

const SPEED_EASE: f64 = 0.9;
const SINK_EASE: f64 = 2.0;
/// Чем быстрее падал, тем резче тормозит раскрытый купол.
const BRAKING: f64 = 0.16;
const CUSHION_EASE: f64 = 14.0;
const BANK_EASE: f64 = 2.6;
const WALL_BANK: f64 = 0.75;
const WALL_DRAG: f64 = 1.6;
const WALL_TURN: f64 = 3.0;
const FALL_LOOK: f64 = 7.0;
const FALL_BANK: f64 = 0.5;
/// Как быстро воздух разворачивает падающее тело: само и когда просят.
const IDLE_GRIP: f64 = 0.6;
const PUSHED_GRIP: f64 = 1.7;
/// Как быстро купол гасит боковой снос и лишний разгон.
const DRIFT_FADES: f64 = 2.5;
const RUSH_FROM: f64 = 24.0;
const RUSH_TO: f64 = 34.0;
const RUSH_FADES: f64 = 1.2;
/// Над памятником и над недостроенной плиткой падать нельзя: купол раскрывается сам.
const NO_FALL: f64 = 90.0;

const CUSHION: f64 = 6.0;
const TOUCH_SPEED: f64 = 4.0;
const TOUCH_SINK: f64 = 1.3;
const HOLD: f64 = 45.0;
/// По крыше собора пешком не ходят: купол проносит над ней и дальше.
const SKIM: f64 = 2.0;
const SKIM_LIFT: f64 = 6.0;
const SKIM_PATIENCE: f64 = 3.0;
const LEAVE_SPEED: f64 = 8.0;

/// Что полёт знает о городе.
pub trait FlightWorld {
    /// Верх того, что в этой точке, для того, кто на высоте `height`.
    fn surface(&self, x: f64, y: f64, height: f64) -> Surface;
}

impl FlightWorld for Around<'_> {
    fn surface(&self, x: f64, y: f64, height: f64) -> Surface {
        Around::surface(self, x, y, height)
    }
}

/// Клямки от -1 до 1, `look` и `gaze`: куда смотрит игрок и насколько вверх.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlightControls {
    pub turn: f64,
    pub pitch: f64,
    pub look: f64,
    pub gaze: f64,
}

/// С чего начинается полёт.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightStart {
    pub place: Place,
    pub yaw: f64,
    pub speed: f64,
    pub sink: f64,
    /// За сколько секунд раскроется купол.
    pub opening: f64,
    /// Раскрывается ли он сразу. Нет: сначала свободное падение.
    pub is_open: bool,
}

impl FlightStart {
    /// Прыжок из самолёта, который ещё толкает вперёд.
    pub fn new(place: Place, yaw: f64) -> Self {
        Self { place, yaw, speed: 20.0, sink: 0.0, opening: 0.4, is_open: true }
    }
}

/// Полёт: чистый расчёт, без клавиш и камеры. Углы по часовой стрелке от севера, крен вправо положительный.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub place: Place,
    pub course: f64,
    pub speed: f64,
    pub sink: f64,
    pub bank: f64,
    /// Насколько раскрыт купол, от 0 до 1.
    pub canopy: f64,
    pub is_open: bool,
    /// Высота над тем, что внизу.
    pub above: f64,
    /// Снос мимо курса, на восток и на север: в падении тело летит не только туда, куда смотрит.
    pub drift: [f64; 2],
    opening: f64,
    unfolded: f64,
    turn_bank: f64,
    look_bank: f64,
    wall_turn: f64,
    /// Сколько секунд скользит над памятником.
    skimmed: f64,
    way_off: Option<f64>,
}

/// Кадр полёта.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flown {
    /// На сколько повернуть взгляд вместе с куполом.
    pub turned: f64,
    /// На что сел: земля, крыша или вода.
    pub landed: Option<SurfaceKind>,
}

impl Flight {
    pub fn new(FlightStart { place, yaw, speed, sink, opening, is_open }: FlightStart) -> Self {
        Self {
            place,
            course: yaw,
            speed,
            sink,
            bank: 0.0,
            canopy: 0.0,
            is_open,
            above: f64::INFINITY,
            drift: [0.0; 2],
            opening,
            unfolded: 0.0,
            turn_bank: 0.0,
            look_bank: 0.0,
            wall_turn: 0.0,
            skimmed: 0.0,
            way_off: None,
        }
    }

    fn steer(&mut self, dt: f64, world: &dyn FlightWorld, controls: FlightControls) -> f64 {
        let FlightControls { turn, look, .. } = controls;
        self.wall_turn = if self.canopy > 0.5 { turn_from_walls(world, self, self.wall_turn) } else { 0.0 };
        let wanted = bank_for_turn(turn) * (1.0 - self.wall_turn.abs() * 0.7) + self.wall_turn * WALL_BANK;
        let by_hand = min(1.0, turn.abs() + self.wall_turn.abs());
        let falling = 1.0 - self.canopy;
        let response = ease(dt, BANK_EASE);
        self.turn_bank += (wanted * self.canopy + turn * FALL_BANK * falling - self.turn_bank) * response;
        self.look_bank += (bank_for_look(look, self.course) * (1.0 - by_hand) * self.canopy - self.look_bank) * response;
        self.bank = limit_bank(self.turn_bank + self.look_bank);
        let turned = turn_rate(self.bank, self.speed) * self.canopy * dt;
        self.course = wrap_angle(self.course + turned);
        self.turn_body(wrap_angle(look - self.course) * ease(dt, FALL_LOOK * falling));
        let total = self.turn_bank.abs() + self.look_bank.abs();
        if total > 0.0 { turned * self.turn_bank.abs() / total } else { 0.0 }
    }

    fn velocity(&self) -> [f64; 2] {
        [sin(self.course) * self.speed + self.drift[0], cos(self.course) * self.speed + self.drift[1]]
    }

    /// Раскладывает скорость на ход по курсу и снос мимо него.
    fn follow(&mut self, [east, north]: [f64; 2]) {
        let (sin, cos) = (sin(self.course), cos(self.course));
        self.speed = east * sin + north * cos;
        self.drift = [east - sin * self.speed, north - cos * self.speed];
    }

    /// В падении тело поворачивается, а летит туда же, куда летело.
    fn turn_body(&mut self, angle: f64) {
        if angle == 0.0 {
            return;
        }
        let moving = self.velocity();
        self.course = wrap_angle(self.course + angle);
        self.follow(moving);
    }

    /// Воздух разгоняет падающее тело туда, куда просят клавиши и взгляд.
    fn push_body(&mut self, dt: f64, pull: FallPull, look: f64) {
        let [east, north] = self.velocity();
        let (sin, cos) = (sin(look), cos(look));
        let share = ease(dt, lerp(IDLE_GRIP, PUSHED_GRIP, pull.push) * (1.0 - self.canopy));
        self.follow([
            lerp(east, sin * pull.ahead + cos * pull.aside, share),
            lerp(north, cos * pull.ahead - sin * pull.aside, share),
        ]);
    }

    fn slow_drift(&mut self, dt: f64, rate: f64) {
        self.drift = self.drift.map(|side| side * exp(-dt * rate));
    }

    fn settle_speed(&mut self, dt: f64, controls: FlightControls, surface: Surface) {
        let trim = trim_for(controls.pitch);
        let fall = fall_for(controls);
        let can_land = !matches!(surface.kind, SurfaceKind::Sight | SurfaceKind::Loading);
        let closeness = if can_land { (1.0 - clamp01(self.above / CUSHION)) * self.canopy } else { 0.0 };
        if self.canopy < 1.0 {
            self.push_body(dt, fall, controls.look);
        }
        let rush = clamp01((self.speed - RUSH_FROM) / (RUSH_TO - RUSH_FROM)) * RUSH_FADES;
        let slowing = ease(dt, (SPEED_EASE + rush + closeness * 2.0) * self.canopy);
        self.speed += (lerp(trim.speed, TOUCH_SPEED, closeness) - self.speed) * slowing;
        self.slow_drift(dt, DRIFT_FADES * self.canopy);
        let share = self.sink / fall.sink;
        self.sink += max(-PULL_OUT, GRAVITY * (1.0 - share * share)) * (1.0 - self.canopy) * dt;
        let extra = self.sink - sink_for(trim, self.speed, self.bank);
        self.sink -= extra * ease(dt, (SINK_EASE + max(0.0, extra) * BRAKING) * self.canopy);
        if can_land {
            let too_fast = max(0.0, self.sink - TOUCH_SINK - max(0.0, self.above) * 1.1);
            self.sink -= too_fast * if self.canopy == 1.0 { 1.0 } else { ease(dt, CUSHION_EASE * self.canopy) };
        } else if surface.kind == SurfaceKind::Loading && self.above < HOLD {
            self.sink = 0.0;
        }
    }

    fn travel(&mut self, dt: f64, world: &dyn FlightWorld) -> f64 {
        let slide = slide_along_walls(world, self.place, self.velocity().map(|part| part * dt));
        [self.place.x, self.place.y] = slide.at;
        if !slide.has_touched {
            return 0.0;
        }
        self.speed *= exp(-dt * WALL_DRAG);
        self.slow_drift(dt, WALL_DRAG);
        let Some([away_x, away_y]) = slide.away.filter(|_| self.canopy >= 0.5) else { return 0.0 };
        let side = or(sign(away_x * cos(self.course) - away_y * sin(self.course)), 1.0);
        let is_heading_in = away_x * sin(self.course) + away_y * cos(self.course) < 0.1;
        let turned = if is_heading_in { side * WALL_TURN * dt } else { 0.0 };
        self.course = wrap_angle(self.course + turned);
        turned
    }

    /// Застрял между башнями: купол сам уходит кратчайшим путём, поднимаясь над тем, что мешает.
    fn leave_sight(&mut self, dt: f64, world: &dyn FlightWorld) -> f64 {
        let way = *self.way_off.get_or_insert_with(|| way_off_sight(world, self.place));
        let turned = wrap_angle(way - self.course) * ease(dt, WALL_TURN);
        self.course = wrap_angle(self.course + turned);
        let (x, y) = (self.place.x + sin(way) * LEAVE_SPEED * dt, self.place.y + cos(way) * LEAVE_SPEED * dt);
        let surface = world.surface(x, y, self.place.height);
        if matches!(surface.kind, SurfaceKind::Ground | SurfaceKind::Water) || surface.height <= self.place.height {
            (self.place.x, self.place.y) = (x, y);
        } else {
            self.place.height += (self.sink + SKIM_LIFT) * dt;
        }
        turned
    }

    /// Возвращает, на что сел.
    fn descend(&mut self, dt: f64, world: &dyn FlightWorld) -> Option<SurfaceKind> {
        self.place.height -= self.sink * dt;
        let surface = world.surface(self.place.x, self.place.y, self.place.height);
        if surface.kind != SurfaceKind::Sight {
            self.skimmed = 0.0;
            self.way_off = None;
        } else if self.place.height < surface.height + SKIM {
            self.place.height = min(surface.height + SKIM, self.place.height + (self.sink + SKIM_LIFT) * dt);
            self.sink = 0.0;
            self.skimmed += dt;
        }
        self.above = max(0.0, self.place.height - surface.height);
        if self.place.height > surface.height || matches!(surface.kind, SurfaceKind::Sight | SurfaceKind::Loading) {
            return None;
        }
        self.place.height = surface.height;
        Some(surface.kind)
    }

    fn unfold(&mut self, dt: f64, surface: Surface) {
        self.is_open |= matches!(surface.kind, SurfaceKind::Sight | SurfaceKind::Loading) && self.above < NO_FALL;
        self.unfolded = clamp01(self.unfolded + if self.is_open { dt / self.opening } else { -dt / CLOSING });
        self.canopy = smooth(clamp01((self.unfolded - 0.25) / 0.75));
    }

    pub fn step(&mut self, dt: f64, world: &dyn FlightWorld, controls: FlightControls) -> Flown {
        let surface = world.surface(self.place.x, self.place.y, self.place.height);
        self.above = max(0.0, self.place.height - surface.height);
        self.unfold(dt, surface);
        let steered = self.steer(dt, world, controls);
        self.settle_speed(dt, controls, surface);
        let deflected = if self.skimmed > SKIM_PATIENCE { self.leave_sight(dt, world) } else { self.travel(dt, world) };
        Flown { turned: steered + deflected, landed: self.descend(dt, world) }
    }
}
