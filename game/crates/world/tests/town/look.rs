use std::sync::Arc;

use canvas::Studio;
use city::tiles::CityGenerator;
use gpu::scene::{MaterialKey, Numbers, Store};
use gpu::shaders::engine::page::shaders::common::{COMMON_LIB, COMMON_UNIFORMS};
use render::meshes::MeshKey;
use render::scene::Scene;
use render::settings::Setting;
use render::shared_uniforms::SharedUniforms;
use render::tiles::{DrawnTile, TileLayer};
use shared::digest::{Dice, Digest};
use shared::js;
use world::physics::ground::CityGround;
use world::town::{BuiltTile, Site, TileBuilder, TileJob, Town};

use crate::kit::{FULL_TURN, Walker, open_plan, print_of};

const TILES: [usize; 8] = [2362, 2427, 2428, 2429, 2492, 97, 2235, 3305];

/// Отдаёт заранее построенную плитку.
struct Delivery(Option<BuiltTile>);

impl TileBuilder for Delivery {
    fn idle(&self) -> usize {
        0
    }

    fn start(&mut self, _: TileJob) {}

    fn take_built(&mut self) -> Vec<BuiltTile> {
        self.0.take().into_iter().collect()
    }

    fn set_size(&mut self, _: usize) {}

    fn size(&self) -> usize {
        0
    }
}

fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

fn count(value: Option<usize>) -> f64 {
    value.filter(|&value| value != usize::MAX).map_or(-1.0, |value| value as f64)
}

fn finite(value: f64) -> f64 {
    if value.is_finite() { value } else { -1.0 }
}

fn print_material(digest: &mut Digest, store: &Store, material: Option<MaterialKey>) {
    let Some(material) = material else {
        digest.number(-1.0);
        return;
    };
    let (defines, vertex) = store[material].vertex().split_once(COMMON_UNIFORMS).unwrap();
    let (_, fragment) = store[material].fragment().split_once(COMMON_LIB).unwrap();
    digest.text(defines).numbers(&[vertex.len() as f64, fragment.len() as f64]);
}

fn print_mesh(digest: &mut Digest, scene: &Scene, key: MeshKey) {
    let mesh = &scene.meshes[key];
    for material in [Some(mesh.main), mesh.alternate, mesh.far] {
        print_material(digest, &scene.store, material);
    }
    let geometry = &scene.store[scene.store[mesh.node].geometry().unwrap()];
    let sphere = geometry.sphere.unwrap();
    let parts = mesh.parts;
    digest.numbers(&[
        count(geometry.index().map(|index| index.rows())),
        count(geometry.get("position").map(|places| places.count())),
        sphere.center.x,
        sphere.center.y,
        sphere.center.z,
        sphere.radius,
        flag(mesh.depth.is_some()),
        flag(mesh.is_reflected),
        flag(scene.store[mesh.main].is_transparent),
        scene.store[mesh.node].render_order,
        finite(mesh.reflection_distance),
        flag(mesh.is_ground),
        flag(mesh.has_levels),
        count(parts.map(|parts| parts.end)),
        count(parts.map(|parts| parts.middle_start)),
        count(parts.map(|parts| parts.far_start)),
        count(parts.and_then(|parts| parts.compact_end)),
        mesh.blocks.as_ref().map_or(-1.0, |blocks| blocks.top),
    ]);
    let starts = mesh.blocks.as_ref().map_or(&[][..], |blocks| &blocks.starts);
    digest.numbers(&starts.iter().map(|&start| start as f64).collect::<Vec<_>>());
}

fn print_copies(digest: &mut Digest, scene: &Scene, key: MeshKey, names: &[&str]) {
    let geometry = &scene.store[scene.store[scene.meshes[key].node].geometry().unwrap()];
    let copies = geometry.instances.unwrap() * 4;
    for name in names {
        match &*geometry.get(name).unwrap().buffer.numbers() {
            Numbers::F32(numbers) => digest.numbers(&numbers[..copies]),
            Numbers::I16(numbers) => digest.numbers(&numbers[..copies]),
            Numbers::U16(numbers) => digest.numbers(&numbers[..copies]),
            Numbers::U8(numbers) => digest.numbers(&numbers[..copies]),
            _ => panic!("таких чисел у копий не бывает"),
        };
    }
}

