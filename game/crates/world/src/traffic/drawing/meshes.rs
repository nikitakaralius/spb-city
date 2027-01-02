//! Тонкий слой: копии машин уходят в сцену видеокарты.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::LazyLock;

use gpu::BlendFactor;
use gpu::BlendOperation;
use gpu::scene::{Attribute, Blend, Blending, Buffer, Geometry, GeometryKey, Node, NodeKey, Uniform, Uniforms};
use gpu::shaders::engine::page::shaders::lite::LITE_VEHICLE_FRAG;
use gpu::shaders::engine::page::traffic::shaders::{CAR_FRAG, CAR_LIGHTS_FRAG, CAR_LIGHTS_VERT, CAR_VERT};
use render::instances::prop_geometry;
use render::materials::{LITE_DEFINE, MaterialOptions, ShaderText};
use render::meshes::MeshKey;
use render::pass::PassKind;
use render::scene::Scene;
use render::settings::Setting;
use shared::geometry::PropMesh;
use shared::math::Vec3;
use shared::shader_text::{Define, with_defines};

use super::lamps::LAMP_CAPACITY;
use super::pools::{COPY_SIZE, PoolModel};
use super::{VehicleDrawing, VehicleView};
use crate::traffic::models::{Detail, VehicleKind, build_far_car};

fn copies_buffer(capacity: usize) -> Buffer {
    Buffer::instances(vec![0f32; capacity * COPY_SIZE], COPY_SIZE)
}

/// Три четвёрки чисел на копию из общего буфера.
fn with_copies(geometry: Geometry, copies: &Buffer) -> Geometry {
    ["iA", "iB", "iC"]
        .into_iter()
        .enumerate()
        .fold(geometry, |geometry, (slot, name)| geometry.with(name, Attribute::part(copies, slot * 4, 4)))
}

/// Знаки номеров сеткой три на пять, по биту на клетку: цифры и буквы, что бывают на номерах.
const PLATE_GLYPHS: [u16; 22] = [
    0b111101101101111,
    0b010110010010111,
    0b111001111100111,
    0b111001111001111,
    0b101101111001001,
    0b111100111001111,
    0b111100111101111,
    0b111001001001001,
    0b111101111101111,
    0b111101111001111,
    0b010101111101101,
    0b110101110101110,
    0b111100111100111,
    0b101101110101101,
    0b101111111101101,
    0b101101111101101,
    0b111101101101111,
    0b111101111100100,
    0b111100100100111,
    0b111010010010010,
    0b101101111001111,
    0b101101010101101,
];

/// Кузов машины со знаками номера внутри.
pub fn car_fragment() -> ShaderText {
    static TEXT: LazyLock<String> = LazyLock::new(|| {
        let glyphs = PLATE_GLYPHS.map(|glyph| glyph.to_string()).join(",");
        with_defines(CAR_FRAG, &[("PLATE_GLYPHS", Define::Text(&glyphs))])
    });
    &TEXT
}

/// Копии одной модели в сцене: машины, двери трамвая.
pub struct VehicleCopies {
    pub mesh: MeshKey,
    geometry: GeometryKey,
    copies: Buffer,
    origin: Uniform,
}

impl VehicleCopies {
    pub fn new(scene: &mut Scene, prop: &PropMesh, capacity: usize) -> Self {
        let copies = copies_buffer(capacity);
        let mut geometry = with_copies(prop_geometry(prop), &copies);
        geometry.instances = Some(0);
        let geometry = scene.store.add_geometry(geometry);
        let origin = Uniform::new(Vec3::ZERO);
        let uniforms = Uniforms::new().with_shared("uO", &origin);
        scene.materials.add_lite(car_fragment(), LITE_VEHICLE_FRAG);
        let mesh = scene.add_mesh(geometry, (CAR_VERT, car_fragment()), &uniforms, &MaterialOptions::with_defines(LITE_DEFINE));
        scene.meshes[mesh].last_shadow_cascade = Some(1);
        Self { mesh, geometry, copies, origin }
    }

    /// Что сейчас лежит в сцене.
    #[cfg(test)]
    pub(super) fn numbers(&self, scene: &Scene) -> Vec<f32> {
        let count = scene.store[self.geometry].instances.unwrap_or(0);
        self.copies.edit(|numbers: &mut [f32]| numbers[..count * COPY_SIZE].to_vec())
    }

    /// Показывает копии, по [`COPY_SIZE`] чисел; отправляет только начиная с номера `from`.
    pub fn show(&self, scene: &mut Scene, [x, y]: [f64; 2], numbers: &[f32], from: usize) {
        let count = numbers.len() / COPY_SIZE;
        scene.store[self.geometry].instances = Some(count);
        scene.meshes[self.mesh].is_on = count > 0;
        self.origin.set(Vec3::new(x, 0.0, -y));
        if count > from {
            self.copies.write(from * COPY_SIZE, &numbers[from * COPY_SIZE..]);
        }
    }
}

