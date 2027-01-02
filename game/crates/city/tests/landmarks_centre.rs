//! Сверка памятников центра и раскладки по клеткам со старой игрой бит в бит.
//! Отпечатки снимает `node game/tools/landmarks-centre-reference.ts`, порядок случайных чисел там такой же.
#![cfg(target_arch = "aarch64")]
#![allow(clippy::approx_constant)]

mod landmark_kit;

use city::geometry::mesh_processing::{bake_ambient_occlusion, height_along};
use city::landmarks::cells::{CellCollector, CellFilter, CellLevel};
use city::landmarks::facade_kit::*;
use city::landmarks::{add_clock_face, add_flat_roof, align_to_edge_with_offset};
use shared::digest::{Dice, Digest};
use shared::geometry::{MeshBuilder, MeshSettings, PackedIndices, PackedMesh, Rgb};
use shared::js::{cos, sin};
use shared::math::length2;

const PRINTS: &str = include_str!("landmarks_centre.json");
const CENTRE: [f64; 3] = [300.0, 300.0, 900.0];

fn check_near(name: &str, near: [f64; 3], build: impl Fn(&mut MeshBuilder)) {
    landmark_kit::assert_print(PRINTS, name, &landmark_kit::print_landmark(build, near));
}

fn check(name: &str, build: impl Fn(&mut MeshBuilder)) {
    check_near(name, CENTRE, build);
}

fn check_digest(name: &str, digest: &Digest) {
    landmark_kit::assert_print(PRINTS, name, &digest.hex());
}

fn color_of(dice: &mut Dice) -> Rgb {
    [0; 3].map(|_| f64::from(dice.below(256)))
}

fn flag(dice: &mut Dice) -> bool {
    dice.below(2) == 1
}

fn placed(seed: u32, rounds: u32, draw: impl Fn(&mut MeshBuilder, &mut Dice)) -> impl Fn(&mut MeshBuilder) {
    move |mesh| {
        let mut dice = Dice::new(seed);
        for _ in 0..rounds {
            let [x, y] = [0; 2].map(|_| dice.between(-900.0, 900.0));
            mesh.at(x, y, dice.between(-360.0, 360.0));
            draw(mesh, &mut dice);
        }
    }
}

fn winter_palace_edges() -> Vec<[f64; 4]> {
    let path = format!("{}/../../../client/tests/engine/requests/landmarks.json", env!("CARGO_MANIFEST_DIR"));
    let request: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    serde_json::from_value(request["win"].clone()).unwrap()
}

#[test]
fn add_facade_parts_random_sizes_match_old_game() {
    check(
        "parts",
        placed(1, 150, |mesh, dice| {
            let color = color_of(dice);
            let [x, y, z] = [[-20.0, 20.0], [0.0, 20.0], [-5.0, 5.0]].map(|[low, high]| dice.between(low, high));
            let (width, rise) = (dice.between(1.0, 12.0), dice.between(0.4, 4.0));
            add_pediment(mesh, x, y, width, rise, z - 1.0, z + 1.0, color, flag(dice));
            let (width, height) = (dice.between(0.5, 3.0), dice.between(1.0, 5.0));
            add_window(mesh, x, y, width, height, z, WindowStyle::default());
            let (width, height) = (dice.between(0.5, 3.0), dice.between(3.0, 5.0));
            let arch_rise = dice.between(0.2, 1.4);
            let style = WindowStyle {
                arch_rise,
                panes: [3.0, 5.0],
                frame_width: 0.34,
                frame_color: color,
                depth: 0.2,
                segments: 7,
                has_sill: true,
            };
            add_window(mesh, x, y, width, height, z, style);
            let painted = ColumnStyle { color, capital: Capital::Painted([1.0, 2.0, 3.0]), sides: 7 };
            for style in [ColumnStyle::default(), ColumnStyle::plain(color, 8), painted] {
                let (radius, height) = (dice.between(0.2, 1.0), dice.between(5.0, 12.0));
                add_column(mesh, x, y, z, radius, height, style);
            }
            let from = dice.between(-20.0, 0.0);
            let to = from + dice.between(0.3, 9.0);
            let (height, spacing) = (dice.between(0.8, 1.3), dice.between(0.3, 0.8));
            add_balustrade(mesh, from, to, y, z, color, height, spacing);
        }),
    );
}

