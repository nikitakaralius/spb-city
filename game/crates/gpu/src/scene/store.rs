use super::{DepthKind, Geometry, Material, Node, RenderTarget, Shape, TargetOptions, Texture};
use shared::math::{Mat4, Vec4};
use slotmap::{SlotMap, new_key_type};
use std::ops::{Index, IndexMut};

new_key_type! {
    /// сетка в хранилище
    pub struct GeometryKey;
    /// картинка в хранилище
    pub struct TextureKey;
    /// материал в хранилище
    pub struct MaterialKey;
    /// узел сцены или сама сцена
    pub struct NodeKey;
    /// картинка, в которую рисуют
    pub struct TargetKey;
}

/// Всё, из чего складывается картинка. Вещи достают по ключам: `store[key]`.
///
/// Удалили вещь: её память в видеокарте освободится сама после ближайшей отправки.
#[derive(Debug, Default)]
pub struct Store {
    geometries: SlotMap<GeometryKey, Geometry>,
    textures: SlotMap<TextureKey, Texture>,
    materials: SlotMap<MaterialKey, Material>,
    nodes: SlotMap<NodeKey, Node>,
    targets: SlotMap<TargetKey, RenderTarget>,
    last_node: u32,
    last_material: u32,
}

macro_rules! shelves {
    ($($key:ty, $thing:ty, $shelf:ident;)*) => {$(
        impl Index<$key> for Store {
            type Output = $thing;

            fn index(&self, key: $key) -> &$thing {
                &self.$shelf[key]
            }
        }

        impl IndexMut<$key> for Store {
            fn index_mut(&mut self, key: $key) -> &mut $thing {
                &mut self.$shelf[key]
            }
        }
    )*};
}

