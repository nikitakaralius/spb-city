use crate::camera::Camera;
use crate::camera_rig::CameraPose;
use crate::frame_view::{FrameView, PlayerMode};
use shared::js;
use shared::math::{Mat4, Vec3};

const LONG_AGO: i64 = -1_000_000_000;
/// Столько кадров вода считается видимой после последнего «да» видеокарты.
const MEMORY: i64 = 9;

/// Откуда нарисовано отражение.
#[derive(Clone, Copy, Debug)]
struct Shot {
    frame: i64,
    eye: Vec3,
    yaw: f64,
    pitch: f64,
    fov: f64,
}

/// Помнит, видно ли воду, и решает, пора ли рисовать отражение заново.
#[derive(Clone, Copy, Debug)]
pub struct MirrorMemory {
    frame: i64,
    last_seen: i64,
    shot: Shot,
    pub max_skipped_frames: i64,
    /// считать воду видимой всегда и рисовать отражение в каждом кадре
    pub is_forced: bool,
    /// отражение обновили в этом кадре
    pub was_drawn: bool,
}

impl Default for MirrorMemory {
    fn default() -> Self {
        Self {
            frame: 0,
            last_seen: LONG_AGO,
            shot: Shot { frame: LONG_AGO, eye: Vec3::ZERO, yaw: 0., pitch: 0., fov: 0. },
            max_skipped_frames: 1,
            is_forced: false,
            was_drawn: false,
        }
    }
}

fn drift(a: Vec3, b: Vec3) -> f64 {
    (a.x - b.x).abs() + (a.y - b.y).abs() * 2. + (a.z - b.z).abs()
}

impl MirrorMemory {
    pub fn is_visible(&self) -> bool {
        self.is_forced || self.frame - self.last_seen < MEMORY
    }

    /// Новый кадр. answer: что ответила видеокарта, None: ещё молчит.
    pub fn step(&mut self, answer: Option<bool>) {
        self.frame += 1;
        if answer == Some(true) {
            self.last_seen = self.frame;
        }
    }

    /// Пора ли рисовать отражение. true: считаем, что нарисовали.
    pub fn needs_shot(&mut self, pose: &CameraPose, fov: f64, is_urgent: bool) -> bool {
        let shot = &self.shot;
        let is_needed = self.is_forced
            || is_urgent
            || self.frame - shot.frame > self.max_skipped_frames
            || js::sin(pose.yaw - shot.yaw).abs() + (pose.pitch - shot.pitch).abs() > 0.024
            || fov != shot.fov
            || drift(pose.position, shot.eye) > 4.;
        if is_needed {
            self.shot = Shot { frame: self.frame, eye: pose.position, yaw: pose.yaw, pitch: pose.pitch, fov };
        }
        is_needed
    }

    /// Старое отражение ещё сойдёт, хотя воду не видно.
    pub fn is_shot_usable(&self, eye: Vec3) -> bool {
        self.frame - self.shot.frame < 90 && drift(eye, self.shot.eye) < 12.
    }

    /// Отражение и ответ устарели: сменили качество.
    pub fn forget(&mut self) {
        (self.shot.frame, self.last_seen) = (LONG_AGO, LONG_AGO);
    }
}

/// Что делать с отражением в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MirrorPlan {
    /// отражение включено
    pub is_on: bool,
    /// отражает лужа под ногами, а не река
    pub is_puddle: bool,
    pub is_visible: bool,
    /// высота зеркала, м
    pub height: f64,
}

impl MirrorPlan {
    /// is_wanted: отражения есть в настройках и на этом уровне качества.
    pub fn new(view: &FrameView, height: f64, is_wanted: bool, is_water_visible: bool) -> Self {
        let level = view.water_level;
        let is_puddle = view.sky.wetness > 0.05 && view.mode != PlayerMode::Boat && height < 40. && view.ground < 3. && level < 0.;
        let is_on = is_wanted && (view.is_water_near || height > 25. || is_puddle || level > -0.5) && height < 900.;
        Self { is_on, is_puddle, is_visible: is_on && (is_puddle || is_water_visible), height: if is_puddle { 0.12 } else { level } }
    }

    /// Ниже этого ничего не рисуем: чуть выше зеркала, чтобы берег не просвечивал.
    pub fn cut_height(&self) -> f64 {
        self.height + if self.is_puddle { 0.1 } else { 0.15 }
    }

    /// Ставит камеру под зеркало.
    pub fn aim(&self, mirror: &mut Camera, camera: &Camera, pose: &CameraPose) {
        mirror.lens = camera.lens;
        mirror.set_fov(if self.is_puddle { camera.fov() } else { camera.fov() * 1.055 });
        (mirror.near, mirror.far) = (camera.near, camera.far);
        mirror.position = Vec3 { y: 2. * self.height - pose.position.y, ..pose.position };
        mirror.set_angles([-pose.pitch, pose.yaw, -pose.roll]);
        mirror.update();
    }
}

/// Матрица прохода с косой ближней плоскостью по воде. None: камера над плоскостью, резать нечего.
pub fn cut_by_water(projection: &Mat4, world: &Mat4, world_inverse: &Mat4, water_level: f64) -> Option<Mat4> {
    let view = &world_inverse.elements;
    let [x, y, z] = [view[4], view[5], view[6]];
    let distance = world.elements[13] - water_level;
    if distance >= 0. {
        return None;
    }
    let mut cut = *projection;
    let elements = &mut cut.elements;
    let corner_x = (js::sign(x) + elements[8]) / elements[0];
    let corner_y = (js::sign(y) + elements[9]) / elements[5];
    let corner_w = (1. + elements[10]) / elements[14];
    let scale = 2. / (x * corner_x + y * corner_y - z + distance * corner_w);
    elements[2] = x * scale;
    elements[6] = y * scale;
    elements[10] = z * scale + 1.;
    elements[14] = distance * scale;
    Some(cut * *world_inverse)
}
