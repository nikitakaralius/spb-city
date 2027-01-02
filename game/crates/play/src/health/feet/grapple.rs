use shared::js::{atan2, cos, exp, hypot, max, min, round, sin, to_fixed};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;

use super::{FeetEvent, FeetWorld, Running};
use crate::health::PlayerBody;
use crate::net::pilot::EYES;
use crate::shots::{Surface, Trace};

const RANGE: f64 = 55.0;
const LIMIT: f64 = 29.0;
/// Стены для пешего бесконечно высокие, поэтому над крышей летят уже в режиме крыш.
const AHEAD: f64 = 1.0;
const LOWEST_ROOF: f64 = 3.0;

/// Сколько секунд крюк перезаряжается после пути такой длины.
pub fn recovery(meters: f64, is_battle: bool) -> f64 {
    if is_battle { min(12.0, 6.0 + meters * 0.12) } else { min(5.0, 1.5 + meters * 0.07) }
}

/// Натяжение меняет только радиальную скорость. Поперечная остаётся для дуги.
pub fn pull(velocity: [f64; 3], delta: [f64; 3], reel: f64, dt: f64) -> [f64; 3] {
    let distance = hypot(&delta);
    if distance == 0.0 {
        return velocity;
    }
    let along = delta.map(|value| value / distance);
    let radial: f64 = (0..3).fold(0.0, |sum, i| sum + velocity[i] * along[i]);
    let impulse = max(0.0, min(43.0 * dt, reel - radial));
    let next: [f64; 3] = std::array::from_fn(|i| velocity[i] + along[i] * impulse);
    let scale = min(1.0, LIMIT / hypot(&next));
    next.map(|speed| speed * scale)
}

/// Крюк держится.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
    /// В осях сцены.
    anchor: Vec3,
    age: f64,
    check_at: f64,
    /// Зацепились за то, что само может уйти.
    is_movable: bool,
    is_from_ground: bool,
    is_closing: bool,
    aim: [f64; 2],
}

impl Hold {
    fn max_age(&self) -> f64 {
        if self.is_from_ground { 0.35 } else { 2.6 }
    }

    /// Путь до зацепа: на восток, на север и вверх.
    fn delta(&self, player: &PlayerBody) -> [f64; 3] {
        [self.anchor.x - player.x, -self.anchor.z - player.y, self.anchor.y - player.eye_height]
    }
}

/// Крюк с тросом: подтягивает, раскачивает и заносит на крыши.
#[derive(Clone, Debug, Default)]
pub struct Grapple {
    is_battle: bool,
    hold: Option<Hold>,
    path: f64,
    /// Когда снова можно стрелять, мс.
    ready: f64,
    /// Отцепился, но ещё летит.
    is_coasting: bool,
    zoom: f64,
    lean: f64,
    last: [f64; 3],
    velocity: [f64; 2],
    /// Скорость, с которой вылетел над крышу.
    carried: Option<[f64; 2]>,
    events: Vec<FeetEvent>,
}

/// Один шаг крюка.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tick {
    pub is_usable: bool,
    /// Часы игры, мс.
    pub now: f64,
    pub dt: f64,
}

/// Трос на экране: от нижнего края к зацепу.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RopeLine {
    /// В точках экрана от места 65% ширины и 100% высоты.
    pub length: f64,
    pub turn: f64,
}

fn place_of(player: &PlayerBody) -> [f64; 3] {
    [player.x, player.y, player.eye_height]
}

/// Движок при выходе на крышу опускает взгляд, а игрок в полёте этого не просил.
fn enter_roof(player: &mut PlayerBody, world: &mut dyn FeetWorld, place: [f64; 3]) {
    let pitch = player.pitch;
    world.enter_roof(player, place);
    (player.mode, player.pitch) = (PlayerMode::Roof, pitch);
}

impl Grapple {
    pub fn new(is_battle: bool) -> Self {
        Self { is_battle, ..Self::default() }
    }

    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    pub fn lean(&self) -> f64 {
        self.lean
    }

    pub(super) fn take_events(&mut self) -> Vec<FeetEvent> {
        std::mem::take(&mut self.events)
    }

    /// За что зацеплен, в осях сцены.
    pub fn anchor(&self) -> Option<Vec3> {
        self.hold.map(|hold| hold.anchor)
    }

    pub(super) fn release(&mut self, player: &PlayerBody, now: f64) {
        if self.hold.take().is_some() {
            self.ready = now + recovery(self.path, self.is_battle) * 1000.0;
            self.is_coasting = player.is_in_air;
            self.events.push(FeetEvent::Hooked(None));
        }
    }

    pub(super) fn cancel(&mut self, player: &PlayerBody, now: f64) {
        self.release(player, now);
        self.is_coasting = false;
        self.carried = None;
    }

