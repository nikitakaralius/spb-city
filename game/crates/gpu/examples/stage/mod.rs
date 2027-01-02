//! Небольшая сцена, в которой есть всё: тень, картинка, экземпляры, прозрачность и сглаженная накладка.

use gpu::CompareFunction;
use gpu::draw::{Overlay, Renderer};
use gpu::scene::*;
use shared::math::{Color, Euler, EulerOrder, Mat4, Quat, Vec3};

const LIT_VERTEX: &str = "in position: vec3f;
in normal: vec3f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
uniform uSunVP: mat4x4f;
out vUv: vec2f;
out vN: vec3f;
out vSun: vec3f;
fn main() {
  let world = modelMatrix * vec4f(position, 1);
  let sun = uSunVP * world;
  vSun = sun.xyz * 0.5 + 0.5;
  vUv = position.xz * 0.5;
  vN = (modelMatrix * vec4f(normal, 0)).xyz;
  clipPosition = uVP * world;
}";

const LIT_FRAGMENT: &str = "in vUv: vec2f;
in vN: vec3f;
in vSun: vec3f;
uniform uMap: texture_2d<f32>;
uniform uShadow: texture_depth_2d;
uniform uTint: vec3f;
out color: vec4f;
fn main() {
  let light = textureSampleCompareLevel(uShadow, uShadowSampler, vSun.xy, vSun.z - 0.004);
  let slope = max(dot(normalize(vN), normalize(vec3f(0.5, 1, 0.4))), 0.);
  color = vec4f(textureSample(uMap, uMapSampler, vUv).rgb * uTint * (0.25 + 0.75 * slope * light), 1);
}";

const CROWD_VERTEX: &str = "in position: vec3f;
in normal: vec3f;
in iPlace: vec4f;
in iColor: vec4f;
uniform uVP: mat4x4f;
out vK: vec3f;
fn main() {
  vK = iColor.rgb * (0.4 + 0.6 * max(dot(normal, normalize(vec3f(0.5, 1, 0.4))), 0.));
  clipPosition = uVP * vec4f(position * iPlace.w + iPlace.xyz, 1);
}";

const CROWD_FRAGMENT: &str = "in vK: vec3f;
out color: vec4f;
fn main() { color = vec4f(vK, 1); }";

const DEPTH_VERTEX: &str = "in position: vec3f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
fn main() { clipPosition = uVP * modelMatrix * vec4f(position, 1); }";

const TINT_FRAGMENT: &str = "uniform uTint: vec4f;
out color: vec4f;
fn main() { color = uTint; }";

