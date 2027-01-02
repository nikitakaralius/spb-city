//! Тени от солнца: три карты, ближняя, средняя и дальняя. Рисуют их по частям, чтобы ни один кадр не стал долгим.

mod mobile;
mod split;
mod streaming;
#[cfg(test)]
mod tests;

pub use mobile::MobileCascades;
pub use split::ShadowSplit;
pub use streaming::{StreamingCascades, StreamingFrame};

use crate::camera::{Camera, Lens};
use crate::pass::Casters;
use gpu::scene::TargetKey;
use shared::js;
use shared::math::{Mat4, Vec3};

pub const CASCADES: usize = 3;

/// Из куба экрана в координаты картинки: от 0 до 1.
const TO_PICTURE: Mat4 = Mat4 { elements: [0.5, 0., 0., 0., 0., 0.5, 0., 0., 0., 0., 0.5, 0., 0.5, 0.5, 0.5, 1.] };

/// Чем рисуют тени: сам рендер со сценой, а в проверках список действий.
pub trait ShadowCanvas {
    fn create_map(&mut self, size: u32, is_precise: bool) -> TargetKey;
    fn remove_map(&mut self, map: TargetKey);
    /// Пустая карта: солнце везде.
    fn clear(&mut self, map: TargetKey);
    fn copy(&mut self, from: TargetKey, to: TargetKey);
    fn draw(&mut self, map: TargetKey, camera: &Camera, cascade: usize, casters: Casters, split: Option<&mut ShadowSplit>);
    /// Грубость памятников в тени; None: каждый снова такой, каким его видно.
    fn limit_landmarks(&mut self, level: Option<usize>);
    /// Показывает спрятанные памятники, но грубыми они остаются.
    fn unhide_landmarks(&mut self);
    /// Шейдеры берут тень этого каскада отсюда.
    fn show_map(&mut self, cascade: usize, map: TargetKey);
    fn show_matrix(&mut self, cascade: usize, matrix: Mat4);
}

/// Карта теней одного каскада.
#[derive(Clone, Debug)]
pub struct ShadowMap {
    pub target: TargetKey,
    pub size: u32,
    pub camera: Camera,
    /// что в ней нарисовано; None: ничего
    drawn: Option<Drawn>,
    half_size: Option<f64>,
    skipped_frames: u32,
}

/// Откуда и когда нарисована карта.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    center: Vec3,
    frame: i64,
    scene_version: usize,
    sun: Vec3,
}

impl Drawn {
    fn is_sun_moved(&self, sun: Vec3) -> bool {
        self.sun.dot(sun) < 0.99999
    }
}

/// Что каскадам надо знать о кадре.
#[derive(Clone, Copy, Debug)]
pub struct ShadowFrame {
    pub sun: Vec3,
    /// половина стороны каждой карты на местности, м
    pub half_sizes: [f64; CASCADES],
    /// вокруг чего строить карты и куда их сдвинуть: вперёд по взгляду тени нужны дальше
    pub base: Vec3,
    pub forward: Vec3,
    /// меняется, когда приехали или уехали кварталы
    pub scene_version: usize,
    pub frame: i64,
}

impl ShadowFrame {
    fn center(&self, cascade: usize) -> Vec3 {
        self.base + self.forward * (self.half_sizes[cascade] * 0.62)
    }

    fn drawn(&self, cascade: usize) -> Drawn {
        Drawn { center: self.center(cascade), frame: self.frame, scene_version: self.scene_version, sun: self.sun }
    }
}

/// Карта, которую рисуют по частям в запасную картинку.
#[derive(Clone, Debug)]
struct Job {
    cascade: usize,
    half_size: f64,
    drawn: Drawn,
    camera: Camera,
    split: ShadowSplit,
}

fn sun_camera() -> Camera {
    Camera::new(Lens::Flat { sides: [-1., 1., 1., -1.] }, 0.1, 2000.)
}

