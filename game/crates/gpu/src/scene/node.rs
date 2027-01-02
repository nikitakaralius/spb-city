use super::{GeometryKey, MaterialKey, NodeKey};
use crate::device::Question;
use shared::math::{Mat4, Quat, Vec3};

/// Что рисует узел.
#[derive(Clone, Debug)]
pub enum Body {
    /// ничего, только держит детей. is_ordered: его `render_order` общий для всего, что внутри, как у `Group` в three;
    /// у `Scene` и `Object3D` это не так
    Group {
        is_ordered: bool,
    },
    Mesh {
        geometry: GeometryKey,
        materials: Vec<MaterialKey>,
    },
    /// точки: каждая вершина рисуется квадратом
    Points {
        geometry: GeometryKey,
        materials: Vec<MaterialKey>,
    },
}

/// Вопрос видеокарте, видно ли узел.
#[derive(Clone, Debug, Default)]
pub enum Sight {
    #[default]
    Silent,
    /// спросить при следующем рисовании
    Ask,
    /// спросили; ответ отдаёт `Renderer::is_seen`
    Asked(Question),
}

/// Упрощённый материал: им рисуют, пока полный ещё собирается в фоне.
#[derive(Clone, Copy, Debug)]
pub struct StandIn {
    pub main: MaterialKey,
    pub lite: MaterialKey,
}

/// Узел сцены: место, видимость и то, что он рисует.
#[derive(Debug)]
pub struct Node {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    /// место относительно родителя; собирается из первых трёх, если `is_auto`
    pub matrix: Mat4,
    pub matrix_world: Mat4,
    pub is_auto: bool,
    /// у самой сцены: пересчитывать места перед каждым рисованием; у узла: можно ли менять его `matrix_world`
    pub is_world_auto: bool,
    /// пересчитать `matrix_world`, хотя `is_auto` выключен
    pub needs_world: bool,
    pub is_visible: bool,
    /// слои: рисует камера, у которой есть хоть один общий
    pub layers: u32,
    pub render_order: f64,
    /// не рисовать, если шар сетки вне обзора
    pub is_culled: bool,
    /// расстояние до игрока или другое число для своей сортировки
    pub distance: f64,
    pub body: Body,
    pub stand_in: Option<StandIn>,
    pub sight: Sight,
    pub(crate) parent: Option<NodeKey>,
    pub(crate) children: Vec<NodeKey>,
    pub(crate) id: u32,
}

impl Default for Node {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            matrix: Mat4::IDENTITY,
            matrix_world: Mat4::IDENTITY,
            is_auto: true,
            is_world_auto: true,
            needs_world: false,
            is_visible: true,
            layers: 1,
            render_order: 0.,
            is_culled: true,
            distance: 0.,
            body: Body::Group { is_ordered: false },
            stand_in: None,
            sight: Sight::Silent,
            parent: None,
            children: Vec::new(),
            id: 0,
        }
    }
}

impl Node {
    /// Сцена или простой держатель детей.
    pub fn scene() -> Self {
        Self::default()
    }

    pub fn group() -> Self {
        Self { body: Body::Group { is_ordered: true }, ..Self::default() }
    }

    pub fn mesh(geometry: GeometryKey, material: MaterialKey) -> Self {
        Self { body: Body::Mesh { geometry, materials: vec![material] }, ..Self::default() }
    }

    pub fn points(geometry: GeometryKey, material: MaterialKey) -> Self {
        Self { body: Body::Points { geometry, materials: vec![material] }, ..Self::default() }
    }

    /// Настройка на месте: `Node::scene().with(|node| node.render_order = 2.)`.
    pub fn with(mut self, change: impl FnOnce(&mut Self)) -> Self {
        change(&mut self);
        self
    }

    /// Узел, который стоит где поставили и рисуется всегда: так живут сетки города, их отбирает сама игра.
    pub fn fixed(mut self) -> Self {
        self.is_auto = false;
        self.is_culled = false;
        self
    }

    pub fn geometry(&self) -> Option<GeometryKey> {
        match self.body {
            Body::Group { .. } => None,
            Body::Mesh { geometry, .. } | Body::Points { geometry, .. } => Some(geometry),
        }
    }

    pub fn materials(&self) -> &[MaterialKey] {
        match &self.body {
            Body::Group { .. } => &[],
            Body::Mesh { materials, .. } | Body::Points { materials, .. } => materials,
        }
    }

    /// Один материал на всю сетку.
    pub fn set_material(&mut self, material: MaterialKey) {
        if let Body::Mesh { materials, .. } | Body::Points { materials, .. } = &mut self.body {
            materials.clear();
            materials.push(material);
        }
    }

    pub fn set_geometry(&mut self, key: GeometryKey) {
        if let Body::Mesh { geometry, .. } | Body::Points { geometry, .. } = &mut self.body {
            *geometry = key;
        }
    }

    pub fn parent(&self) -> Option<NodeKey> {
        self.parent
    }

    pub fn children(&self) -> &[NodeKey] {
        &self.children
    }

    /// Номер по порядку появления в хранилище.
    pub fn id(&self) -> u32 {
        self.id
    }
}
