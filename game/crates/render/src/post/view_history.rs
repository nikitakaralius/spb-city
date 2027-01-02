use super::targets::Frame;
use super::uniforms::PostUniforms;
use gpu::scene::{UniformValue, Uniforms, View};
use shared::math::{Mat4, Vec2, Vec3};

/// Число Халтона: точки раскладываются ровно, но без видимой сетки.
fn halton(mut index: u32, base: u32) -> f64 {
    let (mut fraction, mut result) = (1., 0.);
    while index > 0 {
        fraction /= f64::from(base);
        result += fraction * f64::from(index % base);
        index /= base;
    }
    result
}

/// Сдвиг кадра под этим номером, в долях точки.
pub fn jitter(index: u32) -> Vec2 {
    Vec2::new(halton(index + 1, 2) - 0.5, halton(index + 1, 3) - 0.5)
}

/// Объектив камеры кадра.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    /// угол обзора по высоте в градусах
    pub fov: f64,
    pub aspect: f64,
    pub near: f64,
    pub far: f64,
}

/// Дрожание камеры для сглаживания и перевод точек кадра в прошлый кадр.
#[derive(Debug, Default)]
pub struct ViewHistory {
    /// из мира на экран без дрожания
    pub to_screen: Mat4,
    pub from_screen: Mat4,
    /// из мира на экран прошлого кадра
    pub previous_screen: Mat4,
    last_screen: Mat4,
    still: [f64; 2],
    still_mirror: [f64; 2],
}

fn shift(projection: &mut Mat4, by: Vec2, [width, height]: [u32; 2]) -> [f64; 2] {
    let still = [projection.elements[8], projection.elements[9]];
    projection.elements[8] -= 2. * by.x / f64::from(width);
    projection.elements[9] -= 2. * by.y / f64::from(height);
    still
}

fn restore(projection: &mut Mat4, still: [f64; 2]) {
    projection.elements[8..10].copy_from_slice(&still);
}

impl ViewHistory {
    /// Начинает кадр и сдвигает камеру на долю точки.
    pub fn jitter(&mut self, frame: &mut Frame, uniforms: &PostUniforms, shared: &Uniforms, view: &mut View) {
        self.to_screen = view.to_screen();
        self.still = [view.projection.elements[8], view.projection.elements[9]];
        frame.index += 1;
        let cycle = if f64::from(frame.render[0]) < f64::from(frame.output[0]) * 0.8 { 16 } else { 8 };
        let by = if frame.is_temporal { jitter(frame.index % cycle) } else { Vec2::ZERO };
        if frame.is_temporal {
            shift(&mut view.projection, by, frame.render);
        }
        uniforms.jitter.set(by);
        shared.set("uFr", f64::from(if frame.is_temporal { frame.index % 64 } else { 0 }));
    }

    /// Возвращает камеру на место.
    pub fn restore(&mut self, view: &mut View) {
        self.from_screen = view.to_screen().inverse();
        restore(&mut view.projection, self.still);
    }

    /// Так же сдвигает камеру отражения; size: размер картинки отражения.
    pub fn jitter_mirror(&mut self, frame: &Frame, size: [u32; 2], view: &mut View) {
        self.still_mirror = [view.projection.elements[8], view.projection.elements[9]];
        if frame.is_temporal {
            shift(&mut view.projection, jitter((frame.index * 5 + 3) % 16), size);
        }
    }

    pub fn restore_mirror(&self, view: &mut View) {
        restore(&mut view.projection, self.still_mirror);
    }

    pub(super) fn load_camera(
        &mut self,
        frame: &Frame,
        uniforms: &PostUniforms,
        view: &View,
        half: Vec2,
        lens: &Lens,
        depth: UniformValue,
    ) {
        uniforms.depth.set(depth);
        uniforms.near_far.set(Vec2::new(lens.near, lens.far));
        uniforms.half_size.set(half);
        uniforms.from_screen.set(self.from_screen);
        uniforms.eye_to_world.set(view.world);
        uniforms.world_to_eye.set(view.world_inverse);
        self.previous_screen = if frame.reset > 0 { self.to_screen } else { self.last_screen };
    }

    pub(super) fn load_reprojection(&self, uniforms: &PostUniforms) {
        uniforms.to_previous.set(self.previous_screen * self.from_screen);
        uniforms.previous_screen.set(self.previous_screen);
    }

    pub(super) fn load_directions(&self, uniforms: &PostUniforms, view: &View, half: Vec2) {
        let forward: Vec3 = -view.world.axis(2);
        uniforms.ray.set(forward);
        uniforms.forward.set(forward);
        uniforms.ray_x.set(view.world.axis(0) * half.x);
        uniforms.ray_y.set(view.world.axis(1) * half.y);
    }

    pub(super) fn end_frame(&mut self, frame: &mut Frame) {
        self.last_screen = self.to_screen;
        frame.reset = frame.reset.saturating_sub(1);
    }
}
