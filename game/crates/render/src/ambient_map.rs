//! Карта сверху: высоты города и освещённость земли, от них берётся отражённый свет.

use crate::screen_pass::ScreenPass;
use gpu::draw::Renderer;
use gpu::scene::{DepthKind, Material, MaterialKey, PixelFormat, Sampling, Store, TargetKey, TargetOptions, TextureKey, Uniforms, View};
use gpu::shaders::engine::page::render::shaders::{LIT_GROUND_BLUR_FRAG, LIT_GROUND_FRAG, TOP_DOWN_QUAD_VERT};
use shared::js;
use shared::math::{Color, Mat4, Vec2, Vec3, Vec4};

/// Сторона карты в метрах.
const WORLD: f64 = 2048.;
const LONG_AGO: i64 = -1_000_000_000;

/// Что делать с картой в этом кадре.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Work {
    Nothing,
    /// высоты прежние, свет посчитать заново
    Light,
    /// город снять сверху заново; has_moved: с другого места
    Heights {
        has_moved: bool,
    },
}

/// Что осталось сделать с картой.
#[derive(Clone, Copy, Debug)]
pub enum AmbientWork {
    Nothing,
    /// только посчитать свет
    Light,
    /// снять город этой камерой, потом посчитать свет
    City(Box<View>),
}

#[derive(Debug)]
struct Schedule {
    last_frame: i64,
    center: Vec2,
    last_city: f64,
    /// шаг, по которому двигается карта: две её точки
    snap: f64,
}

impl Schedule {
    fn new(size: u32) -> Self {
        Self { last_frame: LONG_AGO, center: Vec2::new(1e9, 0.), last_city: 0., snap: WORLD / f64::from(size) * 2. }
    }

    fn plan(&mut self, frame: u32, place: Vec2, city: f64) -> Work {
        let frame = i64::from(frame);
        let moved = js::max((place.x - self.center.x).abs(), (place.y - self.center.y).abs());
        let elapsed = frame - self.last_frame;
        if frame < self.last_frame {
            self.last_frame = LONG_AGO;
        }
        let is_stale = moved > 260. || (self.last_city != city && elapsed > 25);
        if !is_stale && elapsed < 50 {
            return Work::Nothing;
        }
        self.last_frame = frame;
        if !is_stale {
            return Work::Light;
        }
        self.last_city = city;
        let has_moved = moved > 1.;
        if has_moved {
            self.center = (place * (1. / self.snap)).map(js::round) * self.snap;
        }
        Work::Heights { has_moved }
    }

    /// Камера над центром карты смотрит вниз.
    fn view(&self) -> View {
        let eye = Vec3::new(self.center.x, 420., -self.center.y);
        let turn = Mat4::look_at(eye, Vec3::new(eye.x, 0., eye.z), Vec3::new(0., 0., -1.));
        let half = WORLD / 2.;
        View::orthographic([-half, half, half, -half], 1., 430., turn.with_position(eye))
    }
}

/// Сама карта. Готовую освещённость шейдеры читают как `uCt`, её место как `uCtO`.
#[derive(Debug)]
pub struct AmbientMap {
    schedule: Schedule,
    heights: TargetKey,
    raw: TargetKey,
    blurred: TargetKey,
    light: MaterialKey,
    blur: MaterialKey,
}

impl AmbientMap {
    /// is_lite: на телефоне карта вдвое грубее.
    pub fn new(store: &mut Store, shared: &Uniforms, is_lite: bool) -> Self {
        let size = if is_lite { 256 } else { 512 };
        let flat = TargetOptions::default();
        let depth = DepthKind::Texture(PixelFormat::Depth24);
        let heights = store.add_target(size, size, TargetOptions { format: PixelFormat::R8, depth, ..flat });
        let raw = store.add_target(size, size, TargetOptions { has_mips: true, sampling: Sampling::SMOOTH, ..flat });
        let blurred = store.add_target(size, size, flat);
        let mut uniforms = Uniforms::new().with("tH", store[heights].depth);
        for name in ["uS2", "uM2", "uCtO"] {
            uniforms.insert(name, shared.get(name).expect("тени и место карты есть среди общих значений").clone());
        }
        let light = Material::new(TOP_DOWN_QUAD_VERT, LIT_GROUND_FRAG).with_uniforms(uniforms).flat();
        let dot = Vec2::splat(1. / WORLD);
        let uniforms = Uniforms::new().with("tA", store[raw].color).with("uD", dot);
        let blur = Material::new(TOP_DOWN_QUAD_VERT, LIT_GROUND_BLUR_FRAG).with_uniforms(uniforms).flat();
        shared.set("uCt", store[blurred].color);
        Self { schedule: Schedule::new(size), heights, raw, blurred, light: store.add_material(light), blur: store.add_material(blur) }
    }

