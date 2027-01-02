//! Истребитель: полёт, пушка с разрывными снарядами, вид из кабины и чужие самолёты.

mod burst;
pub mod cannon;
mod model;
mod sky;

pub use burst::{BurstLayer, Bursts};
pub use model::{JetLayers, flame_shape, jet_shape};
pub use sky::Roar;

use shared::js::{clamp, cos, exp, hypot, max, min, round, sin};
use shared::math::{Mat4, Vec3};
use shared::motion::PlayerMode;
use shared::random::Random;
use shared::view::CameraMatrices;

use crate::health::PlayerBody;
use crate::net::Movement;
use crate::net::peers::Peer;
use crate::net::pilot::EYES;
use crate::net::protocol::{Mode, PlayerId, Ray, ServerMessage, Weapon};
use crate::shots::{Hit, Target, Trace, trace};
use crate::weapon::city::City;
use cannon::{CAR_SHELL, Cannon, RANGE, SKIN, exposure};
use sky::Sky;

const RESPAWN: f64 = 8000.0;
const CEILING: f64 = 1800.0;
const STEP: f64 = 2.0;
const MOST_RAYS: usize = 33;
/// Насколько горизонт и камера повторяют крен.
const ROLL: f64 = 0.42;
const GREEN: &str = "#acffd2";
const AMBER: &str = "#ffc468";
const RED: &str = "#ff6343";

/// Город под истребителем.
pub trait JetTown: City {
    /// Все люди вокруг этого места сцены, до кого может достать взрыв.
    fn nearby(&self, at: Vec3) -> Vec<Target>;
}

/// Истребитель в этом кадре: место в осях города и высота глаз пилота.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JetPose {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub bank: f64,
    pub is_boosted: bool,
}

impl JetPose {
    fn of(peer: &Peer) -> Self {
        let Movement { x, y, height, yaw, pitch, vx, vy, spin, .. } = peer.place;
        let bank = clamp(spin * 1.6, -1.2, 1.2);
        Self { x, y, height: height + EYES, yaw, pitch, bank, is_boosted: hypot(&[vx, vy]) > 100.0 }
    }
}

/// О чём истребитель просит игру.
#[derive(Clone, Debug, PartialEq)]
pub enum JetEvent {
    /// Сменить способ движения.
    Mode(PlayerMode),
    /// Катапультировался: лететь отсюда под раскрытым куполом.
    Eject {
        x: f64,
        y: f64,
        height: f64,
        yaw: f64,
        speed: f64,
    },
    Say(&'static str),
    /// Разбился.
    Crash {
        damage: f64,
        cause: &'static str,
    },
    /// Рассказать остальным о разрыве. Первый луч: место, остальные: кого задело. `is_quiet`: снаряд улетел в пустоту.
    Blast {
        rays: Vec<Ray>,
        is_quiet: bool,
    },
}

/// Всё, на что истребитель смотрит за один вызов.
pub struct Flight<'a> {
    pub town: &'a mut dyn JetTown,
    pub player: &'a mut PlayerBody,
    pub random: &'a mut dyn Random,
    /// Соседи рядом.
    pub peers: &'a [Peer],
    /// Кто сидит в чужой машине.
    pub is_seated: &'a dyn Fn(PlayerId) -> bool,
    /// Игрок погиб или выбыл.
    pub is_dead: bool,
    /// Открыто меню или карточка во весь экран.
    pub is_covered: bool,
    /// Зажат пробел.
    pub wants_fire: bool,
    /// Часы игры, мс.
    pub now: f64,
}

impl Flight<'_> {
    const fn is_blocked(&self) -> bool {
        self.is_covered || self.is_dead
    }
}

/// Куда жмёт пилот.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stick {
    /// Больше нуля: тяга, меньше: тормоз.
    pub throttle: f64,
    /// От -1 влево до 1 вправо.
    pub turn: f64,
    pub is_boosted: bool,
}

/// Приборы на экране.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub text: String,
    /// Насколько нагрелась пушка, от 0 до 1.
    pub heat: f64,
    pub heat_color: &'static str,
    /// Прицел в долях экрана. `None`: точка за спиной камеры, прицел остаётся где был.
    pub reticle: Option<[f64; 2]>,
    pub reticle_color: &'static str,
    /// Поворот линии горизонта и сдвиг вниз в пикселях. Видна только из кабины.
    pub horizon: Option<[f64; 2]>,
}