    pub(super) fn fire(&mut self, player: &PlayerBody, world: &dyn FeetWorld, camera: &CameraMatrices, now: f64) {
        if self.hold.is_some() {
            return self.release(player, now);
        }
        if now < self.ready {
            return;
        }
        let dir = camera.world.axis(2).map(|value| -value);
        let hit = world.trace(camera.world.position(), dir, Trace { range: RANGE, ..Trace::default() });
        let Some(surface) = hit.surface.filter(|&surface| surface == Surface::Ground || hit.distance >= 3.0) else {
            self.events.push(FeetEvent::Say("Наведи на поверхность в пределах 55 м"));
            return;
        };
        let anchor = hit.point;
        self.hold = Some(Hold {
            anchor,
            age: 0.0,
            check_at: 0.1,
            is_movable: matches!(surface, Surface::Metal | Surface::Prop | Surface::Person),
            is_from_ground: !player.is_in_air && surface == Surface::Ground && anchor.y <= player.eye_height,
            is_closing: false,
            aim: [anchor.x - player.x, -anchor.z - player.y],
        });
        self.events.push(FeetEvent::Hooked(Some(anchor)));
        (self.path, self.last, self.is_coasting) = (0.0, place_of(player), false);
    }

    pub(super) fn landed(&mut self, player: &PlayerBody, now: f64) {
        if self.hold.is_some_and(|hold| hold.anchor.y <= player.ground + EYES) {
            self.cancel(player, now);
        }
    }

    /// Раз в кадр, между шагами ходьбы.
    pub(super) fn frame(&mut self, player: &mut PlayerBody, world: &mut dyn FeetWorld, Tick { is_usable, now, dt }: Tick) {
        if !is_usable {
            self.cancel(player, now);
        }
        self.climb_ledge(player, world, now);
        if player.mode == PlayerMode::Walk && player.is_in_air && (self.hold.is_some() || self.is_coasting) {
            self.fly_over_roof(player, world);
        }
        if self.hold.is_none() && !self.is_coasting {
            self.zoom *= exp(-7.0 * dt);
            self.lean *= exp(-7.0 * dt);
        }
    }

    /// На карнизе передаём управление обычному режиму крыш.
    fn climb_ledge(&mut self, player: &mut PlayerBody, world: &mut dyn FeetWorld, now: f64) {
        let Some(Hold { anchor, .. }) = self.hold else { return };
        let (dx, dy) = (anchor.x - player.x, -anchor.z - player.y);
        if player.mode != PlayerMode::Walk || player.rise <= 0.0 || hypot(&[dx, anchor.z + player.y]) >= 1.4 {
            return;
        }
        let (x, y) = (anchor.x + dx * 0.6, -anchor.z + dy * 0.6);
        let roof = world.roof(x, y);
        if roof > 3.0 && roof >= player.eye_height - 1.8 && roof <= player.eye_height + 1.2 {
            self.cancel(player, now);
            player.is_in_air = false;
            enter_roof(player, world, [x, y, roof]);
        }
    }

    fn fly_over_roof(&mut self, player: &mut PlayerBody, world: &mut dyn FeetWorld) {
        let speed = hypot(&self.velocity);
        if speed < 0.2 {
            return;
        }
        let [vx, vy] = self.velocity;
        let roof = world.roof(player.x + vx / speed * AHEAD, player.y + vy / speed * AHEAD);
        if roof < LOWEST_ROOF || player.eye_height - EYES < roof {
            return;
        }
        let PlayerBody { x, y, eye_height, rise, .. } = *player;
        enter_roof(player, world, [x, y, roof]);
        (player.eye_height, player.camera_height, player.rise) = (eye_height, eye_height, rise);
        (player.is_in_air, player.is_jumping) = (true, true);
        self.carried = Some(self.velocity);
    }

    /// Новая скорость игрока на тросе и в полёте после него.
    pub(super) fn step(
        &mut self,
        player: &mut PlayerBody,
        world: &dyn FeetWorld,
        body: &Running,
        Tick { is_usable, now, dt }: Tick,
    ) -> Option<[f64; 2]> {
        if self.hold.is_none() && !self.is_coasting {
            return None;
        }
        let here = place_of(player);
        let moved = hypot(&std::array::from_fn::<f64, 3, _>(|i| here[i] - self.last[i]));
        self.last = here;
        if !is_usable || moved > 5.0 || (self.hold.is_none() && !player.is_in_air) {
            self.cancel(player, now);
            return None;
        }
        let velocity = self.carried.take().unwrap_or(body.velocity);
        let velocity = if let Some(mut hold) = self.hold {
            self.path += moved;
            let (velocity, is_held) = swing(&mut hold, player, world, velocity, body, dt);
            self.hold = Some(hold);
            if !is_held {
                self.release(player, now);
            }
            velocity
        } else {
            coast(player, velocity, body, dt)
        };
        let blend = 1.0 - exp(-7.0 * dt);
        self.zoom += (min(0.11, hypot(&velocity) * 0.004) - self.zoom) * blend;
        self.lean += (body.side * 0.045 - self.lean) * blend;
        self.velocity = velocity;
        if player.mode == PlayerMode::Roof {
            self.carried = Some(velocity);
        }
        Some(velocity)
    }

