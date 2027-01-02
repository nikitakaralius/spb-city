//! Сверка воды, брызг и травы со старой игрой бит в бит. Отпечатки снимает `game/tools/water-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod support;

use gpu::scene::{Geometry, GeometryKey, NodeKey, Store, TargetKey, TargetOptions};
use gpu::shaders::engine::page::shaders::lite::LITE_WATER_FRAG;
use render::device::Device;
use render::far_ground::WaterMask;
use render::grass::{GrassField, GrassLand, grass_tuft};
use render::instances::prop_geometry;
use render::meshes::MeshKey;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::time_of_day::{Sky, TimeOfDay};
use render::water::spray::{FloodedCity, Moment, WaterSpray};
use render::water::{
    PanoramaFrame, PierWake, Sea, SeaMap, Vessel, VesselPose, WaterBox, WaterBoxes, WaterFrame, WaterStage, WaterSurface, WaterViewer,
    lamp_glint_fragment, sea_mesh, water_fragment, water_vertex,
};
use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, Road, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, tile_index_at};
use shared::digest::{Dice, Digest};
use shared::js;
use shared::math::{Vec3, clamp};
use shared::random::SeededRandom;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;
use support::*;

const REFERENCE: &str = include_str!("water.json");

static CITY: LazyLock<City> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap()
});

fn note_geometry(digest: &mut Digest, geometry: &Geometry) {
    geometry.attributes().for_each(|(_, attribute)| note_buffer(digest, &attribute.buffer));
    match geometry.index() {
        Some(index) => note_buffer(digest, index),
        None => _ = digest.numbers::<f64>(&[]),
    }
}

fn hills(x: f64, y: f64, step: f64) -> f64 {
    js::sin(x / step) + js::cos(y / step)
}

fn place_in_tile(tile: usize, dice: &mut Dice) -> [f64; 2] {
    let x = CITY_MIN_X + ((tile % TILE_COLUMNS) as f64 + dice.unit()) * TILE_SIZE;
    [x, CITY_MIN_Y + ((tile / TILE_COLUMNS) as f64 + dice.unit()) * TILE_SIZE]
}

fn box_of(center: [f64; 2], dice: &mut Dice, smallest: f64, largest: f64) -> WaterBox {
    let angle = dice.between(0.0, 6.0);
    WaterBox { center, axis: [js::cos(angle), js::sin(angle)], half: [dice.between(smallest, largest), dice.between(smallest, largest)] }
}

/// Выдуманные дома, опоры и спуски.
struct TestCity {
    piers: Vec<WaterBox>,
}

impl WaterBoxes for TestCity {
    fn piers(&self) -> &[WaterBox] {
        &self.piers
    }

    fn stairs(&self, tile: usize) -> Vec<WaterBox> {
        let mut dice = Dice::new(tile as u32);
        let center = place_in_tile(tile, &mut dice);
        let stairs = box_of(center, &mut dice, 1.0, 12.0);
        if dice.below(3) != 0 { vec![stairs] } else { vec![] }
    }
}

impl FloodedCity for TestCity {
    fn walls_of(&self, tile: usize) -> Vec<[f64; 4]> {
        let mut dice = Dice::new(tile as u32 + 5);
        let mut wall = || {
            let [x, y] = place_in_tile(tile, &mut dice);
            [x, y, x + dice.between(-20.0, 20.0), y + dice.between(-20.0, 20.0)]
        };
        (0..400).map(|_| wall()).collect()
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        hills(x, y, 9.0) > 1.2
    }

    fn is_navigable(&self, x: f64, y: f64) -> bool {
        hills(x, y, 25.0) < 1.1
    }
}

struct Ship {
    pose: VesselPose,
    id: u32,
}

/// Сколько кадров и что поменять перед ними. Пустое остаётся как было.
#[derive(Clone, Copy, Default)]
struct Step {
    frames: u32,
    place: Option<[f64; 2]>,
    level: Option<f64>,
    eye: Option<f64>,
    winter: Option<f64>,
    time: Option<TimeOfDay>,
    boat: Option<f64>,
    detail: Option<usize>,
    is_low: Option<bool>,
    has_mirror: Option<bool>,
}

fn step(frames: u32, change: fn(&mut Step)) -> Step {
    let mut step = Step { frames, ..Step::default() };
    change(&mut step);
    step
}

