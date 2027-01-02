//! Свет ночью: огни всего города точками, карты света вокруг игрока, лучи, вывески, отражения в воде.

mod city_lights;
mod glints;
mod lamp_maps;
mod lamp_points;
mod light_mesh;
mod near_lamps;
mod searchlights;
mod tower_lights;
mod wall_signs;

pub use city_lights::{CityLights, CityLightsBuilder};
pub use lamp_maps::StreetLight;
pub use lamp_points::{Glow, LAMP_MAP_REACH, LampBridge, LampPoints, LampSources, LampTile, NEAR_LAMPS, WET_LAMPS, wet_lamps};
pub use tower_lights::{LeafEdges, TowerLandmarks, TowerLights};

use crate::scene::Scene;
use glints::WaterGlints;
use gpu::draw::Renderer;
use gpu::scene::{Attribute, Geometry, GeometryKey, NodeKey, Store, Uniform, Uniforms};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::{
    FAR_CAR_LIGHTS_VERT, LIGHT_DOT_FRAG, STREET_LAMP_VERT, TOWER_LIGHT_VERT,
};
use lamp_maps::CityLightMap;
pub(crate) use light_mesh::glowing;
use light_mesh::{LightScene, once};
use near_lamps::NearLamps;
use searchlights::Searchlights;
use shared::city::City;
use shared::math::{Mat4, Vec2, Vec4};
use wall_signs::WallSigns;

/// Откуда смотрит игрок и насколько темно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NightView {
    pub place: Vec2,
    /// высота глаз
    pub height: f64,
    pub night: f64,
    /// ступень «Огни города» из меню
    pub lights: u8,
    /// «Люди и машины» из меню
    pub crowd: f64,
    /// телефон не успевает: отражений в воде меньше
    pub is_weak: bool,
}

/// Ждёт, пока расставятся огни города.
#[derive(Clone, Debug)]
struct Waiting {
    lamps: Vec<f32>,
    place: Vec2,
    reach: f64,
}

/// Огни, которые появляются, когда весь город расставлен.
#[derive(Debug)]
struct Placed {
    cars: NodeKey,
    glints: WaterGlints,
    near: NearLamps,
}

#[derive(Debug)]
struct Towers {
    lights: TowerLights,
    geometry: GeometryKey,
}

/// Все ночные огни.
#[derive(Debug)]
pub struct NightLights {
    lights: LightScene,
    builder: CityLightsBuilder,
    placed: Option<Placed>,
    waiting: Option<Waiting>,
    near_range: Uniform,
    car_density: Uniform,
    map: CityLightMap,
    signs: WallSigns,
    beams: Searchlights,
    towers: Option<Towers>,
}