    /// Надпись у прицела: сколько метров до зацепа или сколько ждать.
    pub(super) fn label(&self, player: &PlayerBody, is_usable: bool, now: f64) -> Option<String> {
        let remaining = (self.ready - now) / 1000.0;
        if !is_usable || (self.hold.is_none() && remaining <= 0.0) {
            return None;
        }
        Some(match self.hold {
            Some(hold) => {
                let Vec3 { x, y, z } = hold.anchor;
                format!("Q · {} м", round(hypot(&[x - player.x, y - player.eye_height, z + player.y])))
            }
            None => format!("Q · {} с", to_fixed(remaining, 1)),
        })
    }

    /// Трос на экране размером `width` на `height`.
    pub fn rope(&self, camera: &CameraMatrices, width: f64, height: f64) -> Option<RopeLine> {
        let clip = camera.to_clip(self.hold?.anchor);
        if clip.w <= 0.1 {
            return None;
        }
        let dx = (clip.x / clip.w - 0.3) * width / 2.0;
        let dy = -(1.0 + clip.y / clip.w) * height / 2.0;
        Some(RopeLine { length: hypot(&[dx, dy]), turn: atan2(dy, dx) })
    }
}

/// Рывок в первом шаге после зацепа.
fn launch(hold: &Hold, player: &mut PlayerBody, [vx, vy]: [f64; 2]) -> [f64; 2] {
    if !hold.is_from_ground {
        if !player.is_in_air {
            player.rise = 6.0;
        }
        return [vx, vy];
    }
    let range = hypot(&hold.aim);
    let [nx, ny] = if range > 0.1 { hold.aim.map(|value| value / range) } else { [sin(player.yaw), cos(player.yaw)] };
    let boost = max(0.0, 17.0 - vx * nx - vy * ny);
    // Ниже порога урона при возвращении на ту же высоту.
    player.rise = 10.4;
    [vx + nx * boost, vy + ny * boost]
}

/// Трос перерезали: между игроком и зацепом что-то встало или зацеп ушёл.
fn is_blocked(hold: &mut Hold, player: &PlayerBody, world: &dyn FeetWorld, delta: [f64; 3], distance: f64) -> bool {
    if hold.age < hold.check_at || distance <= 2.0 {
        return false;
    }
    hold.check_at = hold.age + 0.1;
    let dir = Vec3::new(delta[0] / distance, delta[2] / distance, -delta[1] / distance);
    let range = distance + if hold.is_movable { 0.5 } else { -0.5 };
    let trace = Trace { range, sees_people: hold.is_movable, ..Trace::default() };
    let hit = world.trace(Vec3::new(player.x, player.eye_height, -player.y), dir, trace);
    if hold.is_movable { hit.surface.is_none() || (hit.distance - distance).abs() > 0.5 } else { hit.surface.is_some() }
}

/// Шаг на тросе. Отвечает скорость и держится ли ещё крюк.
fn swing(hold: &mut Hold, player: &mut PlayerBody, world: &dyn FeetWorld, velocity: [f64; 2], body: &Running, dt: f64) -> ([f64; 2], bool) {
    let mut delta = hold.delta(player);
    let distance = hypot(&delta);
    let (s, c) = (sin(player.yaw), cos(player.yaw));
    // На земле лебёдка разгоняет вдоль улицы, не тянет ноги обратно вниз.
    let [mut vx, mut vy] = if hold.age == 0.0 { launch(hold, player, velocity) } else { velocity };
    // Отпускаем до следующего импульса, даже если пролетели сбоку или под точкой.
    let along = delta[0] * hold.aim[0] + delta[1] * hold.aim[1];
    let approach = delta[0] * vx + delta[1] * vy + delta[2] * player.rise;
    let has_passed = (hypot(&hold.aim) > 0.5 && along <= 0.0) || (hold.is_closing && approach <= 0.0);
    hold.is_closing |= approach > distance;
    player.is_in_air = true;
    player.is_jumping |= player.mode == PlayerMode::Roof;
    hold.age += dt;
    let is_cut = is_blocked(hold, player, world, delta, distance);
    if has_passed || distance < 1.1 || hold.age > hold.max_age() || is_cut {
        return ([vx, vy], false);
    }
    // Частично разгружаем трос на пологой траектории. При S действует полная гравитация.
    if body.forward >= 0.0 && delta[2] > 0.0 {
        player.rise += 12.0 * dt;
    }
    vx += c * body.side * 23.0 * dt;
    vy -= s * body.side * 23.0 * dt;
    // Лебёдка набирает скорость постепенно. S оставляет свободный маятник.
    let pace = if body.forward < 0.0 {
        0.0
    } else if body.forward > 0.0 {
        25.0
    } else {
        15.0
    };
    if hold.is_from_ground {
        delta[2] = 0.0;
    }
    [vx, vy, player.rise] = pull([vx, vy, player.rise], delta, min(1.0, hold.age * 4.0) * pace, dt);
    ([vx, vy], true)
}

fn coast(player: &PlayerBody, [vx, vy]: [f64; 2], body: &Running, dt: f64) -> [f64; 2] {
    let (s, c) = (sin(player.yaw), cos(player.yaw));
    let drag = exp(-0.32 * dt);
    [vx * drag + (s * body.forward + c * body.side) * 5.0 * dt, vy * drag + (c * body.forward - s * body.side) * 5.0 * dt]
}