/// Всё, что меняется от кадра к кадру.
struct Play {
    scene: Scene,
    workshop: Recorder,
    surface: WaterSurface,
    spray: WaterSpray,
    sea: Sea,
    city: TestCity,
    viewer: WaterViewer,
    water: NodeKey,
    mirrors: [TargetKey; 2],
    ships: Vec<Ship>,
    sky: Sky,
    level: f64,
    winter: f64,
    boat: f64,
    detail: usize,
    is_low: bool,
    has_mirror: bool,
    count: Rc<Cell<u32>>,
}

fn test_sea() -> Sea {
    let (width, height) = (TILE_COLUMNS * 20, TILE_ROWS * 20);
    let is_wet = |at: usize| hills((at % width) as f64, (at / width) as f64, 40.0) > 0.4;
    let mask: Vec<u8> = (0..width * height).map(|at| if is_wet(at) { 255 } else { 0 }).collect();
    let lines: Vec<&[f64]> = CITY.water_lines.iter().map(|line| line.points.as_slice()).collect();
    let mut sea = Sea::default();
    sea.map = Some(SeaMap::new(&mask, width, &lines));
    sea
}

fn test_scene(is_mobile: bool) -> Scene {
    let home = SettingsHome { is_mobile, has_full_effects: true, pixel_ratio: 1.0 };
    let device = Device { is_mobile, ..Device::default() };
    Scene::new(SharedUniforms::default(), Graphics::new(device, Care::new(0), GraphicsSettings::new(home, 2), 2), None)
}

impl Play {
    fn new(is_mobile: bool, dice: &mut Dice) -> Self {
        let mut scene = test_scene(is_mobile);
        let piers = (0..900)
            .map(|_| {
                let angle = dice.between(0.0, 6.0);
                let center = [dice.between(-3000.0, 3000.0), dice.between(-3000.0, 3000.0)];
                WaterBox { center, axis: [js::cos(angle), js::sin(angle)], half: [dice.between(1.0, 30.0), dice.between(1.0, 30.0)] }
            })
            .collect();
        let shared = scene.shared.clone();
        let surface = WaterSurface::new(&mut scene.store, &shared, is_mobile, is_mobile);
        let water = surface.add_mesh(&mut scene);
        let spray = WaterSpray::new(&mut scene);
        let count = Rc::new(Cell::new(0));
        let workshop = Recorder::new({
            let count = Rc::clone(&count);
            move |_| count.get() >= 3
        });
        let ships = (0..20).map(|id| {
            let (x, y) = (dice.between(450.0, 750.0), dice.between(850.0, 1150.0));
            let (heading, speed, length) = (dice.between(-3.0, 3.0), dice.between(0.0, 9.0), dice.between(6.0, 60.0));
            Ship { pose: VesselPose { x, y, heading, half_width: length / 8.0, length, speed }, id }
        });
        Self {
            mirrors: [[800, 450], [400, 225]].map(|[width, height]| scene.store.add_target(width, height, TargetOptions::default())),
            ships: ships.collect(),
            water: scene.meshes[water].node,
            scene,
            workshop,
            surface,
            spray,
            sea: test_sea(),
            city: TestCity { piers },
            viewer: WaterViewer { x: 600.0, y: 1000.0, yaw: 0.0, eye_height: 2.0, boat_yaw: Some(0.0) },
            sky: TimeOfDay::Day.sky(),
            level: -2.2,
            winter: 0.0,
            boat: 0.0,
            detail: 2,
            is_low: false,
            has_mirror: false,
            count,
        }
    }

    fn change(&mut self, step: &Step) {
        if let Some(place) = step.place {
            [self.viewer.x, self.viewer.y] = place;
        }
        self.viewer.eye_height = step.eye.unwrap_or(self.viewer.eye_height);
        self.level = step.level.unwrap_or(self.level);
        self.winter = step.winter.unwrap_or(self.winter);
        self.boat = step.boat.unwrap_or(self.boat);
        self.detail = step.detail.unwrap_or(self.detail);
        self.is_low = step.is_low.unwrap_or(self.is_low);
        self.has_mirror = step.has_mirror.unwrap_or(self.has_mirror);
        self.sky = step.time.map_or(self.sky, TimeOfDay::sky);
    }

    fn sail(&mut self, dice: &mut Dice, dt: f64) {
        let count = self.count.get();
        self.viewer.yaw += dice.between(-0.2, 0.22);
        let heading = self.viewer.boat_yaw.unwrap() + dice.between(-0.1, 0.1);
        self.viewer.boat_yaw = Some(heading);
        self.viewer.x += js::sin(heading) * self.boat * dt;
        self.viewer.y += js::cos(heading) * self.boat * dt;
        let (viewer, now) = (self.viewer, self.sea.time());
        if self.boat > 0.0 {
            let pose = VesselPose { x: viewer.x, y: viewer.y, heading, half_width: 1.25, length: 7.0, speed: self.boat };
            self.surface.wakes.track(Vessel::Player, &pose, &viewer, now);
        }
        for Ship { pose, id } in &mut self.ships {
            pose.x += js::sin(pose.heading) * pose.speed * dt;
            pose.y += js::cos(pose.heading) * pose.speed * dt;
            if count % 900 < 400 || *id % 2 == 1 {
                self.surface.wakes.track(Vessel::Ship(*id), pose, &viewer, now);
            }
        }
    }