fn print_look(digest: &mut Digest, scene: &Scene, drawn: &DrawnTile, is_full: bool) {
    digest.number(drawn.meshes.len() as f64);
    for &key in &drawn.meshes {
        let mesh = &scene.meshes[key];
        let geometry = &scene.store[scene.store[mesh.node].geometry().unwrap()];
        digest.numbers(&[
            mesh.distance,
            flag(mesh.is_on),
            flag(mesh.is_swapped),
            f64::from(mesh.last_shadow_cascade.unwrap_or(-9)),
            flag(mesh.skips_far_reflection),
            count(geometry.instances),
            count(geometry.get("position").map(|places| places.count())),
        ]);
        digest.numbers(mesh.blocks.as_ref().map_or(&[][..], |blocks| &blocks.details));
        if is_full && mesh.has_levels && mesh.is_on {
            print_copies(digest, scene, key, &["iA", "iB"]);
        }
        let is_near_only = scene.graphics.device.is_mobile || scene.graphics.device.is_integrated;
        let is_cornice = scene.store[mesh.main].vertex().starts_with("#define CORN\n");
        if is_full && is_near_only && is_cornice && geometry.instances != Some(0) {
            print_copies(digest, scene, key, &["aE", "aY", "aC", "aF"]);
        }
    }
}

fn print_tile(digest: &mut Digest, town: &Town, scene: &mut Scene, job: TileJob) {
    let drawn = scene.tiles.layer(job.layer)[&(job.tile as i32)].clone();
    let [x, y, z, half] = drawn.cull_box.unwrap();
    digest.numbers(&[drawn.meshes.len() as f64, x, y, z, half]);
    for &mesh in &drawn.meshes {
        print_mesh(digest, scene, mesh);
    }
    if job.layer == TileLayer::City {
        let tile = &town.tiles[&job.tile];
        for obstacle in &tile.obstacles {
            let ([x, z], [width, depth]) = (obstacle.at, obstacle.half);
            digest.numbers(&[x, z, obstacle.angle, width, depth, obstacle.top]);
        }
        let parapets: Vec<f64> = town.parapets()[&job.tile]
            .iter()
            .flat_map(|wall| {
                let ([x0, y0], [x1, y1], [out_x, out_y]) = (wall.from, wall.to, wall.outward);
                [x0, y0, x1, y1, wall.thickness, wall.top, out_x, out_y]
            })
            .collect();
        digest.numbers(&tile.lamps).numbers(&tile.water_stairs).numbers(&parapets);
        return;
    }
    let street = &town.streets[&job.tile];
    let cars: Vec<f64> = street.props.parked.cars.iter().flat_map(|car| [car.x, car.z, car.yaw, car.look]).collect();
    digest.numbers(&street.vases.concat()).numbers(&street.loose).numbers(&street.seats).numbers(&cars);
    digest.numbers(&street.lights).numbers(street.solid_cells.as_deref().unwrap_or_default());
    for yard in &street.yards {
        digest.number(yard.road.width).numbers(&yard.road.points);
    }
}

