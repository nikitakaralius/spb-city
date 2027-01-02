//! Сверка подгрузки памятников со старой игрой: одна прогулка, один строитель, те же просьбы и те же виды в каждом шаге.
//! Эталон снимает `game/tools/sights-streaming-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use city::landmarks::cells::CellLevel;
use city::landmarks::construction::LandmarkSource;
use gpu::scene::GeometryKey;
use render::device::Device;
use render::landmarks::LandmarkShape;
use render::meshes::MeshKey;
use render::occlusion::HorizonOcclusion;
use render::pass::{PassKind, PassLook};
use render::quality::{Care, Graphics};
use render::scene::Scene;
use render::settings::{GraphicsSettings, SettingsHome};
use render::shared_uniforms::SharedUniforms;
use render::sight::Sides;
use shared::digest::{Dice, Digest};
use shared::geometry::{CompressedMesh, PackedIndices, PackedMesh};
use shared::js;
use world::sights::distances::{ScreenLook, loading_distances, shown_distances};
use world::sights::merger::{FarShape, MergedBatch, merge_far_shapes};
use world::sights::nearness::Viewer;
use world::sights::streamer::{Builders, Streamer};
use world::sights::workshop::{BuiltCell, BuiltShape, FarView, Order};

#[derive(serde::Deserialize)]
struct Walk {
    requests: Vec<String>,
    batches: Vec<String>,
    states: Vec<String>,
}

const STEP: f64 = 50.0;

fn far_boxes() -> Vec<(LandmarkSource, Vec<[f64; 4]>)> {
    vec![
        (LandmarkSource::Outskirts, vec![[3000.0, 3900.0, -4200.0, -3100.0]]),
        (LandmarkSource::Shells, vec![[-5200.0, -4100.0, 900.0, 2000.0], [-9000.0, -8000.0, 0.0, 100.0]]),
        (LandmarkSource::Ground, vec![[900.0, 1500.0, 1200.0, 1800.0]]),
        (LandmarkSource::WesternDiameter, vec![[4200.0, 6000.0, 2000.0, 2600.0]]),
    ]
}

fn make_mesh(dice: &mut Dice, lists: usize, reach: f64) -> PackedMesh {
    let vertices = 3 + dice.below(40);
    let counts: Vec<u32> = (0..lists).map(|_| if dice.below(9) != 0 { 3 * (1 + dice.below(600)) } else { 0 }).collect();
    let place =
        |index: u32, dice: &mut Dice| if index % 4 == 3 { dice.below(64) as i16 } else { dice.between(-reach, reach).floor() as i16 };
    let positions = (0..vertices * 4).map(|index| place(index, dice)).collect();
    let mut bytes = |count: u32| -> Vec<u8> { (0..count).map(|_| dice.below(256) as u8).collect() };
    let normals = bytes(vertices * 4).into_iter().map(|byte| byte as i8).collect();
    let colors = bytes(vertices * 4);
    let uvs = bytes(vertices * 4).as_chunks::<2>().0.iter().map(|&pair| i16::from_le_bytes(pair)).collect();
    let indices = counts.iter().map(|&count| PackedIndices::Short((0..count).map(|_| dice.below(vertices) as u16).collect())).collect();
    PackedMesh { positions, normals, colors, uvs, indices }
}

/// Клетки и грубые виды, которые ждут склейки.
#[derive(Default)]
struct Cells {
    first: usize,
    cells: Vec<BuiltCell>,
    shapes: Vec<FarShape>,
}

fn make_cells(
    dice: &mut Dice,
    source: LandmarkSource,
    count: usize,
    area: [f64; 4],
    Cells { first, mut cells, mut shapes }: Cells,
) -> Cells {
    let start = first + cells.len();
    for index in 0..count {
        let (x, z) = (dice.between(area[0], area[1]), dice.between(area[2], area[3]));
        let (size, height) = (dice.between(4.0, 60.0), dice.between(5.0, 90.0));
        let index_count = 10000 + dice.below(1_500_000) as usize;
        let entry = start + index;
        let has_far = dice.below(10) != 0;
        if has_far {
            shapes.push(FarShape { entry, x, z, mesh: make_mesh(dice, 1, if index % 9 != 0 { 9000.0 } else { 32000.0 }) });
        }
        cells.push(BuiltCell {
            key: [source as i32 * 1000 + index as i32, 0],
            source,
            index_count,
            x,
            z,
            bounds: [x - size, x + size, 0.0, height, z - size, z + size],
            far: if has_far { FarView::Merged } else { FarView::Missing },
        });
    }
    Cells { first, cells, shapes }
}

