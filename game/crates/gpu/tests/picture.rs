//! Рисует без окна и читает кадр обратно.

#![cfg(not(target_arch = "wasm32"))]

#[path = "../examples/stage/mod.rs"]
mod stage;

use gpu::draw::{Renderer, Snapshot};
use gpu::scene::*;
use shared::math::{Color, Mat4, Vec3, Vec4};
use stage::Stage;
use std::path::Path;

const WIDTH: u32 = 600;
const HEIGHT: u32 = 400;

fn save(name: &str, picture: &Snapshot) {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let file = std::fs::File::create(&path).expect("папка для проверок есть");
    let mut encoder = png::Encoder::new(file, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().and_then(|mut writer| writer.write_image_data(&picture.bytes)).expect("картинка записалась");
    println!("{}", path.display());
}

fn dot(picture: &Snapshot, x: u32, y: u32) -> [u8; 3] {
    let at = (y * picture.width + x) as usize * 4;
    [picture.bytes[at], picture.bytes[at + 1], picture.bytes[at + 2]]
}

fn open() -> (Renderer, Stage) {
    let shared = Stage::shared();
    let renderer = pollster::block_on(Renderer::headless(WIDTH, HEIGHT, &shared)).expect("видеокарта есть");
    (renderer, Stage::new(&shared, WIDTH, HEIGHT))
}

#[test]
fn draw_whole_stage_shows_every_part() {
    // Arrange
    let (mut renderer, mut stage) = open();

    stage.draw(&mut renderer, 0.6);
    // накладка своих конвейеров не ждёт, в первом кадре её ещё нет
    renderer.wait_pipelines();

    // Act
    stage.draw(&mut renderer, 0.6);
    let picture = renderer.read_frame().expect("рисуем без окна");

    // Assert
    save("stage.png", &picture);
    assert_eq!(renderer.take_errors(), Vec::<String>::new());
    let [sky, badge, lit, shaded, glass] = [(590, 5), (54, 50), (320, 140), (256, 222), (350, 250)].map(|(x, y)| dot(&picture, x, y));
    assert_eq!([sky, badge], [[153, 191, 230], [255, 217, 26]]);
    assert!(lit[0] > 200 && lit[2] < 120, "освещённый верх куба: {lit:?}");
    assert!(shaded.iter().all(|&part| part < 90), "тень под кубом: {shaded:?}");
    assert!(glass[2] > glass[0] + 60, "сквозь синее стекло: {glass:?}");
}

const FLAT_VERTEX: &str = "in position: vec3f;
fn main() { clipPosition = vec4f(position, 1) - vec4f(0, 0, 1, 0); }";

const POINT_VERTEX: &str = "in position: vec3f;
fn main() { clipPosition = vec4f(position, 1) - vec4f(0, 0, 1, 0); pointSize = 4; }";

const TINT_FRAGMENT: &str = "uniform uTint: vec4f;
out color: vec4f;
fn main() { color = uTint; }";

const DEPTH_FRAGMENT: &str = "uniform uDepth: texture_2d<f32>;
out color: vec4f;
fn main() { color = vec4f(textureLoad(uDepth, vec2i(fragCoord.xy), 0).r); }";

/// Сцена для проверок рендера по одной возможности.
struct Table {
    renderer: Renderer,
    store: Store,
}

const SIDE: u32 = 16;
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const EMPTY: [u8; 4] = [0; 4];

impl Table {
    fn new() -> Self {
        let renderer = pollster::block_on(Renderer::headless(SIDE, SIDE, &Uniforms::new())).expect("видеокарта есть");
        Self { renderer, store: Store::new() }
    }

    fn add_material(&mut self, vertex: &str, [r, g, b, a]: [u8; 4]) -> MaterialKey {
        let tint = Vec4::new(r.into(), g.into(), b.into(), a.into()) / 255.;
        self.store.add_material(Material::new(vertex, TINT_FRAGMENT).with_uniforms(Uniforms::new().with("uTint", tint)))
    }

    /// Прямоугольник от low до high в координатах экрана, z от -1 у глаз до 1 вдали.
    fn add_plate(&mut self, [left, bottom]: [f32; 2], [right, top]: [f32; 2], z: f32, color: [u8; 4]) -> NodeKey {
        let places = vec![left, bottom, z, right, bottom, z, left, top, z, right, top, z];
        let shape = Geometry::new().with("position", Attribute::vertices(places, 3)).with_index(vec![0u16, 1, 2, 2, 1, 3]);
        let (shape, paint) = (self.store.add_geometry(shape), self.add_material(FLAT_VERTEX, color));
        self.store.add_node(Node::mesh(shape, paint).fixed())
    }

    fn render(&mut self, nodes: &[NodeKey]) {
        self.renderer.render_list(&mut self.store, nodes, &View::default());
    }

    /// Точка картинки; y идёт снизу вверх.
    fn read(&mut self, target: TargetKey, layer: u32, x: usize, y: usize) -> [u8; 4] {
        let picture = self.renderer.read_target(&mut self.store, target, layer);
        assert_eq!(self.renderer.take_errors(), Vec::<String>::new());
        let at = (y * picture.width as usize + x) * 4;
        picture.bytes[at..at + 4].try_into().expect("в точке четыре байта")
    }
}

#[test]
fn render_near_plate_hides_far_one_in_any_order() {
    // Arrange
    let mut table = Table::new();
    let target = table.store.add_target(SIDE, SIDE, TargetOptions { depth: DepthKind::Buffer, ..TargetOptions::default() });
    let near = table.add_plate([-1., -1.], [0., 1.], -0.5, RED);
    let far = table.add_plate([-1., -1.], [1., 1.], 0.5, GREEN);

    // Act
    let mut seen = Vec::new();
    for order in [[near, far], [far, near]] {
        table.renderer.set_target(&mut table.store, Some(target), 0);
        table.renderer.clear();
        table.render(&order);
        seen.push([table.read(target, 0, 2, 8), table.read(target, 0, 12, 8)]);
    }

    // Assert
    assert_eq!(seen, [[RED, GREEN]; 2]);
}

#[test]
fn is_seen_hidden_plate_answers_no() {
    // Arrange
    let mut table = Table::new();
    let wall = table.add_plate([-1., -1.], [1., 1.], -0.5, RED);
    let plates = [-0.9, 0.5].map(|z| table.add_plate([-0.5, -0.5], [0.5, 0.5], z, GREEN));

    // Act
    let mut answers = Vec::new();
    for plate in plates {
        table.store[plate].sight = Sight::Ask;
        table.renderer.clear();
        table.render(&[wall, plate]);
        table.renderer.finish();
        let Sight::Asked(question) = table.store[plate].sight.clone() else { panic!("вопрос не задан") };
        answers.push((0..1000).find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(1));
            table.renderer.is_seen(&question)
        }));
    }

    // Assert
    assert_eq!(answers, [Some(true), Some(false)]);
}

