use crate::camera::Camera;
use crate::frame_view::{FrameView, PlayerMode};
use shared::js;
use shared::math::{Vec3, Vec4, clamp};

/// Дальше этого ближнюю границу кадра не отодвигают.
const FARTHEST_NEAR: f64 = 8.;
/// Стропы параплана должны быть видны.
const LINES: f64 = 0.8;
const CLOSEST: f64 = 0.12;

/// С высоты ближнюю границу отодвигают ради точности дали, но купол, стропы и самолёт рядом она резать не должна.
pub fn near_limit(view: &FrameView) -> f64 {
    match view.mode {
        PlayerMode::Glide => LINES,
        PlayerMode::Plane => js::min(FARTHEST_NEAR, js::max(CLOSEST, view.ride_distance * 0.2)),
        _ => FARTHEST_NEAR,
    }
}

/// Угол обзора для режима и скорости. setting: «Угол обзора» из меню.
pub fn target_fov(view: &FrameView, is_portrait: bool, setting: f64) -> f64 {
    let fov = match view.mode {
        PlayerMode::Intro => 46.,
        PlayerMode::Boat => 58.,
        PlayerMode::Car => 58. + js::min(14., view.car_speed.abs() * 0.36),
        PlayerMode::Glide => 54. + view.glider_speed.abs() * 0.4 + js::max(0., view.glider_sink - 12.) * 0.25,
        PlayerMode::Fly => 52.,
        PlayerMode::Roof | PlayerMode::Top => 56.,
        _ => 55.,
    };
    let fov = if is_portrait { js::min(74., fov * 1.32) } else { fov };
    if view.mode == PlayerMode::Intro { fov } else { fov * setting }
}

/// Плавно ведёт угол обзора; на заставке и сразу после неё ставит без плавности.
#[derive(Clone, Copy, Debug)]
pub struct FovGlide {
    fov: f64,
    mode: Option<PlayerMode>,
    /// поставить сразу: игрок оказался в новом месте
    pub should_snap: bool,
}

impl Default for FovGlide {
    fn default() -> Self {
        Self { fov: 54., mode: None, should_snap: true }
    }
}

impl FovGlide {
    pub fn step(&mut self, goal: f64, mode: PlayerMode, dt: f64) -> f64 {
        let is_from_intro = self.mode != Some(mode) && (mode == PlayerMode::Intro || self.mode == Some(PlayerMode::Intro));
        self.fov = if std::mem::take(&mut self.should_snap) || is_from_intro {
            goal
        } else {
            self.fov + (goal - self.fov) * (1. - js::exp(-dt * 5.))
        };
        self.mode = Some(mode);
        self.fov
    }
}

/// Фары: место перед капотом и направление, ночью ярче.
pub fn headlights(view: &FrameView) -> Vec4 {
    let strength = if view.mode == PlayerMode::Car { view.sky.night } else { 0. };
    let (sin, cos) = (js::sin(view.car_turn), js::cos(view.car_turn));
    Vec4::new(view.car[0] + sin * 2.2, -view.car[1] - cos * 2.2, sin * strength, -cos * strength)
}

/// Место и углы камеры, пока их собирают.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraPose {
    pub position: Vec3,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
    /// высота игрока над нулём: по ней выбирают подробность, даже если камеру отвели
    pub height: f64,
    /// ближняя граница; None: по высоте
    pub near: Option<f64>,
}

/// Высота, с которой смотрит игрок.
pub fn height_of(view: &FrameView) -> f64 {
    if view.mode == PlayerMode::Plane { view.ride_height } else { view.camera_height }
}

impl CameraPose {
    /// Поза по самому игроку. frame: кадры с перемещения, от них зависит тряска.
    pub fn of_player(view: &FrameView, frame: u32) -> Self {
        let height = height_of(view);
        let mut pose =
            Self { position: Vec3::new(view.x, height, -view.y), yaw: -view.yaw, pitch: view.pitch, roll: 0., height, near: None };
        if matches!(view.mode, PlayerMode::Walk | PlayerMode::Boat) && !view.is_jumping {
            pose.roll = view.roll;
            pose.pitch += view.pitch_offset;
            if view.shake > 0. {
                pose.pitch += js::sin(f64::from(frame) * 2.1) * view.shake * 0.05;
                pose.roll += js::sin(f64::from(frame) * 1.7) * view.shake * 0.06;
            }
        }
        if view.mode == PlayerMode::Boat {
            let yaw = view.boat_yaw.unwrap_or(view.yaw);
            pose.position.x -= js::sin(yaw) * 1.9;
            pose.position.z += js::cos(yaw) * 1.9;
        }
        pose
    }

    pub fn near_plane(&self, view: &FrameView) -> f64 {
        self.near.unwrap_or_else(|| clamp((self.height - 6.) * 0.04, CLOSEST, near_limit(view)))
    }

    pub fn far_plane(&self) -> f64 {
        if self.height > 60. { 42000. } else { 14000. }
    }

    pub fn load(&self, camera: &mut Camera) {
        camera.position = self.position;
        camera.set_angles([self.pitch, self.yaw, self.roll]);
    }

    /// Игра могла отодвинуть камеру: шейдеры и отражение должны знать, где глаз на самом деле.
    pub fn take(&mut self, camera: &Camera) {
        self.position = camera.position;
        [self.pitch, self.yaw, self.roll] = camera.angles();
    }
}
