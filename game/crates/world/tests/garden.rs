//! Сверка раскладки и отбора растений вокруг игрока со старой игрой бит в бит.
//! Отпечатки снимает `game/tools/garden-reference.ts`.

use std::path::Path;

use city::tiles::{Plant, tile_origin};
use gpu::scene::{PixelFormat, Pixels, Texture, WHOLE};
use render::device::Device;
use render::frame_view::FrameView;
use render::occlusion::HorizonOcclusion;
use render::pass::{PassKind, PassLook};
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, Setting, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sight::Sides;
use render::tiles::DrawnTile;
use serde_json::{Value, json};
use shared::city::{Buildings, City, tile_index_at};
use shared::digest::{Dice, Digest};
use world::props::greenery::{GreenLand, GreenMoment, Greenery};

const PASSES: [(PassKind, usize); 3] = [(PassKind::Main, 0), (PassKind::Shadow, 0), (PassKind::Shadow, 1)];

fn open_city() -> City {
    let read = |name: &str| std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/data").join(name)).unwrap();
    City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap()
}

fn open_scene() -> Scene {
    let device = Device::recognize("Apple M4", false);
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1.0 };
    let graphics = Graphics::new(device, Care::new(0), GraphicsSettings::new(home, 2), 2);
    Scene::new(SharedUniforms::default(), graphics, None)
}

struct Land<'a> {
    city: &'a City,
    vases: &'a [(usize, Vec<[f64; 5]>)],
}

impl GreenLand for Land<'_> {
    fn buildings(&self) -> &Buildings {
        &self.city.buildings
    }

    fn vases(&self, tile: usize) -> Option<&[[f64; 5]]> {
        self.vases.iter().find(|known| known.0 == tile).map(|known| known.1.as_slice())
    }

    /// Газоны полосами наискосок.
    fn is_lawn(&self, x: f64, y: f64) -> bool {
        (((x + y * 0.3) / 23.0).floor() + ((y - x * 0.2) / 31.0).floor()) % 3.0 != 0.0
    }
}

/// Прогулка, те же случайные числа в том же порядке, что в скрипте.
struct Walk<'a> {
    city: &'a City,
    dice: Dice,
    scene: Scene,
    greenery: Greenery,
    vases: Vec<(usize, Vec<[f64; 5]>)>,
    view: FrameView,
    now: f64,
    planes: [[[f64; 4]; 6]; 3],
    prints: Vec<String>,
    counts: Vec<usize>,
}

