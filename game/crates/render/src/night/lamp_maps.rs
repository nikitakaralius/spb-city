use super::lamp_points::{LAMP_MAP_REACH, LampPoints, LampSources};
use super::light_mesh::GLOW;
use gpu::draw::Renderer;
use gpu::scene::{
    Attribute, Blending, Geometry, GeometryKey, Material, Node, NodeKey, PixelFormat, Store, TargetKey, TargetOptions, Uniform, Uniforms,
    View,
};
use gpu::shaders::engine::page::boot::startup::shaders::{LAMP_GLOW_FRAG, LAMP_GLOW_VERT};
use gpu::shaders::engine::page::render::night_lights::create_night_lights::shaders::{LAMP_MAP_FRAG, LAMP_MAP_VERT};
use shared::LAMP_MAP_SIZE;
use shared::math::{Color, Vec2, Vec3, length2};
use shared::shader_text::{Define, with_defines};

const FAR_AWAY: Vec2 = Vec2::new(1e9, 0.);

/// Свет фонарей на много километров вокруг: по нему светлеют далёкие дома и улицы (`uLampF`, `uLampG`).
#[derive(Debug)]
pub(super) struct CityLightMap {
    target: TargetKey,
    scene: NodeKey,
    /// где игрок и сколько метров на карте
    place: Uniform,
    reach: Uniform,
    center: Vec2,
}

fn draw_map(renderer: &mut Renderer, store: &mut Store, target: TargetKey, scene: NodeKey) {
    renderer.set_target(store, Some(target), 0);
    renderer.set_clear_color(Color::BLACK, 1.);
    renderer.clear();
    renderer.render(store, scene, &View::default());
}

impl CityLightMap {
    pub fn new(store: &mut Store, shared: &Uniforms) -> Self {
        let target = store.add_target(2048, 2048, TargetOptions { format: PixelFormat::Rg8, ..TargetOptions::default() });
        shared.set("uLampF", store[target].color);
        Self {
            target,
            scene: store.add_node(Node::scene()),
            place: Uniform::new(Vec3::ZERO),
            reach: shared.get("uLampG").expect("место карты света есть среди общих значений").clone(),
            center: FAR_AWAY,
        }
    }

    /// lamps: те же точки, которыми город светит вдали.
    pub fn fill(&mut self, store: &mut Store, lamps: GeometryKey) {
        let uniforms = Uniforms::new().with_shared("uO3", &self.place);
        let material = Material::new(LAMP_MAP_VERT, LAMP_MAP_FRAG).with_uniforms(uniforms).with(|material| {
            material.blending = GLOW;
            material.is_transparent = true;
            (material.depth_test, material.depth_write) = (false, false);
        });
        let material = store.add_material(material);
        store.add_child(self.scene, Node::points(lamps, material).fixed());
    }

    pub fn step(&mut self, renderer: &mut Renderer, store: &mut Store, eye: Vec2) {
        if length2(eye.x - self.center.x, eye.y - self.center.y) <= 700. {
            return;
        }
        self.center = eye;
        let size = f64::from(LAMP_MAP_SIZE);
        self.place.set(Vec3::new(eye.x, -eye.y, size));
        self.reach.set(Vec3::new(eye.x - size / 2., -eye.y - size / 2., size));
        draw_map(renderer, store, self.target, self.scene);
    }
}

/// Свет фонарей, витрин и памятников на земле и стенах в полукилометре от игрока (`uLamp`, `uLampO`).
#[derive(Debug)]
pub struct StreetLight {
    target: TargetKey,
    scene: NodeKey,
    geometry: GeometryKey,
    reach: Uniform,
    center: Vec2,
    is_winter: bool,
    /// вокруг что-то поменялось: карту пора перерисовать
    is_stale: bool,
}

impl StreetLight {
    /// is_lite: на телефоне карта вдвое грубее.
    pub fn new(store: &mut Store, shared: &Uniforms, is_lite: bool) -> Self {
        let (side, scale) = if is_lite { (1024, "1.") } else { (2048, "2.") };
        let target = store.add_target(side, side, TargetOptions { format: PixelFormat::Rgba16F, ..TargetOptions::default() });
        shared.set("uLamp", store[target].color);
        let vertex = with_defines(LAMP_GLOW_VERT, &[("POINT_SCALE", Define::Text(scale))]);
        let material = Material::new(vertex, LAMP_GLOW_FRAG).with(|material| {
            material.blending = Blending::Additive;
            material.is_transparent = true;
            material.depth_test = false;
        });
        let material = store.add_material(material);
        let geometry = store.add_geometry(Geometry::new());
        let scene = store.add_node(Node::scene());
        store.add_child(scene, Node::points(geometry, material).fixed());
        let reach = shared.get("uLampO").expect("место карты света есть среди общих значений").clone();
        Self { target, scene, geometry, reach, center: FAR_AWAY, is_winter: false, is_stale: true }
    }

    /// Вокруг игрока появились или погасли огни.
    pub fn mark_stale(&mut self) {
        self.is_stale = true;
    }

    /// Пора ли перерисовать: игрок отошёл или огни поменялись. Сбор огней не бесплатный, поэтому сначала спрашивают.
    pub fn is_due(&self, eye: Vec2, night: f64, winter: f64) -> bool {
        let has_moved = length2(eye.x - self.center.x, eye.y - self.center.y) >= 60.;
        night >= 0.02 && (self.is_stale || (winter > 0.4) != self.is_winter || has_moved)
    }

    /// Рисует карту и отдаёт собранное: ближние фонари и вывески нужны ночным огням и обработке кадра.
    pub fn draw(&mut self, renderer: &mut Renderer, store: &mut Store, sources: &LampSources, eye: Vec2, winter: f64) -> LampPoints {
        self.is_stale = false;
        self.center = eye;
        self.is_winter = winter > 0.4;
        let points = LampPoints::collect(sources, [eye.x, eye.y], self.is_winter);
        store[self.geometry].set("position", Attribute::vertices(points.spots.clone(), 3));
        store[self.geometry].set("w", Attribute::vertices(points.sizes.clone(), 1));
        self.reach.set(Vec3::new(eye.x - LAMP_MAP_REACH, -eye.y - LAMP_MAP_REACH, LAMP_MAP_REACH * 2.));
        draw_map(renderer, store, self.target, self.scene);
        points
    }
}
