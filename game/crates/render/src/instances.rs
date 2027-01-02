use crate::materials::{MaterialOptions, ShaderText};
use crate::meshes::MeshKey;
use crate::scene::Scene;
use gpu::scene::{Attribute, Buffer, Geometry, Numbers, Uniform, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{INSTANCED_FRAG, INSTANCED_VERT};
use shared::geometry::PropMesh;
use shared::math::Vec3;

/// Копии одного предмета, которые переставляют каждый кадр.
#[derive(Debug)]
pub struct DynamicInstances {
    pub mesh: MeshKey,
    /// начало координат копий в сцене
    pub origin: Uniform,
    /// место и поворот, по четыре числа на копию
    pub places: Buffer,
    /// размер и блеск, по четыре числа на копию
    pub params: Buffer,
}

/// Сетка предмета для видеокарты.
pub fn prop_geometry(prop: &PropMesh) -> Geometry {
    fn floats<const SIZE: usize>(rows: &[[f64; SIZE]]) -> Attribute {
        Attribute::vertices(rows.as_flattened().iter().map(|&value| value as f32).collect::<Vec<_>>(), SIZE)
    }
    let indices: Numbers = if prop.positions.len() > usize::from(u16::MAX) {
        prop.indices.clone().into()
    } else {
        prop.indices.iter().map(|&index| index as u16).collect::<Vec<_>>().into()
    };
    Geometry::new()
        .with("position", floats(&prop.positions))
        .with("normal", floats(&prop.normals))
        .with("color", floats(&prop.colors))
        .with_index(indices)
}

impl DynamicInstances {
    /// fill: чем заполнены размеры, пока копий нет.
    pub fn new(
        scene: &mut Scene,
        prop: &PropMesh,
        capacity: usize,
        fill: f32,
        shaders: (ShaderText, ShaderText),
        uniforms: Uniforms,
        options: &MaterialOptions,
    ) -> Self {
        let places = Buffer::instances(vec![0f32; capacity * 4], 4);
        let params = Buffer::instances(vec![fill; capacity * 4], 4);
        let mut geometry = prop_geometry(prop).with("iA", Attribute::new(places.clone())).with("iB", Attribute::new(params.clone()));
        geometry.instances = Some(0);
        let geometry = scene.store.add_geometry(geometry);
        let origin = Uniform::new(Vec3::ZERO);
        let mesh = scene.add_mesh(geometry, shaders, &uniforms.with_shared("uO", &origin), options);
        Self { mesh, origin, places, params }
    }

    /// Обычные предметы: тень только в двух ближних каскадах.
    pub fn of_prop(scene: &mut Scene, prop: &PropMesh, capacity: usize) -> Self {
        let instances =
            Self::new(scene, prop, capacity, 1.0, (INSTANCED_VERT, INSTANCED_FRAG), Uniforms::new(), &MaterialOptions::default());
        scene.meshes[instances.mesh].last_shadow_cascade = Some(1);
        instances
    }

    pub fn set_count(&self, scene: &mut Scene, count: usize) {
        if let Some(geometry) = scene.store[scene.meshes[self.mesh].node].geometry() {
            scene.store[geometry].instances = Some(count);
        }
    }
}