#[test]
fn time_of_one_frame_arrives_later() {
    // Arrange
    let mut table = Table::new();
    if !table.renderer.has_timer() {
        return;
    }
    let plate = table.add_plate([-1., -1.], [1., 1.], 0., RED);

    // Act
    let question = table.renderer.begin_time();
    table.renderer.clear();
    table.render(&[plate]);
    table.renderer.end_time();
    let early = table.renderer.time(&question);
    table.renderer.finish();
    let time = (0..1000).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(1));
        table.renderer.time(&question)
    });

    // Assert
    assert_eq!(early, None);
    assert!(time.is_some_and(|time| (0. ..1000.).contains(&time)), "{time:?}");
}

#[test]
fn render_smooth_target_softens_edges_and_gives_depth_to_shaders() {
    // Arrange
    let mut table = Table::new();
    let options = TargetOptions { depth: DepthKind::Texture(PixelFormat::Depth32F), is_smooth: true, ..TargetOptions::default() };
    let smooth = table.store.add_target(SIDE, SIDE, options);
    let shown = table.store.add_target(SIDE, SIDE, TargetOptions::default());
    let slope = Geometry::new().with("position", Attribute::vertices(vec![-1f32, -1., 0., 1., -1., 0., -1., 1., 0.], 3));
    let (slope, paint) = (table.store.add_geometry(slope), table.add_material(FLAT_VERTEX, RED));
    let slope = table.store.add_node(Node::mesh(slope, paint).fixed());
    let depth = table.store[smooth].depth.expect("глубину просили картинкой");
    let cover = Geometry::new().with("position", Attribute::vertices(vec![-1f32, -1., 0., 3., -1., 0., -1., 3., 0.], 3));
    let cover = table.store.add_geometry(cover);
    let reader = Material::new(FLAT_VERTEX, DEPTH_FRAGMENT).with_uniforms(Uniforms::new().with("uDepth", depth)).flat();
    let reader = table.store.add_material(reader);
    let cover = table.store.add_node(Node::mesh(cover, reader).fixed());

    // Act
    table.renderer.set_target(&mut table.store, Some(smooth), 0);
    table.renderer.clear();
    table.render(&[slope]);
    table.renderer.set_target(&mut table.store, Some(shown), 0);
    table.render(&[cover]);

    // Assert
    let edge = table.read(smooth, 0, 8, 7);
    assert!(edge[0] > 30 && edge[0] < 225, "край сглажен: {edge:?}");
    assert_eq!([table.read(smooth, 0, 2, 2), table.read(smooth, 0, 14, 14)], [RED, EMPTY]);
    assert_eq!([table.read(shown, 0, 2, 2)[0], table.read(shown, 0, 14, 14)[0]], [128, 0]);
}