#[test]
fn add_portico_random_styles_match_old_game() {
    check(
        "porticoes",
        placed(2, 60, |mesh, dice| {
            let color = color_of(dice);
            let (x, width, columns) = (dice.between(-20.0, 20.0), dice.between(5.0, 30.0), 2 + dice.below(8));
            let size = |dice: &mut Dice| [dice.between(0.0, 5.0), dice.between(5.0, 12.0), dice.between(0.3, 0.8)];
            let [y, height, radius] = size(dice);
            add_portico(mesh, x, width, columns, y, height, radius, PorticoStyle::default());
            let [y, height, radius] = size(dice);
            let style = PorticoStyle {
                wall: dice.between(0.0, 1.0),
                projection: dice.between(1.0, 4.0),
                tympanum: Some(color),
                trim: color_of(dice),
                entablature_height: dice.between(1.0, 3.0),
                pediment_rise: Some(if flag(dice) { 0.0 } else { dice.between(1.0, 5.0) }),
                has_relief: flag(dice),
                has_plinth: flag(dice),
                relief: color,
                capital: Capital::Painted(color),
                roof_depth: dice.between(0.0, 6.0),
            };
            add_portico(mesh, x, width, columns, y, height, radius, style);
        }),
    );
}

#[test]
fn build_facade_random_lines_match_old_game() {
    use WindowOrnament::*;
    let ornaments = [None, Pediment, RoundPediment, MixedPediments, Shelf, Keystone, WithoutSill];
    check("facades", |mesh| {
        let mut dice = Dice::new(3);
        let dice = &mut dice;
        for round in 0..60 {
            let mut last = [0; 2].map(|_| dice.between(-900.0, 900.0));
            let mut line = vec![last];
            let mut heading = dice.between(-3.0, 3.0);
            for _ in 0..1 + dice.below(5) {
                let length = dice.between(3.0, 40.0);
                last = [last[0] + cos(heading) * length, last[1] + sin(heading) * length];
                line.push(last);
                heading += dice.between(-0.8, 0.8);
            }
            let wall_height = dice.between(8.0, 20.0);
            let (depth, wall_color) = (dice.between(0.2, 0.6), color_of(dice));
            let (bay_width, trim) = (dice.between(2.5, 6.0), color_of(dice));
            let rows = [0.0, 1.0, 2.0].map(|floor| FloorRow {
                y: 1.0 + floor * 4.0,
                width: dice.between(0.8, 2.0),
                height: dice.between(1.5, 3.5),
                arch_rise: if flag(dice) { 0.4 } else { 0.0 },
                ornament: ornaments[dice.below(7) as usize],
            });
            let belts = [FacadeBelt::new(4.0, 0.3, 0.2), FacadeBelt::new(8.0, 0.4, 0.5).painted(color_of(dice)).showing(StripFaces::TOP)];
            let (start_margin, end_margin) = (dice.between(0.0, 2.0), dice.between(0.0, 2.0));
            let skip = |bay: WindowBay| bay.offset > 30.0 || bay.index + 2 == bay.count;
            let skip: Option<&dyn Fn(WindowBay) -> bool> = if flag(dice) { Some(&skip) } else { Option::None };
            let roof = flag(dice).then(|| color_of(dice));
            let slope = (round % 3 == 2).then(|| RoofSlope {
                start: flag(dice).then(|| [line[0][0] + 3.0, line[0][1] + 9.0]),
                end: flag(dice).then(|| [line[0][0] + 30.0, line[0][1] + 9.0]),
                ..RoofSlope::new(wall_height + 5.0)
            });
            let plinth = flag(dice).then(|| (0.8, color_of(dice)));
            let spec = FacadeSpec {
                wall_height,
                wall_color,
                depth,
                bay_width,
                trim,
                floor_rows: &rows,
                belts: &belts,
                start_margin,
                end_margin,
                skip,
                back: [0.0, 6.0, 9.0][round % 3],
                slope,
                roof,
                plinth,
                window_segments: if flag(dice) { 6 } else { 4 },
                window_frame_width: if flag(dice) { 0.3 } else { 0.22 },
                panes: flag(dice).then_some([3.0, 6.0]),
                colonnade: flag(dice).then_some(Colonnade { from: 0.5, to: 20.5, y: 5.0, height: 7.0, radius: 0.4, spacing: 2.2 }),
                capital: Capital::Plain,
                has_balustrade: flag(dice),
            };
            let facade = build_facade(mesh, &line, &spec);
            for &offset in &facade.bays {
                facade.go(mesh, offset);
                mesh.block(0.0, 1.0, 0.0, 2.0, 2.0, 2.0, 15.0, [facade.total_length(), 0.0, 0.0]);
            }
            facade.strip(mesh, 0.2, 0.9, 3.0, 4.0, [9.0, 9.0, 9.0], 2.0, StripFaces::FRONT_ONLY);
        }
    });
}

