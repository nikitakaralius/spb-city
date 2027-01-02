//! Отбор сеток для проходов против старой игры: эталон снимает game/tools/frame-reference.ts.

use super::*;
use crate::camera::{Camera, Lens};
use crate::device::Device;
use crate::frame_view::FrameView;
use crate::pass::{Casters, Pass, PassKind};
use crate::quality::{Care, Graphics};
use crate::scene::Scene;
use crate::settings::{GraphicsSettings, SettingsHome};
use crate::shared_uniforms::SharedUniforms;
use crate::tiles::DrawnTile;
use gpu::scene::{Attribute, Geometry};
use serde_json::Value;
use shared::city::City;
use shared::digest::{Dice, Digest};
use shared::math::{Sphere, Vec3};
use std::sync::{Arc, LazyLock};

static CITY: LazyLock<Arc<City>> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Arc::new(City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap())
});

const PLAYER: [f64; 2] = [300., -200.];

/// Материалы, по которым видно, что выбрал проход.
struct Palette {
    depths: Vec<MaterialKey>,
    /// простой, дальний, запасной, для слабых
    roles: Vec<MaterialKey>,
}

impl Palette {
    fn new(scene: &mut Scene) -> Self {
        let mut make = |count| {
            let options = MaterialOptions::default();
            (0..count).map(|_| scene.create_material((GENERIC_VERT, INSTANCED_FRAG), &Uniforms::new(), &options)).collect()
        };
        Self { depths: make(6), roles: make(4) }
    }

    /// Те же номера, что в эталоне; основной материал у каждой сетки свой.
    fn number(&self, material: MaterialKey) -> f64 {
        let find = |list: &[MaterialKey]| list.iter().position(|&known| known == material).map(|at| at as f64);
        find(&self.depths).or_else(|| find(&self.roles).map(|at| 101. + at)).unwrap_or(100.)
    }
}

fn chance(dice: &mut Dice, one: u32) -> bool {
    dice.below(one) == 0
}

fn add_random_mesh(scene: &mut Scene, palette: &Palette, dice: &mut Dice) -> MeshKey {
    let vertex = [GENERIC_VERT, WALL_VERT, PERSON_VERT, CAR_VERT][dice.below(4) as usize];
    let geometry = scene.store.add_geometry(Geometry::new().with("aP", Attribute::vertices(vec![0f32; 12], 4)));
    let key = scene.add_mesh(geometry, (vertex, INSTANCED_FRAG), &Uniforms::new(), &MaterialOptions::default());
    let mesh = &mut scene.meshes[key];
    let geometry = &mut scene.store[geometry];
    (mesh.is_on, mesh.is_uploaded) = (!chance(dice, 10), !chance(dice, 20));
    if chance(dice, 3) {
        geometry.instances = Some(dice.below(3) as usize);
        (mesh.is_instanced, mesh.has_instance_data) = (true, chance(dice, 2));
    }
    mesh.depth = if chance(dice, 5) { None } else { Some(palette.depths[dice.below(6) as usize]) };
    (mesh.is_sky, mesh.is_hidden, mesh.has_levels) = (chance(dice, 40), chance(dice, 20), chance(dice, 10));
    mesh.last_shadow_cascade = [None, None, Some(-1), Some(0), Some(1), Some(2)][dice.below(6) as usize];
    (mesh.is_reflected, mesh.distance, mesh.skips_far_reflection) = (!chance(dice, 5), dice.between(0., 1500.), chance(dice, 4));
    mesh.reflection_distance = if chance(dice, 2) { dice.between(0., 1500.) } else { f64::INFINITY };
    mesh.sort_rank = f64::from(dice.below(4)) * 1e8 + f64::from(dice.below(20)) * 1e6;
    let center = Vec3::new(PLAYER[0] + dice.between(-500., 500.), dice.between(0., 40.), -PLAYER[1] + dice.between(-500., 500.));
    let radius = dice.between(0.1, 60.);
    geometry.sphere = Some(Sphere { center, radius });
    let Vec3 { x, y, z } = center;
    mesh.bounds = chance(dice, 2).then_some([x - radius, x + radius, y - 3., y + 3., z - radius, z + radius]);
    if chance(dice, 2) {
        let [end, middle_start, far_start] = [6, 3, 5].map(|count| dice.below(count) as usize * 30);
        let compact_end = chance(dice, 2).then(|| dice.below(4) as usize * 30);
        mesh.parts = Some(DrawParts { end, middle_start, far_start, compact_end });
    }
    mesh.is_swapped = chance(dice, 4);
    if chance(dice, 5) {
        let mut blocks =
            Blocks { center: [x, -z], top: dice.between(5., 60.), details: std::array::from_fn(|_| dice.below(3) as u8), starts: vec![0] };
        for at in 1..34 {
            blocks.starts.push(blocks.starts[at - 1] + dice.below(3) as usize * 30);
        }
        mesh.blocks = Some(blocks);
    }
    mesh.is_merged = chance(dice, 8);
    mesh.lite = (!chance(dice, 3)).then_some(palette.roles[0]);
    mesh.far = chance(dice, 2).then_some(palette.roles[1]);
    if chance(dice, 3) {
        mesh.alternate = if chance(dice, 4) { mesh.lite } else { Some(palette.roles[2]) };
    }
    mesh.weak = chance(dice, 4).then_some(Weak::Made(palette.roles[3]));
    mesh.is_ground = chance(dice, 4);
    mesh.origin = Some(Uniform::new(center));
    key
}

