//! Рисует маленькую улицу без окна: земля, дома, небо, тени, отражение в воде и обработка. Картинки кладёт в `target/tmp`.

#![cfg(not(target_arch = "wasm32"))]

use gpu::draw::{Renderer, Snapshot};
use gpu::scene::{Attribute, Geometry, Uniform, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use gpu::shaders::engine::page::shaders::{SKY_FRAG, SKY_VERT};
use render::camera::Camera;
use render::device::Device;
use render::frame::{Frame, FrameWorld};
use render::frame_view::{FrameView, PlayerMode};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::patterns::Patterns;
use render::post::PostPipeline;
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, Setting, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::stage::Stage;
use render::time_of_day::{Sky, TimeOfDay};
use shared::math::{Mat4, Sphere, Vec3};
use std::path::Path;

const SIZE: (f64, f64) = (800., 500.);

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&picture.bytes).unwrap();
    println!("{}", path.display());
}

/// Коробка: середина основания, размеры, цвет от 0 до 255.
struct Block {
    at: [f32; 3],
    size: [f32; 3],
    color: [f32; 3],
}

const FACES: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
    ([0., 1., 0.], [1., 0., 0.], [0., 0., -1.]),
    ([0., -1., 0.], [1., 0., 0.], [0., 0., 1.]),
    ([1., 0., 0.], [0., 0., -1.], [0., 1., 0.]),
    ([-1., 0., 0.], [0., 0., 1.], [0., 1., 0.]),
    ([0., 0., 1.], [1., 0., 0.], [0., 1., 0.]),
    ([0., 0., -1.], [-1., 0., 0.], [0., 1., 0.]),
];

