//! Что уходит в видеокарту, когда игра меняет или не меняет сцену.

use super::renderer::Renderer;
use crate::device::{Command, Draw};
use crate::scene::*;
use shared::math::{Mat4, Vec3};

const VERTEX: &str = "in position: vec3f;
in color: vec4f;
uniform modelMatrix: mat4x4f;
uniform uVP: mat4x4f;
out vK: vec4f;
fn main() { vK = color; clipPosition = uVP * modelMatrix * vec4f(position, 1); }";

const FRAGMENT: &str = "in vK: vec4f;
uniform uMap: texture_2d<f32>;
uniform uTint: vec3f;
out color: vec4f;
fn main() { color = vK * textureSample(uMap, uMapSampler, vec2f(0.5)) + vec4f(uTint, 0); }";

struct Drawn {
    pipeline: usize,
    bindings: u32,
    numbers: Vec<f32>,
    index: u32,
    buffers: Vec<u32>,
    calls: Vec<[u32; 4]>,
}

struct Stage {
    renderer: Renderer,
    store: Store,
    scene: NodeKey,
    mesh: NodeKey,
    geometry: GeometryKey,
    material: MaterialKey,
}

fn paint(store: &mut Store, shade: u8) -> TextureKey {
    store.add_texture(Texture::new(1, 1, PixelFormat::Rgba8, Pixels::Bytes(vec![shade; 4])))
}

fn create_stage() -> Stage {
    let shared = Uniforms::new().with("uVP", Mat4::IDENTITY);
    let renderer = pollster::block_on(Renderer::headless(64, 32, &shared)).expect("видеокарта есть");
    let mut store = Store::new();
    let geometry = Geometry::new()
        .with("position", Attribute::vertices(vec![0f32; 18], 3))
        .with("color", Attribute::vertices(vec![0u8; 24], 4).normalized())
        .with_index(vec![0u16, 1, 2, 3, 4, 5]);
    let geometry = store.add_geometry(geometry);
    let map = paint(&mut store, 1);
    let uniforms = Uniforms::new().with("uMap", map).with("uTint", Vec3::new(1., 2., 3.));
    let material = store.add_material(Material::new(VERTEX, FRAGMENT).with_uniforms(uniforms));
    let scene = store.add_node(Node::scene());
    let mesh = store.add_child(scene, Node::mesh(geometry, material).with(|node| node.is_culled = false));
    Stage { renderer, store, scene, mesh, geometry, material }
}

impl Stage {
    /// Один кадр: его рисования и сколько раз что-то загружали.
    fn draw(&mut self) -> (Vec<Drawn>, u32) {
        let before = self.renderer.stats().uploads;
        self.renderer.render(&mut self.store, self.scene, &View::default());
        let recorder = &self.renderer.recorder;
        let read = |Draw { pipeline, bindings, own, buffers, calls, .. }: &Draw| Drawn {
            pipeline: *pipeline,
            bindings: bindings.id,
            numbers: recorder.list.words[*own as usize / 4..][..20].iter().copied().map(f32::from_bits).collect(),
            index: buffers.index.as_ref().map_or(0, |index| index.id),
            buffers: buffers.rows.iter().map(|row| row.id).collect(),
            calls: recorder.commands.calls[calls.clone()].to_vec(),
        };
        let draws =
            recorder.commands.list.iter().filter_map(|command| if let Command::Draw(draw) = command { Some(read(draw)) } else { None });
        let draws = draws.collect();
        self.renderer.finish();
        assert_eq!(self.renderer.take_errors(), Vec::<String>::new());
        (draws, self.renderer.stats().uploads - before)
    }

    fn draw_one(&mut self) -> Drawn {
        self.draw().0.remove(0)
    }

    fn position(&self) -> Buffer {
        self.store[self.geometry].get("position").unwrap().buffer.clone()
    }
}

fn is_sharing(a: &Drawn, b: &Drawn) -> usize {
    a.buffers.iter().filter(|id| b.buffers.contains(id)).count()
}

#[test]
fn render_nothing_changed_repeats_draw_without_uploads() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();

    // Act
    let (second, uploads) = stage.draw();

    // Assert
    let about =
        |drawn: &Drawn| (drawn.pipeline, drawn.bindings, drawn.numbers.clone(), drawn.index, drawn.buffers.clone(), drawn.calls.clone());
    assert_eq!(about(&second[0]), about(&first));
    assert_eq!((second.len(), uploads, stage.renderer.stats().pipelines), (1, 0, 1));
}

