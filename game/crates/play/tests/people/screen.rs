//! Люди на экране: кадр двора без окна с прохожими, полицейскими и игроками. Картинки для глаз ложатся в папку для проверок.

use std::path::Path;

use canvas::Studio;
use gpu::draw::{Renderer, Snapshot};
use gpu::scene::{Attribute, Geometry, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use play::net::Movement;
use play::net::body::Body;
use play::net::figures::{Figure, Figures};
use play::police::squad::{SLOTS, build_squad, draw_label};
use play::weapon::names::WeaponName;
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
use render::stage::Stage as Screen;
use render::time_of_day::TimeOfDay;
use shared::geometry::MeshBuilder;
use shared::math::{Mat4, Vec3};
use shared::people::{Aim, Gait, aim_pose, walk_pose};
use shared::random::SeededRandom;
use world::people::crowd::drawing::{CrowdDrawing, CrowdMoment};
use world::people::crowd::person::{People, Person, PersonId};
use world::people::crowd::reactions::{Reactions, Viewer};
use world::people::crowd::screen::CrowdScreen;
use world::people::stage::screen::{Picture, StageScreen};
use world::people::stage::{Stage, Standing};

const SIZE: [u32; 2] = [1280, 720];
const EYES: f64 = 1.72;

fn add_yard(scene: &mut Scene) {
    let mut builder = MeshBuilder::new();
    builder.block(0., -0.5, 0., 3000., 0.5, 3000., 1., [110., 110., 114.]);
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

#[derive(Default)]
struct Yard {
    stages: Vec<(StageScreen, Stage)>,
    crowd: Option<(CrowdScreen, CrowdDrawing)>,
    view: FrameView,
}

impl FrameWorld for Yard {
    fn begin(&mut self, screen: &mut Screen, _: f64) -> FrameView {
        let light = SkyLight { indirect: 1., shadow: 1., is_city_graphics: true, has_volume_clouds: false };
        light.show(&self.view.sky, WeatherKind::Clear, screen.scene.shared.all());
        self.view
    }

    fn draw_underground(&mut self, _: &mut Screen, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, screen: &mut Screen, _: &FrameView, _: &Camera, _: f64) {
        for (layer, stage) in &mut self.stages {
            layer.show(&mut screen.scene, stage, [0.0; 2], EYES, |_, _| 0);
        }
        if let Some((layer, drawing)) = &mut self.crowd {
            layer.show(&mut screen.scene, drawing, [0.0; 2]);
        }
    }
}

/// Снимает двор на север, в него `fill` ставит людей.
fn shoot(name: &str, fill: impl FnOnce(&mut Scene, &mut Yard)) -> Snapshot {
    let shared = SharedUniforms::default();
    let renderer = pollster::block_on(Renderer::headless(SIZE[0], SIZE[1], shared.all())).expect("видеокарта есть");
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1. };
    let graphics = Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2);
    let mut screen = Screen::new(renderer, Scene::new(shared, graphics, None));
    let mut post = PostPipeline::new(&mut screen.scene.store, &screen.scene.shared.all().clone());
    add_yard(&mut screen.scene);
    let sky = TimeOfDay::Day.sky();
    let view = FrameView {
        mode: PlayerMode::Walk,
        pitch: -0.08,
        eye_height: EYES,
        camera_height: EYES,
        sky,
        target_azimuth: sky.azimuth,
        is_veiled: true,
        ..FrameView::default()
    };
    let mut yard = Yard { view, ..Yard::default() };
    fill(&mut screen.scene, &mut yard);
    let mut frame = Frame::new(&mut screen);
    frame.resize(&mut screen, &mut post, SIZE[0].into(), SIZE[1].into());
    for _ in 0..30 {
        frame.draw(&mut screen, &mut post, &mut yard, 1. / 60., || 0.);
        screen.renderer.wait_pipelines();
        screen.renderer.finish();
    }
    assert_eq!(screen.renderer.take_errors(), Vec::<String>::new());
    let picture = screen.renderer.read_frame().expect("рисуем без окна");
    save(name, &picture);
    picture
}

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let file = std::fs::File::create(&path).expect("папка для проверок есть");
    let mut encoder = png::Encoder::new(file, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).expect("картинка записалась");
    println!("{}", path.display());
}

