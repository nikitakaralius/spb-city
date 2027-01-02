//! Рисует то, что лежит на земле: ящики, рюкзаки, их свечение и гильзы.

use std::collections::HashMap;

use gpu::scene::{Attribute, Geometry};
use gpu::shaders::weapon::crates::shaders::{CRATE_FRAG, CRATE_VERT, FIND_GLOW_FRAG, FIND_GLOW_VERT};
use gpu::shaders::weapon::shaders::{SHELL_FRAG, SHELL_VERT};
use render::materials::MaterialOptions;
use render::scene::Scene;
use shared::js;
use shared::math::Vec3;

use super::bags;
use super::crates::{CrateKind, found};
use super::gun::Gun;
use super::models::{GunModels, Mesh, build_bag};
use super::shells::{self, build_case};
use crate::shots::{Instance, InstanceLayer};

const YELLOW: [f64; 3] = [1.0, 0.66, 0.12];
const GREEN: [f64; 3] = [0.12, 0.85, 0.36];
const BLUE: [f64; 3] = [0.1, 0.45, 1.0];
const ORANGE: [f64; 3] = [1.0, 0.34, 0.1];
/// Радиус свечения в метрах.
const GLOW_SIZE: f64 = 1.15;
const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

fn on_ground() -> MaterialOptions {
    MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::default() }
}

const fn color_of(kind: CrateKind) -> [f64; 3] {
    match kind {
        CrateKind::Weapon(_) => YELLOW,
        CrateKind::Medkit => GREEN,
        CrateKind::Module => BLUE,
    }
}

fn lie([x, y]: [f64; 2], height: f64, yaw: f64, size: f64) -> Instance {
    [[x, height, -y, yaw], [size, 0.0, 0.0, 0.0]]
}

pub(crate) fn glow([x, y]: [f64; 2], height: f64, [r, g, b]: [f64; 3]) -> Instance {
    [[x, height, -y, 0.0], [r, g, b, GLOW_SIZE]]
}

/// Одинаковые вещи на земле одной сеткой. Сетка собирается к первой вещи.
#[derive(Default)]
struct Pile(Option<(InstanceLayer, f64)>);

impl Pile {
    fn build(scene: &mut Scene, mesh: &Mesh, limit: usize) -> (InstanceLayer, f64) {
        let column = |from: usize| mesh.iter().flat_map(|vertex| vertex[from..from + 3].iter().map(|&value| value as f32)).collect();
        let [position, normal, color]: [Vec<f32>; 3] = [0, 3, 6].map(column);
        let geometry = Geometry::new()
            .with("position", Attribute::vertices(position, 3))
            .with("normal", Attribute::vertices(normal, 3))
            .with("color", Attribute::vertices(color, 3));
        let radius = mesh.iter().fold(0.0, |radius, vertex| js::max(radius, js::hypot(&vertex[..3])));
        (InstanceLayer::new(scene, geometry, limit, (CRATE_VERT, CRATE_FRAG), &on_ground()), radius)
    }

    fn show(&mut self, scene: &mut Scene, create_mesh: impl FnOnce() -> Mesh, limit: usize, instances: Vec<Instance>) {
        if self.0.is_none() && instances.is_empty() {
            return;
        }
        let (layer, radius) = self.0.get_or_insert_with(|| Self::build(scene, &create_mesh(), limit));
        layer.show_in_sight(scene, instances, *radius);
    }

    /// Собирает сетку заранее, пока игроку не до неё. false: она уже готова.
    fn prepare(&mut self, scene: &mut Scene, create_mesh: impl FnOnce() -> Mesh, limit: usize) -> bool {
        if self.0.is_some() {
            return false;
        }
        let (layer, radius) = self.0.insert(Self::build(scene, &create_mesh(), limit));
        layer.show_in_sight(scene, Vec::new(), *radius);
        true
    }
}

/// Мягкое свечение вокруг вещи и пятно на земле. Издалека и с парашюта его не видно.
#[derive(Default)]
pub(crate) struct GlowLayer(Option<InstanceLayer>);