#[derive(Clone, Debug, Default)]
pub struct Jet {
    cannon: Cannon,
    sky: Sky,
    bursts: Bursts,
    bank: f64,
    speed: f64,
    is_boosted: bool,
    /// Зажата кнопка мыши.
    is_held: bool,
    is_in_cockpit: bool,
    shake: f64,
    ready_at: f64,
    aim_distance: Option<f64>,
}

fn direction(yaw: f64, pitch: f64) -> Vec3 {
    Vec3::new(sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch))
}

fn is_flying(player: &PlayerBody) -> bool {
    player.mode == PlayerMode::Fly && player.is_jet
}

fn others(peers: &[Peer]) -> impl Iterator<Item = JetPose> + '_ {
    peers.iter().filter(|peer| peer.place.mode == Mode::Jet && peer.is_alive()).map(JetPose::of)
}

fn trace_in(town: &dyn JetTown) -> impl Fn(Vec3, Vec3, Trace) -> Hit + '_ {
    move |from, dir, options| trace(town, from, dir, options)
}

impl Jet {
    pub const fn speed(&self) -> f64 {
        self.speed
    }

    pub const fn cannon(&self) -> &Cannon {
        &self.cannon
    }

    fn own_pose(&self, player: &PlayerBody) -> JetPose {
        let &PlayerBody { x, y, eye_height: height, yaw, pitch, .. } = player;
        JetPose { x, y, height, yaw, pitch, bank: self.bank, is_boosted: self.is_boosted }
    }

    fn leave(&mut self, player: &mut PlayerBody, now: f64) {
        (player.is_jet, self.is_held, self.ready_at) = (false, false, now + RESPAWN);
    }

    /// Клавиша Z: сесть в самолёт или катапультироваться. `may_fly`: правила игры сейчас разрешают полёт.
    pub fn press(&mut self, flight: &mut Flight, may_fly: bool) -> Vec<JetEvent> {
        if flight.is_blocked() {
            return Vec::new();
        }
        let now = flight.now;
        if is_flying(flight.player) {
            self.leave(flight.player, now);
            let &mut PlayerBody { x, y, eye_height, yaw, .. } = flight.player;
            return vec![JetEvent::Eject { x, y, height: eye_height - EYES, yaw, speed: 22.0 }];
        }
        let can_start = matches!(flight.player.mode, PlayerMode::Walk | PlayerMode::Roof | PlayerMode::Fly);
        if !can_start || flight.player.is_swimming {
            return Vec::new();
        }
        if now < self.ready_at {
            return vec![JetEvent::Say("Самолёт ещё не готов")];
        }
        if !may_fly {
            return Vec::new();
        }
        let roof = flight.town.roof(flight.player.x, flight.player.y);
        let player = &mut *flight.player;
        (player.is_jet, player.mode, player.pitch) = (true, PlayerMode::Fly, -0.12);
        player.eye_height = max(125.0, max(player.eye_height, roof + 85.0));
        player.camera_height = player.eye_height;
        (self.speed, self.bank) = (65.0, 0.0);
        (self.is_in_cockpit, self.is_boosted, self.is_held) = (false, false, false);
        vec![JetEvent::Mode(PlayerMode::Fly)]
    }

    /// Клавиша I: вид из кабины или снаружи. Отвечает, пригодилась ли.
    pub fn press_view(&mut self, player: &PlayerBody, is_blocked: bool) -> bool {
        let is_used = is_flying(player) && !is_blocked;
        self.is_in_cockpit ^= is_used;
        is_used
    }

    /// Левая кнопка мыши.
    pub fn hold(&mut self, is_held: bool, player: &PlayerBody, is_blocked: bool) {
        self.is_held = is_held && is_flying(player) && !is_blocked;
    }

