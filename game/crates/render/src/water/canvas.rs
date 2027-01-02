use super::surface::WaterStage;
use gpu::scene::{Geometry, GeometryKey, MaterialKey, Node, NodeKey, Store, TargetKey, TargetOptions, TextureKey};

/// Картинка, в которую рисуют одну сетку.
#[derive(Debug)]
pub(super) struct Canvas {
    scene: NodeKey,
    node: NodeKey,
    geometry: GeometryKey,
    side: u32,
    target: Option<TargetKey>,
}

impl Canvas {
    pub fn new(store: &mut Store, material: MaterialKey, side: u32) -> Self {
        let geometry = store.add_geometry(Geometry::new());
        let scene = store.add_node(Node::scene());
        let node = store.add_child(scene, Node::mesh(geometry, material).fixed());
        Self { scene, node, geometry, side, target: None }
    }

    pub fn geometry(&self) -> GeometryKey {
        self.geometry
    }

    pub fn set_geometry(&mut self, store: &mut Store, geometry: Geometry) {
        store.remove_geometry(self.geometry);
        self.geometry = store.add_geometry(geometry);
        store[self.node].set_geometry(self.geometry);
    }

    /// Стирает картинку и рисует на ней сетку, если она есть.
    pub fn draw(&mut self, stage: &mut WaterStage, has_mesh: bool) -> TextureKey {
        let side = self.side;
        let target = *self.target.get_or_insert_with(|| stage.store.add_target(side, side, TargetOptions::default()));
        stage.workshop.draw(stage.store, has_mesh.then_some(self.scene), target);
        stage.store[target].color
    }
}
