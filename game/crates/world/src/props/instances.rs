//! Копии предметов: где стоят и какого размера.

use std::f64::consts::PI;

use render::instances::DynamicInstances;
use render::scene::Scene;
use shared::geometry::PropMesh;
use shared::math::Vec3;

/// Места и размеры копий для видеокарты, по четыре числа на копию.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstanceLists {
    /// Место в сцене и поворот.
    pub places: Vec<f32>,
    /// Размеры и случайное число.
    pub params: Vec<f32>,
}

impl InstanceLists {
    pub fn push(&mut self, place: [f64; 4], params: [f64; 4]) {
        self.places.extend(place.map(|number| number as f32));
        self.params.extend(params.map(|number| number as f32));
    }

    pub fn len(&self) -> usize {
        self.places.len() / 4
    }

    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    pub fn clear(&mut self) {
        self.places.clear();
        self.params.clear();
    }
}

/// Предмет на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedProp {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    /// Случайное число, от него цвет.
    pub seed: f64,
    /// Растянуть по высоте, обычно 1.
    pub stretch: f64,
}

/// Копии одного предмета, которые расставляют по карте.
#[derive(Debug)]
pub struct PropInstances {
    pub instances: DynamicInstances,
    lists: InstanceLists,
}

impl PropInstances {
    /// Спрятаны, пока их не включат.
    pub fn new(scene: &mut Scene, prop: &PropMesh, capacity: usize) -> Self {
        let instances = DynamicInstances::of_prop(scene, prop, capacity);
        scene.meshes[instances.mesh].is_on = false;
        Self { instances, lists: InstanceLists::default() }
    }

    /// `origin`: точка карты, от которой считаются места копий.
    pub fn place(&mut self, scene: &mut Scene, origin: [f64; 2], props: &[PlacedProp]) {
        self.lists.clear();
        for prop in props {
            self.lists.push([prop.x - origin[0], prop.height, -(prop.y - origin[1]), PI - prop.yaw], [1.0, prop.stretch, 1.0, prop.seed]);
        }
        self.instances.places.write(0, &self.lists.places);
        self.instances.params.write(0, &self.lists.params);
        self.instances.set_count(scene, props.len());
        self.instances.origin.set(Vec3::new(origin[0], 0.0, -origin[1]));
    }

    pub fn show(&self, scene: &mut Scene, is_on: bool) {
        scene.meshes[self.instances.mesh].is_on = is_on;
    }
}
