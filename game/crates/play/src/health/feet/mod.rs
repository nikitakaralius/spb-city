//! Присед, подкат, силы, крюк и самокат. Ходьба каждый кадр спрашивает, куда и как быстро двигать игрока.

mod dust;
pub mod grapple;
mod slide;
mod stamina;

use render::particles::Puff;
use shared::js::{clamp, cos, hypot, max, min, sin};
use shared::math::Vec3;
use shared::motion::{ENGINE_RUN, Follower, PlayerMode, Run, Stance};
use shared::random::Random;
use shared::view::CameraMatrices;

use super::{PlayerBody, Scene};
use crate::battle::scooters::ride::Ride;
use crate::shots::{Hit, Trace};
use dust::Dust;
use grapple::{Grapple, Tick};
use slide::{FAST_ENOUGH, Slide};
pub use stamina::{Exertion, Stamina};

const CROUCH_PACE: f64 = 0.55;
/// Нажатие в прыжке ждёт приземления столько секунд.
const PATIENCE: f64 = 0.7;
const SLIDE_ROLL: f64 = 0.055;
const SLIDE_PITCH: f64 = 0.02;
const SLIDE_ZOOM: f64 = 0.09;
const RUSH_FROM: f64 = 4.5;
const RUSH_TO: f64 = 8.5;
const RUSH_ZOOM: f64 = 0.1;
const RUSH_ROLL: f64 = 0.007;
const RUSH_PITCH: f64 = 0.004;
const RIDE_ROLL: f64 = 0.35;
const LONGEST_FRAME: f64 = 0.05;
/// Медленнее этой доли бега сил не тратит: упёрся в стену или стоит.
const LEAST_EFFORT: f64 = 0.6;
const FASTEST_EFFORT: f64 = 1.3;
const FULL_STRENGTH: f64 = 0.995;

/// Как ходьба двигает бегущего.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Running {
    pub velocity: [f64; 2],
    /// Вбок, от -1 до 1.
    pub side: f64,
    /// Вперёд, от -1 до 1.
    pub forward: f64,
    pub is_in_air: bool,
    pub is_on_ice: bool,
}

/// Что ногам нужно от города.
pub trait FeetWorld {
    fn trace(&self, from: Vec3, dir: Vec3, trace: Trace) -> Hit;

    /// Высота крыши, по которой можно ходить. Крыши нет: не больше нуля.
    fn roof(&self, x: f64, y: f64) -> f64;

    /// Ставит игрока на крышу. Нажатые клавиши остаются нажатыми.
    fn enter_roof(&mut self, player: &mut PlayerBody, place: [f64; 3]);

    fn is_winter(&self) -> bool {
        false
    }
}

/// Что ноги просят сделать.
#[derive(Clone, Debug)]
pub enum FeetEvent {
    /// Начался подкат: зашаркать.
    SlideStarted,
    /// Подкат кончился: оборвать шарканье.
    SlideEnded,
    Dust(Puff),
    /// Крюк зацепился или отпустил. Об этом надо сказать серверу.
    Hooked(Option<Vec3>),
    Say(&'static str),
    /// Просит сойти с самоката.
    LeaveScooter,
}

/// Шарканье подката: какую запись играть и как.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrape {
    pub clip: &'static str,
    pub level: f64,
    pub rate: f64,
}

impl Scrape {
    pub fn new(random: &mut dyn Random) -> Self {
        let clip = ["slide-1", "slide-2"][(random.unit() * 2.0).floor() as usize];
        Self { clip, level: 0.5, rate: 0.94 + random.unit() * 0.12 }
    }
}

/// Полоса сил под здоровьем.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaminaBar {
    pub left: f64,
    pub is_tired: bool,
    pub is_shown: bool,
}

/// Кто и где: всё, на что ноги смотрят за один вызов.
pub struct Ground<'a> {
    pub player: &'a mut PlayerBody,
    pub scene: &'a Scene,
    pub world: &'a mut dyn FeetWorld,
    /// Часы игры, мс.
    pub now: f64,
}

#[derive(Clone, Debug)]
pub struct Feet {
    is_battle: bool,
    low: Follower,
    sliding: Follower,
    rush: Follower,
    slide: Slide,
    dust: Dust,
    stamina: Stamina,
    grapple: Grapple,
    stance: Stance,
    ride: Option<Ride>,
    is_running: bool,
    wants_run: bool,
    /// Скорость бега с этим оружием.
    agility: f64,
    /// Где был в прошлом кадре.
    from: Option<[f64; 2]>,
    /// Сколько ещё ждать, что бег превратится в подкат.
    asked: f64,
    speed: f64,
    side: f64,
    landing_window: f64,
    slide_velocity: Option<[f64; 2]>,
    events: Vec<FeetEvent>,
}