impl<'a> Walk<'a> {
    fn new(city: &'a City) -> Self {
        let mut scene = open_scene();
        let greenery = Greenery::new(&mut scene, false);
        let dot = scene.store.add_texture(Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(vec![0; 4])));
        greenery.impostor_atlas().set(dot);
        Self {
            city,
            dice: Dice::new(21),
            scene,
            greenery,
            vases: vec![],
            view: FrameView { x: 1010.0, y: 480.0, ..FrameView::default() },
            now: 0.0,
            planes: [[[0.0; 4]; 6]; 3],
            prints: vec![],
            counts: vec![],
        }
    }

    fn add_tile(&mut self, x: f64, y: f64, count: usize) -> usize {
        let tile = tile_index_at(x, y).unwrap();
        let dice = &mut self.dice;
        let plants: Vec<_> = (0..count)
            .map(|_| {
                let (x, z) = (dice.between(0.0, 500.0), dice.between(-500.0, 0.0));
                Plant { x, z, height: dice.between(0.0, 20.0), variant: dice.unit() }
            })
            .collect();
        self.greenery.add_tile(&mut self.scene, tile, tile_origin(tile), &plants);
        self.scene.tiles.city.insert(tile as i32, DrawnTile::default());
        tile
    }

    fn make_ready(&mut self, tile: usize) {
        self.scene.tiles.city[&(tile as i32)].is_ready = true;
    }

    fn add_vases(&mut self, tile: usize) {
        let dice = &mut self.dice;
        let vase = |_| {
            let (x, z) = (dice.between(0.0, 500.0), dice.between(-500.0, 0.0));
            [x, z, dice.between(0.5, 1.0), 0.4, dice.unit()]
        };
        let vases = (0..12).map(vase).collect();
        self.vases.push((tile, vases));
    }

    fn turn_planes(&mut self, pass: usize, is_nudge: bool) {
        let dice = &mut self.dice;
        for plane in &mut self.planes[pass] {
            if is_nudge {
                plane.iter_mut().for_each(|side| *side += dice.between(-0.004, 0.004));
                continue;
            }
            let (x, y, z) = (dice.between(-1.0, 1.0), dice.between(-0.3, 0.3), dice.between(-1.0, 1.0));
            let size = (x * x + y * y + z * z).sqrt();
            let [a, b, c] = [x / size, y / size, z / size];
            let eye = a * self.view.x + b * self.view.camera_height - c * self.view.y;
            *plane = [a, b, c, -eye + dice.between(0.0, 60.0)];
        }
    }

    fn step(&mut self, quality: usize) {
        self.scene.graphics.settings.choose(Setting::Trees, quality as f64, 2);
        let land = Land { city: self.city, vases: &self.vases };
        let moment = GreenMoment { view: &self.view, land: &land, now: self.now, is_smooth: false };
        self.greenery.lay_out(&mut self.scene, &moment);
        self.note();
    }

    fn note(&mut self) {
        let scene = &mut self.scene;
        let mut print = Digest::new();
        let mut shown = 0;
        let keys = scene.meshes.loose().to_vec();
        let values = self.greenery.plant_uniforms();
        let vec3 = |name: &str| values.get(name).unwrap().vec3().to_array();
        let center = values.get("uAn").unwrap().vec4().to_array();
        print.numbers(&center.into_iter().chain(["uAp", "uLr", "uO"].into_iter().flat_map(vec3)).collect::<Vec<_>>());
        let occlusion = HorizonOcclusion::new(None);
        for key in keys {
            let mesh = &scene.meshes[key];
            let (is_on, has_levels, cascade) = (mesh.is_on, mesh.has_levels, mesh.last_shadow_cascade.unwrap());
            let geometry = scene.store[mesh.node].geometry().unwrap();
            let (sphere, range) = (scene.store[geometry].sphere.unwrap(), scene.store[geometry].draw_range);
            let count = if range.count == WHOLE { -1.0 } else { range.count as f64 };
            let center = sphere.center;
            let on = f64::from(u8::from(is_on));
            print.numbers(&[on, center.x, center.y, center.z, sphere.radius, range.start as f64, count, f64::from(cascade)]);
            if !is_on || has_levels {
                continue;
            }
            let mut cut = scene.meshes[key].cut.take().unwrap();
            for (pass, (kind, cascade)) in PASSES.into_iter().enumerate() {
                let look = PassLook { kind, cascade, sides: Sides(self.planes[pass]), occlusion: &occlusion };
                let is_drawn = cut(&look, &mut scene.store);
                print.number(f64::from(u8::from(is_drawn)));
                if !is_drawn {
                    continue;
                }
                let drawn = &scene.store[geometry];
                let count = drawn.instances.unwrap();
                shown += count;
                print.number(count as f64);
                for name in ["iA", "iB"] {
                    let numbers = drawn.get(name).unwrap().buffer.numbers();
                    print.numbers(&(0..count * 4).map(|at| numbers.get(at)).collect::<Vec<_>>());
                }
            }
            scene.meshes[key].cut = Some(cut);
        }
        self.counts.push(shown);
        self.prints.push(print.hex());
    }
}

#[test]
fn walk_through_garden_shows_same_plants_as_old_game() {
    // Arrange
    let reference: Value = serde_json::from_str(include_str!("garden.json")).unwrap();
    let city = open_city();
    let mut walk = Walk::new(&city);

    // Act
    let first = [[1100.0, 700.0], [600.0, 700.0], [1100.0, 200.0]].map(|[x, y]| walk.add_tile(x, y, 900));
    (0..3).for_each(|pass| walk.turn_planes(pass, false));
    walk.step(1);
    first.iter().for_each(|&tile| walk.make_ready(tile));
    walk.scene.tiles.version += 1;
    walk.step(1);
    first.iter().for_each(|&tile| walk.add_vases(tile));
    for i in 0..60 {
        walk.now += if i % 7 == 3 { 400.0 } else { 90.0 };
        walk.view.x += walk.dice.between(-1.5, 2.0);
        walk.view.y += walk.dice.between(-1.5, 2.5);
        walk.view.eye_height = if i > 45 { f64::from(i) * 3.0 } else { 1.7 };
        walk.view.camera_height = walk.view.eye_height;
        match i {
            20 => (walk.view.x, walk.view.y) = (walk.view.x - 300.0, walk.view.y + 150.0),
            25 => {
                let extra = walk.add_tile(600.0, 200.0, 2500);
                walk.make_ready(extra);
                walk.add_vases(extra);
                walk.scene.tiles.version += 1;
            }
            30 => {
                walk.greenery.remove_tile(first[1]);
                walk.scene.tiles.version += 1;
            }
            _ => {}
        }
        (0..3).for_each(|pass| walk.turn_planes(pass, (i as usize + pass) % 4 != 0));
        walk.step(if i < 35 {
            1
        } else if i < 42 {
            2
        } else {
            0
        });
    }
    (walk.view.x, walk.view.y, walk.view.eye_height, walk.view.camera_height) = (30.0, -7000.0, 600.0, 600.0);
    walk.step(2);

    // Assert
    assert_eq!(json!(walk.counts), reference["counts"]);
    assert_eq!(json!(walk.prints), reference["steps"]);
}
