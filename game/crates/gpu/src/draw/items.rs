//! Что из сцены видит камера и в каком порядке это рисовать.

use crate::scene::{Body, GeometryKey, Group, MaterialKey, NodeKey, Store, View};
use shared::math::{Depth, Frustum, Mat4};
use std::cmp::Ordering;

/// Одно рисование: узел с одним из своих материалов.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub node: NodeKey,
    pub geometry: GeometryKey,
    pub material: MaterialKey,
    /// номер материала по порядку появления
    pub material_id: u32,
    pub group: Option<Group>,
    /// порядок группы, внутри которой лежит узел
    pub group_order: f64,
    pub render_order: f64,
    /// глубина на экране, дальше больше; ноль, когда не сортируют
    pub z: f64,
    /// `Node::distance`
    pub distance: f64,
    /// номер узла по порядку появления
    pub id: u32,
}

/// Порядок непрозрачных.
pub type OpaqueSort = fn(&Item, &Item) -> Ordering;

fn near(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

fn by_order(a: &Item, b: &Item) -> Ordering {
    near(a.group_order, b.group_order).then(near(a.render_order, b.render_order))
}

fn by_order_then_near(a: &Item, b: &Item) -> Ordering {
    by_order(a, b).then(a.material_id.cmp(&b.material_id)).then(near(a.z, b.z)).then(a.id.cmp(&b.id))
}

fn by_order_then_far(a: &Item, b: &Item) -> Ordering {
    by_order(a, b).then(near(b.z, a.z)).then(a.id.cmp(&b.id))
}

struct Collector<'a> {
    store: &'a mut Store,
    layers: u32,
    is_sorted: bool,
    to_screen: Mat4,
    frustum: Frustum,
    opaque: Vec<Item>,
    transparent: Vec<Item>,
}

impl Collector<'_> {
    fn add(&mut self, item: Item) {
        let Some(material) = self.store.material(item.material).filter(|material| material.is_visible) else { return };
        let list = if material.is_transparent { &mut self.transparent } else { &mut self.opaque };
        list.push(Item { material_id: material.id, ..item });
    }

    fn visit(&mut self, key: NodeKey, order: f64) {
        let Some(node) = self.store.node(key).filter(|node| node.is_visible) else { return };
        let mut group_order = order;
        if node.layers & self.layers != 0 {
            match node.body {
                Body::Group { is_ordered: true } => group_order = node.render_order,
                Body::Group { .. } => {}
                Body::Mesh { geometry, .. } | Body::Points { geometry, .. } => self.visit_mesh(key, geometry, order),
            }
        }
        for at in 0..self.store[key].children.len() {
            self.visit(self.store[key].children[at], group_order);
        }
    }

    fn visit_mesh(&mut self, key: NodeKey, geometry: GeometryKey, group_order: f64) {
        let is_culled = self.store[key].is_culled;
        let Some(shape) = self.store.geometry_mut(geometry) else { return };
        if (is_culled || self.is_sorted) && shape.sphere.is_none() {
            shape.compute_sphere();
        }
        let sphere = shape.sphere;
        let node = &self.store[key];
        if is_culled && sphere.is_some_and(|sphere| !self.frustum.intersects_sphere(&sphere.transformed(&node.matrix_world))) {
            return;
        }
        let z = match sphere {
            Some(sphere) if self.is_sorted => (self.to_screen * (node.matrix_world * sphere.center.extend(1.))).z,
            _ => 0.,
        };
        let item = Item {
            node: key,
            geometry,
            material: node.materials()[0],
            material_id: 0,
            group: None,
            group_order,
            render_order: node.render_order,
            z,
            distance: node.distance,
            id: node.id,
        };
        if node.materials().len() == 1 {
            self.add(item);
            return;
        }
        for at in 0..self.store[geometry].groups.len() {
            let group = self.store[geometry].groups[at];
            if let Some(&material) = self.store[key].materials().get(group.material) {
                self.add(Item { material, group: Some(group), ..item });
            }
        }
    }
}

/// Сначала непрозрачное, затем прозрачное.
pub fn collect_items(store: &mut Store, roots: &[NodeKey], view: &View, is_sorted: bool, opaque_sort: Option<OpaqueSort>) -> Vec<Item> {
    let to_screen = view.to_screen();
    let frustum = Frustum::from_matrix(&to_screen, Depth::Symmetric);
    let (opaque, transparent) = (Vec::new(), Vec::new());
    let mut collector = Collector { store, layers: view.layers, is_sorted, to_screen, frustum, opaque, transparent };
    for &root in roots {
        collector.visit(root, 0.);
    }
    let Collector { mut opaque, mut transparent, .. } = collector;
    if is_sorted {
        opaque.sort_by(opaque_sort.unwrap_or(by_order_then_near));
        transparent.sort_by(by_order_then_far);
    }
    opaque.append(&mut transparent);
    opaque
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Attribute, Geometry, Material, Node};
    use shared::math::Vec3;

    fn create_scene(places: &[(f64, bool, f64)]) -> (Store, NodeKey, Vec<NodeKey>) {
        let mut store = Store::new();
        let scene = store.add_node(Node::scene());
        let geometry =
            store.add_geometry(Geometry::new().with("position", Attribute::vertices(vec![-1f32, 0., 0., 1., 0., 0., 0., 1., 0.], 3)));
        let solid = store.add_material(Material::new("", ""));
        let clear = store.add_material(Material::new("", "").with(|material| material.is_transparent = true));
        let nodes = places.iter().map(|&(z, is_clear, render_order)| {
            let node = Node::mesh(geometry, if is_clear { clear } else { solid });
            store.add_child(scene, Node { position: Vec3::new(0., 0., z), render_order, ..node })
        });
        let nodes = nodes.collect();
        store.update_world(scene, false);
        (store, scene, nodes)
    }

    fn collect(store: &mut Store, scene: NodeKey) -> Vec<NodeKey> {
        let view = View::perspective(60., 1., 0.1, 100., Mat4::IDENTITY);
        collect_items(store, &[scene], &view, true, None).iter().map(|item| item.node).collect()
    }

    #[test]
    fn collect_items_mixed_scene_draws_solid_near_first_then_clear_far_first() {
        // Arrange
        let (mut store, scene, nodes) = create_scene(&[(-5., true, 0.), (-20., false, 0.), (-10., true, 0.), (-8., false, 0.)]);

        // Act
        let drawn = collect(&mut store, scene);

        // Assert
        assert_eq!(drawn, [nodes[3], nodes[1], nodes[2], nodes[0]]);
    }

    #[test]
    fn collect_items_render_order_wins_over_distance() {
        // Arrange
        let (mut store, scene, nodes) = create_scene(&[(-5., false, 1.), (-20., false, 0.)]);

        // Act
        let drawn = collect(&mut store, scene);

        // Assert
        assert_eq!(drawn, [nodes[1], nodes[0]]);
    }

    #[test]
    fn collect_items_behind_camera_or_hidden_is_skipped() {
        // Arrange
        let (mut store, scene, nodes) = create_scene(&[(5., false, 0.), (-5., false, 0.), (-6., false, 0.)]);
        store[nodes[2]].is_visible = false;

        // Act
        let drawn = collect(&mut store, scene);

        // Assert
        assert_eq!(drawn, [nodes[1]]);
    }
}
