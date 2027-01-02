//! Прошлый кадр поверх нового: прикрывает картинку, когда она меняется скачком.
//!
//! Образец: `coverWithSnapshot` в `client/src/engine/page/boot/enter-city.ts`.

use gpu::scene::{Blend, Blending, MaterialKey, TargetKey, TargetOptions, TextureKey, Uniform, Uniforms};
use gpu::{BlendFactor, BlendOperation};
use render::screen_pass::{ScreenPass, screen_material};
use render::stage::Stage;

/// Перенос и посадка в машину.
pub const LONG: f64 = 900.;
/// Возврат машины на дорогу.
pub const SHORT: f64 = 500.;
/// Регулятор сам сменил уровень графики. Когда кадры редкие, прикрывает вдвое короче.
pub const BRIEF: f64 = 220.;
const RARE_FRAME: f64 = 1. / 24.;
/// Столько кадров новая картинка приходит в себя, прежде чем её показать.
const HELD: u32 = 3;
const OVER: Blend = Blend { source: BlendFactor::One, target: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add, alpha: None };
const FRAGMENT: &str = "in vU: vec2f;
uniform tA: texture_2d<f32>;
uniform uOpacity: f32;
out O: vec4f;

fn main() {
  O = vec4f(textureSample(tA, tASampler, vU).rgb, 1.0) * uOpacity;
}
";

struct Kept {
    picture: TargetKey,
    held: u32,
    fade: f64,
    left: f64,
}

pub struct Cover {
    wish: Option<f64>,
    kept: Option<Kept>,
    pass: ScreenPass,
    material: MaterialKey,
    source: Uniform,
    opacity: Uniform,
}

impl Cover {
    pub fn new(stage: &mut Stage) -> Self {
        let store = &mut stage.scene.store;
        let (source, opacity) = (Uniform::new(None::<TextureKey>), Uniform::new(1.));
        let uniforms = Uniforms::new().with_shared("tA", &source).with_shared("uOpacity", &opacity);
        let material = screen_material(FRAGMENT, uniforms).with(|material| {
            material.is_transparent = true;
            material.blending = Blending::Custom(OVER);
        });
        Self { wish: None, kept: None, pass: ScreenPass::new(store), material: store.add_material(material), source, opacity }
    }

    /// Картинка сейчас сменится скачком: следующий кадр проступит сквозь прошлый за столько миллисекунд.
    pub const fn ask(&mut self, fade: f64) {
        self.wish = Some(fade);
    }

    pub(crate) fn brief(frame: f64) -> f64 {
        if frame > RARE_FRAME { BRIEF / 2. } else { BRIEF }
    }

    pub const fn is_shown(&self) -> bool {
        self.kept.is_some()
    }

    /// Оставляет себе прошлый кадр, если просили. Зовут до рисования нового. true: оставил.
    pub(crate) fn keep(&mut self, stage: &mut Stage, is_veiled: bool) -> bool {
        let Some(fade) = self.wish.take().filter(|_| !is_veiled) else { return false };
        self.keep_now(stage, fade);
        true
    }

    /// Оставляет прошлый кадр сразу: сейчас сменится размер картинки, и потом его уже не взять.
    pub(crate) fn keep_now(&mut self, stage: &mut Stage, fade: f64) {
        self.drop_picture(stage);
        let (width, height) = stage.renderer.size();
        let store = &mut stage.scene.store;
        let picture = store.add_target(width, height, TargetOptions::default());
        stage.renderer.keep_screen(store, picture);
        self.source.set(store[picture].color);
        self.kept = Some(Kept { picture, held: HELD, fade, left: fade });
    }

    /// Кладёт прошлый кадр поверх нового.
    pub(crate) fn draw(&mut self, stage: &mut Stage, dt: f64) {
        let Some(kept) = &mut self.kept else { return };
        if kept.held > 0 {
            kept.held -= 1;
        } else {
            kept.left -= dt * 1000.;
        }
        if kept.left <= 0. {
            self.drop_picture(stage);
            return;
        }
        let rest = kept.left / kept.fade;
        self.opacity.set(rest * rest * (3. - 2. * rest));
        self.pass.draw(&mut stage.renderer, &mut stage.scene.store, self.material, None);
    }

    fn drop_picture(&mut self, stage: &mut Stage) {
        if let Some(Kept { picture, .. }) = self.kept.take() {
            self.source.set(None::<TextureKey>);
            stage.scene.store.remove_target(picture);
        }
    }
}
