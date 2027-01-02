use crate::workshop::Workshop;
use gpu::scene::{
    Attribute, Blend, Blending, Buffer, Geometry, GeometryKey, Material, MaterialKey, Node, NodeKey, Store, Uniform, Uniforms,
};
use gpu::shaders::engine::page::shaders::precipitation::{
    LIGHTNING_FRAG, LIGHTNING_VERT, RAIN_FRAG, RAIN_SPLASH_FRAG, RAIN_SPLASH_VERT, RAIN_VERT, SNOW_FRAG, SNOW_VERT,
};
use gpu::{BlendFactor, BlendOperation};
use shared::random::Random;

pub(super) const RAIN_DROPS: usize = 5200;
const SPLASHES: usize = 700;
const SNOWFLAKES: usize = 30000;
pub(super) const BOLT_SEGMENTS: usize = 420;

/// Сетка погоды в сцене. Рисуется, только когда погода этого хочет и проход это разрешил.
#[derive(Debug)]
pub(super) struct WeatherMesh {
    pub node: NodeKey,
    pub geometry: GeometryKey,
    pub material: MaterialKey,
    pub is_on: bool,
}

impl WeatherMesh {
    pub fn show(&self, store: &mut Store, is_allowed: bool) {
        store[self.node].is_visible = is_allowed && self.is_on;
    }
}

/// Осадки складываются с цветом по прозрачности, а прозрачность кадра только растёт.
pub(super) fn as_haze(material: &mut Material) {
    material.is_transparent = true;
    material.depth_write = false;
    material.blending = Blending::Custom(Blend {
        source: BlendFactor::SrcAlpha,
        target: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
        alpha: Some((BlendFactor::One, BlendFactor::One, BlendOperation::Add)),
    });
}

/// Дождь, брызги на земле, снег и молния.
#[derive(Debug)]
pub(super) struct PrecipitationMeshes {
    pub rain: WeatherMesh,
    pub splash: WeatherMesh,
    pub snow: WeatherMesh,
    pub lightning: WeatherMesh,
    /// ствол и ветви: по 16 чисел на отрезок
    pub bolt_places: Buffer,
    pub bolt_ends: Buffer,
}

fn quad_indices(count: usize) -> Vec<u16> {
    (0..count).flat_map(|quad| [0, 1, 2, 2, 1, 3].map(|corner| (quad * 4 + corner) as u16)).collect()
}

/// Прячет готовую сетку в сцену.
pub(super) fn add_hidden(store: &mut Store, scene: NodeKey, node: Node, order: f64) -> WeatherMesh {
    let geometry = node.geometry().expect("узел с сеткой");
    let material = node.materials()[0];
    let node = node.fixed().with(|node| {
        node.render_order = order;
        node.is_visible = false;
    });
    WeatherMesh { node: store.add_child(scene, node), geometry, material, is_on: false }
}

impl PrecipitationMeshes {
    /// `near`: ближе этого капель нет, чтобы не шло в машине.
    pub fn new(workshop: &mut dyn Workshop, store: &mut Store, scene: NodeKey, near: &Uniform, random: &mut dyn Random) -> Self {
        let near = Uniforms::new().with_shared("uNr", near);
        let quads =
            |vertices: Vec<f32>, count| Geometry::new().with("position", Attribute::vertices(vertices, 4)).with_index(quad_indices(count));

        let mut drops = Vec::with_capacity(RAIN_DROPS * 16);
        for _ in 0..RAIN_DROPS {
            let [x, y, z] = [(); 3].map(|()| random.unit() as f32);
            drops.extend((0..4u8).flat_map(|corner| [x, y, z, corner.into()]));
        }
        let geometry = store.add_geometry(quads(drops, RAIN_DROPS));
        let material = workshop.create_material(store, RAIN_VERT, RAIN_FRAG, near.clone(), &as_haze);
        let rain = add_hidden(store, scene, Node::mesh(geometry, material), 6.0);

        let corners = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0f32]];
        let splashes = (0..SPLASHES).flat_map(|i| corners.iter().flat_map(move |[x, y]| [*x, *y, 0.0, i as f32 + 0.5]));
        let geometry = store.add_geometry(quads(splashes.collect(), SPLASHES));
        let material = workshop.create_material(store, RAIN_SPLASH_VERT, RAIN_SPLASH_FRAG, Uniforms::new(), &as_haze);
        let splash = add_hidden(store, scene, Node::mesh(geometry, material), 6.0);

        let flakes: Vec<f32> = (0..SNOWFLAKES * 3).map(|_| random.unit() as f32).collect();
        let geometry = store.add_geometry(Geometry::new().with("position", Attribute::vertices(flakes, 3)));
        let material = workshop.create_material(store, SNOW_VERT, SNOW_FRAG, near, &as_haze);
        let snow = add_hidden(store, scene, Node::points(geometry, material), 5.0);

        let [bolt_places, bolt_ends] = [(); 2].map(|()| Buffer::vertices(vec![0f32; BOLT_SEGMENTS * 16], 4));
        let bolt = Geometry::new()
            .with("position", Attribute::new(bolt_places.clone()))
            .with("aB", Attribute::new(bolt_ends.clone()))
            .with_index(quad_indices(BOLT_SEGMENTS));
        let geometry = store.add_geometry(bolt);
        let material = workshop.create_material(store, LIGHTNING_VERT, LIGHTNING_FRAG, Uniforms::new(), &|material| {
            as_haze(material);
            material.blending = Blending::Additive;
        });
        let lightning = add_hidden(store, scene, Node::mesh(geometry, material), 4.0);
        Self { rain, splash, snow, lightning, bolt_places, bolt_ends }
    }
}