    fn shoot(&mut self, flight: &mut Flight) -> JetEvent {
        let player = *flight.player;
        let from = Vec3::new(player.x, player.eye_height, -player.y);
        let dir = direction(player.yaw, player.pitch);
        let hit = trace(flight.town, from, dir, Trace { range: RANGE, ..Trace::default() });
        self.aim_distance = Some(hit.distance);
        let at = hit.point - dir * 0.35;
        let has_hit = hit.surface.is_some();
        self.blast(flight, [from, at], has_hit);
        let ray = |target| Ray { x: at.x as f32, y: -at.z as f32, height: at.y as f32, target, officer: 0 };
        let mut rays = vec![ray(0)];
        if has_hit {
            strike_people(flight, at);
            for peer in flight.peers {
                let Movement { mode, x, y, height, .. } = peer.place;
                let is_open = matches!(mode, Mode::Walk | Mode::Jet | Mode::Car | Mode::Glide | Mode::Fall);
                if !peer.is_alive() || rays.len() >= MOST_RAYS || !is_open {
                    continue;
                }
                let shell = if mode == Mode::Car || (flight.is_seated)(peer.id) { CAR_SHELL } else { SKIN };
                if exposure(trace_in(flight.town), at, Vec3::new(x, height + 0.9, -y), shell) != 0.0 {
                    rays.push(ray(peer.id));
                }
            }
        }
        JetEvent::Blast { rays, is_quiet: !has_hit }
    }

    fn blast(&mut self, flight: &mut Flight, [from, at]: [Vec3; 2], has_hit: bool) {
        self.sky.blast(flight.town, flight.player, [from, at], has_hit, flight.random);
        self.bursts.add(from, at, has_hit, flight.now);
    }

    fn crash(&mut self, flight: &mut Flight) -> Vec<JetEvent> {
        let at = Vec3::new(flight.player.x, flight.player.eye_height, -flight.player.y);
        self.blast(flight, [at, at], true);
        self.leave(flight.player, flight.now);
        vec![JetEvent::Crash { damage: 100.0, cause: "Крушение" }, JetEvent::Mode(PlayerMode::Walk)]
    }

    /// Ведёт самолёт. `None`: игрок не в нём, и двигать его должен обычный полёт.
    pub fn fly(&mut self, flight: &mut Flight, stick: Stick, dt: f64) -> Option<Vec<JetEvent>> {
        if !is_flying(flight.player) {
            return None;
        }
        if flight.is_blocked() || dt == 0.0 {
            return Some(Vec::new());
        }
        self.is_boosted = stick.is_boosted;
        self.bank += (clamp(stick.turn, -1.0, 1.0) * 1.18 - self.bank) * (1.0 - exp(-5.0 * dt));
        flight.player.yaw += self.bank * 0.72 * dt;
        let wanted = match stick.throttle {
            _ if stick.is_boosted => 145.0,
            throttle if throttle > 0.0 => 95.0,
            throttle if throttle < 0.0 => 35.0,
            _ => 65.0,
        };
        self.speed += (wanted - self.speed) * (1.0 - exp(-1.5 * dt));
        let dir = direction(flight.player.yaw, flight.player.pitch);
        let steps = max(1.0, (self.speed * dt / STEP).ceil());
        let way = self.speed * dt / steps;
        for _ in 0..steps as usize {
            let player = &mut *flight.player;
            player.x += dir.x * way;
            player.y -= dir.z * way;
            player.eye_height = min(CEILING, player.eye_height + dir.y * way);
            player.camera_height = player.eye_height;
            let (x, y, town) = (player.x, player.y, &*flight.town);
            let ground = town.ground(x, y, Some(player.eye_height)).unwrap_or(0.0);
            let floor = max(town.water_level(), max(ground, town.roof(x, y)));
            if player.eye_height < floor + 1.4 {
                return Some(self.crash(flight));
            }
        }
        let fires = (self.is_held || flight.wants_fire) && self.cannon.fire(flight.now / 1000.0);
        Some(if fires { vec![self.shoot(flight)] } else { Vec::new() })
    }

    /// Каждый кадр, даже без своего самолёта: слышно и чужие.
    pub fn step(&mut self, flight: &mut Flight, dt: f64) -> (Roar, Vec<JetEvent>) {
        let mut events = Vec::new();
        if is_flying(flight.player) && flight.is_dead {
            self.leave(flight.player, flight.now);
            events.push(JetEvent::Mode(PlayerMode::Walk));
        }
        if flight.player.is_jet && flight.player.mode != PlayerMode::Fly {
            self.leave(flight.player, flight.now);
        }
        let is_own = is_flying(flight.player);
        let own = is_own.then(|| self.own_pose(flight.player));
        let planes: Vec<JetPose> = own.into_iter().chain(others(flight.peers)).collect();
        let roar = self.sky.step(flight.player, &planes, is_own, dt);
        self.shake = roar.shake;
        if !is_own || flight.is_blocked() {
            self.is_held = false;
        } else if !self.is_held && !flight.wants_fire {
            self.aim_distance = None;
        }
        (roar, events)
    }

