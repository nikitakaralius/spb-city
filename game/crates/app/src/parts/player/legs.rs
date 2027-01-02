//! Ноги игрока: между ходьбой мира и силами, подкатом, крюком, здоровьем и оружием.

use super::around::Blocks;
use crate::parts::weapon::Weapon;
use play::health::feet::{self, Feet, FeetWorld, Ground};
use play::health::{Health, PlayerBody, Scene, stride};
use play::shots::{self, Hit, Trace};
use shared::math::Vec3;
use shared::motion::{PlayerMode, Stance};
use world::player::{EYES, Legs, Player, Running, roof_height};

/// Как то, что в руках, мешает двигаться и смотреть.
pub trait Hands {
    /// Доля обычной скорости шага: целясь, идут медленнее.
    fn walk_speed(&self, _body: &PlayerBody) -> f64 {
        1.
    }

    /// Доля скорости бега с этим оружием.
    fn agility(&self, _body: &PlayerBody) -> f64 {
        1.
    }

    /// Во сколько раз рывок быстрее бега.
    fn boost(&self, _body: &PlayerBody) -> f64 {
        1.
    }

    fn look_speed(&self, _body: &PlayerBody) -> f64 {
        1.
    }

    fn is_aiming(&self, _body: &PlayerBody) -> bool {
        false
    }

    fn hold_breath(&mut self, _is_on: bool) {}

    /// Бежит ли тот, у кого на это есть силы.
    fn runs(&mut self, _now: f64, _body: &PlayerBody, is_wanted: bool, _forward: f64) -> bool {
        is_wanted
    }
}

impl Hands for Weapon {}

/// Тело для правил здоровья и ног.
pub fn body_of(player: &Player, feet: &Feet) -> PlayerBody {
    PlayerBody {
        mode: player.mode,
        stance: feet.stance(),
        lowered: feet.lowered(),
        x: player.x,
        y: player.y,
        ground: player.ground,
        eye_height: player.eye_height,
        camera_height: player.camera_height,
        yaw: player.yaw,
        pitch: player.pitch,
        rise: player.rise,
        is_in_air: player.is_in_air,
        is_jumping: player.is_jumping,
        is_swimming: player.is_swimming,
        is_jet: false,
        bob_phase: player.bob_phase,
        shake: player.shake,
    }
}

/// Возвращает игроку то, что правила поменяли в теле.
pub fn take_body(player: &mut Player, body: &PlayerBody) {
    (player.mode, player.x, player.y, player.ground) = (body.mode, body.x, body.y, body.ground);
    (player.eye_height, player.camera_height) = (body.eye_height, body.camera_height);
    (player.yaw, player.pitch, player.rise, player.shake) = (body.yaw, body.pitch, body.rise, body.shake);
    (player.is_in_air, player.is_jumping) = (body.is_in_air, body.is_jumping);
}

/// Стены и крыши для ног.
pub struct Footing<'a> {
    pub blocks: &'a Blocks<'a>,
    pub is_winter: bool,
}

impl FeetWorld for Footing<'_> {
    fn trace(&self, from: Vec3, dir: Vec3, trace: Trace) -> Hit {
        shots::trace(self.blocks, from, dir, trace)
    }

    fn roof(&self, x: f64, y: f64) -> f64 {
        roof_height(self.blocks, x, y).unwrap_or(0.)
    }

    fn enter_roof(&mut self, player: &mut PlayerBody, [x, y, height]: [f64; 3]) {
        player.mode = PlayerMode::Roof;
        (player.x, player.y, player.ground) = (x, y, height);
        (player.eye_height, player.camera_height) = (height + EYES, height + EYES);
        (player.rise, player.is_in_air, player.is_jumping) = (0., false, false);
    }

    fn is_winter(&self) -> bool {
        self.is_winter
    }
}

/// Один шаг игрока со всем, что в него вмешивается.
pub struct GameLegs<'a> {
    pub feet: &'a mut Feet,
    pub health: &'a mut Health,
    pub hands: &'a mut dyn Hands,
    pub scene: Scene,
    pub footing: Footing<'a>,
    /// часы игры, мс
    pub now: f64,
    /// кто идёт, каким его видели в начале шага
    pub body: PlayerBody,
}

impl GameLegs<'_> {
    fn on_ground<T>(&mut self, player: &mut Player, work: impl FnOnce(&mut Feet, &mut Ground<'_>) -> T) -> T {
        let mut body = body_of(player, self.feet);
        let mut ground = Ground { player: &mut body, scene: &self.scene, world: &mut self.footing, now: self.now };
        let answer = work(self.feet, &mut ground);
        take_body(player, &body);
        answer
    }
}

fn running(body: Running) -> feet::Running {
    let Running { velocity, side, forward, is_in_air, is_on_ice } = body;
    feet::Running { velocity, side, forward, is_in_air, is_on_ice }
}

impl Legs for GameLegs<'_> {
    fn walk_speed(&mut self) -> f64 {
        self.hands.walk_speed(&self.body)
    }

    fn runs(&mut self, player: &mut Player, is_wanted: bool, forward: f64) -> bool {
        let body = body_of(player, self.feet);
        let is_aiming = self.hands.is_aiming(&body);
        self.hands.hold_breath(is_aiming && is_wanted);
        let can_run = self.feet.run(is_wanted && !is_aiming, self.hands.agility(&body));
        self.hands.runs(self.now, &body, can_run, forward)
    }

    fn boost(&mut self) -> f64 {
        self.hands.boost(&self.body)
    }

    fn pace(&self) -> f64 {
        self.feet.pace()
    }

    fn lowered(&self) -> f64 {
        self.feet.lowered()
    }

    fn cadence(&self, speed: f64) -> f64 {
        if matches!(self.feet.stance(), Stance::Slide | Stance::Ride) { 0. } else { stride::cadence(speed) }
    }

    fn carry(&mut self, dt: f64, player: &mut Player, body: Running) -> Option<[f64; 2]> {
        self.on_ground(player, |feet, ground| feet.step(ground, &running(body), dt))
    }

    fn roof_carry(&mut self, dt: f64, player: &mut Player, forward: f64, side: f64) -> Option<[f64; 2]> {
        self.on_ground(player, |feet, ground| feet.roof_carry(ground, forward, side, dt))
    }

    fn jump(&mut self, _: &mut Player) -> bool {
        self.feet.jump()
    }

    fn land(&mut self, player: &mut Player, speed: f64, velocity: Option<[f64; 2]>) -> bool {
        let mut body = body_of(player, self.feet);
        if velocity.is_some_and(|velocity| self.feet.land(&body, &self.scene, speed, velocity, self.now)) {
            return true;
        }
        self.health.land(&mut body, &self.scene, speed);
        player.shake = body.shake;
        false
    }
}