#[test]
fn clear_layers_and_part_fills_only_them() {
    // Arrange
    let mut table = Table::new();
    let [stack, volume] = [Shape::Layers(3), Shape::Volume(3)]
        .map(|shape| table.store.add_target(SIDE, SIDE, TargetOptions { shape, ..TargetOptions::default() }));
    let part = table.store.add_target(SIDE, SIDE, TargetOptions { depth: DepthKind::Buffer, ..TargetOptions::default() });
    table.store[part].scissor = Vec4::new(8., 0., 8., 16.);
    table.store[part].is_scissored = true;
    table.renderer.set_clear_color(Color::new(1., 0., 0.), 1.);

    // Act
    for target in [stack, volume] {
        table.renderer.set_target(&mut table.store, Some(target), 1);
        table.renderer.clear();
    }
    table.renderer.set_target(&mut table.store, Some(part), 0);
    table.renderer.clear();

    // Assert
    for target in [stack, volume] {
        assert_eq!([0, 1, 2].map(|layer| table.read(target, layer, 5, 5)), [EMPTY, RED, EMPTY]);
    }
    assert_eq!([table.read(part, 0, 3, 3), table.read(part, 0, 12, 3)], [EMPTY, RED]);
}

#[test]
fn render_points_draws_squares_of_their_size() {
    // Arrange
    let mut table = Table::new();
    let target = table.store.add_target(SIDE, SIDE, TargetOptions::default());
    let shape = Geometry::new().with("position", Attribute::vertices(vec![-0.5f32, -0.5, 0., 0.5, 0.5, 0.], 3));
    let (shape, paint) = (table.store.add_geometry(shape), table.add_material(POINT_VERTEX, GREEN));
    let points = table.store.add_node(Node::points(shape, paint).fixed());

    // Act
    table.renderer.set_target(&mut table.store, Some(target), 0);
    table.renderer.clear();
    table.render(&[points]);

    // Assert
    let picture = table.renderer.read_target(&mut table.store, target, 0);
    let painted = picture.bytes.chunks(4).filter(|dot| **dot == GREEN).count();
    assert_eq!(
        (painted, table.read(target, 0, 4, 4), table.read(target, 0, 12, 12), table.read(target, 0, 12, 4)),
        (32, GREEN, GREEN, EMPTY)
    );
}