    pub fn texture(&self, store: &Store) -> TextureKey {
        store[self.blurred].color
    }

    /// Решает, что обновить в этом кадре. `place`: где игрок, `city`: число, которое меняется вместе с плитками вокруг.
    /// Ответ `City`: картинка высот уже выбрана и очищена, город надо нарисовать в неё одной глубиной, как дальнюю тень.
    pub fn begin(
        &mut self,
        renderer: &mut Renderer,
        store: &mut Store,
        shared: &Uniforms,
        frame: u32,
        place: Vec2,
        city: f64,
    ) -> AmbientWork {
        let corner = |schedule: &Schedule, is_kept: bool| {
            let Vec2 { x, y } = schedule.center;
            Vec4::new(x - WORLD / 2., -y - WORLD / 2., WORLD, f64::from(u8::from(is_kept)))
        };
        match self.schedule.plan(frame, place, city) {
            Work::Nothing => AmbientWork::Nothing,
            Work::Light => {
                shared.set("uCtO", Vec4 { w: 1., ..shared.get("uCtO").map_or(corner(&self.schedule, true), |at| at.vec4()) });
                AmbientWork::Light
            }
            Work::Heights { has_moved } => {
                let view = self.schedule.view();
                shared.set("uVP", view.to_screen());
                shared.set("uCtO", corner(&self.schedule, !has_moved));
                renderer.set_target(store, Some(self.heights), 0);
                renderer.set_clear_color(Color::WHITE, 1.);
                renderer.clear();
                AmbientWork::City(Box::new(view))
            }
        }
    }

    /// Считает свет по картинке высот.
    pub fn finish(&self, renderer: &mut Renderer, store: &mut Store, screen: &ScreenPass) {
        screen.draw(renderer, store, self.light, Some(self.raw));
        screen.draw(renderer, store, self.blur, Some(self.blurred));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_far_step_moves_center_by_two_dots() {
        // Arrange
        let mut schedule = Schedule::new(512);

        // Act
        let first = schedule.plan(5, Vec2::new(1003., -498.), 7.);
        let center = schedule.center;
        let calm = schedule.plan(6, Vec2::new(1003., -400.), 7.);

        // Assert
        assert_eq!((first, center, calm), (Work::Heights { has_moved: true }, Vec2::new(1000., -496.), Work::Nothing));
    }

    #[test]
    fn plan_new_tiles_redraws_from_same_place() {
        // Arrange
        let mut schedule = Schedule::new(512);
        schedule.plan(0, Vec2::new(0., 0.), 1.);

        // Act
        let works = [20, 26, 70, 76].map(|frame| schedule.plan(frame, Vec2::new(0.5, 0.), 2.));

        // Assert
        assert_eq!(works, [Work::Nothing, Work::Heights { has_moved: false }, Work::Nothing, Work::Light]);
    }

    #[test]
    fn view_looks_down_with_north_up() {
        // Arrange
        let schedule = Schedule { center: Vec2::new(100., 200.), ..Schedule::new(512) };

        // Act
        let [north, east] =
            [Vec3::new(100., 0., -1224.), Vec3::new(1124., 0., -200.)].map(|place| schedule.view().to_screen().transform_point(place));

        // Assert
        assert_eq!([north.x, north.y, east.x, east.y], [0., 1., 1., 0.]);
    }
}