/// Склеивает грубые виды, как это делает строитель. Не влезшие остаются у своих клеток.
fn merge(Cells { first, mut cells, shapes }: Cells) -> (Vec<BuiltCell>, Vec<MergedBatch>) {
    let (batches, rejected) = merge_far_shapes(shapes);
    for shape in rejected {
        cells[shape.entry - first].far = FarView::Own(shape.mesh);
    }
    (cells, batches)
}

enum Answer {
    Areas,
    Cells(Vec<BuiltCell>, Vec<MergedBatch>),
    Shape(usize, CellLevel, BuiltShape),
    End,
}

struct Unpacking {
    left: u32,
    entry: usize,
    level: CellLevel,
    mesh: Arc<CompressedMesh>,
}

/// Строитель: за два шага отдаёт один ответ.
struct Builder {
    dice: Dice,
    step: usize,
    requests: Vec<String>,
    answers: Option<VecDeque<Answer>>,
    unpacking: Vec<Unpacking>,
    batches: Vec<String>,
}

impl Builder {
    fn log(&mut self, line: &str) {
        self.requests.push(format!("{} {line}", self.step));
    }

    fn shape(&mut self, entry: usize, level: CellLevel, is_packed: bool) -> Answer {
        let mesh = make_mesh(&mut self.dice, if level == CellLevel::Detailed { 2 } else { 1 }, 9000.0);
        let shape = if is_packed { BuiltShape::Packed(Arc::new(CompressedMesh::new(&mesh))) } else { BuiltShape::Ready(mesh) };
        Answer::Shape(entry, level, shape)
    }

    fn print_batches(&mut self, batches: &[MergedBatch]) {
        for batch in batches {
            let mut print = Digest::new();
            print.numbers(&batch.center).numbers(&batch.positions).numbers(&batch.normals).numbers(&batch.colors).numbers(&batch.uvs);
            self.batches.push(print.numbers(&batch.indices).hex());
        }
    }
}

impl Builders for Builder {
    fn request(&mut self, order: Order) -> bool {
        if self.answers.is_some() {
            return false;
        }
        let answers = match order {
            Order::Core { .. } => unreachable!("центр города строят до прогулки"),
            Order::Boxes => {
                self.log("boxes");
                vec![Answer::Areas, Answer::End]
            }
            Order::Distant { source, first } => {
                self.log(&format!("far {} {first}", source as u8));
                let area = far_boxes().into_iter().find(|(known, _)| *known == source).unwrap().1[0];
                let (cells, batches) = merge(make_cells(&mut self.dice, source, 24, area, Cells { first, ..Cells::default() }));
                self.print_batches(&batches);
                vec![
                    Answer::Cells(cells, batches),
                    self.shape(first, CellLevel::Detailed, false),
                    self.shape(first, CellLevel::Middle, false),
                    self.shape(first + 1, CellLevel::Middle, false),
                    Answer::End,
                ]
            }
            Order::Cells(order) => {
                let circle = Digest::new().numbers(&order.circle.map_or(vec![], Vec::from)).hex();
                let cells: Vec<String> = order.cells.iter().map(|(entry, key)| format!("{entry}:{}", key[0])).collect();
                self.log(&format!("more {} {} {circle}", order.source as u8, cells.join(" ")));
                let mut answers = Vec::new();
                for (entry, _) in order.cells {
                    answers.push(self.shape(entry, CellLevel::Detailed, true));
                    answers.push(self.shape(entry, CellLevel::Middle, true));
                }
                answers.push(Answer::End);
                answers
            }
        };
        self.answers = Some(answers.into());
        true
    }