impl GlowLayer {
    pub(crate) fn show(&mut self, scene: &mut Scene, limit: usize, spots: &[Instance]) {
        if self.0.is_none() && spots.is_empty() {
            return;
        }
        let layer = self.0.get_or_insert_with(|| {
            let corners: Vec<f32> = [0.0, 1.0].into_iter().flat_map(|kind| CORNERS.map(|[x, y]| [x, y, kind])).flatten().collect();
            let geometry =
                Geometry::new().with("position", Attribute::vertices(corners, 3)).with_index(vec![0u16, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
            let options = MaterialOptions { is_transparent: true, depth_write: false, render_order: 3.0, ..on_ground() };
            InstanceLayer::new(scene, geometry, limit, (FIND_GLOW_VERT, FIND_GLOW_FRAG), &options)
        });
        layer.show(scene, spots);
    }
}

#[derive(Default)]
struct ShellLayer(Option<InstanceLayer>);

impl ShellLayer {
    fn show(&mut self, scene: &mut Scene, instances: &[Instance]) {
        if self.0.is_none() && instances.is_empty() {
            return;
        }
        let layer = self.0.get_or_insert_with(|| {
            let case = build_case();
            let flat = |list: &[Vec3]| list.iter().flat_map(|one| one.to_array()).map(|value| value as f32).collect::<Vec<f32>>();
            let geometry = Geometry::new()
                .with("position", Attribute::vertices(flat(&case.position), 3))
                .with("normal", Attribute::vertices(flat(&case.normal), 3))
                .with("base", Attribute::vertices(case.base.iter().map(|&value| value as f32).collect::<Vec<f32>>(), 1));
            InstanceLayer::new(scene, geometry, shells::LIMIT, (SHELL_VERT, SHELL_FRAG), &on_ground())
        });
        layer.show(scene, instances);
    }
}

/// Всё, что от оружия лежит на земле.
#[derive(Default)]
pub struct GroundLayers {
    crates: HashMap<CrateKind, Pile>,
    crate_glow: GlowLayer,
    bags: Pile,
    open_bag: Pile,
    bag_glow: GlowLayer,
    shells: ShellLayer,
}

impl GroundLayers {
    /// Что может лежать в ящике.
    fn kinds() -> impl Iterator<Item = CrateKind> {
        found().map(CrateKind::Weapon).chain([CrateKind::Medkit, CrateKind::Module])
    }

    fn show_crates(&mut self, scene: &mut Scene, gun: &Gun, models: &GunModels, player: [f64; 2]) {
        let (is_shown, limit) = (gun.is_loot_shown(), gun.crates.limit());
        if gun.is_battle && !is_shown {
            Self::kinds().any(|kind| self.crates.entry(kind).or_default().prepare(scene, || models.crate_mesh(kind), limit));
        }
        for kind in Self::kinds() {
            let seen = gun.crates.drawn(player).filter(|(one, _)| is_shown && one.kind == kind);
            let instances = seen.map(|(one, size)| lie([one.place.x, one.place.y], one.place.height, one.place.yaw, size)).collect();
            self.crates.entry(kind).or_default().show(scene, || models.crate_mesh(kind), limit, instances);
        }
        if gun.is_battle {
            let lit = gun.crates.all().filter(|_| is_shown).filter_map(|one| Some((one.place, color_of(gun.useful_in(one)?))));
            let spots: Vec<Instance> = lit.map(|(place, color)| glow([place.x, place.y], place.height, color)).collect();
            self.crate_glow.show(scene, limit, &spots);
        }
    }

    fn show_bags(&mut self, scene: &mut Scene, gun: &Gun) {
        let opened = gun.search.store();
        let lying = |is_open: bool| {
            let some = gun.bags.drawn().filter(move |bag| (Some(bag.number) == opened) == is_open);
            some.map(|bag| lie([bag.x, bag.y], bag.height, bag.yaw(), 1.0)).collect()
        };
        self.bags.show(scene, || build_bag(false), bags::LIMIT, lying(false));
        self.open_bag.show(scene, || build_bag(true), 1, lying(true));
        let useful = gun.bags.drawn().filter(|bag| gun.is_useful(bag));
        let spots: Vec<Instance> = useful.map(|bag| glow([bag.x, bag.y], bag.height, ORANGE)).collect();
        self.bag_glow.show(scene, bags::LIMIT, &spots);
    }

    /// `player`: где стоит игрок в осях города.
    pub fn show(&mut self, scene: &mut Scene, gun: &Gun, models: &GunModels, player: [f64; 2]) {
        self.show_crates(scene, gun, models, player);
        self.show_bags(scene, gun);
        self.shells.show(scene, &gun.shells.instances());
    }
}
