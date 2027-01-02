use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, Uniforms};
use render::materials::{MaterialOptions, ShaderText};
use render::meshes::MeshKey;
use render::scene::Scene;

/// Две четвёрки чисел одного экземпляра, `iA` и `iB`: через них шейдеры движка получают место и вид.
pub type Instance = [[f64; 4]; 2];

fn write(places: &Buffer, looks: &Buffer, instances: &[Instance]) {
    let column = |i: usize| instances.iter().flat_map(|one| one[i]).map(|value| value as f32).collect::<Vec<f32>>();
    places.write(0, &column(0));
    looks.write(0, &column(1));
}

/// Одинаковые предметы, которые рисует одна сетка.
pub struct InstanceLayer {
    pub mesh: MeshKey,
    geometry: GeometryKey,
    places: Buffer,
    looks: Buffer,
    limit: usize,
}

impl InstanceLayer {
    /// `limit`: сколько экземпляров сразу.
    pub fn new(scene: &mut Scene, geometry: Geometry, limit: usize, shaders: (ShaderText, ShaderText), options: &MaterialOptions) -> Self {
        let [places, looks] = [(); 2].map(|()| Buffer::instances(vec![0f32; limit * 4], 4));
        let mut geometry = geometry.with("iA", Attribute::new(places.clone())).with("iB", Attribute::new(looks.clone()));
        geometry.instances = Some(0);
        let geometry = scene.store.add_geometry(geometry);
        let mesh = scene.add_mesh(geometry, shaders, &Uniforms::new(), options);
        Self { mesh, geometry, places, looks, limit }
    }

    pub fn show(&self, scene: &mut Scene, instances: &[Instance]) {
        let instances = &instances[..instances.len().min(self.limit)];
        write(&self.places, &self.looks, instances);
        scene.store[self.geometry].instances = Some(instances.len());
        scene.meshes[self.mesh].is_on = !instances.is_empty();
    }

    /// То же для неподвижных предметов радиуса `radius`: каждый проход рисует только те, что в нём видны.
    pub fn show_in_sight(&self, scene: &mut Scene, instances: Vec<Instance>, radius: f64) {
        self.show(scene, &instances);
        let (geometry, places, looks) = (self.geometry, self.places.clone(), self.looks.clone());
        scene.meshes[self.mesh].cut = Some(Box::new(move |look, store| {
            let seen: Vec<Instance> = instances.iter().copied().filter(|[[x, y, z, _], _]| look.is_in_sight(*x, *y, *z, radius)).collect();
            write(&places, &looks, &seen);
            store[geometry].instances = Some(seen.len());
            true
        }));
    }
}