/// Все огни машин: восемнадцать прямоугольников на машину.
fn lamp_geometry(copies: &Buffer) -> Geometry {
    const QUADS: u16 = 18;
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let positions: Vec<f32> = (0..QUADS).flat_map(|quad| corners.into_iter().flat_map(move |[x, y]| [x, y, f32::from(quad)])).collect();
    let indices: Vec<u16> = (0..QUADS).flat_map(|quad| [0, 1, 2, 0, 2, 3].map(|corner| quad * 4 + corner)).collect();
    with_copies(Geometry::new().with("position", Attribute::vertices(positions, 3)).with_index(indices), copies)
}

/// Сетки машин в сцене.
pub struct VehicleMeshes {
    pub(super) pools: Vec<VehicleCopies>,
    pub(super) lamps: NodeKey,
    lamp_geometry: GeometryKey,
    lamp_copies: Buffer,
    lamp_origin: Uniform,
    /// Яркость огней из настроек.
    pub(super) lamp_strength: Uniform,
    skips_far_shadows: Rc<Cell<bool>>,
}

impl VehicleMeshes {
    pub fn new(scene: &mut Scene, drawing: &VehicleDrawing) -> Self {
        let skips_far_shadows = Rc::new(Cell::new(false));
        let add = |pool: &super::Pool| {
            let prop = match pool.model {
                PoolModel::Near(kind) => kind.build(Detail::Medium),
                PoolModel::Far(kind) | PoolModel::Hero(kind) => kind.build(Detail::Low),
                PoolModel::Box => build_far_car(),
            };
            let copies = VehicleCopies::new(scene, &prop, pool.capacity());
            if matches!(pool.model, PoolModel::Far(_)) {
                let skips = Rc::clone(&skips_far_shadows);
                scene.meshes[copies.mesh].cut =
                    Some(Box::new(move |look, _| !(look.kind == PassKind::Shadow && look.cascade == 0 && skips.get())));
            }
            copies
        };
        let pools = drawing.pools().iter().map(add).collect();
        let lamp_copies = copies_buffer(LAMP_CAPACITY);
        let (lamp_origin, lamp_strength) = (Uniform::new(Vec3::ZERO), Uniform::new(1.0));
        let mut geometry = lamp_geometry(&lamp_copies);
        geometry.instances = Some(0);
        let lamp_geometry = scene.store.add_geometry(geometry);
        let blend = Blend { source: BlendFactor::One, target: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add, alpha: None };
        let material = scene.create_material(
            (CAR_LIGHTS_VERT, CAR_LIGHTS_FRAG),
            &Uniforms::new().with_shared("uO", &lamp_origin).with_shared("uFx", &lamp_strength),
            &MaterialOptions {
                is_transparent: true,
                depth_write: false,
                blending: Blending::Custom(blend),
                polygon_offset: Some((-3.0, 0.0)),
                ..MaterialOptions::default()
            },
        );
        let extras = scene.extras;
        let node = Node::mesh(lamp_geometry, material).fixed().with(|node| {
            node.render_order = 4.0;
            node.is_visible = false;
        });
        let lamps = scene.store.add_child(extras, node);
        Self { pools, lamps, lamp_geometry, lamp_copies, lamp_origin, lamp_strength, skips_far_shadows }
    }

    /// Машины с салоном за стеклом, спицами и номерами. Зовут один раз, когда город открылся.
    pub fn upgrade_cars(scene: &mut Scene) {
        scene.materials.swap_defines(&mut scene.store, CAR_VERT, car_fragment(), LITE_DEFINE, "");
    }

    /// Ставит самую подробную модель вместо упрощённой.
    fn show_hero(&self, scene: &mut Scene, drawing: &VehicleDrawing, kind: VehicleKind) {
        let slot = drawing.pools().iter().position(|pool| pool.model == PoolModel::Hero(kind));
        let Some(pool) = slot.map(|slot| &self.pools[slot]) else { return };
        let detailed = prop_geometry(&kind.build(Detail::Full));
        let geometry = &mut scene.store[pool.geometry];
        for (name, attribute) in detailed.attributes() {
            geometry.set(name, attribute.clone());
        }
        geometry.set_index(detailed.index().cloned());
    }

    /// Отправляет видеокарте то, что разложил [`VehicleDrawing::draw`]. `hero`: его ответ.
    pub fn show(&self, scene: &mut Scene, drawing: &VehicleDrawing, view: &VehicleView, hero: Option<VehicleKind>) {
        if let Some(kind) = hero {
            self.show_hero(scene, drawing, kind);
        }
        self.skips_far_shadows.set(drawing.skips_far_shadows(&view.viewer));
        let origin = drawing.origin();
        for (copies, pool) in self.pools.iter().zip(drawing.pools()) {
            copies.show(scene, origin, pool.copies(), pool.changed_from());
        }
        let lamps = drawing.lamps();
        scene.store[self.lamp_geometry].instances = Some(lamps.count());
        scene.store[self.lamps].is_visible = lamps.count() > 0;
        self.lamp_strength.set(scene.graphics.settings[Setting::Lights]);
        self.lamp_origin.set(Vec3::new(origin[0], 0.0, -origin[1]));
        if lamps.count() > 0 {
            self.lamp_copies.write(0, lamps.copies());
        }
    }

    /// Прячет весь транспорт: игрок слишком высоко.
    pub fn hide(&self, scene: &mut Scene) {
        for pool in &self.pools {
            scene.meshes[pool.mesh].is_on = false;
        }
        scene.store[self.lamps].is_visible = false;
    }
}
