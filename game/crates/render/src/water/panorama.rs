use super::uniforms::WaterUniforms;
use super::{Sea, WaterViewer};
use crate::mirror::cut_by_water;
use crate::shared_uniforms::SharedUniforms;
use crate::time_of_day::Sky;
use gpu::scene::View;
use shared::js;
use shared::math::{Depth, Euler, EulerOrder, Mat4, Quat, Vec3, Vec4, length3};
use std::f64::consts::PI;

pub(super) const FACE_WIDTH: u32 = 512;
pub(super) const FACE_HEIGHT: u32 = 256;
pub(super) const FACES: usize = 4;

/// на столько выше воды обрезано отражение, м
const ABOVE_WATER: f64 = 0.15;
const HORIZON_OFFSET: f64 = -0.015;
const NEVER: f64 = -1e9;
/// сторону, которую не рисовали дольше этого, считаем нерисованной
const FOREVER: f64 = 1e8;

/// При смене этих чисел освещение изменилось и отражения пора перерисовать.
type LightKey = [i32; 6];

fn light_key(sky: &Sky) -> LightKey {
    [sky.sun[0] * 4.0, sky.horizon[0] * 24.0, sky.zenith[2] * 24.0, sky.night * 8.0, sky.winter * 4.0, sky.wetness * 6.0].map(js::int32)
}

/// Одна сторона света: откуда её сняли.
#[derive(Clone, Copy, Debug)]
struct Face {
    place: Vec3,
    top_slope: f64,
    drawn_at: f64,
    light: Option<LightKey>,
    weight: f64,
}

/// Что нужно панораме в кадре.
#[derive(Clone, Copy, Debug)]
pub struct PanoramaFrame<'a> {
    pub eye: Vec3,
    pub viewer: WaterViewer,
    pub water_level: f64,
    /// номер кадра
    pub now: f64,
    /// высота картинки в точках
    pub picture_height: f64,
    pub sky: &'a Sky,
    /// не чаще чем раз в столько кадров
    pub interval: f64,
}

/// Сторона, которую пора нарисовать.
#[derive(Clone, Copy, Debug)]
pub struct PanoramaShot {
    pub face: usize,
    pub view: View,
    /// угол, по которому отсеивают мелочь, в градусах
    pub fov: f64,
    pub to_screen: Mat4,
    /// низ отрезан косой плоскостью по воде
    pub has_water_cut: bool,
    water_level: f64,
    /// простые шейдеры были включены и до съёмки
    was_fast: f64,
}

/// Отражение берега без зеркала: четыре стороны света, за раз обновляется одна, самая устаревшая.
#[derive(Debug)]
pub struct Panorama {
    is_mobile: bool,
    has_oblique_cut: bool,
    faces: [Face; FACES],
    is_water_near: bool,
    frames_to_look: i32,
    last_shot: f64,
}

impl PanoramaShot {
    fn new(face: usize, place: Vec3, top_slope: f64, water_level: f64, has_oblique_cut: bool, picture_height: f64) -> Self {
        let turn = Quat::from(Euler::new(0.0, -(face as f64 * PI) / 2.0, 0.0, EulerOrder::YXZ));
        let world = Mat4::compose(place, turn, Vec3::ONE);
        const NEAR: f64 = 0.5;
        let projection = Mat4::perspective([-NEAR, NEAR, top_slope * NEAR, HORIZON_OFFSET * NEAR], NEAR, 3500.0, Depth::Symmetric);
        let view = View::new(projection, world);
        let cut =
            has_oblique_cut.then(|| cut_by_water(&view.projection, &view.world, &view.world_inverse, water_level + ABOVE_WATER)).flatten();
        Self {
            face,
            view,
            fov: js::atan(0.005 * picture_height / 1.2) * 360.0 / PI,
            to_screen: cut.unwrap_or_else(|| view.to_screen()),
            has_water_cut: cut.is_some(),
            water_level,
            was_fast: 0.0,
        }
    }

    /// Отдаёт взгляд прохода шейдерам.
    pub(super) fn load(&mut self, shared: &SharedUniforms) {
        self.was_fast = shared.is_fast.number();
        shared.to_screen.set(self.to_screen);
        shared.from_screen.set(self.view.to_screen().inverse());
        shared.eye.set(self.view.world.position());
        shared.clip.set(9.0 + self.water_level + ABOVE_WATER);
        shared.is_fast.set(1.0);
    }

    /// Возвращает шейдерам взгляд игрока.
    pub(super) fn unload(&self, shared: &SharedUniforms, eye: Vec3) {
        shared.is_fast.set(self.was_fast);
        shared.clip.set(0.0);
        shared.eye.set(eye);
    }

    /// Прямоугольник стороны на общей картинке.
    pub(super) fn area(&self) -> Vec4 {
        Vec4::new(f64::from(self.face as u32 * FACE_WIDTH), 0.0, FACE_WIDTH.into(), FACE_HEIGHT.into())
    }
}

impl Panorama {
    pub(super) fn new(is_mobile: bool, has_oblique_cut: bool) -> Self {
        let face = Face { place: Vec3::new(1e9, 0.0, 0.0), top_slope: 0.5, drawn_at: NEVER, light: None, weight: 0.0 };
        Self { is_mobile, has_oblique_cut, faces: [face; FACES], is_water_near: false, frames_to_look: 0, last_shot: 0.0 }
    }

    /// Счёт кадров начался заново: город только открылся или игрока перенесли. Прежние снимки сделаны не отсюда или без домов.
    fn forget(&mut self) {
        self.last_shot = 0.0;
        for face in &mut self.faces {
            (face.drawn_at, face.light) = (NEVER, None);
        }
    }

