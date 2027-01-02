//! Слой рисования: что ложится на картинку оружия и на землю. Кадр для глаз ложится в папку для проверок.

use std::path::Path;

use gpu::draw::{Renderer, Snapshot};
use gpu::scene::{Attribute, Geometry, Numbers, Store, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use indexmap::IndexMap;
use play::weapon::arsenal::Outfit;
use play::weapon::bags::LyingBag;
use play::weapon::crates::{BATTLE, Stock};
use play::weapon::input::{Button, Key};
use play::weapon::loot::LootAccess;
use play::weapon::models::{GunModel, GunModels, Packed, SCALE};
use play::weapon::names::{OptionName, Part, Slot, WeaponName};
use play::weapon::on_ground::GroundLayers;
use play::weapon::overlay::{GunOverlay, solid_geometry};
use play::weapon::pack::Pack;
use play::weapon::picture::{GunDraw, SpriteKind};
use play::weapon::projection::Size;
use render::camera::Camera;
use render::device::Device;
use render::frame::{Frame, FrameWorld};
use render::frame_view::{FrameView, PlayerMode};
use render::materials::MaterialOptions;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sky::{SkyLight, WeatherKind};
use render::stage::Stage;
use render::time_of_day::TimeOfDay;
use serde_json::{Value, json};
use shared::geometry::MeshBuilder;
use shared::math::{Mat4, Vec3};

use crate::golden::matches_golden;
use crate::models::MODELS;
use crate::rig::{Rig, Town};

const SCREEN: Size = Size { width: 1280.0, height: 720.0 };

fn rows(geometry: &Geometry, name: &str) -> Vec<Vec<f64>> {
    let attribute = geometry.get(name).expect("такой столбец есть");
    let (stride, width) = (attribute.buffer.stride(), attribute.size);
    let numbers = attribute.buffer.numbers();
    let Numbers::F32(values) = &*numbers else { panic!("вершины в f32") };
    values.chunks(stride).map(|row| row[attribute.offset..attribute.offset + width].iter().map(|&one| f64::from(one)).collect()).collect()
}

#[test]
fn solid_geometry_keeps_position_normal_color_per_vertex() {
    // Arrange
    // крошечная модель старых тестов: там в метре тысяча делений
    let finer = (SCALE / 1000.0) as i16;
    let triangle: Vec<i16> = (0..10).map(|i| if i == 0 { 0 } else { i * 37 % 200 * finer }).collect();
    let body = Packed { palette: vec![[0.2, 0.2, 0.2]], parts: IndexMap::from([(Part::Slide, triangle)]) };
    let guns = IndexMap::from([(WeaponName::Pistol, GunModel { body, modules: Packed::default() })]);
    let models = GunModels { guns, shared: None };

    // Act
    let geometry = solid_geometry(&models.guns[&WeaponName::Pistol].body.unpack()[&Part::Slide]);

    // Assert
    let columns = ["position", "normal", "color"].map(|name| rows(&geometry, name));
    let vertices: Value = (0..3).map(|i| json!(columns.each_ref().map(|column| column[i].clone()))).collect();
    matches_golden("weapon/weapon-vertices", &vertices);
}

fn shooting() -> Rig {
    let mut rig = Rig::armed(WeaponName::Rifle, Town::default());
    rig.press(Button::Fire);
    rig.seconds(0.4);
    rig.lift(Button::Fire);
    rig.frames(1);
    rig
}

#[test]
fn arrange_shooting_frames_keep_order_and_vertex_counts() {
    // Arrange
    let mut store = Store::new();
    let mut overlay = GunOverlay::new(&mut store);
    let mut rig = shooting();

    for _ in 0..30 {
        // Act
        rig.frames(1);
        let picture = rig.gun.picture.as_ref().expect("оружие в руках");
        overlay.arrange(&mut store, &MODELS, picture);

        // Assert
        let drawn = store[overlay.scene()].children().iter().map(|&node| {
            let geometry = &store[store[node].geometry().expect("это сетка")];
            let count = geometry.get("position").expect("вершины есть").count();
            if geometry.get("corner").is_some() { geometry.draw_range.count } else { count }
        });
        let expected = picture.draws.iter().filter_map(|draw| match draw {
            GunDraw::Part(part) => MODELS.parts(part.weapon).get(&part.part).map(Vec::len),
            GunDraw::Sprites(_, sprites) => Some(sprites.len()).filter(|&count| count > 0),
        });
        assert_eq!(drawn.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
    }
}

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let file = std::fs::File::create(&path).expect("папка для проверок есть");
    let mut encoder = png::Encoder::new(file, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).expect("картинка записалась");
    println!("{}", path.display());
}

fn add_yard(scene: &mut Scene, [x, y]: [f64; 2]) {
    let mut builder = MeshBuilder::new();
    builder.block(0., -0.5, 0., 3000., 0.5, 3000., 1., [110., 110., 114.]);
    builder.block(x, 0., -y - 14., 40., 9., 2., 0., [190., 165., 120.]);
    let mesh = builder.mesh;
    let geometry = Geometry::new()
        .with("aP", Attribute::vertices(mesh.positions, 4))
        .with("aN", Attribute::vertices(mesh.normals, 4))
        .with("aK", Attribute::vertices(mesh.colors, 4))
        .with("aT", Attribute::vertices(mesh.uvs, 2))
        .with_index(mesh.indices);
    let geometry = scene.store.add_geometry(geometry);
    let uniforms = Uniforms::new().with("uO", Vec3::ZERO).with("uMat", Mat4::IDENTITY).with("uS", 1);
    scene.add_mesh(geometry, (GENERIC_VERT, GENERIC_FRAG), &uniforms, &MaterialOptions::default());
}

struct Yard<'a> {
    rig: &'a Rig,
    layers: GroundLayers,
    view: FrameView,
}