impl Feet {
    pub fn new(is_battle: bool) -> Self {
        Self {
            is_battle,
            low: Follower::default(),
            sliding: Follower::default(),
            rush: Follower::default(),
            slide: Slide::new(is_battle),
            dust: Dust::default(),
            stamina: Stamina::default(),
            grapple: Grapple::new(is_battle),
            stance: Stance::Stand,
            ride: None,
            is_running: false,
            wants_run: false,
            agility: 1.0,
            from: None,
            asked: 0.0,
            speed: 0.0,
            side: 1.0,
            landing_window: 0.0,
            slide_velocity: None,
            events: Vec::new(),
        }
    }

    pub fn stance(&self) -> Stance {
        self.stance
    }

    /// На сколько метров опустились глаза.
    pub fn lowered(&self) -> f64 {
        self.low.value()
    }

    /// Насколько присел, от 0 до 1.
    pub fn crouched(&self) -> f64 {
        clamp(self.low.value() / Stance::Crouch.lowered(), 0.0, 1.0)
    }

    /// Насколько скользит, от 0 до 1.
    pub fn sliding(&self) -> f64 {
        self.sliding.value()
    }

    pub fn pace(&self) -> f64 {
        if self.stance == Stance::Crouch { CROUCH_PACE } else { 1.0 }
    }

    pub fn stamina(&self) -> &Stamina {
        &self.stamina
    }

    pub fn grapple(&self) -> &Grapple {
        &self.grapple
    }

    /// Самокат под игроком.
    pub fn ride(&self) -> Option<&Ride> {
        self.ride.as_ref()
    }

    pub fn take_events(&mut self) -> Vec<FeetEvent> {
        let mut events = std::mem::take(&mut self.events);
        events.extend(self.grapple.take_events());
        events
    }

    fn stand(&mut self) {
        (self.landing_window, self.slide_velocity, self.ride) = (0.0, None, None);
        if self.stance == Stance::Slide {
            self.events.push(FeetEvent::SlideEnded);
        }
        self.stance = Stance::Stand;
    }

    /// Есть ли сейчас чем приседать: пешком на ногах, жив, меню закрыто.
    pub fn is_able(player: &PlayerBody, scene: &Scene) -> bool {
        player.is_on_foot() && !player.is_swimming && !scene.is_menu_open && !scene.is_dead
    }

    /// Меню с самоката не сбрасывает, а вода, смерть и чужой транспорт сбрасывают.
    fn can_ride(player: &PlayerBody, scene: &Scene) -> bool {
        player.mode == PlayerMode::Walk && !player.is_swimming && !scene.is_dead && !scene.is_out
    }

    /// Пассажир машины тоже числится пешим, но с сиденья крюком не стреляют.
    fn can_grapple(&self, player: &PlayerBody, scene: &Scene) -> bool {
        Self::is_able(player, scene) && !scene.is_passenger && self.stance == Stance::Stand && (!self.is_battle || scene.is_fighting)
    }

    fn is_grapple_usable(&self, player: &PlayerBody, scene: &Scene) -> bool {
        self.can_grapple(player, scene) && !scene.is_out
    }

    /// Кнопка приседа.
    pub fn press(&mut self, player: &PlayerBody, scene: &Scene) {
        if !Self::is_able(player, scene) {
            return;
        }
        if self.ride.is_some() {
            self.events.push(FeetEvent::LeaveScooter);
        } else if self.stance != Stance::Stand {
            self.stand();
        } else if self.can_grapple(player, scene) && player.is_in_air {
            self.landing_window = PATIENCE;
        } else if player.mode == PlayerMode::Walk && self.speed > FAST_ENOUGH {
            self.asked = PATIENCE;
        } else {
            self.stance = Stance::Crouch;
        }
    }

    /// Кнопка крюка: стреляет или отпускает.
    pub fn fire_grapple(&mut self, ground: &Ground<'_>, camera: &CameraMatrices) {
        if self.is_grapple_usable(ground.player, ground.scene) {
            self.grapple.fire(ground.player, ground.world, camera, ground.now);
        }
    }

    /// Прыжок на тросе отпускает его. Отвечает, пригодилось ли нажатие.
    pub fn release_grapple(&mut self, ground: &Ground<'_>) -> bool {
        let is_used = self.grapple.anchor().is_some() && self.is_grapple_usable(ground.player, ground.scene);
        if is_used {
            self.grapple.release(ground.player, ground.now);
        }
        is_used
    }

    /// Окно игры потеряло клавиатуру.
    pub fn blur(&mut self, player: &PlayerBody, now: f64) {
        self.grapple.cancel(player, now);
    }