/// Куб с нормалями: 24 вершины.
fn create_cube(size: f32) -> Geometry {
    let (mut places, mut normals, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for side in 0..6u16 {
        let (axis, sign) = (side as usize / 2, if side % 2 == 0 { 1. } else { -1. });
        for corner in 0..4 {
            let (u, v) = (if corner % 2 == 0 { -1. } else { 1. }, if corner < 2 { -1. } else { 1. });
            let mut place = [0f32; 3];
            (place[axis], place[(axis + 1) % 3], place[(axis + 2) % 3]) = (sign, u * sign, v);
            places.extend(place.map(|value| value * size / 2.));
            let mut normal = [0i8; 4];
            normal[axis] = 127 * sign as i8;
            normals.extend(normal);
        }
        index.extend([0, 1, 2, 2, 1, 3].map(|corner: u16| side * 4 + corner));
    }
    let normals = Attribute { size: 3, ..Attribute::vertices(normals, 4).normalized() };
    Geometry::new().with("position", Attribute::vertices(places, 3)).with("normal", normals).with_index(index)
}

/// Четыре угла одним буфером: место и нормаль в одной строке.
fn create_floor(half: f32) -> Geometry {
    let corners = [[-1., -1.], [1., -1.], [-1., 1.], [1., 1.]].map(|[x, z]: [f32; 2]| [x * half, 0., z * half, 0., 1., 0.]);
    let rows = Buffer::vertices(corners.concat(), 6);
    Geometry::new()
        .with("position", Attribute::part(&rows, 0, 3))
        .with("normal", Attribute::part(&rows, 3, 3))
        .with_index(vec![0u16, 2, 1, 1, 2, 3])
}

fn create_checker() -> Texture {
    let dots = (0..64 * 64).flat_map(|i| if (i % 64 / 32 + i / 64 / 32) % 2 == 0 { [255, 255, 255, 255] } else { [90, 110, 150, 255] });
    let texture = Texture::new(64, 64, PixelFormat::Rgba8, Pixels::Bytes(dots.collect()));
    texture.with_sampling(Sampling::SMOOTH.repeated().with_anisotropy(8)).with_mips()
}

pub struct Stage {
    pub store: Store,
    shared: Uniforms,
    sun: View,
    scene: NodeKey,
    casters: NodeKey,
    pub cube: NodeKey,
    caster: NodeKey,
    shadow: TargetKey,
    badge: NodeKey,
    pub overlay: Overlay,
    pub aspect: f64,
}

impl Stage {
    /// Общие значения: нужны рендеру при открытии.
    pub fn shared() -> Uniforms {
        Uniforms::new().with("uVP", Mat4::IDENTITY).with("uCam", Vec3::ZERO)
    }

    pub fn new(shared: &Uniforms, width: u32, height: u32) -> Self {
        let mut store = Store::new();
        let sun_place = Mat4::look_at(Vec3::new(5., 10., 4.), Vec3::ZERO, Vec3::Y).with_position(Vec3::new(5., 10., 4.));
        let sun = View::orthographic([-7., 7., 7., -7.], 1., 25., sun_place);
        let depth = DepthKind::Texture(PixelFormat::Depth16);
        let shadow = store.add_target(1024, 1024, TargetOptions { depth, ..TargetOptions::default() });
        let shadow_map = store[shadow].depth.expect("глубину просили картинкой");
        store[shadow_map].sampling = Sampling::LINEAR;

        let map = store.add_texture(create_checker());
        let lit = Uniforms::new().with("uMap", map).with("uShadow", shadow_map).with("uSunVP", sun.to_screen());
        let create_lit = |store: &mut Store, tint: Vec3| {
            store.add_material(Material::new(LIT_VERTEX, LIT_FRAGMENT).with_uniforms(lit.clone().with("uTint", tint)))
        };
        let stone = create_lit(&mut store, Vec3::new(0.9, 0.9, 0.85));
        let brick = create_lit(&mut store, Vec3::new(1., 0.45, 0.3));
        let tint = |tint: [f64; 4]| Uniforms::new().with("uTint", shared::math::Vec4::new(tint[0], tint[1], tint[2], tint[3]));
        let glass = Material::new(DEPTH_VERTEX, TINT_FRAGMENT).with_uniforms(tint([0.1, 0.5, 1., 0.5])).with(|glass| {
            glass.is_transparent = true;
            glass.depth_write = false;
            glass.side = Side::Double;
        });
        let glass = store.add_material(glass);
        let depth_only = store.add_material(Material::new(DEPTH_VERTEX, TINT_FRAGMENT).with_uniforms(tint([0.; 4])).with(|material| {
            material.color_write = false;
            material.polygon_offset = Some((2., 2.));
            material.depth_compare = CompareFunction::Less;
        }));

        let scene = store.add_node(Node::scene());
        let floor = store.add_geometry(create_floor(6.));
        store.add_child(scene, Node::mesh(floor, stone));
        let box_shape = store.add_geometry(create_cube(2.));
        let cube = store.add_child(scene, Node::mesh(box_shape, brick).with(|cube| cube.position = Vec3::new(0., 1.6, 0.)));
        let pane = store.add_child(scene, Node::mesh(floor, glass));
        store[pane].position = Vec3::new(2.2, 1.2, 2.);
        store[pane].rotation = Quat::from_axis_angle(Vec3::X, std::f64::consts::FRAC_PI_2);
        store[pane].scale = Vec3::splat(0.18);

        let places = (0..12).flat_map(|i| {
            let turn = f64::from(i) / 12. * std::f64::consts::TAU;
            [(shared::js::cos(turn) * 4.5) as f32, 0.4, (shared::js::sin(turn) * 4.5) as f32, 0.35]
        });
        let colors = (0..12u8).flat_map(|i| [60 + i * 16, 220 - i * 12, 90, 255]);
        let mut crowd = create_cube(2.);
        crowd.instances = Some(12);
        crowd.set("iPlace", Attribute::instances(places.collect::<Vec<f32>>(), 4));
        crowd.set("iColor", Attribute::instances(colors.collect::<Vec<u8>>(), 4).normalized());
        let crowd = store.add_geometry(crowd);
        let crowd_paint = store.add_material(Material::new(CROWD_VERTEX, CROWD_FRAGMENT));
        store.add_child(scene, Node::mesh(crowd, crowd_paint).with(|node| node.is_culled = false));

        let casters = store.add_node(Node::scene());
        let caster = store.add_child(casters, Node::mesh(box_shape, depth_only));

        let badge = store.add_node(Node::scene());
        let triangle = Geometry::new().with("position", Attribute::vertices(vec![-0.95f32, 0.6, 0., -0.7, 0.6, 0., -0.82, 0.93, 0.], 3));
        let triangle = store.add_geometry(triangle);
        let badge_paint = Material::new(DEPTH_VERTEX, TINT_FRAGMENT).with_uniforms(tint([1., 0.85, 0.1, 1.]).with("uVP", Mat4::IDENTITY));
        let badge_paint = store.add_material(badge_paint);
        store.add_child(badge, Node::mesh(triangle, badge_paint));
        let overlay = Overlay::new(&mut store, width, height);
        let aspect = f64::from(width) / f64::from(height);
        Self { store, shared: shared.clone(), sun, scene, casters, cube, caster, shadow, badge, overlay, aspect }
    }

    fn look(&self, view: &View) {
        self.shared.set("uVP", view.to_screen());
        self.shared.set("uCam", view.world.position());
    }

    /// Рисует кадр; turn поворачивает куб, в радианах.
    pub fn draw(&mut self, renderer: &mut Renderer, turn: f64) {
        let store = &mut self.store;
        store[self.cube].rotation = Quat::from(Euler::new(turn * 0.5, turn, 0., EulerOrder::XYZ));
        (store[self.caster].position, store[self.caster].rotation) = (store[self.cube].position, store[self.cube].rotation);

        self.look(&self.sun);
        renderer.set_target(&mut self.store, Some(self.shadow), 0);
        renderer.clear();
        renderer.render(&mut self.store, self.casters, &self.sun);

        let eye = Vec3::new(5., 5., 8.);
        let world = Mat4::look_at(eye, Vec3::new(0., 0.8, 0.), Vec3::Y).with_position(eye);
        let view = View::perspective(50., self.aspect, 0.1, 500., world);
        self.look(&view);
        renderer.set_target(&mut self.store, None, 0);
        renderer.set_clear_color(Color::from_srgb(0.6, 0.75, 0.9), 1.);
        renderer.clear();
        renderer.render(&mut self.store, self.scene, &view);
        self.overlay.render(renderer, &mut self.store, self.badge, &View::default());
    }
}
