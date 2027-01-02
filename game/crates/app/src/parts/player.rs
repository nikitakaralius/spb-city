use crate::input::InputEvent;
use crate::launch::StartPlace;
use crate::part::{Part, Setup};
use crate::viewpoints::{START, VIEWPOINTS};
use crate::world::World;
use render::frame::OwnVehicle;
use render::frame_view::{self, FrameView};
use render::settings::Setting;
use render::stage::Stage;
use shared::js;
use shared::math::{Vec3, clamp};
use shared::motion::PlayerMode;
use world::physics::ground::CityGround;

/// Глаза стоящего над землёй.
pub const EYES: f64 = 1.72;

/// Игрок: x на восток, y на север, высоты в метрах, углы в радианах.
#[derive(Clone, Debug)]
pub struct Player {
    pub mode: PlayerMode,
    pub x: f64,
    pub y: f64,
    /// высота земли под ногами
    pub ground: f64,
    pub eye_height: f64,
    /// высота камеры: глаза с приседанием и качкой
    pub camera_height: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    pub pitch_offset: f64,
    pub shake: f64,
    pub velocity: Vec3,
    /// камеру ведёт замер или съёмка, а не игрок
    pub is_led: bool,
}

/// Скорость взгляда: радиан на точку.
const LOOK_SPEED: f64 = 0.0021;

impl Player {
    pub fn new(_setup: &mut Setup) -> Self {
        Self {
            mode: PlayerMode::Intro,
            x: START.x,
            y: START.y,
            ground: 0.15,
            eye_height: 1.8,
            camera_height: 1.8,
            yaw: START.heading.to_radians(),
            pitch: 0.,
            roll: 0.,
            pitch_offset: 0.,
            shake: 0.,
            velocity: Vec3::ZERO,
            is_led: false,
        }
    }

    /// Ставит на место запуска: на землю или в воздух.
    pub fn start(&mut self, place: &StartPlace, ground: &CityGround) {
        (self.x, self.y, self.velocity) = (place.x, place.y, Vec3::ZERO);
        self.yaw = place.heading.to_radians();
        self.pitch = place.tilt.to_radians();
        self.ground = ground.height(place.x, place.y, 30.).unwrap_or(0.15);
        self.mode = if place.height.is_some() { PlayerMode::Fly } else { PlayerMode::Walk };
        self.eye_height = place.height.unwrap_or(self.ground + EYES);
        self.camera_height = self.eye_height;
    }

    /// Место, с которого начинают без просьбы о другом.
    pub fn usual_place() -> StartPlace {
        StartPlace { x: START.x, y: START.y, heading: START.heading, tilt: 0.04_f64.to_degrees(), height: None }
    }

    /// Ставит камеру точно сюда: замер и съёмка ведут её сами.
    pub fn lead(&mut self, [x, y, height]: [f64; 3], yaw: f64, pitch: f64) {
        self.is_led = true;
        self.mode = PlayerMode::Fly;
        (self.x, self.y, self.eye_height, self.camera_height) = (x, y, height, height);
        (self.yaw, self.pitch) = (yaw, pitch);
    }

    fn look(&mut self, dx: f64, dy: f64, speed: f64) {
        self.yaw += dx * LOOK_SPEED * speed;
        self.pitch = clamp(self.pitch - dy * LOOK_SPEED * speed, -1.5, 1.5);
    }

    /// Катер игрока для сглаживания.
    pub fn own_vehicle(&self) -> Option<OwnVehicle> {
        None
    }
}

fn seen_mode(mode: PlayerMode) -> frame_view::PlayerMode {
    use frame_view::PlayerMode as Seen;
    match mode {
        PlayerMode::Intro => Seen::Intro,
        PlayerMode::Walk => Seen::Walk,
        PlayerMode::Fly | PlayerMode::Jet => Seen::Fly,
        PlayerMode::Boat => Seen::Boat,
        PlayerMode::Car => Seen::Car,
        PlayerMode::Tram => Seen::Tram,
        PlayerMode::Top => Seen::Top,
        PlayerMode::Roof => Seen::Roof,
        PlayerMode::Sub => Seen::Metro,
        PlayerMode::Plane => Seen::Plane,
        PlayerMode::Glide | PlayerMode::Fall => Seen::Glide,
    }
}

impl Part for Player {
    fn handle(world: &mut World, stage: &mut Stage, event: &InputEvent) -> bool {
        let World { player, .. } = world;
        match event {
            InputEvent::Look { dx, dy } if !player.is_led && player.mode != PlayerMode::Intro => {
                player.look(*dx, *dy, stage.scene.graphics.settings[Setting::LookSpeed]);
                true
            }
            _ => false,
        }
    }

    /// Свободный полёт: чем выше, тем быстрее.
    fn walk(world: &mut World, _: &mut Stage, dt: f64) {
        let World { player, input, ground, outdoors, .. } = world;
        if player.is_led || player.mode != PlayerMode::Fly {
            return;
        }
        let forward = input.axis(&["KeyW", "ArrowUp"], &["KeyS", "ArrowDown"]);
        let sideways = input.axis(&["KeyD", "ArrowRight"], &["KeyA", "ArrowLeft"]);
        let climb = input.axis(&["Space"], &["KeyC", "ControlLeft"]);
        let (sin, cos) = (js::sin(player.yaw), js::cos(player.yaw));
        let haste = if input.is_any_down(&["ShiftLeft", "ShiftRight"]) { 4. } else { 1. };
        let speed = haste * clamp(player.eye_height * 0.55, 14., 260.);
        let level = js::cos(player.pitch);
        let goal = Vec3::new(
            (sin * forward * level + cos * sideways) * speed,
            (js::sin(player.pitch) * forward + climb * 0.7) * speed,
            (cos * forward * level - sin * sideways) * speed,
        );
        player.velocity = player.velocity.lerp(goal, js::min(1., dt * 3.5));
        player.x += player.velocity.x * dt;
        player.y += player.velocity.z * dt;
        let lowest = js::max(outdoors.flood.water_level() + 1.2, if ground.is_water(player.x, player.y) { -1. } else { 1.7 });
        player.eye_height = clamp(player.eye_height + player.velocity.y * dt, lowest, 3500.);
        player.camera_height = player.eye_height;
    }

    fn describe(world: &World, view: &mut FrameView) {
        let player = &world.player;
        view.mode = seen_mode(player.mode);
        (view.x, view.y, view.ground) = (player.x, player.y, player.ground);
        (view.yaw, view.pitch, view.roll) = (player.yaw, player.pitch, player.roll);
        (view.pitch_offset, view.shake) = (player.pitch_offset, player.shake);
        (view.eye_height, view.camera_height) = (player.eye_height, player.camera_height);
    }
}

/// Наклон взгляда, с которым смотрят на эту видовую точку.
pub fn pitch_at_viewpoint(x: f64, y: f64) -> Option<f64> {
    VIEWPOINTS.iter().find(|point| (point.x, point.y) == (x, y))?.pitch
}
