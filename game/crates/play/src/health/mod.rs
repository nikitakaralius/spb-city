//! Тело игрока: здоровье, падения, аварии и наезды, ноги, силы, подкат и крюк.

pub mod car_contact;
pub mod fall_camera;
pub mod feet;
pub mod life;
pub mod run_over;
pub mod screen;
pub mod stride;

use shared::js::{clamp, max, min};
use shared::motion::{PlayerMode, Stance};

use car_contact::PassingCar;
use fall_camera::FallCamera;
use life::{CRASH, FALL, Life, damage};
use run_over::RunOver;
use screen::Screen;

/// Тело игрока: его двигают ходьба, машина, самолёт и крюк.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerBody {
    pub mode: PlayerMode,
    pub stance: Stance,
    /// На сколько метров опустились глаза.
    pub lowered: f64,
    pub x: f64,
    pub y: f64,
    /// Высота земли под ногами.
    pub ground: f64,
    pub eye_height: f64,
    /// Высота камеры: она догоняет глаза плавно.
    pub camera_height: f64,
    pub yaw: f64,
    pub pitch: f64,
    /// Скорость вверх.
    pub rise: f64,
    /// Не касается земли или крыши.
    pub is_in_air: bool,
    /// На крыше: в воздухе после прыжка, а не сошёл с края.
    pub is_jumping: bool,
    pub is_swimming: bool,
    /// Летит на истребителе.
    pub is_jet: bool,
    pub bob_phase: f64,
    /// Тряска камеры, затухает сама.
    pub shake: f64,
}

impl Default for PlayerBody {
    fn default() -> Self {
        Self {
            mode: PlayerMode::Walk,
            stance: Stance::Stand,
            lowered: 0.0,
            x: 0.0,
            y: 0.0,
            ground: 0.0,
            eye_height: crate::net::pilot::EYES,
            camera_height: crate::net::pilot::EYES,
            yaw: 0.0,
            pitch: 0.0,
            rise: 0.0,
            is_in_air: false,
            is_jumping: false,
            is_swimming: false,
            is_jet: false,
            bob_phase: 0.0,
            shake: 0.0,
        }
    }
}

impl PlayerBody {
    pub fn is_on_foot(&self) -> bool {
        matches!(self.mode, PlayerMode::Walk | PlayerMode::Roof)
    }
}

/// Что сейчас с игрой вокруг тела.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    pub is_menu_open: bool,
    /// Открыта карта во весь экран.
    pub is_map_open: bool,
    pub is_dead: bool,
    /// Выбыл из боя.
    pub is_out: bool,
    /// Бой идёт, и игрок уже на земле.
    pub is_fighting: bool,
    /// Сидит в чужой машине.
    pub is_passenger: bool,
}

/// Что здоровью нужно от города.
pub trait HealthTown {
    /// Едущие и стоящие машины.
    fn cars(&self) -> Vec<PassingCar>;

    fn is_inside_building(&self, x: f64, y: f64) -> bool;

    /// Есть ли земля: над водой её нет.
    fn has_ground(&self, x: f64, y: f64) -> bool;

    /// Ближайшее свободное место, где человек встанет, не дальше, чем ищет город.
    fn free_near(&self, x: f64, y: f64) -> Option<[f64; 2]>;
}

/// Что здоровье просит сделать.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HealthEvent {
    /// Сам поранился: осталось столько. Об этом надо сказать серверу.
    Hurt { left: f64 },
    /// Глухой удар такой громкости.
    Thud { loudness: f64 },
    /// Игрок погиб: отпустить всё, что он держал нажатым.
    LetGo,
    /// Поставить игрока на ноги в этом месте.
    Revive { x: f64, y: f64, yaw: f64 },
}

const CRASH_PAUSE: f64 = 0.5;
const LONGEST_STEP: f64 = 0.05;

/// Здоровье игрока и всё, что его отнимает.
#[derive(Clone, Debug)]
pub struct Health {
    pub life: Life,
    screen: Screen,
    run_over: RunOver,
    fall_camera: FallCamera,
    crashed: f64,
    /// Есть ли в игре другие игроки: тогда карта не прячет от ран.
    pub is_crowded: bool,
    events: Vec<HealthEvent>,
}