fn build(blocks: &[Block]) -> Geometry {
    let (mut places, mut normals, mut colors, mut spots, mut index) = (vec![], vec![], vec![], vec![], vec![]);
    for block in blocks {
        for (normal, right, up) in FACES {
            let first = (places.len() / 4) as u32;
            for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let corner: [f32; 3] = std::array::from_fn(|axis| normal[axis] + right[axis] * a + up[axis] * b);
                places.extend([0, 1, 2].map(|axis| {
                    let lift = if axis == 1 { 1. } else { 0. };
                    block.at[axis] + (corner[axis] + lift) * block.size[axis] / 2.
                }));
                places.push(0.);
                normals.extend([normal[0], normal[1], normal[2], 0.]);
                colors.extend([block.color[0], block.color[1], block.color[2], 255.]);
                spots.extend([a, b]);
            }
            index.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
    let mut geometry = Geometry::new()
        .with("aP", Attribute::vertices(places, 4))
        .with("aN", Attribute::vertices(normals, 4))
        .with("aK", Attribute::vertices(colors, 4))
        .with("aT", Attribute::vertices(spots, 2))
        .with_index(index);
    geometry.sphere = Some(Sphere { center: Vec3::ZERO, radius: 400. });
    geometry
}

fn own(at: Vec3) -> Uniforms {
    Uniforms::new().with("uMat", Mat4::IDENTITY).with("uS", 1.).with_shared("uO", &Uniform::new(at))
}

fn add_blocks(scene: &mut Scene, blocks: &[Block], at: Vec3, options: &MaterialOptions) -> MeshKey {
    let geometry = scene.store.add_geometry(build(blocks));
    scene.add_mesh(geometry, (GENERIC_VERT, GENERIC_FRAG), &own(at), options)
}

/// Город из нескольких домов. Вместо воды голубая плита: сама в себе она не отражается.
struct Street {
    view: FrameView,
    mirrors: u32,
}

impl FrameWorld for Street {
    fn begin(&mut self, stage: &mut Stage, _dt: f64) -> FrameView {
        let (sky, shared) = (&self.view.sky, &stage.scene.shared);
        sky.load_colors(shared.all());
        let settings = &stage.scene.graphics.settings;
        shared.shadow_quality.set(settings[Setting::Shadows]);
        shared.indirect_light.set(settings[Setting::IndirectLight]);
        shared.night.set(sky.night);
        shared.lit.set(sky.lit_windows);
        shared.wet.set(sky.wetness);
        let (azimuth, elevation) = (sky.azimuth.to_radians(), sky.elevation.to_radians());
        shared.sun.set(Vec3::new(azimuth.sin() * elevation.cos(), elevation.sin(), -azimuth.cos() * elevation.cos()));
        self.view
    }

    fn draw_underground(&mut self, _: &mut Stage, _: &mut PostPipeline, _: f64) {}

    fn update(&mut self, _: &mut Stage, _: &FrameView, _: &Camera, _: f64) {}

    fn take_mirror(&mut self, _: &mut Stage, _: gpu::scene::TargetKey) {
        self.mirrors += 1;
    }
}

struct Show {
    stage: Stage,
    frame: Frame,
    post: PostPipeline,
    street: Street,
}

impl Show {
    fn new(level: usize, has_full_effects: bool) -> Self {
        let shared = SharedUniforms::default();
        let renderer = pollster::block_on(Renderer::headless(SIZE.0 as u32, SIZE.1 as u32, shared.all())).expect("видеокарта есть");
        let device = Device::recognize(renderer.gpu_name(), false);
        let home = SettingsHome { is_mobile: false, has_full_effects, pixel_ratio: 1. };
        let graphics = Graphics::new(device, Care::new(0), GraphicsSettings::new(home, level), level);
        let mut stage = Stage::new(renderer, Scene::new(shared, graphics, None));
        let scene = &mut stage.scene;

        let ground = Block { at: [0., -1., 0.], size: [600., 1., 300.], color: [150., 145., 135.] };
        let wet = MaterialOptions { defines: "#define WETR\n".into(), ..MaterialOptions::default() };
        add_blocks(scene, &[ground], Vec3::new(0., 0., 60.), &wet);
        let house = |x: f32, z: f32, height: f32, color| Block { at: [x, 0., z], size: [22., height, 16.], color };
        let houses = [
            house(-40., 0., 18., [214., 178., 110.]),
            house(0., -4., 26., [190., 120., 100.]),
            house(40., 0., 14., [150., 180., 160.]),
            house(-20., 50., 9., [220., 210., 190.]),
        ];
        add_blocks(scene, &houses, Vec3::ZERO, &MaterialOptions::default());
        let river = Block { at: [0., -2.2, -180.], size: [600., 0.2, 200.], color: [60., 90., 120.] };
        let still = MaterialOptions { casts_shadow: false, ..MaterialOptions::default() };
        scene.water = Some(add_blocks(scene, &[river], Vec3::ZERO, &still));

        let corners = vec![-1f32, -1., 0., 3., -1., 0., -1., 3., 0.];
        let triangle = scene.store.add_geometry(Geometry::new().with("position", Attribute::vertices(corners, 3)));
        let behind = MaterialOptions { casts_shadow: false, render_order: 1., depth_write: false, ..MaterialOptions::default() };
        let sky = scene.add_mesh(triangle, (SKY_VERT, SKY_FRAG), &Uniforms::new(), &behind);
        scene.meshes[sky].is_sky = true;

        let mut patterns = Patterns::new(scene);
        patterns.step(&mut stage);
        while patterns.left() > 0 {
            patterns.step(&mut stage);
        }
        let mut frame = Frame::new(&mut stage);
        let mut post = PostPipeline::new(&mut stage.scene.store, stage.scene.shared.all());
        frame.resize(&mut stage, &mut post, SIZE.0, SIZE.1);
        let view = FrameView {
            mode: PlayerMode::Fly,
            x: 0.,
            y: -130.,
            pitch: -0.28,
            eye_height: 45.,
            camera_height: 45.,
            is_water_near: true,
            ..FrameView::default()
        };
        Self { stage, frame, post, street: Street { view, mirrors: 0 } }
    }

    /// Рисует, пока конвейеры собираются, потом начинает заново, как после входа в игру: сглаживание копит прошлые кадры.
    fn shoot(&mut self, name: &str) -> Snapshot {
        for _ in 0..3 {
            self.step();
            self.stage.renderer.wait_pipelines();
        }
        self.frame.count = 0;
        for _ in 0..12 {
            self.step();
        }
        assert_eq!(self.stage.renderer.take_errors(), Vec::<String>::new());
        let picture = self.stage.renderer.read_frame().expect("рисуем без окна");
        save(name, &picture);
        picture
    }

    /// Кадр с ожиданием видеокарты: без него их сотни в секунду, и ответ о видимости воды опаздывает на десятки.
    fn step(&mut self) {
        self.frame.draw(&mut self.stage, &mut self.post, &mut self.street, 1. / 60., || 0.);
        self.stage.renderer.read_frame();
    }
}

/// Средняя яркость квадрата 9 на 9 точек, от 0 до 255.
fn brightness(picture: &Snapshot, x: u32, y: u32) -> f64 {
    let spots = (y - 4..=y + 4).flat_map(|row| (x - 4..=x + 4).map(move |column| ((row * picture.width + column) * 4) as usize));
    spots.flat_map(|at| &picture.bytes[at..at + 3]).map(|&part| f64::from(part)).sum::<f64>() / (81. * 3.)
}

#[test]
fn draw_sunny_street_shows_houses_sky_and_shadows() {
    // Arrange
    let mut show = Show::new(2, true);

    // Act
    let picture = show.shoot("street-day.png");

    // Assert
    let [sky, wall, sunny, shade] = [(400, 20), (400, 230), (600, 400), (365, 340)].map(|(x, y)| brightness(&picture, x, y));
    assert!(wall > sunny && sunny > shade * 1.7 && sky > shade, "небо {sky}, стена {wall}, земля {sunny}, тень {shade}");
    assert!(show.street.mirrors > 0, "вода видна, отражение должно обновиться");
}

#[test]
fn draw_light_quality_at_dusk_keeps_long_shadows() {
    // Arrange
    let mut show = Show::new(0, false);
    show.street.view.sky = TimeOfDay::Dusk.sky();

    // Act
    let picture = show.shoot("street-dusk.png");

    // Assert
    let [sunny, shade] = [(100, 420), (600, 420)].map(|(x, y)| brightness(&picture, x, y));
    assert!(sunny > shade * 1.3, "земля {sunny}, тень {shade}");
    assert_eq!(show.street.mirrors, 0, "на лёгком качестве отражений нет");
}

#[test]
fn draw_wet_street_mirrors_houses_in_ground() {
    // Arrange
    let mut show = Show::new(2, true);
    show.street.view.sky = Sky { wetness: 1., ..TimeOfDay::Autumn.sky() };
    (show.street.view.eye_height, show.street.view.camera_height, show.street.view.pitch) = (4., 4., -0.05);

    // Act
    show.shoot("street-rain.png");

    // Assert
    let target = show.post.reflection_target().expect("отражение включено");
    let mirror = show.stage.renderer.read_target(&mut show.stage.scene.store, target, 0);
    assert_eq!(show.stage.scene.shared.is_mirror_on.number(), 1.);
    assert!(mirror.bytes.iter().any(|&part| part > 0), "в отражении что-то нарисовано");
}