#[test]
fn write_buffer_between_passes_of_one_frame_keeps_both_pictures() {
    // Arrange
    let mut table = Table::new();
    let targets = [0, 1].map(|_| table.store.add_target(SIDE, SIDE, TargetOptions::default()));
    let plate = table.add_plate([-1., -1.], [0., 1.], 0., RED);
    let shape = table.store[plate].geometry().expect("пластина нарисована сеткой");
    let places = table.store[shape].get("position").expect("место есть").buffer.clone();

    // Act
    for target in targets {
        table.renderer.set_target(&mut table.store, Some(target), 0);
        table.renderer.clear();
        table.render(&[plate]);
        for row in 0..4 {
            places.edit(|numbers: &mut [f32]| numbers[row * 3] += 1.);
            places.mark(row * 3..row * 3 + 1);
        }
    }

    // Assert
    let seen = targets.map(|target| [table.read(target, 0, 3, 8), table.read(target, 0, 12, 8)]);
    assert_eq!(seen, [[RED, EMPTY], [EMPTY, RED]]);
}

#[test]
fn read_frame_picture_smaller_than_window_is_stretched() {
    // Arrange
    let mut table = Table::new();
    table.renderer.set_size(SIDE / 2, SIDE / 2);
    let plate = table.add_plate([-1., 0.], [1., 1.], 0., RED);

    // Act
    table.renderer.clear();
    table.render(&[plate]);
    let picture = table.renderer.read_frame().expect("рисуем без окна");

    // Assert
    assert_eq!((picture.width, picture.height), (SIDE, SIDE));
    assert_eq!([dot(&picture, 8, 2), dot(&picture, 8, 13)], [[255, 0, 0], [0, 0, 0]]);
}

#[test]
fn render_mirrored_node_keeps_front_side() {
    // Arrange
    const VERTEX: &str = "in position: vec3f;
uniform modelMatrix: mat4x4f;
fn main() { clipPosition = modelMatrix * vec4f(position, 1) - vec4f(0, 0, 1, 0); }";
    let mut table = Table::new();
    let target = table.store.add_target(SIDE, SIDE, TargetOptions::default());
    let plate = table.add_plate([0., -1.], [1., 1.], 0., RED);
    let paint = table.add_material(VERTEX, RED);
    table.store[plate].set_material(paint);
    table.store[plate].matrix_world = Mat4::scaling(-1., 1., 1.);

    // Act
    table.renderer.set_target(&mut table.store, Some(target), 0);
    table.renderer.clear();
    table.render(&[plate]);

    // Assert
    assert_eq!([table.read(target, 0, 3, 8), table.read(target, 0, 12, 8)], [RED, EMPTY]);
}

#[test]
fn render_stand_in_shows_until_main_is_built() {
    // Arrange
    let mut table = Table::new();
    let target = table.store.add_target(SIDE, SIDE, TargetOptions::default());
    let plate = table.add_plate([-1., -1.], [1., 1.], 0., RED);
    let lite = table.store[plate].materials()[0];
    table.renderer.set_target(&mut table.store, Some(target), 0);
    table.render(&[plate]);
    let fresh = Material::new(format!("// другой текст, значит, другой конвейер\n{FLAT_VERTEX}"), TINT_FRAGMENT);
    let main = table.store.add_material(fresh.with_uniforms(Uniforms::new().with("uTint", Vec3::Y.extend(1.))));
    table.store[plate].set_material(main);
    table.store[plate].stand_in = Some(StandIn { main, lite });
    table.renderer.sort_objects = false;

    // Act
    table.render(&[plate]);
    let before = table.read(target, 0, 8, 8);
    table.renderer.wait_pipelines();
    table.render(&[plate]);
    let after = table.read(target, 0, 8, 8);

    // Assert
    assert_eq!([before, after], [RED, GREEN]);
}
