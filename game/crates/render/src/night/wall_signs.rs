use super::light_mesh::{add_hidden, buffer_of, repeated};
use crate::materials::MaterialOptions;
use crate::scene::Scene;
use gpu::scene::{Attribute, Blend, Blending, GeometryKey, Node, NodeKey, Store, Uniforms};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::{WALL_SIGN_FRAG, WALL_SIGN_VERT};
use gpu::{BlendFactor, BlendOperation};
use shared::city::hash01;

const SIGNS: usize = 800;

/// Неоновые значки на стенах и лампы под козырьками.
#[derive(Debug)]
pub(super) struct WallSigns {
    node: NodeKey,
    geometry: GeometryKey,
}

/// Место с нормалью и вид: высота, случайное число, знак.
fn rows(signs: &[[f32; 7]]) -> (Vec<[f32; 4]>, Vec<[f32; 3]>) {
    let describe = |sign: &[f32; 7]| {
        let [x, y, normal_x, normal_y, height, along, kind] = sign.map(f64::from);
        let lift = match kind {
            ..0. => 0.,
            ..2. => 0.45,
            _ => 0.35,
        };
        let place = [x - normal_y * along, y + normal_x * along, normal_x, normal_y].map(|number| number as f32);
        (place, [height + lift, hash01(x * 9., y * 7.), kind].map(|number| number as f32))
    };
    signs.iter().filter(|sign| sign[6] >= -2.5).take(SIGNS).map(describe).unzip()
}

impl WallSigns {
    pub fn new(scene: &mut Scene) -> Self {
        let mut signs = repeated(&[-1., -1., 1., -1., 1., 1., -1., 1.], 2, vec![0, 1, 2, 0, 2, 3])
            .with("iA", Attribute::instances(vec![0f32; SIGNS * 4], 4))
            .with("iB", Attribute::instances(vec![0f32; SIGNS * 3], 3));
        signs.instances = Some(0);
        let geometry = scene.store.add_geometry(signs);
        let (source, target) = (BlendFactor::One, BlendFactor::OneMinusSrcAlpha);
        let blending = Blending::Custom(Blend { source, target, operation: BlendOperation::Add, alpha: None });
        let options = MaterialOptions { blending, is_transparent: true, ..MaterialOptions::default() };
        let material = scene.create_material((WALL_SIGN_VERT, WALL_SIGN_FRAG), &Uniforms::new(), &options);
        Self { node: add_hidden(scene, Node::mesh(geometry, material), 2.), geometry }
    }

    pub fn set(&self, store: &mut Store, signs: &[[f32; 7]]) {
        let (places, looks) = rows(signs);
        buffer_of(store, self.geometry, "iA").write(0, &places.concat());
        buffer_of(store, self.geometry, "iB").write(0, &looks.concat());
        store[self.geometry].instances = Some(places.len());
        store[self.node].is_visible = !places.is_empty();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_sign_and_awning_lamp_keep_signs_and_drop_hidden() {
        // Arrange
        let signs = [[10., 20., 0., 1., 3., 2., 7.], [0., 0., 1., 0., 3., 2., -3.], [0., 0., 1., 0., 3., 2., -1.]];

        // Act
        let (places, looks) = rows(&signs);

        // Assert
        assert_eq!(places, [[8., 20., 0., 1.], [0., 2., 1., 0.]]);
        assert_eq!(looks, [[3.35, hash01(90., 140.) as f32, 7.], [3., hash01(0., 0.) as f32, -1.]]);
    }
}
