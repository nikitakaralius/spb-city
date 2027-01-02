use gpu::scene::{Material, MaterialKey, Store, TargetKey, Uniforms};

/// Чем части кадра делают материалы и рисуют на весь экран. В проверках подменяется, видеокарта не нужна.
pub trait Workshop {
    /// Материал города: к шейдерам добавляются общие тексты, к значениям общие значения. Обе стороны видны.
    /// `adjust` настраивает смешивание и глубину.
    fn create_material(
        &mut self,
        store: &mut Store,
        vertex: &str,
        fragment: &str,
        uniforms: Uniforms,
        adjust: &dyn Fn(&mut Material),
    ) -> MaterialKey;

    /// Шейдер собран, материалом уже можно рисовать.
    fn is_ready(&mut self, store: &Store, material: MaterialKey) -> bool;

    /// Рисует материалом на всю картинку; без материала заливает её прозрачным чёрным. layer: слой объёма.
    fn paint(&mut self, store: &mut Store, material: Option<MaterialKey>, target: TargetKey, layer: u32);

    /// Эти материалы понадобятся раньше прочих.
    fn hurry(&mut self, _materials: &[MaterialKey]) {}
}