    /// Приборы. `None`: игрок не в самолёте или их закрыло меню.
    pub fn panel(&self, player: &PlayerBody, camera: &CameraMatrices, is_blocked: bool, now: f64) -> Option<Panel> {
        if !is_flying(player) || is_blocked {
            return None;
        }
        let time = now / 1000.0;
        let is_locked = self.cannon.is_locked(time);
        let from = Vec3::new(player.x, player.eye_height, -player.y);
        let aim = from + direction(player.yaw, player.pitch) * self.aim_distance.unwrap_or(RANGE);
        let state = match (is_locked, self.is_boosted) {
            (true, _) => "ПЕРЕГРЕВ",
            (false, true) => "ФОРСАЖ",
            (false, false) => "ОФ-10",
        };
        Some(Panel {
            text: format!("F-16   {} км/ч    {} м    {state}", round(self.speed * 3.6), round(player.eye_height)),
            heat: self.cannon.heat(time),
            heat_color: if is_locked { RED } else { AMBER },
            reticle: camera.project(aim),
            reticle_color: if is_locked { RED } else { GREEN },
            horizon: self.is_in_cockpit.then(|| [-self.bank * ROLL, clamp(player.pitch * 260.0, -180.0, 180.0)]),
        })
    }

    /// На что домножить матрицу камеры справа. Тряску от взрывов рядом чувствует и пеший.
    pub fn camera(&self, player: &PlayerBody, now: f64) -> Mat4 {
        let mut shift = Mat4::IDENTITY;
        if is_flying(player) {
            shift = shift * Mat4::rotation_z(-self.bank * ROLL);
            shift = shift
                * if self.is_in_cockpit {
                    Mat4::translation(0.0, 0.0, -8.5)
                } else {
                    Mat4::translation(0.0, 6.5, 26.0) * Mat4::rotation_x(-0.065)
                };
        }
        if self.shake > 0.0001 { shift * Mat4::rotation_x(self.shake * sin(now * 0.08)) } else { shift }
    }

    /// Какие самолёты рисовать. Свой из кабины не виден.
    pub fn poses(&self, player: &PlayerBody, peers: &[Peer]) -> Vec<JetPose> {
        let own = (is_flying(player) && !self.is_in_cockpit).then(|| self.own_pose(player));
        own.into_iter().chain(others(peers)).collect()
    }

    pub const fn bursts(&mut self) -> &mut Bursts {
        &mut self.bursts
    }

    /// Чужой выстрел. `shooter`: где стрелявший сейчас.
    pub fn receive(&mut self, message: &ServerMessage, shooter: Option<&Movement>, flight: &mut Flight) {
        let ServerMessage::Fired(fired) = message else { return };
        if fired.weapon != Weapon::Empty {
            return;
        }
        if let (Some(ray), Some(shooter)) = (fired.rays.first(), shooter) {
            let from = Vec3::new(shooter.x, shooter.height + EYES, -shooter.y);
            let at = Vec3::new(ray.x.into(), ray.height.into(), -f64::from(ray.y));
            self.blast(flight, [from, at], !fired.quiet);
        }
    }
}

/// Взрыв рядом с прохожими: стены защищают, живучие выдерживают.
fn strike_people(flight: &mut Flight, at: Vec3) {
    flight.town.panic(at);
    for target in flight.town.nearby(at) {
        let center = Vec3::new(target.x, target.bottom + target.height * 0.5, target.z);
        let damage = exposure(trace_in(flight.town), at, center, SKIN);
        if damage == 0.0 || (flight.town.is_tough(target.id) && flight.town.endure(target.id, damage)) {
            continue;
        }
        let away = center - at;
        let length = shared::js::or(hypot(&away.to_array()), 1.0);
        flight.town.hit_person(&target, away.map(|value| value / length), 5.0, flight.random);
    }
}