#[test]
fn add_clock_and_flat_roof_random_outlines_match_old_game() {
    check("kit", |mesh| {
        let mut dice = Dice::new(4);
        let dice = &mut dice;
        for _ in 0..40 {
            let [x, y] = [0; 2].map(|_| dice.between(-900.0, 900.0));
            let to = [x + dice.between(-50.0, 50.0), y + dice.between(-50.0, 50.0)];
            let offset = if flag(dice) { dice.between(-5.0, 5.0) } else { 0.0 };
            let length = align_to_edge_with_offset(mesh, [x, y], to, offset);
            add_clock_face(mesh, 0.0, length / 4.0, 1.0, dice.between(0.5, 3.0));
            let corners = 3 + dice.below(9);
            let corner = |i| {
                let radius = dice.between(5.0, 30.0);
                let angle = f64::from(i) / f64::from(corners) * 6.2832;
                [x + cos(angle) * radius, y + sin(angle) * radius]
            };
            let outline: Vec<[f64; 2]> = (0..corners).map(corner).collect();
            add_flat_roof(mesh, &outline, 12.0, 3.0, color_of(dice));
        }
    });
}

#[test]
fn build_winter_palace_real_walls_match_old_game() {
    let edges = winter_palace_edges();
    check_near("winter-palace", [-150.0, 100.0, 120.0], |mesh| build_winter_palace_facades(mesh, &edges));
}

/// Большая сетка: дворец и россыпь плоскостей, у части рисунок далеко от нуля.
fn big_mesh() -> shared::geometry::Mesh {
    let mut mesh = MeshBuilder::with_settings(MeshSettings { far_detail: Some(1.0), ..MeshSettings::default() });
    build_winter_palace_facades(&mut mesh, &winter_palace_edges());
    let mut dice = Dice::new(5);
    for i in 0..9000 {
        let [x, y] = [0; 2].map(|_| dice.between(-400.0, 400.0));
        mesh.at(x, y, dice.between(-360.0, 360.0));
        let [width, height] = [0; 2].map(|_| dice.between(0.05, 9.0));
        let shift = if i % 3 == 0 { dice.between(-900.0, 900.0) } else { 0.0 };
        let quad = [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]].map(|[x, y]| {
            let normal = [dice.between(-1.0, 1.0), 0.3, 1.0];
            mesh.add_vertex([x, y, 0.0], normal, 15.0 + f64::from(i % 3), [f64::from(i); 3], [x + shift, y - shift])
        });
        mesh.add_quad(quad);
    }
    mesh.finish().parts.remove(0)
}

fn digest_packed(digest: &mut Digest, mesh: &PackedMesh) {
    for &value in mesh.positions.iter() {
        digest.number(value);
    }
    for &value in mesh.normals.iter() {
        digest.number(value);
    }
    for &value in mesh.colors.iter() {
        digest.number(value);
    }
    for &value in mesh.uvs.iter() {
        digest.number(value);
    }
    for indices in &mesh.indices {
        match indices {
            PackedIndices::Short(indices) => indices.iter().for_each(|&index| _ = digest.number(index)),
            PackedIndices::Long(indices) => indices.iter().for_each(|&index| _ = digest.number(index)),
        }
    }
}

fn check_cells(name: &str, filter: CellFilter) {
    let mesh = big_mesh();
    let mut collector = CellCollector::new(filter);
    collector.add(&mesh);
    collector.add(&mesh);
    let mut digest = Digest::new();
    for cell in collector.cells.values_mut() {
        digest.number(f64::from(cell.key[0]) * 4096.0 + f64::from(cell.key[1]));
        digest.number(cell.index_count as f64).number(cell.x).number(cell.z).numbers(&cell.bounds);
        for level in [CellLevel::Detailed, CellLevel::Middle, CellLevel::Far] {
            let mesh = cell.take(level);
            digest.number(f64::from(u8::from(mesh.is_some())));
            if let Some(mesh) = mesh {
                digest_packed(&mut digest, &mesh);
            }
        }
    }
    check_digest(name, &digest);
}

#[test]
fn collect_cells_every_filter_matches_old_game() {
    check_cells("cells-all", CellFilter::All);
    check_cells("cells-wanted", CellFilter::Wanted([[-1, -1], [-2, -1], [0, 2]].into()));
    let is_near =
        |[x, z]: [f64; 2], level: CellLevel| length2(x + 100.0, z + 100.0) < if level == CellLevel::Detailed { 200.0 } else { 420.0 };
    check_cells("cells-near", CellFilter::Near(&is_near));
}

#[test]
fn bake_occlusion_big_mesh_matches_old_game() {
    let mesh = big_mesh();
    let occlusion = bake_ambient_occlusion(&mesh.positions, &mesh.normals, &mesh.indices, 18);
    let mut digest = Digest::new();
    digest.numbers(&occlusion);
    check_digest("occlusion", &digest);
}

#[test]
fn height_along_bridge_any_share_matches_old_game() {
    let mut digest = Digest::new();
    for profile in [&[][..], &[[0.0, 1.0], [0.3, 6.0], [0.8, 5.0], [1.0, 2.0]]] {
        let mut t = -0.2;
        while t < 1.3 {
            digest.number(height_along(profile, t));
            t += 0.01;
        }
    }
    check_digest("heights", &digest);
}
