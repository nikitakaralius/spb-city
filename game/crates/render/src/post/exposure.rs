use crate::screen_pass::ScreenPass;
use crate::time_of_day::Sky;
use gpu::draw::Renderer;
use gpu::scene::{Material, MaterialKey, Store, TargetKey, TextureKey, UniformValue, Uniforms};
use gpu::shaders::engine::page::render::shaders::{EXPOSURE_FRAG, EXPOSURE_VERT};
use shared::js;
use shared::math::{Vec4, clamp};

use super::targets::HALF_NEAREST;

/// Плавная подстройка экспозиции по яркости кадра: глаз привыкает за доли секунды.
#[derive(Debug)]
pub struct Exposure {
    targets: [TargetKey; 2],
    current: usize,
    material: MaterialKey,
    uniforms: Uniforms,
}

/// К какой яркости подстраиваться: ночью с высоты город темнее.
pub fn exposure_key(sky: &Sky, height: f64) -> f64 {
    sky.exposure_key * (1. - 0.36 * sky.night * sky.night * clamp((height - 25.) / 110., 0., 1.))
}

/// Один шаг привыкания.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExposureStep {
    /// секунды с прошлого шага
    pub dt: f64,
    /// привыкнуть сразу
    pub is_instant: bool,
}

/// Решает, в каких кадрах подстраивать экспозицию: обычно в каждом третьем.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExposureClock {
    /// сколько ещё кадров привыкать сразу; после прыжка камеры или смены неба ставят больше нуля
    pub snap_frames: i32,
    waited: f64,
}

impl Default for ExposureClock {
    fn default() -> Self {
        Self { snap_frames: 1, waited: 0. }
    }
}

impl ExposureClock {
    /// frames: сколько кадров прошло с перемещения игрока, turn: на сколько градусов солнце ещё не дошло до своего
    /// места, is_forced: подстраивать в каждом кадре.
    pub fn tick(&mut self, dt: f64, frames: u32, turn: f64, is_forced: bool) -> Option<ExposureStep> {
        self.waited += if dt == 0. { 0.016 } else { dt };
        let is_instant = self.snap_frames > 0;
        let is_due = is_forced || is_instant || frames.is_multiple_of(3);
        let step = is_due.then(|| ExposureStep { dt: std::mem::take(&mut self.waited), is_instant });
        self.snap_frames = if turn.abs() > 1. || frames < 40 { 1 } else { self.snap_frames - 1 };
        step
    }
}

impl Exposure {
    pub fn new(store: &mut Store) -> Self {
        let empty = || UniformValue::Texture(None);
        let uniforms = Uniforms::new().with("tC", empty()).with("tP", empty()).with("uK", Vec4::ZERO);
        let material = Material::new(EXPOSURE_VERT, EXPOSURE_FRAG).with_uniforms(uniforms.clone()).flat();
        Self {
            targets: [(); 2].map(|()| store.add_target(1, 1, HALF_NEAREST)),
            current: 0,
            material: store.add_material(material),
            uniforms,
        }
    }

    /// Картинка 1 на 1, в которой лежит множитель.
    pub fn texture(&self, store: &Store) -> TextureKey {
        store[self.targets[self.current]].color
    }

    /// key: нужная яркость, её даёт [`exposure_key`].
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        renderer: &mut Renderer,
        store: &mut Store,
        screen: &ScreenPass,
        scene: TextureKey,
        sky: &Sky,
        key: f64,
        ExposureStep { dt, is_instant }: ExposureStep,
    ) {
        self.uniforms.set("tC", scene);
        self.uniforms.set("tP", self.texture(store));
        let speed = if is_instant { 1. } else { 1. - js::exp(-dt * 1.6) };
        self.uniforms.set("uK", Vec4::new(sky.exposure, key, speed, 0.));
        self.current ^= 1;
        screen.draw(renderer, store, self.material, Some(self.targets[self.current]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time_of_day::TimeOfDay;

    #[test]
    fn tick_settled_frame_steps_every_third() {
        // Arrange
        let mut clock = ExposureClock { snap_frames: 0, waited: 0. };

        // Act
        let steps = [99, 100, 101, 102].map(|frame| clock.tick(0.25, frame, 0., false));

        // Assert
        let step = |dt| Some(ExposureStep { dt, is_instant: false });
        assert_eq!(steps, [step(0.25), None, None, step(0.75)]);
    }

    #[test]
    fn tick_turning_sun_steps_at_once() {
        // Arrange
        let mut clock = ExposureClock { snap_frames: 0, waited: 0. };

        // Act
        let steps = [100, 101].map(|frame| clock.tick(0., frame, 30., false));

        // Assert
        assert_eq!(steps, [None, Some(ExposureStep { dt: 0.032, is_instant: true })]);
    }

    #[test]
    fn exposure_key_high_above_night_city_gets_darker() {
        // Arrange
        let night = TimeOfDay::Night.sky();

        // Act
        let keys = [0., 80., 400.].map(|height| exposure_key(&night, height));

        // Assert
        assert_eq!(keys, [0.12, 0.12 * (1. - 0.36 * 0.5), 0.12 * (1. - 0.36)]);
    }
}