    fn interrupt(&mut self) -> bool {
        let was_busy = self.answers.take().is_some();
        if was_busy {
            self.log("stop");
        }
        was_busy
    }

    fn unpack(&mut self, entry: usize, level: CellLevel, mesh: Arc<CompressedMesh>) {
        self.unpacking.push(Unpacking { left: 2, entry, level, mesh });
    }
}

fn open_scene(is_mobile: bool) -> Scene {
    let device = Device { is_mobile, ..Device::default() };
    let home = SettingsHome { is_mobile, has_full_effects: false, pixel_ratio: 1.0 };
    let care = Care { landmark_reach: 0.8, ..Care::new(0) };
    Scene::new(SharedUniforms::default(), Graphics::new(device, care, GraphicsSettings::new(home, 2), 2), None)
}

fn take_step(digest: &mut Digest, scene: &Scene, placeholder: GeometryKey) {
    for landmark in &scene.landmarks {
        let mesh = &scene.meshes[landmark.mesh];
        let geometry = scene.store[mesh.node].geometry().unwrap();
        let slot = landmark.shapes.iter().position(|&shape| shape == LandmarkShape::Ready(geometry));
        let shown = if geometry == placeholder { 4.0 } else { slot.map_or(-1.0, |slot| slot as f64) };
        digest.numbers(&[landmark.level as f64, landmark.is_on.into(), mesh.is_on.into(), mesh.distance, shown]);
        let code = |shape: &LandmarkShape| match shape {
            LandmarkShape::Loading => 0u8,
            LandmarkShape::Missing => 1,
            LandmarkShape::Ready(_) => 2,
        };
        digest.numbers(&landmark.shapes.iter().map(code).collect::<Vec<_>>());
    }
}

/// Что каждая общая сетка рисует при таком взгляде.
fn take_groups(digest: &mut Digest, scene: &mut Scene, merged: &[MeshKey], look: &PassLook<'_>) {
    for &key in merged {
        let mut cut = scene.meshes[key].cut.take().unwrap();
        digest.number(cut(look, &mut scene.store));
        scene.meshes[key].cut = Some(cut);
        let geometry = scene.store[scene.meshes[key].node].geometry().unwrap();
        let groups: Vec<f64> = scene.store[geometry].groups.iter().flat_map(|group| [group.start as f64, group.count as f64]).collect();
        digest.numbers(&groups);
    }
}