#[test]
fn see_same_walk_shows_same_meshes_as_old_game() {
    // Arrange
    let mut generator = CityGenerator::new(Arc::new(open_plan()), Studio::fingerprint());
    let mut ground = CityGround::new(generator.plan().city.clone().into());
    let payloads: Vec<BuiltTile> = TILES
        .into_iter()
        .flat_map(|tile| {
            let houses = BuiltTile::City(Box::new(generator.building_tile(tile)));
            [houses, BuiltTile::Street(Box::new(generator.street_tile(tile)))]
        })
        .collect();
    let (mut dice, mut built, mut seen, mut walker) = (Dice::new(302), Digest::new(), Digest::new(), Walker::new());
    let (mut clock, mut looks, mut wet) = (0.0, 0, 0.0);
    walker.graphics.settings.choose(Setting::Mirrors, 0.0, 2);

    // Act
    for _ in 0..14 {
        walker.shuffle_device(&mut dice);
        let mut scene = Scene::new(SharedUniforms::default(), walker.graphics.clone(), None);
        scene.shared.wet.set(wet);
        let mut town = Town::new();
        if dice.below(2) > 0 {
            town.upgrade_walls(&mut scene);
        }
        for payload in &payloads {
            let job = payload.job();
            if job.layer == TileLayer::Detail && dice.below(4) == 0 {
                continue;
            }
            town.collect(&mut Delivery(Some(payload.clone())));
            town.assemble_first(&mut Site { scene: &mut scene, ground: &mut ground, guest: &mut () });
            scene.tiles.layer(job.layer)[&(job.tile as i32)].is_ready = dice.below(3) > 0;
            print_tile(&mut built, &town, &mut scene, job);
        }
        let [home_x, home_y] = town.tiles[dice.below(TILES.len() as u32) as usize].origin;
        let view = &mut walker.view;
        (view.x, view.y) = (home_x + dice.between(0.0, 500.0), home_y + dice.between(0.0, 500.0));
        let (mut angle, mut speed) = (0.0, 0.0);
        for step in 0..220 {
            if dice.below(25) == 0 {
                angle = dice.between(0.0, FULL_TURN);
                speed = [0.0, 1.5, 15.0, 60.0, 200.0][dice.below(5) as usize];
                view.eye_height = [1.7, 20.0, 35.0, 90.0, 200.0][dice.below(5) as usize];
            }
            if dice.below(40) == 0 {
                (view.x, view.y) = (home_x + dice.between(-900.0, 1400.0), home_y + dice.between(-900.0, 1400.0));
            }
            let elapsed = dice.between(8.0, 60.0);
            clock += elapsed;
            view.x += js::cos(angle) * speed * (elapsed / 1000.0);
            view.y += js::sin(angle) * speed * (elapsed / 1000.0);
            view.eye_height = js::max(1.7, view.eye_height + dice.between(-0.5, 0.5));
            if dice.below(70) == 0 {
                scene.graphics.requested = dice.below(4) as usize;
            }
            if dice.below(50) == 0 {
                wet = [0.0, 0.003, 0.5][dice.below(3) as usize];
                scene.shared.wet.set(wet);
            }
            if dice.below(50) == 0 {
                (view.sky.wetness, view.sky.winter) = (dice.unit(), dice.unit());
            }
            if dice.below(50) == 0 {
                let mirrors = f64::from(dice.below(4));
                let requested = scene.graphics.requested;
                scene.graphics.settings.choose(Setting::Mirrors, mirrors, requested);
            }
            view.is_jumping = dice.below(20) == 0;
            view.is_veiled = dice.below(40) == 0;
            if dice.below(60) == 0 {
                town.upgrade_walls(&mut scene);
            }
            if dice.below(50) == 0 {
                let tiles = &mut scene.tiles;
                tiles.city.values_mut().chain(tiles.detail.values_mut()).for_each(|tile| tile.is_ready = true);
                tiles.version += 1;
            }
            if dice.below(60) == 0 && !town.streets.is_empty() {
                let (&tile, _) = town.streets.get_index(dice.below(town.streets.len() as u32) as usize).unwrap();
                let job = TileJob { layer: TileLayer::Detail, tile };
                town.remove(&mut Site { scene: &mut scene, ground: &mut ground, guest: &mut () }, job);
            }
            scene.graphics.choose_lean();
            let is_new = town.see(&mut scene, view, clock);
            looks += i32::from(is_new);
            let shared = &scene.shared;
            seen.numbers(&[flag(is_new), shared.screen_mirrors.number(), shared.puddles.number(), scene.graphics.far_walls]);
            if is_new {
                for drawn in scene.tiles.city.values().chain(scene.tiles.detail.values()) {
                    print_look(&mut seen, &scene, drawn, step % 10 == 0);
                }
            }
        }
        walker.graphics = scene.graphics.clone();
        walker.graphics.is_lean = false;
        walker.graphics.far_walls = 260.0;
    }

    // Assert
    assert_eq!(built.hex(), print_of("built"));
    assert_eq!(looks, print_of("looks"));
    assert_eq!(seen.hex(), print_of("seen"));
}
