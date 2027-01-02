//! Тонкий слой: кузова, салоны, стёкла и люди в сцене видеокарты.

use std::collections::HashMap;

use gpu::scene::{Attribute, Geometry, GeometryKey, Uniform, Uniforms};
use gpu::shaders::engine::page::driving::shaders::{PHYSICAL_VEHICLE_FRAG, PHYSICAL_VEHICLE_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::driving::vehicles::vehicles;
use shared::math::Vec4;

use super::body::{BodyMesh, UnexpectedLayout, classic_body, read_vehicle};
use super::interior::{has_own_interior, interior};
use super::rider::seated_player;
use super::{BodyPose, ShownCars};

/// С запасом на крен и длинный кузов.
const REACH: f64 = 4.0;

fn geometry(body: &BodyMesh, indices: Vec<u32>) -> Geometry {
    let column = |rows: &[f32], size: usize| Attribute::vertices(rows.to_vec(), size);
    Geometry::new()
        .with("position", column(body.positions.as_flattened(), 3))
        .with("normal", column(body.normals.as_flattened(), 3))
        .with("color", column(body.colors.as_flattened(), 4))
        .with("aHub", column(body.hubs.as_flattened(), 3))
        .with_index(indices)
}

/// Одна машина или один человек: сетки с общими числами.
pub(super) struct Layer {
    pub meshes: Vec<MeshKey>,
    pub place: Uniform,
    pub chassis: Uniform,
    pub wheels: Uniform,
    pub lights: Uniform,
    pub seat: Uniform,
}

impl Layer {
    /// Третья сетка это стёкла.
    fn new(scene: &mut Scene, shapes: &[GeometryKey]) -> Self {
        let [place, chassis, wheels, lights, seat] = std::array::from_fn(|_| Uniform::new(Vec4::default()));
        let uniforms = Uniforms::new()
            .with_shared("uVehicle", &place)
            .with_shared("uChassis", &chassis)
            .with_shared("uWheels", &wheels)
            .with_shared("uLights", &lights)
            .with_shared("uSeat", &seat);
        let glass = MaterialOptions {
            is_transparent: true,
            depth_write: false,
            casts_shadow: false,
            render_order: 6.0,
            ..MaterialOptions::default()
        };
        let add = |(part, &shape): (usize, &GeometryKey)| {
            let options = if part == 2 { glass.clone() } else { MaterialOptions::default() };
            let mesh = scene.add_mesh(shape, (PHYSICAL_VEHICLE_VERT, PHYSICAL_VEHICLE_FRAG), &uniforms, &options);
            let place = place.clone();
            scene.meshes[mesh].cut = Some(Box::new(move |look, _| {
                let Vec4 { x, y, z, .. } = place.vec4();
                look.is_in_sight(x, y + 1.0, z, REACH)
            }));
            mesh
        };
        let meshes = shapes.iter().enumerate().map(add).collect();
        Self { meshes, place, chassis, wheels, lights, seat }
    }

    fn pose(&self, pose: &BodyPose, seat: [f64; 4]) {
        let put = |uniform: &Uniform, [x, y, z, w]: [f64; 4]| uniform.set(Vec4::new(x, y, z, w));
        put(&self.place, pose.place);
        put(&self.chassis, pose.chassis);
        put(&self.wheels, pose.wheels);
        put(&self.lights, pose.lights);
        put(&self.seat, seat);
    }
}

/// Сетки одного вида и сколько их занято в этом кадре.
struct Stock {
    shapes: Vec<GeometryKey>,
    layers: Vec<Layer>,
    used: usize,
}

impl Stock {
    fn new(shapes: Vec<GeometryKey>) -> Self {
        Self { shapes, layers: vec![], used: 0 }
    }

    fn take(&mut self, scene: &mut Scene) -> &Layer {
        if self.layers.len() == self.used {
            self.layers.push(Layer::new(scene, &self.shapes));
        }
        self.used += 1;
        &self.layers[self.used - 1]
    }

    fn release(&mut self, scene: &mut Scene) {
        for mesh in self.layers[..self.used].iter().flat_map(|layer| &layer.meshes) {
            scene.meshes[*mesh].is_on = false;
        }
        self.used = 0;
    }
}

/// Сетки машин гаража и людей в них. Заводятся, когда впервые понадобились.
pub struct CloseCarMeshes {
    /// Кузова по номеру в гараже.
    bodies: Vec<BodyMesh>,
    cars: HashMap<usize, Stock>,
    riders: HashMap<(usize, bool), Stock>,
}

impl CloseCarMeshes {
    /// `read` отдаёт файл из `client/models` по имени машины.
    ///
    /// # Errors
    /// Точки в файле лежат не так, как их кладёт подготовка моделей.
    pub fn new(mut read: impl FnMut(&str) -> Vec<u8>) -> Result<Self, UnexpectedLayout> {
        let body = |profile: &_| match profile {
            profile @ shared::driving::vehicles::VehicleProfile { is_stock: true, .. } => Ok(classic_body(profile)),
            profile => read_vehicle(profile, &read(profile.id)),
        };
        Ok(Self { bodies: vehicles().iter().map(body).collect::<Result<_, _>>()?, cars: HashMap::new(), riders: HashMap::new() })
    }

    #[cfg(test)]
    pub(super) fn layers(&self) -> impl Iterator<Item = &Layer> {
        self.cars.values().chain(self.riders.values()).flat_map(|stock| &stock.layers)
    }

    pub fn show(&mut self, scene: &mut Scene, shown: &ShownCars) {
        self.cars.values_mut().chain(self.riders.values_mut()).for_each(|stock| stock.release(scene));
        for car in &shown.cars {
            let stock = self.cars.entry(car.model).or_insert_with(|| {
                let body = &self.bodies[car.model];
                let [solid, glass] = body.separate_panes();
                let cabin = interior(car.model);
                let cabin_indices = cabin.indices.clone();
                let shapes = [geometry(body, solid), geometry(&cabin, cabin_indices), geometry(body, glass)];
                Stock::new(shapes.map(|shape| scene.store.add_geometry(shape)).to_vec())
            });
            let layer = stock.take(scene);
            layer.pose(&car.pose, [0.0; 4]);
            for (part, &mesh) in layer.meshes.iter().enumerate() {
                scene.meshes[mesh].is_on = if part == 1 { !has_own_interior(car.model) } else { car.has_shell };
            }
            scene.meshes[layer.meshes[2]].sort_rank = 618_000_000.0 - shared::js::round(1000.0 * car.distance);
        }
        for rider in &shown.riders {
            let stock = self.riders.entry((rider.look, rider.is_driver)).or_insert_with(|| {
                let body = seated_player(rider.look, rider.is_driver);
                let shape = geometry(&body, body.indices.clone());
                Stock::new(vec![scene.store.add_geometry(shape)])
            });
            let layer = stock.take(scene);
            layer.pose(&BodyPose { lights: [0.0; 4], ..rider.pose }, rider.seat);
            scene.meshes[layer.meshes[0]].is_on = true;
        }
    }
}