fn check_walk(name: &str, is_mobile: bool) {
    // Arrange
    let mut walks: BTreeMap<String, Walk> = serde_json::from_str(include_str!("sights/streaming.json")).unwrap();
    let expected = walks.remove(name).unwrap();
    let mut scene = open_scene(is_mobile);
    let mut streamer = Streamer::new(&mut scene);
    let mut builder = Builder {
        dice: Dice::new(if is_mobile { 77 } else { 41 }),
        step: 0,
        requests: vec![],
        answers: None,
        unpacking: vec![],
        batches: vec![],
    };
    let cells = make_cells(&mut builder.dice, LandmarkSource::Core, 70, [-2600.0, 2600.0, -2600.0, 2600.0], Cells::default());
    let (cells, batches) = merge(make_cells(&mut builder.dice, LandmarkSource::NewMetro, 8, [-1500.0, 1500.0, -1500.0, 1500.0], cells));
    builder.print_batches(&batches);
    streamer.add_cells(&mut scene, cells, batches);
    let look = ScreenLook { render_height: 1080.0, window_height: 900.0, fov: 68.0 };
    let mut viewer = Viewer { x: 0.0, y: 0.0, eye_height: 2.0, yaw: 0.4 };
    let mut failures = VecDeque::from([190, 515, 1202]);
    let mut digest = Digest::new();
    let occlusion = HorizonOcclusion::new(None);

    for step in 1..=1400 {
        // Act
        builder.step = step;
        let now = step as f64 * STEP;
        scene.graphics.requested = [2, 0, 1][usize::from(step >= 700) + usize::from(step >= 1000)];
        let phase = step % 700;
        let speed = match phase {
            ..200 => 3.0,
            200..380 => 28.0,
            380..460 => 90.0,
            _ => 14.0,
        };
        if step % 90 == 0 {
            viewer.yaw += 0.9;
        }
        viewer.x += js::sin(viewer.yaw) * speed * (STEP / 1000.0);
        viewer.y += js::cos(viewer.yaw) * speed * (STEP / 1000.0);
        match step {
            102 => (viewer.x, viewer.y) = (2300.0, 1900.0),
            60 => (viewer.x, viewer.y) = (-1900.0, 1700.0),
            _ => {}
        }
        viewer.eye_height = if (380..460).contains(&phase) { 220.0 } else { 2.0 };
        let answer = if step % 2 == 0 { builder.answers.as_mut().and_then(VecDeque::pop_front) } else { None };
        match answer {
            Some(Answer::End) => {
                builder.answers = None;
                streamer.finish();
            }
            Some(Answer::Areas) => streamer.set_areas(far_boxes()),
            Some(Answer::Cells(cells, batches)) => streamer.add_cells(&mut scene, cells, batches),
            Some(Answer::Shape(entry, level, shape)) => streamer.add_shape(&mut scene, entry, level, shape),
            None => {}
        }
        if failures.front().is_some_and(|&failure| step >= failure) && builder.answers.take().is_some() {
            failures.pop_front();
            builder.log("fail");
            streamer.fail();
        }
        let loading = loading_distances(&scene.graphics, &look);
        let shown = shown_distances(&scene.graphics, &look);
        streamer.choose_levels(&mut scene, viewer, &shown);
        streamer.step(&mut scene, &mut builder, &loading, now);
        if (270..330).contains(&phase) {
            let place = if step < 700 { [1900.0, -1700.0] } else { [-4300.0, -1500.0] };
            let radii = if is_mobile { [130.0, 0.0] } else { [170.0, 420.0] };
            let is_ready = streamer.aim(&mut scene, &mut builder, &loading, now, (place, radii));
            digest.numbers(&[f64::from(is_ready), f64::from(streamer.is_rough_ready(place, 300.0))]);
            if phase == 329 {
                [viewer.x, viewer.y] = place;
                streamer.forget_aim();
            }
        }
        builder.unpacking.iter_mut().for_each(|job| job.left -= 1);
        while builder.unpacking.first().is_some_and(|job| job.left == 0) {
            let Unpacking { entry, level, mesh, .. } = builder.unpacking.remove(0);
            let mesh = (builder.dice.below(40) != 0).then(|| mesh.unpack().unwrap());
            streamer.finish_unpacking(&mut scene, entry, level, mesh);
        }
        take_step(&mut digest, &scene, streamer.placeholder());
        if step % 10 == 0 {
            let mut plane = || [-1.0, -1.0, -1.0, 0.0].map(|low| builder.dice.between(low, if low == 0.0 { 3000.0 } else { 1.0 }));
            let sides = Sides([plane(), plane(), plane(), plane(), plane(), plane()]);
            let kind = if step % 20 == 0 { PassKind::Shadow } else { PassKind::Main };
            let merged: Vec<MeshKey> = scene.meshes.loose().iter().copied().filter(|&key| scene.meshes[key].is_merged).collect();
            take_groups(&mut digest, &mut scene, &merged, &PassLook { kind, cascade: 0, sides, occlusion: &occlusion });

            // Assert
            let known = expected.requests.iter().zip(&builder.requests).position(|(old, new)| old != new);
            assert_eq!(known.map(|index| (&expected.requests[index], &builder.requests[index])), None, "{name}, шаг {step}");
            assert_eq!(digest.hex(), expected.states[step / 10 - 1], "{name}, шаг {step}");
        }
    }
    assert_eq!(builder.requests, expected.requests);
    assert_eq!(builder.batches, expected.batches);
}

#[test]
fn walk_on_computer_matches_old_game() {
    check_walk("desktop", false);
}

#[test]
fn walk_on_phone_matches_old_game() {
    check_walk("mobile", true);
}