impl FrameWorld for Yard<'_> {
    fn begin(&mut self, stage: &mut Stage, _: f64) -> FrameView {
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, WeatherKind::Clear, stage.scene.shared.all());
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, stage: &mut Stage, view: &FrameView, _: &Camera, _: f64) {
        self.layers.show(&mut stage.scene, &self.rig.gun, &MODELS, [view.x, view.y]);
    }
}

/// Кадр двора без окна: сначала с землёй, потом с оружием поверх.
fn shoot(name: &str, rig: &Rig, is_loot_drawn: bool) -> Snapshot {
    let shared = SharedUniforms::default();
    let (width, height) = (SCREEN.width, SCREEN.height);
    let renderer = pollster::block_on(Renderer::headless(width as u32, height as u32, shared.all())).expect("видеокарта есть");
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
    let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2);
    let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
    let mut post = PostPipeline::new(&mut stage.scene.store, &stage.scene.shared.all().clone());
    let (x, y) = (rig.player.look.x, rig.player.look.y);
    add_yard(&mut stage.scene, [x, y]);
    let sky = TimeOfDay::Day.sky();
    let view = FrameView {
        mode: PlayerMode::Walk,
        x,
        y,
        pitch: -0.3,
        eye_height: 1.72,
        camera_height: 1.72,
        sky,
        target_azimuth: sky.azimuth,
        is_veiled: true,
        ..FrameView::default()
    };
    let empty = Rig::new(Town::default());
    let mut world = Yard { rig: if is_loot_drawn { rig } else { &empty }, layers: GroundLayers::default(), view };
    let mut frame = Frame::new(&mut stage);
    frame.resize(&mut stage, &mut post, width, height);
    let mut overlay = GunOverlay::new(&mut stage.scene.store);
    for _ in 0..30 {
        frame.draw(&mut stage, &mut post, &mut world, 1. / 60., || 0.);
        let Stage { renderer, scene } = &mut stage;
        overlay.prepare(renderer, &mut scene.store);
        overlay.show(renderer, &mut scene.store, &MODELS, rig.gun.picture.as_ref(), SCREEN, 1.0);
        renderer.wait_pipelines();
        renderer.finish();
    }
    assert_eq!(stage.renderer.take_errors(), Vec::<String>::new());
    let picture = stage.renderer.read_frame().expect("рисуем без окна");
    save(name, &picture);
    picture
}