    /// Надпись о крюке у прицела.
    pub fn grapple_label(&self, player: &PlayerBody, scene: &Scene, now: f64) -> Option<String> {
        self.grapple.label(player, self.is_grapple_usable(player, scene), now)
    }

    fn begin(&mut self, body: &Running) -> [f64; 2] {
        (self.stance, self.asked) = (Stance::Slide, 0.0);
        self.stamina.spend(Exertion::Slide);
        self.side = if body.side > 0.0 { -1.0 } else { 1.0 };
        self.events.push(FeetEvent::SlideStarted);
        self.slide.start(body.velocity)
    }

    fn settle(&mut self) {
        self.slide_velocity = None;
        self.events.push(FeetEvent::SlideEnded);
        self.stance = if self.wants_run { Stance::Stand } else { Stance::Crouch };
    }

    /// Как быстро игрок бежит, в долях обычного бега. Считается по пути, поэтому годится и для крыш.
    fn effort(&mut self, player: &PlayerBody, dt: f64) -> f64 {
        let run = if self.is_battle { Run::BATTLE.run } else { Run::CITY.run } * ENGINE_RUN;
        let before = self.from.replace([player.x, player.y]).filter(|_| dt > 0.0);
        let pace = before.map_or(0.0, |[x, y]| hypot(&[player.x - x, player.y - y]) / dt / (run * self.agility));
        if self.is_running && pace > LEAST_EFFORT { min(pace, FASTEST_EFFORT) } else { 0.0 }
    }

    /// Раз в кадр.
    pub fn frame(&mut self, ground: &mut Ground<'_>, passed: f64) {
        let dt = min(LONGEST_FRAME, max(0.0, passed));
        let is_usable = self.is_grapple_usable(ground.player, ground.scene);
        let Ground { player, scene, world, now } = ground;
        self.grapple.frame(player, *world, Tick { is_usable, now: *now, dt });
        let effort = self.effort(player, dt);
        if scene.is_dead || scene.is_out || player.mode == PlayerMode::Car {
            self.stamina = Stamina::default();
        } else {
            self.stamina.step(effort, dt);
        }
        self.is_running = false;
        let has_feet = if self.ride.is_some() { Self::can_ride(player, scene) } else { Self::is_able(player, scene) };
        if !has_feet {
            self.stand();
            (self.asked, self.speed) = (0.0, 0.0);
        }
        self.low.step(self.stance.lowered(), dt);
        self.sliding.step(f64::from(u8::from(self.stance == Stance::Slide)), dt);
        let is_rushing = self.is_battle && (self.stance == Stance::Stand || self.ride.is_some()) && !player.is_in_air;
        let rush = if is_rushing { clamp((self.speed - RUSH_FROM) / (RUSH_TO - RUSH_FROM), 0.0, 1.0) } else { 0.0 };
        self.rush.step(rush, dt);
        (player.stance, player.lowered) = (self.stance, self.low.value());
    }

    /// Приземлился. Решается до урона, уже после столкновений со стенами. Отвечает, ушло ли падение в подкат.
    pub fn land(&mut self, player: &PlayerBody, scene: &Scene, impact: f64, velocity: [f64; 2], now: f64) -> bool {
        self.grapple.landed(player, now);
        let is_requested = std::mem::take(&mut self.landing_window) > 0.0;
        if !is_requested || !self.can_grapple(player, scene) {
            return false;
        }
        let is_fast = hypot(&velocity) > FAST_ENOUGH;
        if !is_fast && impact < 8.0 {
            self.stance = Stance::Crouch;
            return false;
        }
        self.grapple.cancel(player, now);
        // При отвесном падении часть импульса уходит в движение по взгляду.
        let pace = min(12.0, impact * 0.8);
        let velocity = if is_fast { velocity } else { [sin(player.yaw) * pace, cos(player.yaw) * pace] };
        self.slide_velocity = Some(self.begin(&Running { velocity, ..Running::default() }));
        true
    }

    /// Скорость на крыше в подкате и на тросе.
    pub fn roof_carry(&mut self, ground: &mut Ground<'_>, forward: f64, side: f64, dt: f64) -> Option<[f64; 2]> {
        self.landing_window = max(0.0, self.landing_window - dt);
        let sliding = self.slide_velocity.filter(|_| self.stance == Stance::Slide);
        if let Some(velocity) = sliding {
            let body = Running { velocity, side, is_in_air: ground.player.is_in_air, ..Running::default() };
            self.slide_velocity = self.slide.glide(&body, dt);
            if self.slide_velocity.is_none() {
                self.settle();
            }
            return self.slide_velocity;
        }
        self.swing(ground, &Running { forward, side, ..Running::default() }, dt)
    }

