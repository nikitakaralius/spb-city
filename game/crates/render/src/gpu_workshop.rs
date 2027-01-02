use crate::materials::{MaterialOptions, Materials, ShaderText};
use crate::screen_pass::ScreenPass;
use crate::workshop::Workshop;
use gpu::draw::Renderer;
use gpu::scene::{Material, MaterialKey, NodeKey, Store, TargetKey, Uniforms, View};
use shared::math::Color;
use slotmap::SecondaryMap;

/// Что мастерская помнит от кадра к кадру: про какие материалы её уже спросили.
#[derive(Debug, Default)]
pub struct WorkshopMemory {
    frame: u32,
    asked: SecondaryMap<MaterialKey, u32>,
}

/// Мастерская на настоящей видеокарте. Живёт, пока части кадра рисуют свои картинки.
pub struct GpuWorkshop<'a> {
    pub renderer: &'a mut Renderer,
    pub materials: &'a mut Materials,
    pub screen: &'a ScreenPass,
    pub memory: &'a mut WorkshopMemory,
}

impl WorkshopMemory {
    pub fn next_frame(&mut self) {
        self.frame += 1;
    }
}

impl GpuWorkshop<'_> {
    fn clear(&mut self, store: &mut Store, target: TargetKey, layer: u32) {
        let (color, alpha) = self.renderer.clear_color();
        self.renderer.set_target(store, Some(target), layer);
        self.renderer.set_clear_color(Color::BLACK, 0.);
        self.renderer.clear();
        self.renderer.set_clear_color(color, alpha);
    }
}

impl Workshop for GpuWorkshop<'_> {
    fn create_material(
        &mut self,
        store: &mut Store,
        vertex: ShaderText,
        fragment: ShaderText,
        uniforms: Uniforms,
        adjust: &dyn Fn(&mut Material),
    ) -> MaterialKey {
        let material = self.materials.create(store, vertex, fragment, &uniforms, &MaterialOptions::default());
        adjust(&mut store[material]);
        material
    }

    /// Первый вопрос разбирает шейдер, и только со следующего кадра им рисуют: так в одном кадре не копится вся сборка.
    fn is_ready(&mut self, store: &mut Store, material: MaterialKey) -> bool {
        if let Some(&asked) = self.memory.asked.get(material) {
            return asked != self.memory.frame;
        }
        self.screen.warm(self.renderer, store, material);
        self.memory.asked.insert(material, self.memory.frame);
        false
    }

    fn paint(&mut self, store: &mut Store, material: Option<MaterialKey>, target: TargetKey, layer: u32) {
        match material {
            Some(material) => self.screen.draw_layer(self.renderer, store, material, target, layer),
            None => self.clear(store, target, layer),
        }
    }

    fn draw(&mut self, store: &mut Store, scene: Option<NodeKey>, target: TargetKey) {
        self.clear(store, target, 0);
        if let Some(scene) = scene {
            self.renderer.render(store, scene, &View::default());
        }
    }
}
