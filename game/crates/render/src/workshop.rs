use crate::materials::ShaderText;
use gpu::scene::{Material, MaterialKey, NodeKey, Store, TargetKey, Uniforms};

/// Чем части кадра делают материалы и рисуют на весь экран. В проверках подменяется, видеокарта не нужна.
pub trait Workshop {
    /// Материал города: к шейдерам добавляются общие тексты, к значениям общие значения. Обе стороны видны.
    /// `adjust` настраивает смешивание и глубину.
    fn create_material(
        &mut self,
        store: &mut Store,
        vertex: ShaderText,
        fragment: ShaderText,
        uniforms: Uniforms,
        adjust: &dyn Fn(&mut Material),
    ) -> MaterialKey;

    /// Шейдер собран, материалом уже можно рисовать.
    fn is_ready(&mut self, store: &mut Store, material: MaterialKey) -> bool;

    /// Рисует материалом на всю картинку; без материала заливает её прозрачным чёрным. layer: слой объёма.
    fn paint(&mut self, store: &mut Store, material: Option<MaterialKey>, target: TargetKey, layer: u32);

    /// Стирает картинку до прозрачного чёрного и рисует на ней сцену, если она есть.
    fn draw(&mut self, store: &mut Store, scene: Option<NodeKey>, target: TargetKey);

    /// Эти материалы понадобятся раньше прочих.
    fn hurry(&mut self, _materials: &[MaterialKey]) {}
}
