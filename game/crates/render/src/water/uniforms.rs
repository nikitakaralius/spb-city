use crate::shared_uniforms::SharedUniforms;
use gpu::scene::{PixelFormat, Pixels, Store, Texture, TextureKey, Uniform, Uniforms};
use shared::math::{Mat4, Vec4};

/// Значения шейдера воды. Пока картинки не готовы, рябь ровная, а остальное пустое.
#[derive(Clone, Debug)]
pub struct WaterUniforms {
    pub ripples: Uniform,
    pub pixel_size: Uniform,
    /// карта берегов: середина, точек на метр, размер точки
    pub shore: Uniform,
    pub shore_place: Uniform,
    /// следы судов и круги, место так же
    pub wakes: Uniform,
    pub wake_place: Uniform,
    pub mirror: Uniform,
    pub blurred_mirror: Uniform,
    /// откуда снята каждая сторона круговой картинки и насколько она видна
    pub faces: Uniform,
    pub face_weights: Uniform,
    pub mirror_matrix: Uniform,
    all: Uniforms,
}

fn add_dot(store: &mut Store, color: [u8; 4]) -> Option<TextureKey> {
    Some(store.add_texture(Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(color.to_vec()))))
}

impl WaterUniforms {
    pub fn new(store: &mut Store, shared: &SharedUniforms) -> Self {
        shared.ripples.set(add_dot(store, [128, 128, 128, 0]));
        let empty = add_dot(store, [0; 4]);
        let unset = Vec4::new(0.0, 0.0, 0.0, 1.0);
        let [shore, wakes, mirror, blurred_mirror] = std::array::from_fn(|_| Uniform::new(empty));
        let [shore_place, wake_place, face_weights] = std::array::from_fn(|_| Uniform::new(unset));
        let (faces, mirror_matrix) = (Uniform::new(vec![unset; 4]), Uniform::new(Mat4::IDENTITY));
        let all = Uniforms::new()
            .with_shared("uRip", &shared.ripples)
            .with_shared("uPx", &shared.pixel_size)
            .with_shared("uShr", &shore)
            .with_shared("uShO", &shore_place)
            .with_shared("uWk", &wakes)
            .with_shared("uWkO", &wake_place)
            .with_shared("uRefl", &mirror)
            .with_shared("uReB", &blurred_mirror)
            .with_shared("uPn", &faces)
            .with_shared("uPw", &face_weights)
            .with_shared("uMVP", &mirror_matrix);
        let (ripples, pixel_size) = (shared.ripples.clone(), shared.pixel_size.clone());
        Self { ripples, pixel_size, shore, shore_place, wakes, wake_place, mirror, blurred_mirror, faces, face_weights, mirror_matrix, all }
    }

    pub fn all(&self) -> &Uniforms {
        &self.all
    }
}