    fn reflect(&mut self, frame: u32) {
        let store = &mut self.scene.store;
        if !self.surface.is_ready() {
            return;
        }
        if self.has_mirror {
            if frame % 2 == 1 {
                self.surface.take_mirror(&mut self.workshop, store, self.mirrors[usize::from(frame % 50 >= 25)]);
            }
            return;
        }
        let viewer = self.viewer;
        let eye = Vec3::new(viewer.x, self.level + viewer.eye_height + 0.5, -viewer.y);
        let (now, sky) = (f64::from(self.count.get()), self.sky);
        let look = PanoramaFrame { eye, viewer, water_level: self.level, now, picture_height: 900.0, sky: &sky, interval: 9.0 };
        let shared = &self.scene.shared;
        if let Some((shot, target)) = self.surface.aim_panorama(store, shared, &look, &self.sea, &|x, y| hills(x, y, 300.0) > 1.0) {
            self.workshop.note_clear(&store[target]);
            let mut row = [shared.to_screen.mat4().elements, shared.from_screen.mat4().elements].concat();
            row.extend(shared.eye.vec3().to_array());
            row.extend([shared.clip.number(), shared.is_fast.number(), shot.fov, f64::from(u8::from(shot.has_water_cut))]);
            self.workshop.note_draw(&row);
            self.surface.finish_panorama(&mut self.workshop, store, shared, &shot, eye);
        }
        self.surface.show_panorama(store, &look);
    }

    fn step(&mut self, frame: u32, dice: &mut Dice, random: &mut SeededRandom, time: f64, dt: f64) {
        self.sea.set_time(time);
        self.sea.flood = clamp((self.level + 1.5) / 2.5, 0.0, 1.0);
        self.sea.wave_strength = (1.0 - self.winter * 0.95) * (1.0 + self.sea.flood * 2.2);
        self.scene.shared.time.set(time);
        self.scene.shared.winter.set(self.winter);
        self.sail(dice, dt);
        let now = Moment { dt, level: self.level, sea: &self.sea, viewer: &self.viewer, city: &self.city };
        let (wakes, piers) = self.surface.split();
        self.spray.step(&mut self.scene, &now, (self.boat > 0.0).then_some(self.boat), wakes, piers, random);
        let detail = if self.is_low { 0 } else { self.detail };
        let look = WaterFrame { viewer: self.viewer, detail, fov: f64::from(60 + frame % 9), picture_height: 900.0 };
        let Self { workshop, scene, sea, city, .. } = self;
        let stage = &mut WaterStage { workshop, store: &mut scene.store, sea, city: &CITY, boxes: city };
        self.surface.step(stage, self.water, &look);
        self.reflect(frame);
        self.spray.show(&mut self.scene.store, true);
    }

    fn geometry_of(store: &Store, node: NodeKey) -> &Geometry {
        let key: GeometryKey = store[node].geometry().unwrap();
        &store[key]
    }

    /// Сетки брызг, затем вещи, которые несёт вода.
    fn spray_nodes(&self) -> (Vec<NodeKey>, Vec<MeshKey>) {
        let Scene { store, extras, meshes, water, .. } = &self.scene;
        (store[*extras].children().to_vec(), meshes.loose().iter().copied().filter(|&key| Some(key) != *water).collect())
    }

