use super::Renderer;
use crate::scene::{DepthKind, NodeKey, Store, TargetKey, TargetOptions, View};
use shared::math::Color;

/// Прозрачная сглаженная картинка поверх игры. Рисует в том порядке, в каком сетки лежат в сцене.
///
/// Нарисованное остаётся на экране до следующего `render`.
#[derive(Debug)]
pub struct Overlay {
    target: TargetKey,
    trial: TargetKey,
}

impl Overlay {
    pub fn new(store: &mut Store, width: u32, height: u32) -> Self {
        let options = TargetOptions { is_smooth: true, depth: DepthKind::Buffer, ..TargetOptions::default() };
        Self { target: store.add_target(width, height, options), trial: store.add_target(2, 2, options) }
    }

    pub fn set_size(&self, store: &mut Store, width: u32, height: u32) {
        store.resize_target(self.target, width, height);
    }

    fn draw(renderer: &mut Renderer, store: &mut Store, to: TargetKey, scene: NodeKey, view: &View) {
        let (was_target, was_sorted) = (renderer.target(), renderer.sort_objects);
        let (color, alpha) = renderer.clear_color();
        renderer.sort_objects = false;
        renderer.set_target(store, Some(to), 0);
        renderer.set_clear_color(Color::new(0., 0., 0.), 0.);
        renderer.clear();
        renderer.render(store, scene, view);
        renderer.set_target(store, was_target, 0);
        renderer.set_clear_color(color, alpha);
        renderer.sort_objects = was_sorted;
    }

    pub fn render(&self, renderer: &mut Renderer, store: &mut Store, scene: NodeKey, view: &View) {
        Self::draw(renderer, store, self.target, scene, view);
        renderer.show_over(store, self.target);
    }

    /// Собирает шейдеры сцены, ничего не показывая. true: всё готово.
    pub fn prepare(&self, renderer: &mut Renderer, store: &mut Store, scene: NodeKey, view: &View) -> bool {
        Self::draw(renderer, store, self.trial, scene, view);
        !renderer.is_busy()
    }
}