#[test]
fn render_two_nodes_with_one_material_have_own_places() {
    // Arrange
    let mut stage = create_stage();
    let neighbour = Node::mesh(stage.geometry, stage.material).with(|node| {
        node.is_culled = false;
        node.position.x = 7.;
    });
    stage.store.add_child(stage.scene, neighbour);
    stage.draw();
    stage.store[stage.mesh].position.x = 5.;

    // Act
    let (draws, _) = stage.draw();

    // Assert
    let has = |number| draws.iter().filter(|drawn| drawn.numbers.contains(&number)).count();
    assert_eq!([has(5.), has(7.)], [1, 1]);
}

#[test]
fn render_attribute_marked_uploads_same_buffer() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();
    stage.position().mark_all();

    // Act
    let (again, uploads) = stage.draw();

    // Assert
    assert_eq!((again[0].buffers.clone(), uploads), (first.buffers, 1));
}

#[test]
fn render_attribute_replaced_reads_new_buffer() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();
    stage.store[stage.geometry].set("position", Attribute::vertices(vec![0f32; 18], 3));

    // Act
    let again = stage.draw_one();

    // Assert
    assert_eq!(is_sharing(&again, &first), 1);
}

#[test]
fn render_attribute_grown_replaces_buffer() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();
    stage.position().replace(vec![0f32; 36]);

    // Act
    let again = stage.draw_one();

    // Assert
    assert_eq!(is_sharing(&again, &first), 1);
}

#[test]
fn render_index_replaced_reads_new_index() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();
    stage.store[stage.geometry].set_index(Some(Buffer::index(vec![0u16, 1, 2])));

    // Act
    let again = stage.draw_one();

    // Assert
    assert_ne!(again.index, first.index);
    assert_eq!(again.calls, [[0, 3, 0, 1]]);
}

#[test]
fn render_draw_range_changed_draws_new_part() {
    // Arrange
    let mut stage = create_stage();
    stage.draw();
    stage.store[stage.geometry].set_draw_range(3, 3);

    // Act
    let again = stage.draw_one();

    // Assert
    assert_eq!(again.calls, [[3, 3, 0, 1]]);
}

#[test]
fn render_geometry_disposed_and_drawn_again_uploads_everything_anew() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();
    stage.store[stage.geometry].dispose();

    // Act
    let (again, uploads) = stage.draw();

    // Assert
    assert_eq!((is_sharing(&again[0], &first), uploads), (0, 3));
    assert_ne!(again[0].index, first.index);
}

#[test]
fn render_neighbour_with_shared_attributes_removed_keeps_buffers() {
    // Arrange
    let mut stage = create_stage();
    let attributes: Vec<(String, Attribute)> =
        stage.store[stage.geometry].attributes().map(|(name, attribute)| (name.to_owned(), attribute.clone())).collect();
    let twin = attributes.into_iter().fold(Geometry::new(), |twin, (name, attribute)| twin.with(&name, attribute));
    let twin = stage.store.add_geometry(twin);
    stage.store.add_child(stage.scene, Node::mesh(twin, stage.material).with(|node| node.is_culled = false));
    let first = stage.draw_one();
    stage.store.remove_node(stage.mesh);
    stage.store.remove_geometry(stage.geometry);

    // Act
    let (again, uploads) = stage.draw();

    // Assert
    assert_eq!((again.len(), is_sharing(&again[0], &first), uploads), (1, 2, 0));
}

#[test]
fn render_texture_replaced_takes_other_bindings_and_returns_to_old() {
    // Arrange
    let mut stage = create_stage();
    let map = stage.store[stage.material].uniforms.get("uMap").unwrap().clone();
    let old = map.texture();
    let first = stage.draw_one();
    map.set(paint(&mut stage.store, 2));

    // Act
    let other = stage.draw_one();
    map.set(old);
    let back = stage.draw_one();

    // Assert
    assert_ne!(other.bindings, first.bindings);
    assert_eq!(back.bindings, first.bindings);
}

#[test]
fn render_texture_removed_makes_new_bindings() {
    // Arrange
    let mut stage = create_stage();
    let map = stage.store[stage.material].uniforms.get("uMap").unwrap().texture().unwrap();
    let first = stage.draw_one();
    stage.store.remove_texture(map);

    // Act
    let again = stage.draw_one();

    // Assert
    assert_ne!(again.bindings, first.bindings);
}

#[test]
fn render_material_side_changed_takes_other_pipeline() {
    // Arrange
    let mut stage = create_stage();
    let first = stage.draw_one();
    stage.store[stage.material].side = Side::Double;

    // Act
    let again = stage.draw_one();

    // Assert
    assert_ne!(again.pipeline, first.pipeline);
}

