//! Опоры ЛЭП и башенные краны: далеко видны, поэтому у них два уровня подробности.

use render::instances::DynamicInstances;
use render::scene::Scene;
use shared::geometry::PropMesh;
use shared::math::length2;

use super::InstanceLists;
use super::struts::{Lattice, add_strut, square};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TowerKind {
    PowerPylon,
    TowerCrane,
}

impl TowerKind {
    pub fn build(self, is_low_detail: bool) -> PropMesh {
        let mut mesh = PropMesh::default();
        match self {
            Self::PowerPylon => draw_power_pylon(&mut mesh, is_low_detail),
            Self::TowerCrane => draw_tower_crane(&mut mesh, is_low_detail),
        }
        mesh
    }
}

fn draw_power_pylon(mesh: &mut PropMesh, is_low_detail: bool) {
    let steel = [0.27, 0.29, 0.3, 0.0];
    let insulator = [0.2, 0.26, 0.22, 0.0];
    let neck = square([0.0, 19.0, 0.0], 0.85);
    let head = square([0.0, 33.0, 0.0], 0.45);
    let legs = Lattice { bottom: square([0.0; 3], 2.6), top: neck, sections: [5, 3], radius: 0.11, color: steel };
    legs.draw(mesh, is_low_detail);
    Lattice { bottom: neck, top: head, sections: [5, 3], radius: 0.09, color: steel }.draw(mesh, is_low_detail);
    for corner in head {
        add_strut(mesh, corner, [0.0, 37.0, 0.0], if is_low_detail { 0.18 } else { 0.08 }, steel);
    }
    for [height, arm] in [[20.0, 4.4], [25.5, 6.4], [31.0, 4.0]] {
        for side in [1.0, -1.0] {
            let tip = [side * arm, height, 0.0];
            add_strut(mesh, [0.0, height, -0.5], tip, if is_low_detail { 0.2 } else { 0.08 }, steel);
            if !is_low_detail {
                add_strut(mesh, [0.0, height, 0.5], tip, 0.08, steel);
            }
            add_strut(mesh, [0.0, height + 2.0, 0.0], tip, if is_low_detail { 0.16 } else { 0.07 }, steel);
            if !is_low_detail {
                let profile = [[0.13, 0.0], [0.16, 0.3], [0.1, 0.8], [0.16, 1.2], [0.03, 1.7]];
                mesh.cylinder([side * arm, height - 1.7, 0.0], &profile, insulator, 6, [1.0, 1.0]);
            }
        }
    }
}