struct Case {
    name: &'static str,
    device: Device,
    level: usize,
    economy: u8,
}

fn make_scene(case: &Case, dice: &mut Dice) -> (Scene, Palette, Vec<MeshKey>) {
    let mut care = Care::new(0);
    if case.name == "weakPhone" {
        care.weaken();
    }
    let home = SettingsHome { is_mobile: case.device.is_mobile, has_full_effects: true, pixel_ratio: 1. };
    let mut graphics = Graphics::new(case.device, care, GraphicsSettings::new(home, case.level), case.level);
    graphics.economy = case.economy;
    graphics.choose_lean();
    let mut scene = Scene::new(SharedUniforms::default(), graphics, Some(Arc::clone(&CITY)));
    scene.size = (1920, 1200);
    let palette = Palette::new(&mut scene);
    let mut pool: Vec<MeshKey> = (0..150).map(|_| add_random_mesh(&mut scene, &palette, dice)).collect();
    scene.water = Some(pool[3]);
    let mut add_tile = |scene: &mut Scene, dice: &mut Dice| {
        let origin = PLAYER.map(|at| at + dice.between(-1500., 1000.));
        let half = dice.between(5., 40.);
        let known = scene.meshes.loose().len();
        (0..10).for_each(|_| {
            add_random_mesh(scene, &palette, dice);
        });
        let meshes = scene.meshes.claim_since(known);
        pool.extend(&meshes);
        let (top, is_ready) = (dice.between(0., 40.), !chance(dice, 8));
        let cull_box = (!chance(dice, 10)).then_some([origin[0] + 250., half, -(origin[1] + 250.), half]);
        DrawnTile { origin, cull_box, is_ready, is_occluded: false, top, wall: Some(meshes[0]), meshes }
    };
    for number in 0..24 {
        let tile = add_tile(&mut scene, dice);
        scene.tiles.city.insert(number, tile);
    }
    for number in [0, 3, 6, 9, 100] {
        let tile = add_tile(&mut scene, dice);
        scene.tiles.detail.insert(number, tile);
    }
    (scene, palette, pool)
}

fn whole(count: usize) -> f64 {
    if count == usize::MAX { f64::INFINITY } else { count as f64 }
}