/// Ставит камеру солнца. Сдвиг кратен точке карты, иначе края теней дрожат на ходу.
fn aim_sun(camera: &mut Camera, map_size: u32, center: Vec3, half_size: f64, sun: Vec3, is_near: bool) {
    let texel = (2. * half_size) / f64::from(map_size);
    camera.lens = Lens::Flat { sides: [-half_size, half_size, half_size, -half_size] };
    (camera.near, camera.far) = if is_near { (600., 1900.) } else { (1., 3200.) };
    camera.position = sun * 1500.;
    camera.look_at(Vec3::ZERO, Vec3::Y);
    camera.update_place();
    let mut snapped = camera.world_inverse.transform_point(center);
    snapped.x = js::round(snapped.x / texel) * texel;
    snapped.y = js::round(snapped.y / texel) * texel;
    snapped.z = 0.;
    let snapped = camera.world.transform_point(snapped);
    camera.position = snapped + sun * -sun.dot(snapped) + sun * (sun.dot(center) + 1500.);
    camera.update();
}

/// Из мира в координаты карты теней.
fn shadow_matrix(camera: &Camera) -> Mat4 {
    TO_PICTURE * camera.to_screen()
}

/// Что сейчас с игрой и качеством: по этому выбирают, как обновлять тени.
#[derive(Clone, Copy, Debug)]
pub struct ShadowSituation {
    pub sun: Vec3,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub eye_height: f64,
    pub scene_version: usize,
    pub frame: i64,
    pub frame_divisor: u32,
    pub has_heavy_job: bool,
    /// вода видна, а отражение в прошлый раз не обновили
    pub is_mirror_pending: bool,
    pub is_mobile: bool,
    pub level: usize,
    pub is_light_desktop: bool,
    /// экономия дошла до выключения теней
    pub is_disabled: bool,
    /// игра идёт на средне слабом телефоне
    pub is_gentle: bool,
}

/// Сколько кадров можно не обновлять средний и дальний каскад, по уровням.
const REFRESH_FRAMES: [[i64; 2]; 3] = [[7, 150], [5, 45], [3, 9]];

/// Все тени игры.
#[derive(Debug)]
pub struct Shadows {
    pub maps: [ShadowMap; CASCADES],
    pub mobile: MobileCascades,
    pub streaming: StreamingCascades,
    /// перерисовывать карты целиком, как на телефоне с хорошим качеством
    pub is_plain: bool,
    are_cleared: bool,
    skipped_frames: u32,
}

/// Точность глубины ближней карты: на хорошем телефоне она из 24 бит.
fn is_precise(is_mobile: bool, size: u32, cascade: usize) -> bool {
    cascade == 0 && size >= 2048 && is_mobile
}

impl Shadows {
    pub fn new(canvas: &mut impl ShadowCanvas, size: u32, is_mobile: bool) -> Self {
        let maps = std::array::from_fn(|cascade| {
            let target = canvas.create_map(size, is_precise(is_mobile, size, cascade));
            canvas.show_map(cascade, target);
            ShadowMap { target, size, camera: sun_camera(), drawn: None, half_size: None, skipped_frames: 0 }
        });
        Self {
            maps,
            mobile: MobileCascades::default(),
            streaming: StreamingCascades::default(),
            is_plain: false,
            are_cleared: false,
            skipped_frames: 0,
        }
    }

    /// Размер точки карты на местности в каждом каскаде, для шейдеров.
    pub fn texel(size: u32) -> Vec3 {
        Vec3::new(0.05, 0.18, 0.8) * (2048. / f64::from(size))
    }

    /// После смены качества: карты другого размера и перерисовка всех.
    pub fn resize(&mut self, canvas: &mut impl ShadowCanvas, size: u32, is_mobile: bool) {
        for (cascade, map) in self.maps.iter_mut().enumerate() {
            if map.size != size {
                canvas.remove_map(map.target);
                map.size = size;
                map.target = canvas.create_map(size, is_precise(is_mobile, size, cascade));
                canvas.show_map(cascade, map.target);
            }
            map.drawn = None;
        }
    }