    fn swing(&mut self, ground: &mut Ground<'_>, body: &Running, dt: f64) -> Option<[f64; 2]> {
        let is_usable = self.is_grapple_usable(ground.player, ground.scene);
        self.grapple.step(ground.player, ground.world, body, Tick { is_usable, now: ground.now, dt })
    }

    /// Встаёт на самокат: дальше скоростью управляет он. Отвечает, получилось ли.
    pub fn mount(&mut self, player: &PlayerBody, scene: &Scene, heading: f64) -> bool {
        if !Self::is_able(player, scene) || !Self::can_ride(player, scene) {
            return false;
        }
        self.stand();
        (self.stance, self.ride, self.asked) = (Stance::Ride, Some(Ride::new(heading)), 0.0);
        true
    }

    pub fn dismount(&mut self) {
        if self.ride.is_some() {
            self.stand();
        }
    }

    /// Можно ли бежать. Нажатый бег поднимает из приседа. `agility`: скорость бега с этим оружием, силы тратятся одинаково с любым.
    pub fn run(&mut self, is_wanted: bool, agility: f64) -> bool {
        self.agility = agility;
        let is_pressed = is_wanted && !self.wants_run;
        self.wants_run = is_wanted;
        if is_pressed && self.stance == Stance::Crouch {
            self.stand();
        }
        self.is_running = self.wants_run && self.stance == Stance::Stand && !self.stamina.is_tired;
        self.is_running
    }

    /// Прыжок: из приседа игрок сначала встаёт, из подката прыгает, не теряя скорости. Отвечает, прыгнул ли.
    pub fn jump(&mut self) -> bool {
        if self.ride.is_some() {
            return true;
        }
        let is_free = self.stance != Stance::Crouch;
        self.stand();
        if is_free {
            self.stamina.spend(Exertion::Jump);
        }
        is_free
    }

    /// Новая скорость в подкате, на тросе и на самокате. Иначе ничего.
    pub fn step(&mut self, ground: &mut Ground<'_>, body: &Running, dt: f64) -> Option<[f64; 2]> {
        self.landing_window = max(0.0, self.landing_window - dt);
        if self.stance == Stance::Slide && self.slide_velocity.is_some() {
            return self.slide_velocity.take();
        }
        self.speed = hypot(&body.velocity);
        if let Some(velocity) = self.swing(ground, body, dt) {
            return Some(velocity);
        }
        if let Some(ride) = &mut self.ride {
            return Some(ride.go(body, ground.player.yaw, dt));
        }
        self.asked = max(0.0, self.asked - dt);
        if self.stance == Stance::Slide {
            return self.slide_on(ground, body, dt);
        }
        self.slide.rest(dt);
        if self.asked == 0.0 || body.is_in_air {
            return None;
        }
        if self.speed > FAST_ENOUGH {
            return Some(self.begin(body));
        }
        (self.asked, self.stance) = (0.0, Stance::Crouch);
        None
    }

    fn slide_on(&mut self, ground: &Ground<'_>, body: &Running, dt: f64) -> Option<[f64; 2]> {
        let velocity = self.slide.glide(body, dt);
        if let Some(velocity) = velocity.filter(|_| !body.is_in_air) {
            self.events.extend(self.dust.raise(ground.player, velocity, ground.world.is_winter(), dt).map(FeetEvent::Dust));
        }
        if velocity.is_none() {
            self.settle();
        }
        velocity
    }

    /// Взгляд бегущего: углы `[тангаж, рыскание, крен]` и во сколько раз шире обзор.
    pub fn view(&self, [pitch, yaw, roll]: [f64; 3], bob_phase: f64) -> ([f64; 3], f64) {
        let (sliding, rush) = (self.sliding.value(), self.rush.value());
        let zoom = (1.0 + self.grapple.zoom()) * (1.0 + SLIDE_ZOOM * sliding) * (1.0 + RUSH_ZOOM * rush);
        let angles = [
            pitch + SLIDE_PITCH * sliding + RUSH_PITCH * cos(bob_phase * 2.0) * rush,
            yaw,
            roll + self.grapple.lean() + SLIDE_ROLL * self.side * sliding + RUSH_ROLL * sin(bob_phase) * rush
                - RIDE_ROLL * self.ride.map_or(0.0, |ride| ride.lean),
        ];
        (angles, zoom)
    }

    /// Полоса сил: в бою видна всегда, в городе пока силы не полны.
    pub fn stamina_bar(&self, player: &PlayerBody, scene: &Scene) -> StaminaBar {
        let Stamina { left, is_tired, .. } = self.stamina;
        StaminaBar { left, is_tired, is_shown: Self::is_able(player, scene) && (self.is_battle || left < FULL_STRENGTH) }
    }
}