    fn note(&mut self, digest: &mut Digest) {
        let count = self.count.get();
        let mut print = Digest::new();
        self.workshop.note_frame(&mut print, &count.to_string(), &self.scene.store, self.surface.uniforms.all());
        let mut note = |label: &str, row: &[f64]| {
            dump(label, row);
            print.numbers(row);
        };
        note("draws", &self.workshop.take_draws());
        let store = &self.scene.store;
        let (children, debris) = self.spray_nodes();
        for &child in &children {
            let uniforms = &store[store[child].materials()[0]].uniforms;
            let own = ["uB", "uC"].iter().filter_map(|name| uniforms.get(name));
            note("spray", &own.flat_map(|value| value.vec4().to_array()).collect::<Vec<_>>());
        }
        for &child in &children {
            let range = Self::geometry_of(store, child).draw_range;
            let end = if range.count == gpu::scene::WHOLE { f64::INFINITY } else { range.count as f64 };
            note("child", &[f64::from(u8::from(store[child].is_visible)), store[child].render_order, range.start as f64, end]);
        }
        for mesh in debris.iter().map(|&key| &self.scene.meshes[key]) {
            let mut row = vec![f64::from(u8::from(mesh.is_on))];
            if mesh.is_on {
                let geometry = Self::geometry_of(store, mesh.node);
                let things = geometry.instances.unwrap();
                row.push(things as f64);
                row.extend(mesh.origin.as_ref().unwrap().vec3().to_array());
                let places = geometry.get("iA").unwrap().buffer.numbers();
                row.extend((0..things * 4).map(|at| places.get(at)));
            }
            note("debris", &row);
        }
        let shared = &self.scene.shared;
        let corners = Self::geometry_of(store, self.water).get("position").unwrap().count() as f64;
        let piers: &[PierWake] = self.surface.pier_wakes();
        note("shared", &[shared.eye.vec3().x, shared.clip.number(), corners, piers.len() as f64]);
        if count.is_multiple_of(25) {
            for &child in &children[..2] {
                for (_, attribute) in Self::geometry_of(store, child).attributes() {
                    note_buffer(&mut print, &attribute.buffer);
                }
            }
        }
        digest.text(&print.hex());
    }
}

fn play(name: &str, seed: u32, is_mobile: bool, steps: &[Step]) {
    // Arrange
    let mut dice = Dice::new(seed);
    let mut random = SeededRandom::new(seed);
    let mut play = Play::new(is_mobile, &mut dice);
    let mut shapes = Digest::new();
    let (children, debris) = play.spray_nodes();
    let debris = debris.iter().map(|&key| play.scene.meshes[key].node);
    children.into_iter().chain(debris).for_each(|node| note_geometry(&mut shapes, Play::geometry_of(&play.scene.store, node)));
    let mut digest = Digest::new();
    let mut time = 1.0;

    // Act
    for step in steps {
        play.change(step);
        for frame in 0..step.frames {
            let dt = dice.between(0.004, 0.05);
            time += dt;
            play.step(frame, &mut dice, &mut random, time, dt);
            play.note(&mut digest);
            play.count.set(play.count.get() + 1);
        }
    }

    // Assert
    assert_eq!(shapes.hex(), print_of(REFERENCE, &format!("{name}Shapes")));
    assert_eq!(play.count.get().to_string(), print_of(REFERENCE, &format!("{name}Frames")));
    assert_eq!(digest.hex(), print_of(REFERENCE, name));
}

#[test]
fn water_step_desktop_matches_old_game() {
    play(
        "desktop",
        21,
        false,
        &[
            step(200, |_| {}),
            step(300, |step| step.boat = Some(12.0)),
            step(200, |step| (step.boat, step.has_mirror) = (Some(3.0), Some(true))),
            step(300, |step| {
                (step.boat, step.has_mirror) = (Some(0.0), Some(false));
                (step.place, step.time) = (Some([1050.0, 790.0]), Some(TimeOfDay::Dusk));
            }),
            step(500, |step| (step.level, step.place) = (Some(1.0), Some([400.0, -300.0]))),
            step(200, |step| (step.level, step.eye) = (Some(-0.9), Some(40.0))),
            step(100, |step| (step.eye, step.level, step.detail) = (Some(250.0), Some(-2.2), Some(0))),
            step(60, |step| (step.eye, step.place) = (Some(1000.0), Some([3000.0, 0.0]))),
            step(200, |step| {
                (step.eye, step.winter) = (Some(2.0), Some(1.0));
                (step.place, step.is_low) = (Some([407.0, -9744.0]), Some(true));
            }),
            step(600, |step| {
                (step.winter, step.place) = (Some(0.0), Some([2000.0, 2000.0]));
                (step.is_low, step.detail) = (Some(false), Some(1));
            }),
        ],
    );
}

#[test]
fn water_step_mobile_matches_old_game() {
    play(
        "mobile",
        22,
        true,
        &[
            step(300, |step| step.boat = Some(8.0)),
            step(200, |step| (step.eye, step.boat) = (Some(50.0), Some(0.0))),
            step(300, |step| {
                (step.eye, step.level) = (Some(2.0), Some(1.2));
                (step.place, step.time) = (Some([700.0, 300.0]), Some(TimeOfDay::Night));
            }),
        ],
    );
}