shelves! {
    GeometryKey, Geometry, geometries;
    TextureKey, Texture, textures;
    MaterialKey, Material, materials;
    NodeKey, Node, nodes;
    TargetKey, RenderTarget, targets;
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_geometry(&mut self, geometry: Geometry) -> GeometryKey {
        self.geometries.insert(geometry)
    }

    pub fn add_texture(&mut self, texture: Texture) -> TextureKey {
        self.textures.insert(texture)
    }

    pub fn add_material(&mut self, mut material: Material) -> MaterialKey {
        self.last_material += 1;
        material.id = self.last_material;
        self.materials.insert(material)
    }

    /// Узел сам по себе: сцена или то, что потом прикрепят. Рисуют и такие, по списку.
    pub fn add_node(&mut self, mut node: Node) -> NodeKey {
        self.last_node += 1;
        node.id = self.last_node;
        self.nodes.insert(node)
    }

    /// Новый узел внутри другого.
    pub fn add_child(&mut self, parent: NodeKey, node: Node) -> NodeKey {
        let key = self.add_node(node);
        self.attach(parent, key);
        key
    }

    pub fn geometry(&self, key: GeometryKey) -> Option<&Geometry> {
        self.geometries.get(key)
    }

    pub fn texture(&self, key: TextureKey) -> Option<&Texture> {
        self.textures.get(key)
    }

    pub fn material(&self, key: MaterialKey) -> Option<&Material> {
        self.materials.get(key)
    }

    pub fn node(&self, key: NodeKey) -> Option<&Node> {
        self.nodes.get(key)
    }

    pub fn target(&self, key: TargetKey) -> Option<&RenderTarget> {
        self.targets.get(key)
    }

    pub fn geometry_mut(&mut self, key: GeometryKey) -> Option<&mut Geometry> {
        self.geometries.get_mut(key)
    }

    pub fn texture_mut(&mut self, key: TextureKey) -> Option<&mut Texture> {
        self.textures.get_mut(key)
    }

    pub fn remove_geometry(&mut self, key: GeometryKey) -> Option<Geometry> {
        self.geometries.remove(key)
    }

    pub fn remove_texture(&mut self, key: TextureKey) -> Option<Texture> {
        self.textures.remove(key)
    }

    pub fn remove_material(&mut self, key: MaterialKey) -> Option<Material> {
        self.materials.remove(key)
    }

    /// Убирает узел; его дети остаются сами по себе.
    pub fn remove_node(&mut self, key: NodeKey) -> Option<Node> {
        self.detach(key);
        let node = self.nodes.remove(key)?;
        for &child in &node.children {
            self.nodes[child].parent = None;
        }
        Some(node)
    }

    /// Прикрепляет узел последним ребёнком другого, открепив от прежнего места.
    pub fn attach(&mut self, parent: NodeKey, child: NodeKey) {
        self.detach(child);
        self.nodes[child].parent = Some(parent);
        self.nodes[parent].children.push(child);
    }

    pub fn detach(&mut self, child: NodeKey) {
        let Some(parent) = self.nodes.get_mut(child).and_then(|node| node.parent.take()) else { return };
        self.nodes[parent].children.retain(|&known| known != child);
    }

    /// Снимает всех детей, сами узлы остаются.
    pub fn clear_children(&mut self, parent: NodeKey) {
        for child in std::mem::take(&mut self.nodes[parent].children) {
            self.nodes[child].parent = None;
        }
    }

    /// Картинка, в которую рисуют, вместе с картинками цвета и глубины.
    pub fn add_target(&mut self, width: u32, height: u32, options: TargetOptions) -> TargetKey {
        let TargetOptions { format, sampling, depth, has_mips, shape, .. } = options;
        let color = self.add_texture(Texture::target(width, height, shape, format, sampling, has_mips));
        let depth = match depth {
            DepthKind::Texture(format) => {
                Some(self.add_texture(Texture::target(width, height, Shape::Flat, format, super::Sampling::NEAREST, false)))
            }
            DepthKind::None | DepthKind::Buffer => None,
        };
        let whole = Vec4::new(0., 0., width.into(), height.into());
        self.targets.insert(RenderTarget {
            width,
            height,
            options,
            color,
            depth,
            viewport: whole,
            scissor: whole,
            is_scissored: false,
            stored: None,
        })
    }

    /// Меняет размер; содержимое пропадает, ключи картинок прежние.
    pub fn resize_target(&mut self, key: TargetKey, width: u32, height: u32) {
        let target = &mut self.targets[key];
        let whole = Vec4::new(0., 0., width.into(), height.into());
        (target.viewport, target.scissor) = (whole, whole);
        if (target.width, target.height) == (width, height) {
            return;
        }
        (target.width, target.height) = (width, height);
        target.stored = None;
        for key in [Some(target.color), target.depth].into_iter().flatten() {
            let texture = &mut self.textures[key];
            (texture.width, texture.height) = (width, height);
            texture.stored = None;
        }
    }

    /// Убирает и саму картинку, и её цвет с глубиной.
    pub fn remove_target(&mut self, key: TargetKey) {
        if let Some(target) = self.targets.remove(key) {
            for key in [Some(target.color), target.depth].into_iter().flatten() {
                self.textures.remove(key);
            }
        }
    }

    /// Пересчитывает места узла и всех внутри. force: даже тех, кто ничего не менял.
    pub fn update_world(&mut self, key: NodeKey, force: bool) {
        let parent = self.nodes[key].parent.map(|parent| self.nodes[parent].matrix_world);
        self.update_node(key, parent, force);
    }

    fn update_node(&mut self, key: NodeKey, parent: Option<Mat4>, mut force: bool) {
        let node = &mut self.nodes[key];
        if node.is_auto {
            node.matrix = Mat4::compose(node.position, node.rotation, node.scale);
            node.needs_world = true;
        }
        if node.needs_world || force {
            if node.is_world_auto {
                node.matrix_world = parent.map_or(node.matrix, |parent| parent * node.matrix);
            }
            node.needs_world = false;
            force = true;
        }
        let world = node.matrix_world;
        for at in 0..self.nodes[key].children.len() {
            self.update_node(self.nodes[key].children[at], Some(world), force);
        }
    }
}