fn draw_tower_crane(mesh: &mut PropMesh, is_low_detail: bool) {
    let yellow = [0.72, 0.47, 0.05, 0.0];
    let dark_steel = [0.16, 0.17, 0.18, 0.0];
    let jib = |x: f64, half_size: f64| {
        let top = 64.0 + half_size * 1.7;
        [[x, 64.0, -half_size], [x, 64.0, half_size], [x, top, half_size * 0.2], [x, top, -half_size * 0.2]]
    };
    let cable_radius = if is_low_detail { 0.12 } else { 0.05 };
    mesh.block([0.0; 3], [5.6, 1.0, 5.6], [0.36, 0.35, 0.33, 0.0]);
    let mast = Lattice {
        bottom: square([0.0, 1.0, 0.0], 0.95),
        top: square([0.0, 62.0, 0.0], 0.95),
        sections: [22, 8],
        radius: 0.12,
        color: yellow,
    };
    mast.draw(mesh, is_low_detail);
    mesh.block([0.0, 62.0, 0.0], [2.6, 1.4, 2.6], dark_steel);
    mesh.block([1.7, 62.6, 1.6], [1.7, 2.1, 1.5], [0.62, 0.63, 0.62, 0.0]);
    mesh.block([2.56, 63.2, 1.6], [0.06, 1.2, 1.3], [0.05, 0.07, 0.09, 0.0]);
    Lattice { bottom: jib(1.2, 0.8), top: jib(52.0, 0.5), sections: [20, 8], radius: 0.09, color: yellow }.draw(mesh, is_low_detail);
    Lattice { bottom: jib(-1.2, 0.8), top: jib(-15.0, 0.8), sections: [6, 3], radius: 0.09, color: yellow }.draw(mesh, is_low_detail);
    let head =
        Lattice { bottom: square([0.0, 63.4, 0.0], 0.9), top: square([0.0, 72.0, 0.0], 0.2), sections: [4, 2], radius: 0.1, color: yellow };
    head.draw(mesh, is_low_detail);
    add_strut(mesh, [0.0, 72.0, 0.0], [34.0, 65.0, 0.0], cable_radius, dark_steel);
    add_strut(mesh, [0.0, 72.0, 0.0], [-14.0, 65.0, 0.0], cable_radius, dark_steel);
    mesh.block([-13.4, 61.6, 0.0], [3.0, 2.8, 1.4], [0.4, 0.4, 0.38, 0.0]);
    add_strut(mesh, [30.0, 64.0, 0.0], [30.0, 34.0, 0.0], if is_low_detail { 0.1 } else { 0.035 }, dark_steel);
    mesh.block([30.0, 33.0, 0.0], [0.6, 1.1, 0.4], [0.55, 0.07, 0.05, 0.0]);
    mesh.block([30.0, 63.4, 0.0], [1.6, 0.5, 1.2], dark_steel);
    mesh.block([52.0, 64.4, 0.0], [0.35, 0.35, 0.35], [1.0, 0.08, 0.05, 0.95]);
}

/// Где на карте стоит башня.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerSpot {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub scale: f64,
}

/// Как давно раскладывали башни по уровням.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    at: [f64; 2],
    quality: usize,
}

/// Все башни одного вида.
#[derive(Debug)]
pub struct Towers {
    spots: Vec<TowerSpot>,
    /// Для каждого качества: докуда подробная модель и докуда башню вообще видно.
    limits: Vec<[f64; 2]>,
    levels: [DynamicInstances; 2],
    layout: Option<Layout>,
}

/// Раскладывает башни по двум уровням вокруг точки карты.
pub fn split_towers(spots: &[TowerSpot], [x, y]: [f64; 2], [near, far]: [f64; 2]) -> [InstanceLists; 2] {
    let mut lists = [InstanceLists::default(), InstanceLists::default()];
    for spot in spots {
        let distance = length2(spot.x - x, spot.y - y);
        if distance > far {
            continue;
        }
        let list = &mut lists[usize::from(distance >= near)];
        list.push([spot.x, 0.0, -spot.y, spot.heading], [spot.scale, spot.scale, spot.scale, 0.5]);
    }
    lists
}

impl Towers {
    pub fn new(scene: &mut Scene, kind: TowerKind, spots: Vec<TowerSpot>, limits: Vec<[f64; 2]>) -> Self {
        let levels = [false, true].map(|is_low_detail| {
            let instances = DynamicInstances::of_prop(scene, &kind.build(is_low_detail), spots.len());
            let mesh = &mut scene.meshes[instances.mesh];
            mesh.is_on = false;
            mesh.last_shadow_cascade = Some(if is_low_detail { 0 } else { 1 });
            instances
        });
        Self { spots, limits, levels, layout: None }
    }

    /// Перекладывает башни, когда игрок отошёл на 40 метров или сменилось качество.
    pub fn update(&mut self, scene: &mut Scene, at: [f64; 2], quality: usize) {
        let is_fresh = self.layout.is_some_and(|last| last.quality == quality && length2(at[0] - last.at[0], at[1] - last.at[1]) < 40.0);
        if is_fresh {
            return;
        }
        self.layout = Some(Layout { at, quality });
        for (instances, lists) in self.levels.iter().zip(split_towers(&self.spots, at, self.limits[quality])) {
            instances.places.write(0, &lists.places);
            instances.params.write(0, &lists.params);
            instances.set_count(scene, lists.len());
            scene.meshes[instances.mesh].is_on = !lists.is_empty();
        }
    }
}