/// Сколько точек различаются заметно.
fn changed(one: &Snapshot, other: &Snapshot) -> usize {
    let (one, other) = (one.bytes.as_chunks::<4>().0, other.bytes.as_chunks::<4>().0);
    one.iter().zip(other).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 12)).count()
}

fn add_squad(scene: &mut Scene, yard: &mut Yard) {
    let mut stage = build_squad(SLOTS);
    stage.call(0.0, 0.0, |_, _, _| Some(0.0));
    for slot in 0..SLOTS {
        let gait = Gait { phase: slot as f64, pace: 1.5 };
        let pose = if slot % 2 == 1 { aim_pose(Aim { gait, pitch: 0.0, kick: 0.0 }) } else { walk_pose(gait) };
        let yaw = if slot < 4 { 0.0 } else { 3.1 };
        stage.show(slot, Standing { x: slot as f64 * 0.9 - 3.1, y: 4.5, yaw, height: 0.0 }, &pose);
    }
    let layer = StageScreen::new(scene, &stage, draw_label(&Studio::with_builtin_fonts()), 300.0);
    yard.stages.push((layer, stage));
}

fn add_players(scene: &mut Scene, yard: &mut Yard) {
    let mut figures = Figures::default();
    let body = Body::new(2.4);
    let players: Vec<Figure<'_>> = (0..8)
        .map(|id| {
            let weapon = Some(WeaponName::ALL[id as usize]).into();
            let place = Movement { x: f64::from(id) * 0.95 - 3.3, y: 4.5, yaw: 2.4, weapon, ..Movement::STILL };
            let still =
                Figure { id, place, dead: 0.0, kick: 0.0, prone: 0.0, sink: 0.0, crouched: 0.0, sliding: 0.0, lowered: 0.0, body: None };
            Figure { body: Some(&body), ..still }
        })
        .collect();
    figures.show(&players, true, [0.0; 2], |_, _, _| Some(0.0));
    let layer = StageScreen::new(scene, &figures.troupe.stage, Picture::default(), 1000.0);
    yard.stages.push((layer, figures.troupe.stage));
}

fn add_crowd(_: &mut Scene, yard: &mut Yard) {
    let mut people = People::new();
    let person =
        |i: i32| Person::new(f64::from(i) * 0.137 % 1.0, 1.0).at(f64::from(i % 8) * 0.95 - 3.3, 4.5 + f64::from(i / 8) * 9.0, 0.0, 2.8);
    let shown: Vec<PersonId> = (0..24).map(|i| people.add(person(i))).collect();
    let mut drawing = CrowdDrawing::default();
    for frame in 0..60 {
        let mut moment = CrowdMoment {
            viewer: Viewer { x: 0.0, y: 0.0, yaw: 0.0, eye_height: EYES, is_driving: false },
            origin: [0.0; 2],
            now: 20.0 + f64::from(frame) / 30.0,
            is_winter: false,
            rain: 0.0,
            night: 0.0,
            quality: 2,
            is_lean: false,
            has_breath: false,
            can_build: &mut || true,
            track: None,
        };
        drawing.draw(&mut people, &shown, &Reactions::default(), &mut moment, &mut SeededRandom::new(1));
    }
    yard.crowd = Some((CrowdScreen::default(), drawing));
}

type Fill = fn(&mut Scene, &mut Yard);

#[test]
fn show_people_of_every_kind_appear_in_yard() {
    // Arrange
    let empty = shoot("people-empty.png", |_, _| {});

    for (name, fill) in [("people-squad.png", add_squad as Fill), ("people-players.png", add_players), ("people-crowd.png", add_crowd)] {
        // Act
        let picture = shoot(name, fill);

        // Assert
        let count = changed(&picture, &empty);
        assert!((60_000..400_000).contains(&count), "{name}: изменилось точек: {count}");
    }
}