#[test]
fn render_uniform_changed_or_replaced_sends_new_number() {
    // Arrange
    let mut stage = create_stage();
    stage.draw();

    // Act
    stage.store[stage.material].uniforms.set("uTint", Vec3::new(41., 42., 43.));
    let changed = stage.draw_one();
    stage.store[stage.material].uniforms.insert("uTint", Uniform::new(Vec3::new(51., 52., 53.)));
    let replaced = stage.draw_one();

    // Assert
    assert!([41., 42., 43.].iter().all(|number| changed.numbers.contains(number)));
    assert!([51., 52., 53.].iter().all(|number| replaced.numbers.contains(number)));
}

#[test]
fn prepare_mesh_before_first_draw_leaves_nothing_to_upload() {
    // Arrange
    let mut stage = create_stage();
    stage.renderer.prepare_mesh(&mut stage.store, stage.geometry, stage.material);

    // Act
    let (draws, uploads) = stage.draw();

    // Assert
    assert_eq!((draws.len(), uploads), (1, 0));
}

#[test]
fn render_numbers_freed_after_upload_keeps_drawing() {
    // Arrange
    let mut stage = create_stage();
    stage.store[stage.geometry].set("position", Attribute::new(Buffer::vertices(vec![0f32; 18], 3).freed_after_upload()));
    stage.draw();

    // Act
    let (draws, uploads) = stage.draw();

    // Assert
    assert_eq!((draws.len(), uploads, stage.position().byte_length(), stage.position().rows()), (1, 0, 0, 6));
}

#[test]
fn render_unsorted_builds_in_background_then_draws() {
    // Arrange
    let mut stage = create_stage();
    stage.renderer.sort_objects = false;

    // Act
    stage.draw();
    stage.renderer.wait_pipelines();
    let (ready, _) = stage.draw();

    // Assert
    assert_eq!((ready.len(), stage.renderer.stats().pipelines), (1, 1));
}

#[test]
fn send_mesh_small_budget_arrives_in_parts_and_draws_whole() {
    // Arrange: строка из трёх байт дополняется до четырёх, частей должно выйти несколько
    let mut stage = create_stage();
    let count = 200_000;
    let colors: Vec<u8> = (0..count * 3).map(|i| (i % 251) as u8).collect();
    let wide: Vec<u8> = colors.chunks(3).flat_map(|row| [row[0], row[1], row[2], 255]).collect();
    stage.store[stage.geometry].set("color", Attribute::vertices(colors, 3).normalized());

    // Act
    let mut parts = 0;
    while !stage.renderer.send_mesh(&mut stage.store, stage.geometry, stage.material, &mut 1) {
        parts += 1;
    }
    let (draws, uploads) = stage.draw();
    let stored = {
        let color = stage.store[stage.geometry].get("color").expect("цвет есть").buffer.clone();
        let data = color.data();
        data.stored.as_ref().expect("буфер загружен").raw.clone()
    };

    // Assert
    assert!(stage.renderer.recorder.gpu.read_buffer(&stored) == wide);
    assert_eq!((parts > 3, draws.len(), uploads), (true, 1, 0));
}

#[test]
fn render_mesh_sent_partly_finishes_at_once() {
    // Arrange
    let mut stage = create_stage();
    let position = Buffer::vertices((0..600_000).map(|i| i as f32).collect::<Vec<_>>(), 3);
    stage.store[stage.geometry].set("position", Attribute::new(position.clone()));
    stage.renderer.send_mesh(&mut stage.store, stage.geometry, stage.material, &mut 1);

    // Act
    stage.draw();

    // Assert
    let stored = position.data().stored.as_ref().expect("буфер загружен").raw.clone();
    assert!(stage.renderer.recorder.gpu.read_buffer(&stored) == position.numbers().bytes());
}

#[test]
fn render_sent_partly_then_changed_keeps_last_numbers() {
    // Arrange
    let mut stage = create_stage();
    let position = Buffer::vertices(vec![1f32; 300_000], 3);
    stage.store[stage.geometry].set("position", Attribute::new(position.clone()));
    stage.renderer.send_mesh(&mut stage.store, stage.geometry, stage.material, &mut 1);

    // Act
    position.write(0, &[5f32; 3]);
    stage.draw();

    // Assert
    let stored = position.data().stored.as_ref().expect("буфер загружен").raw.clone();
    assert!(stage.renderer.recorder.gpu.read_buffer(&stored) == position.numbers().bytes());
}