impl Health {
    /// `is_mortal`: идёт бой, здоровье само не растёт, а после смерти управление не возвращается.
    pub fn new(is_mortal: bool) -> Self {
        Self {
            life: Life::new(is_mortal),
            screen: Screen::default(),
            run_over: RunOver::default(),
            fall_camera: FallCamera::default(),
            crashed: 0.0,
            is_crowded: false,
            events: Vec::new(),
        }
    }

    fn is_vulnerable(&self, player: &PlayerBody, scene: &Scene) -> bool {
        let can_be_hurt = player.is_on_foot() || player.mode == PlayerMode::Car || (player.mode == PlayerMode::Fly && player.is_jet);
        can_be_hurt && (self.life.is_mortal || self.is_crowded || !scene.is_map_open)
    }

    fn feel(&mut self, player: &mut PlayerBody, amount: f64) {
        self.screen.jolt(amount);
        player.shake = max(player.shake, min(0.6, amount / 90.0));
        self.events.push(HealthEvent::Thud { loudness: clamp(amount / 60.0, 0.3, 1.0) });
    }

    /// Своя рана. Отвечает, подействовала ли.
    pub fn hurt(&mut self, player: &mut PlayerBody, scene: &Scene, amount: f64, cause: &str) -> bool {
        if !self.is_vulnerable(player, scene) || !self.life.hurt(amount, cause) {
            return false;
        }
        self.feel(player, amount);
        self.events.push(HealthEvent::Hurt { left: self.life.value });
        true
    }

    /// Ранил сервер: он решает, сколько осталось. `is_soft`: здоровье уходит понемногу, без толчка и звука.
    pub fn struck(&mut self, player: &mut PlayerBody, left: f64, cause: &str, is_soft: bool) {
        let lost = self.life.drop_to(left, cause);
        if lost > 0.0 && is_soft && left > 0.0 {
            self.screen.ache();
        } else if lost > 0.0 {
            self.feel(player, lost);
        }
    }

    /// Упал с такой скоростью.
    pub fn land(&mut self, player: &mut PlayerBody, scene: &Scene, speed: f64) {
        self.hurt(player, scene, damage(speed, FALL), "Падение с высоты");
    }

    /// Врезался на машине с такой скоростью.
    pub fn crash(&mut self, player: &mut PlayerBody, scene: &Scene, speed: f64) {
        if self.crashed <= 0.0 && self.hurt(player, scene, damage(speed, CRASH), "Авария") {
            self.crashed = CRASH_PAUSE;
        }
    }

    pub fn step(&mut self, player: &mut PlayerBody, scene: &Scene, town: &dyn HealthTown, passed: f64) {
        let dt = min(LONGEST_STEP, passed);
        self.crashed -= dt;
        self.run_over(player, scene, town, dt);
        if self.life.is_dead() && self.fall_camera.fallen() == 0.0 {
            self.events.push(HealthEvent::LetGo);
        }
        if self.life.step(dt) && self.is_vulnerable(player, scene) {
            let [x, y] = town.free_near(player.x, player.y).unwrap_or([player.x, player.y]);
            self.events.push(HealthEvent::Revive { x, y, yaw: player.yaw });
        }
        self.fall_camera.step(dt, !self.life.has_control());
        self.screen.step(dt);
    }

    fn run_over(&mut self, player: &mut PlayerBody, scene: &Scene, town: &dyn HealthTown, dt: f64) {
        self.run_over.forget(dt);
        if player.mode == PlayerMode::Walk {
            for car in &town.cars() {
                let is_hit = car.touches(player)
                    && self.run_over.strength(car).is_none_or(|amount| self.hurt(player, scene, amount, "Под колёсами"));
                if is_hit {
                    self.run_over.meet(car);
                }
            }
        }
        self.run_over.slide(player, town, dt);
    }

    /// Накопившиеся просьбы.
    pub fn take_events(&mut self) -> Vec<HealthEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn screen(&self) -> screen::HealthView<'_> {
        self.screen.view(&self.life)
    }

    /// Взгляд убитого опускается к земле: новая высота камеры и её крен.
    pub fn camera(&self, player: &PlayerBody, height: f64, roll: f64) -> (f64, f64) {
        if player.is_on_foot() { self.fall_camera.apply(player.ground, height, roll) } else { (height, roll) }
    }
}
