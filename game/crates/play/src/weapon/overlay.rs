//! Рисует кадр оружия на прозрачной картинке поверх игры. Что и в каком порядке рисовать, решает `picture`.

use std::collections::HashMap;

use gpu::draw::{Overlay, Renderer};
use gpu::scene::{
    Attribute, Blend, Blending, Buffer, Geometry, GeometryKey, Material, MaterialKey, Node, NodeKey, Side, Store, Uniform, Uniforms, View,
};
use gpu::shaders::weapon::shaders::{GLOW_FRAG, LENS_FRAG, RETICLE_FRAG, SPRITE_VERT, WEAPON_FRAG, WEAPON_VERT};
use gpu::shaders::weapon::smoke::shaders::SMOKE_FRAG;
use gpu::{BlendFactor, BlendOperation, CompareFunction};
use indexmap::IndexMap;
use shared::math::{Vec2, Vec3};

use super::catalog::REST;
use super::models::{GunModels, Mesh};
use super::names::{Part, WeaponName};
use super::picture::{DrawnPart, GunDraw, Picture, SpriteKind};
use super::projection::Size;
use super::quads::Sprite;

const SPRITE_VALUES: usize = 10;
/// Столько вершин у пятен сразу: их число всё время меняется, поэтому память берётся с запасом.
const ROOM: usize = 96;
const MOST_PIXELS: f64 = 2.0;
/// Краска уже умножена на прозрачность.
const OVER: Blend = Blend { source: BlendFactor::One, target: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add, alpha: None };

const KINDS: [SpriteKind; 6] =
    [SpriteKind::Glow, SpriteKind::HiddenGlow, SpriteKind::SoftSmoke, SpriteKind::Smoke, SpriteKind::Reticle, SpriteKind::Lens];

/// Вершины детали: место, нормаль, цвет.
pub fn solid_geometry(mesh: &Mesh) -> Geometry {
    let buffer = Buffer::vertices(mesh.iter().flatten().map(|&value| value as f32).collect::<Vec<f32>>(), 9);
    ["position", "normal", "color"]
        .into_iter()
        .enumerate()
        .fold(Geometry::new(), |geometry, (i, name)| geometry.with(name, Attribute::part(&buffer, i * 3, 3)))
}

fn sprite_geometry(buffer: &Buffer) -> Geometry {
    Geometry::new()
        .with("position", Attribute::part(buffer, 0, 4))
        .with("color", Attribute::part(buffer, 4, 4))
        .with("corner", Attribute::part(buffer, 8, 2))
}

fn sprite_material(kind: SpriteKind) -> Material {
    let (fragment, uniforms) = match kind {
        SpriteKind::Glow | SpriteKind::HiddenGlow => (GLOW_FRAG, Uniforms::new()),
        SpriteKind::SoftSmoke => (SMOKE_FRAG, Uniforms::new().with("soft", 1)),
        SpriteKind::Smoke => (SMOKE_FRAG, Uniforms::new().with("soft", 0)),
        SpriteKind::Reticle => (RETICLE_FRAG, Uniforms::new()),
        SpriteKind::Lens => (LENS_FRAG, Uniforms::new()),
    };
    let is_hidden = matches!(kind, SpriteKind::HiddenGlow | SpriteKind::Reticle);
    Material::new(SPRITE_VERT, fragment).with_uniforms(uniforms).with(|material| {
        material.side = Side::Double;
        material.depth_compare = CompareFunction::Less;
        (material.depth_test, material.depth_write) = (is_hidden, is_hidden);
        material.blending = if kind == SpriteKind::Lens { Blending::None } else { Blending::Custom(OVER) };
    })
}

/// Свет и вспышка: одни на все детали.
struct Common {
    lens: Uniform,
    sun: Uniform,
    sun_color: Uniform,
    sky: Uniform,
    earth: Uniform,
    flash: Uniform,
}

impl Common {
    fn new() -> Self {
        let [sun, sun_color, sky, earth] = [(); 4].map(|()| Uniform::new(Vec3::ZERO));
        Self { lens: Uniform::new(Vec2::ZERO), sun, sun_color, sky, earth, flash: Uniform::new(0) }
    }

    fn show(&self, picture: &Picture) {
        self.lens.set(Vec2::new(picture.lens[0], picture.lens[1]));
        self.sun.set(picture.light.sun);
        self.sun_color.set(picture.light.sun_color);
        self.sky.set(picture.light.sky);
        self.earth.set(picture.light.earth);
        self.flash.set(picture.flash);
    }

    fn material(&self) -> Material {
        let own = ["offset", "turn", "shift", "twist", "pivot"].into_iter().fold(Uniforms::new(), |own, name| own.with(name, REST));
        let uniforms = own
            .with_shared("lens", &self.lens)
            .with_shared("sun", &self.sun)
            .with_shared("sunColor", &self.sun_color)
            .with_shared("sky", &self.sky)
            .with_shared("earth", &self.earth)
            .with_shared("flash", &self.flash);
        Material::new(WEAPON_VERT, WEAPON_FRAG).with_uniforms(uniforms).with(|material| {
            material.side = Side::Double;
            material.depth_compare = CompareFunction::Less;
            material.blending = Blending::None;
        })
    }
}

struct Solid {
    node: NodeKey,
    material: MaterialKey,
}

struct Sprites {
    node: NodeKey,
    geometry: GeometryKey,
    buffer: Buffer,
    /// вершин помещается
    room: usize,
}

impl Sprites {
    fn new(store: &mut Store, material: MaterialKey) -> Self {
        let buffer = Buffer::vertices(vec![0f32; SPRITE_VALUES * ROOM], SPRITE_VALUES);
        let geometry = store.add_geometry(sprite_geometry(&buffer));
        Self { node: store.add_node(Node::mesh(geometry, material).fixed()), geometry, buffer, room: ROOM }
    }