    /// Раз в несколько кадров смотрит, есть ли вода впереди.
    fn look_for_water(&mut self, viewer: &WaterViewer, is_flooded: bool, is_water: &dyn Fn(f64, f64) -> bool) {
        self.frames_to_look -= 1;
        if self.frames_to_look >= 0 {
            return;
        }
        self.frames_to_look = 12;
        self.is_water_near = is_flooded
            || (0..7).any(|i| {
                let angle = viewer.yaw + f64::from(i - 3) * 0.26;
                let (sin, cos) = (js::sin(angle), js::cos(angle));
                [6.0, 18.0, 45.0, 90.0, 170.0, 320.0].iter().any(|distance| is_water(viewer.x + sin * distance, viewer.y + cos * distance))
            });
    }

    /// Самая устаревшая сторона и насколько она устарела.
    fn stalest(&self, frame: &PanoramaFrame, light: LightKey) -> Option<(usize, f64)> {
        let PanoramaFrame { eye, water_level, now, .. } = *frame;
        let tolerance = 1.1 + (eye.y - water_level) * 0.05;
        let mut stalest = None;
        let mut worst = 1.0;
        for (i, face) in self.faces.iter().enumerate() {
            let rise = (2.0 * water_level - eye.y - face.place.y) * 1.5;
            let moved = length3(eye.x - face.place.x, rise, eye.z - face.place.z) / tolerance;
            let facing = js::cos(frame.viewer.yaw - i as f64 * 1.5708);
            let weight = match facing {
                facing if facing > 0.1 => 1.0,
                facing if facing > -0.45 => 0.45,
                _ => 0.06,
            };
            let age = now - face.drawn_at;
            let mut score = moved * weight;
            if age > FOREVER {
                score = 1e6 * weight;
            } else {
                if face.light != Some(light) {
                    score = js::max(score, weight * 4.0);
                }
                if age > 420.0 {
                    score = js::max(score, weight * 1.5);
                }
            }
            if score > worst {
                (stalest, worst) = (Some((i, score)), score);
            }
        }
        stalest
    }

    /// Решает, какую сторону снять в этом кадре.
    pub(super) fn choose(&mut self, frame: &PanoramaFrame, sea: &Sea, is_water: &dyn Fn(f64, f64) -> bool) -> Option<PanoramaShot> {
        let PanoramaFrame { eye, water_level, now, .. } = *frame;
        if now < self.last_shot {
            self.forget();
        }
        let (height, is_flooded) = (eye.y - water_level, sea.flood > 0.3);
        self.look_for_water(&frame.viewer, is_flooded, is_water);
        if !self.is_water_near || height >= 95.0 {
            return None;
        }
        let light = light_key(frame.sky);
        let (face, score) = self.stalest(frame, light)?;
        let interval = match self.is_mobile {
            true if height > 25.0 => 20.0,
            true => 14.0,
            false => frame.interval,
        };
        if now - self.last_shot <= interval && score < 10000.0 {
            return None;
        }
        self.last_shot = now;
        let place = Vec3 { y: 2.0 * water_level - eye.y, ..eye };
        let top_slope = js::min(1.3, 0.42 + height * 0.012 + if is_flooded { 0.5 } else { 0.0 });
        let weight = self.faces[face].weight;
        self.faces[face] = Face { place, top_slope, drawn_at: now, light: Some(light), weight };
        Some(PanoramaShot::new(face, place, top_slope, water_level, self.has_oblique_cut, frame.picture_height))
    }

    /// Плавно гасит стороны, снятые далеко отсюда.
    pub(super) fn blend(&mut self, frame: &PanoramaFrame, uniforms: &WaterUniforms) {
        let PanoramaFrame { eye, water_level, now, .. } = *frame;
        let height = eye.y - water_level;
        for face in &mut self.faces {
            let rise = (2.0 * water_level - eye.y - face.place.y) * 2.0;
            let drift = length3(eye.x - face.place.x, eye.z - face.place.z, rise);
            let is_drawn = now - face.drawn_at <= FOREVER;
            let goal = if is_drawn { js::clamp((26.0 + height - drift) / 14.0, 0.0, 1.0) } else { 0.0 };
            face.weight = js::or(face.weight + (goal - face.weight) * 0.12, 0.0);
        }
        uniforms.face_weights.set(Vec4::from_slice(&self.faces.map(|face| face.weight)));
        uniforms.faces.set(self.faces.map(|face| face.place.extend(face.top_slope)).to_vec());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time_of_day::TimeOfDay;

    fn frame_of(now: f64, sky: &Sky) -> PanoramaFrame<'_> {
        let viewer = WaterViewer { x: 0., y: 0., yaw: 0., eye_height: 2., boat_yaw: None };
        PanoramaFrame { eye: Vec3::new(0., 2., 0.), viewer, water_level: -2.2, now, picture_height: 720., sky, interval: 9. }
    }

    #[test]
    fn choose_after_frames_start_over_takes_every_side_again() {
        // Arrange
        let (sky, sea) = (TimeOfDay::Day.sky(), Sea::default());
        let mut panorama = Panorama::new(false, true);
        let mut sides =
            |first: u32| (first..first + 4).filter_map(|now| panorama.choose(&frame_of(now.into(), &sky), &sea, &|_, _| true)).count();
        sides(300);

        // Act
        let taken = sides(1);

        // Assert
        assert_eq!(taken, FACES);
    }
}