/// Сколько точек различаются заметно.
fn changed(one: &Snapshot, other: &Snapshot) -> usize {
    let dots = |picture: &Snapshot| picture.bytes.as_chunks::<4>().0.to_vec();
    let differs = |(a, b): &([u8; 4], [u8; 4])| a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 12);
    dots(one).into_iter().zip(dots(other)).filter(differs).count()
}

/// Двор с ящиком, рюкзаком и гильзами перед игроком.
fn yard() -> Rig {
    let mut rig = Rig::with(Town { has_crates: true, ..Town::default() }, Outfit::bare(), true);
    let cell = BATTLE.cells_around(0.0, 0.0, 1)[0];
    rig.gun.crates.fill([(cell, Stock { number: 1, pack: Pack::of_weapon(WeaponName::Scar) })]);
    let place = BATTLE.place_crate(&rig.town, cell).expect("место свободно");
    let (x, y) = (place.x - 0.8, place.y - 3.5);
    (rig.player.look.x, rig.player.look.y) = (x, y);
    rig.gun.bags.add(LyingBag { number: 3, pack: Pack::of_weapon(WeaponName::Akm), x: x - 1.2, y: y + 4.0, height: 0.0 });
    for i in 0..12 {
        let at = Vec3::new(x + f64::from(i) * 0.1 - 0.6, 0.4, -y - 2.6);
        rig.gun.shells.add(WeaponName::Shotgun, at, Vec3::ZERO, 0.3, &mut || f64::from(i) / 12.0);
    }
    rig.seconds(1.5);
    rig
}

#[test]
fn show_crate_bag_and_shells_appear_on_ground() {
    // Arrange
    let rig = yard();

    // Act
    let (with, without) = (shoot("weapon-ground.png", &rig, true), shoot("weapon-empty.png", &rig, false));

    // Assert
    let count = changed(&with, &without);
    assert_eq!(rig.gun.crates.drawn([rig.player.look.x, rig.player.look.y]).count(), 1);
    assert!((1500..200_000).contains(&count), "изменилось точек: {count}");
}

#[test]
fn show_gun_in_hands_flash_and_scope_are_over_the_game() {
    // Arrange
    let bare = Rig::with(Town::default(), Outfit::bare(), true);
    let empty = shoot("weapon-none.png", &bare, false);
    let mut shot = Rig::armed(WeaponName::Rifle, Town::default());
    shot.press(Button::Fire);
    shot.frames(2);
    let mut scoped = Rig::armed(WeaponName::Rifle, Town::default());
    scoped.gun.modules.fit(WeaponName::Rifle, Slot::Sight, OptionName::Scope);
    scoped.press(Button::Aim);
    scoped.seconds(1.5);

    for (name, rig, kind) in [("weapon-shot.png", &shot, SpriteKind::Glow), ("weapon-scope.png", &scoped, SpriteKind::Lens)] {
        // Act
        let picture = shoot(name, rig, false);

        // Assert
        let count = changed(&picture, &empty);
        assert!(count > 20_000, "{name}: изменилось точек: {count}");
        let draws = &rig.gun.picture.as_ref().expect("оружие в руках").draws;
        assert!(draws.iter().any(|draw| matches!(draw, GunDraw::Sprites(one, _) if *one == kind)), "{name}");
    }
}

#[test]
fn show_hidden_crates_prepare_one_mesh_per_frame() {
    // Arrange
    let mut rig = Rig::with(Town { has_crates: true, ..Town::default() }, Outfit::bare(), true);
    rig.gun.allow_loot(LootAccess { is_shown: false, is_open: false });
    let graphics = Graphics::new(
        Device::default(),
        Care::new(0),
        GraphicsSettings::new(SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. }, 2),
        2,
    );
    let mut scene = Scene::new(SharedUniforms::default(), graphics, None);
    let mut layers = GroundLayers::default();

    // Act
    let counts: Vec<usize> = (0..20)
        .map(|_| {
            layers.show(&mut scene, &rig.gun, &MODELS, [0.0, 0.0]);
            scene.meshes.loose().len()
        })
        .collect();

    // Assert
    let kinds = play::weapon::crates::found().count() + 2;
    assert_eq!(counts, (1..=20).map(|frame| frame.min(kinds)).collect::<Vec<_>>());
    assert!(!rig.key(Key::Take));
}