#[test]
fn sea_mesh_every_detail_matches_old_game() {
    for segments in [52, 72, 128, 220] {
        // Arrange
        let mut digest = Digest::new();

        // Act
        note_geometry(&mut digest, &sea_mesh(segments));

        // Assert
        assert_eq!(digest.hex(), print_of(REFERENCE, &format!("sheets{segments}")), "{segments}");
    }
}

#[test]
fn water_shader_texts_match_old_game() {
    let texts = [("Vertex", water_vertex()), ("Fragment", water_fragment()), ("Glint", lamp_glint_fragment()), ("Lite", LITE_WATER_FRAG)];
    for (name, text) in texts {
        // Arrange
        let mut digest = Digest::new();

        // Act
        digest.text(text);

        // Assert
        assert_eq!(digest.hex(), print_of(REFERENCE, &format!("sheets{name}")), "{name}");
    }
}

/// Выдуманные газоны и дороги.
struct TestLand {
    tiles: HashMap<usize, bool>,
    lawn: Vec<u8>,
    roads: Vec<Road>,
}

impl GrassLand for TestLand {
    fn has_tile(&self, tile: usize) -> bool {
        self.tiles.contains_key(&tile)
    }

    fn lawns(&self, tile: usize) -> Option<&[u8]> {
        self.tiles.get(&tile).filter(|&&has_lawn| has_lawn).map(|_| self.lawn.as_slice())
    }

    fn roads_near(&self, _: f64, _: f64) -> Vec<&Road> {
        self.roads.iter().collect()
    }
}

fn test_roads() -> Vec<Road> {
    let mut dice = Dice::new(4);
    let template = CITY.roads[0].clone();
    let road = |_| {
        let (mut x, mut y) = (dice.between(-700.0, 700.0), dice.between(-700.0, 700.0));
        let mut points = Vec::new();
        for _ in 0..6 {
            x += dice.between(-60.0, 60.0);
            y += dice.between(-60.0, 60.0);
            points.extend([x as f32, y as f32]);
        }
        let width = dice.between(2.0, 12.0);
        let heights = (dice.below(5) == 0).then(|| vec![0.0, 2.0, 0.0, 0.0, 0.0, 0.0]);
        Road { points, width, heights, ..template.clone() }
    };
    (0..120).map(road).collect()
}

#[test]
fn grass_field_walk_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(9);
    let lawn = (0..131072).map(|at| if hills((at % 128) as f64, (at / 128) as f64, 30.0) > -0.3 { 255 } else { (at % 251) as u8 });
    let mut land = TestLand { tiles: HashMap::new(), lawn: lawn.collect(), roads: test_roads() };
    let mut field = GrassField::new(14400);
    let mut digest = Digest::new();
    let ([mut x, mut y], mut grid) = ([0.0; 2], 9);

    // Act
    for frame in 0..6000 {
        if frame % 700 == 0 {
            grid = [9, 12, 5][frame / 700 % 3];
        }
        if frame % 1500 == 1499 {
            [x, y] = [dice.between(-4500.0, 4500.0), dice.between(-4500.0, 4500.0)];
        }
        x += dice.between(-0.1, 0.5);
        y += dice.between(-0.3, 0.2);
        if frame % 200 == 20 {
            let around = [-25.0, 0.0, 25.0].map(|right| [-25.0, 0.0, 25.0].map(|up| tile_index_at(x + right, y + up).unwrap()));
            land.tiles = around.as_flattened().iter().map(|&tile| (tile, tile % 7 != 0)).collect();
        }
        field.step(x, y, grid, &land);
        let origin = field.origin;
        let row = [f64::from(u8::from(field.is_alive())), field.count() as f64, field.radius(), origin[0], 0.0, -origin[1]];
        digest.numbers(&row);
        if frame % 20 == 0 {
            digest.numbers(&field.places).numbers(&field.params);
        }
    }

    // Assert
    assert_eq!(digest.hex(), print_of(REFERENCE, "grass"));
}

#[test]
fn grass_tuft_matches_old_game() {
    // Arrange
    let mut digest = Digest::new();

    // Act
    note_geometry(&mut digest, &prop_geometry(&grass_tuft()));

    // Assert
    assert_eq!(digest.hex(), print_of(REFERENCE, "grassTuft"));
}

#[test]
fn water_mask_real_city_knows_neva_from_streets() {
    // Arrange
    let mask = WaterMask::new(&canvas::Studio::with_builtin_fonts(), &CITY);

    // Act
    let answers = [[650.0, 1090.0], [-12000.0, 0.0], [1900.0, -750.0]].map(|[x, y]| mask.is_water(x, y));

    // Assert
    assert_eq!(answers, [true, true, false]);
}
