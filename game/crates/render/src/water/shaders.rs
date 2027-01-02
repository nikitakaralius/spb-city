use super::wave_shader;
use crate::materials::ShaderText;
use gpu::shaders::engine::page::water::shaders::{LAMP_GLINT_FRAG, WATER_FRAG, WATER_VERT};
use shared::shader_text::fill_slots;
use std::sync::LazyLock;

fn with_waves(source: &str) -> String {
    fill_slots(source, &[("waves", wave_shader())]).expect("место для волн в шейдере есть")
}

/// Вершины воды: сетка поднимается на те же волны, что и [`super::Sea`].
pub fn water_vertex() -> ShaderText {
    static TEXT: LazyLock<String> = LazyLock::new(|| with_waves(WATER_VERT));
    &TEXT
}

pub fn water_fragment() -> ShaderText {
    static TEXT: LazyLock<String> = LazyLock::new(|| with_waves(WATER_FRAG));
    &TEXT
}

/// Блик фонаря на воде.
pub fn lamp_glint_fragment() -> ShaderText {
    static TEXT: LazyLock<String> = LazyLock::new(|| with_waves(LAMP_GLINT_FRAG));
    &TEXT
}