fn describe(scene: &Scene, palette: &Palette, pool: &[MeshKey], drawn: &[MeshKey], log: &mut Digest) {
    for key in drawn {
        let node = &scene.store[scene.meshes[*key].node];
        let Body::Mesh { geometry, materials } = &node.body else { panic!("это сетка") };
        let geometry = &scene.store[*geometry];
        let mut numbers = vec![pool.iter().position(|known| known == key).unwrap() as f64, palette.number(materials[0])];
        numbers.extend([f64::from(u8::from(materials.len() > 1)), geometry.draw_range.start as f64, whole(geometry.draw_range.count)]);
        numbers.extend(geometry.groups.iter().flat_map(|group| [group.start as f64, group.count as f64]));
        log.numbers(&numbers);
    }
}

/// Триста проходов с разных мест: что нарисовали, в каком порядке, чем и какие участки.
fn run(case: &Case) -> (String, u64) {
    let (mut dice, mut log) = (Dice::new(19), Digest::new());
    let (mut scene, palette, pool) = make_scene(case, &mut dice);
    let mut total = 0;
    for _ in 0..300 {
        let height = if chance(&mut dice, 3) { dice.between(20., 80.) } else { dice.between(1., 6.) };
        let view = FrameView { x: PLAYER[0], y: PLAYER[1], eye_height: height, camera_height: height, ..FrameView::default() };
        let mut camera = Camera::new(Lens::Perspective { fov: 60., aspect: 1.6 }, 0.12, 14000.);
        camera.position = Vec3::new(PLAYER[0] + dice.between(-30., 30.), height, -PLAYER[1] + dice.between(-30., 30.));
        camera.set_angles([dice.between(-0.6, 0.3), dice.between(-4., 4.), 0.]);
        camera.update();
        scene.shared.to_screen.set(camera.to_screen());
        scene.graphics.far_ground = if chance(&mut dice, 2) { 60. } else { -1. };
        let kind = [PassKind::Main, PassKind::Mirror, PassKind::Shadow][dice.below(3) as usize];
        let cascade = dice.below(3) as usize;
        let casters = [Casters::All, Casters::Still, Casters::Moving][dice.below(3) as usize];
        let casters = if kind == PassKind::Shadow { casters } else { Casters::All };
        let drawn = scene.select(&mut Pass { kind, cascade, casters, ..Pass::main(&camera.view(), 60.) }, &view);
        let walls = if kind == PassKind::Main { scene.prepass_nodes() } else { vec![] };
        let count = walls.len() + drawn.len();
        total += count as u64;
        log.number(count as f64);
        for wall in walls {
            let owner = pool.iter().position(|&key| scene.meshes[key].prepass == Some(wall)).unwrap();
            log.numbers(&[-1., owner as f64]);
        }
        describe(&scene, &palette, &pool, &drawn, &mut log);
    }
    (log.hex(), total)
}

#[test]
fn select_random_scene_draws_same_meshes_in_same_order_as_old_game() {
    // Arrange
    let reference: Value = serde_json::from_str(include_str!("../../tests/frame.json")).unwrap();
    let phone = Device { is_mobile: true, ..Device::default() };
    let weak_desktop = Device { is_integrated: true, ..Device::default() };
    let cases = [
        Case { name: "weakPhone", device: phone, level: 0, economy: 2 },
        Case { name: "phone", device: phone, level: 1, economy: 0 },
        Case { name: "light", device: weak_desktop, level: 0, economy: 0 },
        Case { name: "tired", device: weak_desktop, level: 1, economy: 1 },
        Case { name: "high", device: Device::default(), level: 2, economy: 0 },
    ];

    // Act
    let results = cases.each_ref().map(|case| (case.name, run(case)));

    // Assert
    let expected = cases.each_ref().map(|case| {
        let name = format!("select.{}", case.name);
        (case.name, (reference[&name].as_str().unwrap().to_owned(), reference[format!("{name}.drawn")].as_u64().unwrap()))
    });
    assert_eq!(results, expected);
}