    /// Обновляет карты, которым пора.
    pub fn step(&mut self, canvas: &mut impl ShadowCanvas, now: &ShadowSituation) {
        if now.is_disabled {
            if !self.are_cleared {
                self.are_cleared = true;
                self.maps.iter().for_each(|map| canvas.clear(map.target));
            }
            return;
        }
        let is_low_mobile = now.is_mobile && now.level == 0;
        let frame = ShadowFrame {
            sun: now.sun,
            half_sizes: match (now.eye_height > if is_low_mobile { 45. } else { 150. }, is_low_mobile) {
                (true, true) => [90., 420., 1800.],
                (true, false) => [90., 420., 2600.],
                (false, true) => [32., 150., 650.],
                (false, false) => [32., 150., 850.],
            },
            base: Vec3::new(now.x, js::max(0., js::min(now.eye_height, 40.) * 0.3), -now.y),
            forward: Vec3::new(js::sin(now.yaw), 0., -js::cos(now.yaw)),
            scene_version: now.scene_version,
            frame: now.frame,
        };
        let was_cleared = std::mem::take(&mut self.are_cleared);
        if is_low_mobile {
            if was_cleared {
                self.mobile.reset();
            }
            let rest = if now.has_heavy_job { 4 } else { now.frame_divisor.saturating_sub(1).max(1) };
            return self.mobile.step(canvas, &mut self.maps, &frame, rest, now.eye_height > 45., now.is_gentle);
        }
        self.mobile.free(canvas);
        let level = if now.is_light_desktop { 0 } else { now.level };
        if !now.is_mobile && !self.is_plain {
            if was_cleared {
                self.streaming.reset();
            }
            let skipped = self.skipped_frames;
            let skips_near = level == 0
                && now.frame > 9
                && (skipped < now.frame_divisor.saturating_sub(1).max(1)
                    || (now.has_heavy_job && skipped < 4)
                    || (self.streaming.is_busy() && skipped < 2));
            self.skipped_frames = if skips_near { skipped + 1 } else { 0 };
            let plan = StreamingFrame {
                is_low: level == 0,
                is_lite: level < 2,
                compose_interval: [6, 4, 3][level],
                draws_near: !skips_near,
                can_wait: now.is_mirror_pending || (level == 0 && !skips_near),
            };
            return self.streaming.step(canvas, &mut self.maps, &frame, plan);
        }
        self.streaming.free(canvas);
        self.step_plain(canvas, &frame, now, level);
    }

    /// Каждая карта перерисовывается целиком, когда пора.
    fn step_plain(&mut self, canvas: &mut impl ShadowCanvas, frame: &ShadowFrame, now: &ShadowSituation, level: usize) {
        let mut is_far_drawn = false;
        for cascade in if level > 0 { [0, 1, 2] } else { [1, 2, 0] } {
            let map = &mut self.maps[cascade];
            let half_size = frame.half_sizes[cascade];
            let drawn = frame.drawn(cascade);
            let is_same_size = map.half_size == Some(half_size);
            if cascade == 0 {
                let skipped = map.skipped_frames;
                if level == 0
                    && is_same_size
                    && frame.frame > 9
                    && (skipped < now.frame_divisor.saturating_sub(1).max(1)
                        || (now.has_heavy_job && skipped < 4)
                        || (is_far_drawn && skipped < 2))
                {
                    map.skipped_frames += 1;
                    continue;
                }
                map.skipped_frames = 0;
            } else {
                if let Some(old) = map.drawn.filter(|_| frame.frame > 9 && is_same_size) {
                    let refresh = REFRESH_FRAMES[level][cascade - 1];
                    let age = frame.frame - old.frame;
                    let drift = old.center.distance(drawn.center) / half_size;
                    let is_due = age > refresh
                        || drift > 0.09
                        || (old.scene_version != frame.scene_version && age > 12)
                        || (old.is_sun_moved(frame.sun) && age > 3);
                    let can_wait = is_far_drawn || (now.level > 0 && now.is_mirror_pending && age < refresh + 3);
                    if !is_due || (can_wait && drift < 0.25 && age < refresh * 2) {
                        continue;
                    }
                }
                is_far_drawn = true;
                map.drawn = Some(drawn);
            }
            map.half_size = Some(half_size);
            aim_sun(&mut map.camera, map.size, drawn.center, half_size, frame.sun, cascade == 0);
            canvas.show_matrix(cascade, shadow_matrix(&map.camera));
            if cascade > 0 {
                canvas.limit_landmarks(Some(cascade + 1));
            }
            canvas.clear(map.target);
            canvas.draw(map.target, &map.camera, cascade, Casters::All, None);
            if cascade > 0 {
                canvas.unhide_landmarks();
            }
        }
        canvas.limit_landmarks(None);
    }
}