impl NightLights {
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            lights: LightScene::default(),
            builder: CityLightsBuilder::default(),
            placed: None,
            waiting: None,
            near_range: Uniform::new(Vec4::new(0., 0., 0., 1.)),
            car_density: Uniform::new(1),
            map: CityLightMap::new(&mut scene.store, scene.shared.all()),
            signs: WallSigns::new(scene),
            beams: Searchlights::new(scene),
            towers: None,
        }
    }

    /// Расставлены ли уже огни всего города.
    pub fn is_placed(&self) -> bool {
        self.placed.is_some()
    }

    /// Расставляет огни города, пока `has_time` разрешает.
    pub fn build(&mut self, scene: &mut Scene, city: &City, is_near_water: &dyn Fn(f64, f64) -> bool, mut has_time: impl FnMut() -> bool) {
        while self.placed.is_none() && has_time() {
            if let Some(city_lights) = self.builder.step(city, is_near_water) {
                self.place(scene, city_lights);
            }
        }
    }

    fn place(&mut self, scene: &mut Scene, city: CityLights) {
        let glints = glints::GlintSources::new(&city);
        let lamps = Geometry::new()
            .with("aP", once(Attribute::vertices(city.lamp_places, 2)))
            .with("aL", once(Attribute::vertices(city.lamp_looks, 4)).normalized());
        let lamps = scene.store.add_geometry(lamps);
        let range = Uniforms::new().with_shared("uNr", &self.near_range);
        let material = scene.create_material((STREET_LAMP_VERT, LIGHT_DOT_FRAG), &range, &glowing());
        self.lights.add_points(scene, lamps, material, 3.);
        let glints = WaterGlints::new(scene, &mut self.lights, glints);
        let cars = Geometry::new()
            .with("aA", once(Attribute::vertices(city.car_paths, 4)))
            .with("aB", once(Attribute::vertices(city.car_looks, 4)));
        let cars = scene.store.add_geometry(cars);
        let density = Uniforms::new().with_shared("uCd", &self.car_density);
        let material = scene.create_material((FAR_CAR_LIGHTS_VERT, LIGHT_DOT_FRAG), &density, &glowing());
        let cars = self.lights.add_points(scene, cars, material, 3.);
        let mut near = NearLamps::new(scene, &mut self.lights);
        self.map.fill(&mut scene.store, lamps);
        if let Some(Waiting { lamps, place, reach }) = self.waiting.take() {
            near.place(&mut scene.store, &self.near_range, &lamps, place, reach);
        }
        self.placed = Some(Placed { cars, glints, near });
    }

    /// Ближние фонари: по пять чисел из [`LampPoints::lamps`]. Дальше reach метров светят уже точки всего города.
    pub fn set_near(&mut self, store: &mut Store, lamps: &[f32], place: Vec2, reach: f64) {
        match &mut self.placed {
            Some(placed) => placed.near.place(store, &self.near_range, lamps, place, reach),
            None => self.waiting = Some(Waiting { lamps: lamps.to_vec(), place, reach }),
        }
    }

    /// Вывески и лампы под козырьками из [`LampPoints::signs`].
    pub fn set_signs(&self, store: &mut Store, signs: &[[f32; 7]]) {
        self.signs.set(store, signs);
    }

    /// Огни башен и мостов. Их добавляют один раз, `leaves`: как сейчас стоят крылья моста.
    pub fn add_towers(&mut self, scene: &mut Scene, landmarks: &TowerLandmarks, leaves: &[Mat4]) {
        let lights = TowerLights::new(landmarks);
        let geometry = Geometry::new()
            .with("aP", Attribute::vertices(lights.places.clone(), 3))
            .with("aL", Attribute::vertices(lights.looks.clone(), 4).normalized());
        let geometry = scene.store.add_geometry(geometry);
        let material = scene.create_material((TOWER_LIGHT_VERT, LIGHT_DOT_FRAG), &Uniforms::new(), &glowing());
        self.lights.add_points(scene, geometry, material, 3.);
        self.towers = Some(Towers { lights, geometry });
        self.move_leaves(&scene.store, leaves);
    }

    pub fn has_towers(&self) -> bool {
        self.towers.is_some()
    }

    /// Двигает огни за крыльями моста.
    pub fn move_leaves(&self, store: &Store, leaves: &[Mat4]) {
        if let Some(Towers { lights, geometry }) = &self.towers {
            let places = store[*geometry].get("aP").expect("места огней есть всегда");
            places.buffer.write(lights.first_leaf_light() * 3, &lights.leaf_places(leaves));
        }
    }

    /// Лучи прожекторов: is_active: на Неве праздник.
    pub fn step_beams(&mut self, store: &mut Store, is_active: bool, dt: f64, eye: Vec2, night: f64) {
        self.beams.step(store, is_active, dt, eye, night);
    }

    /// Один кадр: что видно и карта света города. До того как огни расставлены, ничего не делает.
    pub fn step(&mut self, renderer: &mut Renderer, store: &mut Store, view: &NightView) {
        let Some(placed) = &mut self.placed else { return };
        let is_night = view.night > 0.05;
        self.lights.show(store, is_night);
        if !is_night {
            return;
        }
        placed.glints.step(store, view.place, view.is_weak);
        store[placed.cars].is_visible = view.lights > 0 || view.height > 25.;
        store[placed.near.beams()].is_visible = view.lights > 0 && view.height < 40.;
        self.car_density.set(if view.lights > 0 { 1. } else { 0.6 } * view.crowd);
        self.map.step(renderer, store, view.place);
    }
}