    fn fill(&mut self, store: &mut Store, sprites: &[Sprite]) {
        let values: Vec<f32> = sprites.iter().flatten().map(|&value| value as f32).collect();
        if sprites.len() > self.room {
            self.room = sprites.len() * 2;
            let mut roomy = values;
            roomy.resize(self.room * SPRITE_VALUES, 0.0);
            self.buffer.replace(roomy);
        } else {
            self.buffer.write(0, &values);
        }
        store[self.geometry].set_draw_range(0, sprites.len());
    }
}

/// Оружие на своей картинке поверх игры.
pub struct GunOverlay {
    overlay: Overlay,
    scene: NodeKey,
    /// по пустому треугольнику каждого вида: так шейдеры собираются заранее, и первый выстрел виден весь
    trial: NodeKey,
    common: Common,
    kinds: [MaterialKey; 6],
    meshes: HashMap<WeaponName, IndexMap<Part, GeometryKey>>,
    solids: Vec<Solid>,
    sprites: Vec<Sprites>,
    size: (u32, u32),
    is_ready: bool,
    is_shown: bool,
}

impl GunOverlay {
    pub fn new(store: &mut Store) -> Self {
        let common = Common::new();
        let kinds = KINDS.map(|kind| store.add_material(sprite_material(kind)));
        let (scene, trial) = (store.add_node(Node::scene()), store.add_node(Node::scene()));
        let nothing = store.add_geometry(solid_geometry(&vec![[0.0; 9]; 3]));
        let material = store.add_material(common.material());
        store.add_child(trial, Node::mesh(nothing, material).fixed());
        let nothing = store.add_geometry(sprite_geometry(&Buffer::vertices(vec![0f32; 3 * SPRITE_VALUES], SPRITE_VALUES)));
        for material in kinds {
            store.add_child(trial, Node::mesh(nothing, material).fixed());
        }
        let (meshes, solids, sprites) = (HashMap::new(), Vec::new(), Vec::new());
        let overlay = Overlay::new(store, 1, 1);
        Self { overlay, scene, trial, common, kinds, meshes, solids, sprites, size: (1, 1), is_ready: false, is_shown: false }
    }

    /// Узел, в котором лежит последний кадр.
    pub const fn scene(&self) -> NodeKey {
        self.scene
    }

    /// Зовут каждый кадр, пока шейдеры не соберутся.
    pub fn prepare(&mut self, renderer: &mut Renderer, store: &mut Store) {
        self.is_ready = self.is_ready || self.overlay.prepare(renderer, store, self.trial, &View::default());
    }

    fn draw_part(&mut self, store: &mut Store, models: &GunModels, at: usize, drawn: &DrawnPart) -> Option<NodeKey> {
        let meshes = self.meshes.entry(drawn.weapon).or_insert_with(|| {
            models.parts(drawn.weapon).iter().map(|(&part, mesh)| (part, store.add_geometry(solid_geometry(mesh)))).collect()
        });
        let geometry = *meshes.get(&drawn.part)?;
        if at == self.solids.len() {
            let material = store.add_material(self.common.material());
            self.solids.push(Solid { node: store.add_node(Node::mesh(geometry, material).fixed()), material });
        }
        let Solid { node, material } = self.solids[at];
        store[node].set_geometry(geometry);
        let (held, place) = (&drawn.held, &drawn.place);
        let own = [("offset", held.shift), ("turn", held.turn), ("shift", place.shift), ("twist", place.turn), ("pivot", place.pivot)];
        for (name, value) in own {
            store[material].uniforms.set(name, value);
        }
        Some(node)
    }

    fn draw_sprites(&mut self, store: &mut Store, at: usize, kind: SpriteKind, sprites: &[Sprite]) -> Option<NodeKey> {
        if sprites.is_empty() {
            return None;
        }
        let material = self.kinds[KINDS.iter().position(|&one| one == kind)?];
        if at == self.sprites.len() {
            self.sprites.push(Sprites::new(store, material));
        }
        let own = &mut self.sprites[at];
        own.fill(store, sprites);
        store[own.node].set_material(material);
        Some(own.node)
    }

    /// Складывает кадр в сцену по порядку, ничего не рисуя.
    pub fn arrange(&mut self, store: &mut Store, models: &GunModels, picture: &Picture) {
        self.common.show(picture);
        store.clear_children(self.scene);
        let (mut solids, mut sprites) = (0, 0);
        for draw in &picture.draws {
            let (node, count) = match draw {
                GunDraw::Part(drawn) => (self.draw_part(store, models, solids, drawn), &mut solids),
                GunDraw::Sprites(kind, list) => (self.draw_sprites(store, sprites, *kind, list), &mut sprites),
            };
            if let Some(node) = node {
                *count += 1;
                store.attach(self.scene, node);
            }
        }
    }

    /// Показывает кадр. `None`: оружия не видно. `ratio`: точек экрана в одной точке страницы.
    pub fn show(
        &mut self,
        renderer: &mut Renderer,
        store: &mut Store,
        models: &GunModels,
        picture: Option<&Picture>,
        screen: Size,
        ratio: f64,
    ) {
        let Some(picture) = picture else {
            if std::mem::take(&mut self.is_shown) {
                renderer.hide_over();
            }
            return;
        };
        let size = [screen.width, screen.height].map(|side| shared::js::round(side * ratio.min(MOST_PIXELS)).max(1.0) as u32);
        if self.size != size.into() {
            self.size = size.into();
            self.overlay.set_size(store, size[0], size[1]);
        }
        self.arrange(store, models, picture);
        self.overlay.render(renderer, store, self.scene, &View::default());
        self.is_shown = true;
    }
}
