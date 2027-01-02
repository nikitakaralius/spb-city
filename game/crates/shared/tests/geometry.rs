//! Сверка сборщика сеток со старой игрой бит в бит. Отпечатки снимает `node game/tools/geometry-reference.ts`,
//! порядок случайных чисел там такой же.
#![cfg(target_arch = "aarch64")]

use serde_json::Value;
use shared::digest::{Dice, Digest};
use shared::geometry::*;
use shared::js;

const SETTINGS: [MeshSettings; 3] = [
    MeshSettings { near: None, far_detail: None, vertex_limit: None },
    MeshSettings { near: None, far_detail: Some(1.0), vertex_limit: None },
    MeshSettings { near: Some([0.0, 0.0, 600.0]), far_detail: Some(3.0), vertex_limit: None },
];

fn reference() -> Value {
    serde_json::from_str(include_str!("geometry.json")).unwrap()
}

fn assert_print(name: &str, digest: &Digest) {
    assert_eq!(digest.hex(), reference()["prints"][name].as_str().unwrap(), "{name}");
}

fn digest_mesh(digest: &mut Digest, mesh: &Mesh) {
    digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
    if let Some(far) = &mesh.far_indices {
        digest.numbers(far);
    }
}

fn check(name: &str, seed: u32, draw: impl Fn(&mut MeshBuilder, &mut Dice, u32)) {
    // Arrange
    let mut digest = Digest::new();

    // Act
    for settings in SETTINGS {
        let mut dice = Dice::new(seed);
        let mut mesh = MeshBuilder::with_settings(settings);
        for round in 0..120 {
            let x = dice.between(-500.0, 500.0);
            let y = dice.between(-500.0, 500.0);
            mesh.at(x, y, dice.between(-360.0, 360.0));
            draw(&mut mesh, &mut dice, round);
        }
        let built = mesh.finish();
        digest_mesh(&mut digest, &built.parts[0]);
        for solid in &built.solids {
            digest.numbers(solid);
        }
    }

    // Assert
    assert_print(name, &digest);
}

fn spot(dice: &mut Dice, reach: f64) -> [f64; 3] {
    let x = dice.between(-reach, reach);
    let y = dice.between(0.0, reach);
    [x, y, dice.between(-reach, reach)]
}

fn paint(dice: &mut Dice) -> Rgb {
    let r = dice.between(0.0, 300.0);
    let g = dice.between(-20.0, 255.0);
    [r, g, f64::from(dice.below(256))]
}

fn size(dice: &mut Dice) -> f64 {
    js::pow(dice.unit(), 3.0) * 30.0 + 0.02
}

fn sizes(dice: &mut Dice, scale: f64) -> [f64; 3] {
    std::array::from_fn(|_| size(dice) / scale)
}

fn profile_of(dice: &mut Dice, count: u32) -> Vec<[f64; 2]> {
    let mut height = dice.between(0.0, 1.0);
    (0..count)
        .map(|i| {
            if i % 4 != 3 {
                height += size(dice) / 4.0;
            }
            [if i % 5 == 4 { 0.0 } else { size(dice) / 3.0 }, height]
        })
        .collect()
}

#[test]
fn block_random_sizes_matches_game() {
    check("block", 101, |mesh, dice, round| {
        let [x, y, z] = spot(dice, 4.0);
        let [width, height, depth] = sizes(dice, 1.0);
        let color = paint(dice);
        let alpha = if round % 3 == 0 { f64::from(dice.below(256)) } else { 255.0 };
        mesh.block_with_alpha(x, y, z, width, height, depth, f64::from(round % 40), color, alpha);
        mesh.solid(x, z, width, depth).round(x, z, width);
    });
}

#[test]
fn lathe_random_profiles_matches_game() {
    check("lathe", 102, |mesh, dice, round| {
        let [x, y, z] = spot(dice, 20.0);
        let count = 2 + dice.below(9);
        let profile = profile_of(dice, count);
        let color = paint(dice);
        let material = f64::from(round % 40);
        let segments = (!round.is_multiple_of(4)).then(|| 3 + dice.below(30));
        let scale_x = dice.between(0.3, 2.0);
        let scale_z = dice.between(0.3, 2.0);
        let start_angle = dice.between(-3.0, 3.0);
        let arc = round.is_multiple_of(3).then(|| dice.between(0.4, 6.0));
        let twist = if round % 5 == 0 { dice.between(-1.0, 1.0) } else { 0.0 };
        let uv = if round % 4 == 2 { LatheUv::Turn { u_repeats: 5.0, v_repeats: 3.0 } } else { LatheUv::Meters };
        let (flat, hard) = (round % 2 == 1, round % 7 < 3);
        let options = LatheOptions { segments, scale_x, scale_z, start_angle, arc, twist, alpha: 200.0, flat, hard, uv };
        mesh.lathe(x, y, z, &profile, material, color, options);
        mesh.lathe(x, y, z, &profile, material, paint(dice), LatheOptions::default());
    });
}

#[test]
fn turned_shapes_random_sizes_match_game() {
    check("turned", 103, |mesh, dice, _| {
        let [x, y, z] = spot(dice, 20.0);
        let color = paint(dice);
        let (radius, height) = (size(dice) / 10.0, size(dice));
        mesh.column(x, y, z, radius, height, 16.0, color);
        let end = spot(dice, 20.0);
        mesh.columns([x, z], [end[0], end[2]], 1 + dice.below(4), y, 0.3, 5.0, 16.0, color);
        let (radius, height) = (size(dice), size(dice));
        mesh.dome(x, y, z, radius, height, 9.0, color, LatheOptions::default());
        let (radius, height) = (size(dice), size(dice));
        mesh.dome(x, y, z, radius, height, 9.0, color, LatheOptions { flat: true, ..LatheOptions::segments(10) });
        let (radius, height) = (size(dice), size(dice));
        mesh.onion(x, y, z, radius, height, 9.0, color, OnionOptions::default());
        let (radius, height) = (size(dice), size(dice));
        mesh.onion(x, y, z, radius, height, 9.0, color, OnionOptions { lathe: LatheOptions::segments(9), without_cross: true });
        mesh.cross(x, y, z, size(dice));
        mesh.ball(x, y, z, sizes(dice, 4.0), 7.0, color, 14);
        mesh.ball(x, y, z, [1.0, 2.0, 1.0], 7.0, color, 9);
    });
}

#[test]
fn flat_shapes_random_corners_match_game() {
    check("flat", 104, |mesh, dice, round| {
        let [x, y, z] = spot(dice, 20.0);
        let color = paint(dice);
        let [width, rise, depth] = sizes(dice, 1.0);
        let turn = if round % 2 == 1 { 0.0 } else { dice.between(-3.0, 3.0) };
        mesh.pediment(x, y, z, width, rise, depth, 4.0, color, turn);
        let corners = std::array::from_fn(|_| spot(dice, 20.0));
        mesh.face(corners, spot(dice, 20.0), 5.0, color).plate(corners, 6.0, color);
        let (from, to) = (spot(dice, 20.0), spot(dice, 20.0));
        mesh.beam(from, to, [0.3, 0.4], [0.1, 0.2], 6.0, color);
    });
}

#[test]
fn tubes_random_sections_match_game() {
    check("tube", 105, |mesh, dice, round| {
        let color = paint(dice);
        let (from, to) = (spot(dice, 6.0), spot(dice, 6.0));
        let radius = size(dice) / 20.0;
        mesh.bar(from, to, radius, 23.0, color).tapered_bar(from, to, [radius, radius / 2.0], 23.0, color);
        let count = 2 + dice.below(5);
        let sections: Vec<[f64; 4]> = (0..count)
            .map(|_| {
                let [x, y, z] = spot(dice, 6.0);
                [x, y, z, size(dice) / 10.0]
            })
            .collect();
        mesh.tube(&sections, 8.0, color, TubeOptions::default());
        let oval: Vec<[f64; 5]> = sections.iter().map(|&[x, y, z, radius]| [x, y, z, radius, size(dice) / 10.0]).collect();
        let options = TubeOptions {
            segments: Some(3 + dice.below(12)),
            steps: Some(1 + dice.below(5)),
            open: round % 2 == 1,
            u_repeats: (round % 3 == 0).then_some(4.0),
            starts_from_x: round % 4 == 0,
        };
        mesh.tube(&oval, 8.0, color, options);
        let path: Vec<[f64; 2]> = sections.iter().map(|section| [section[0], section[2]]).collect();
        mesh.rail(&path, from[1], 1.05, color);
    });
}

#[test]
fn hull_arch_and_plane_random_sizes_match_game() {
    check("large", 106, |mesh, dice, round| {
        let color = paint(dice);
        let stations: [[f64; 4]; 5] = std::array::from_fn(|i| {
            let half_beam = dice.between(1.0, 4.0);
            let deck = dice.between(1.0, 5.0);
            [i as f64 * 8.0 - 16.0, half_beam, deck, dice.between(3.0, 6.0)]
        });
        let is_plain = round % 2 == 1;
        let (one, two) = ([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]);
        mesh.hull(&stations, 1.5, color, if is_plain { HullOptions::default() } else { HullOptions { below_waterline: one, deck: two } });
        let [x, y, z] = spot(dice, 20.0);
        let opening = dice.between(1.0, 4.0);
        let (width, depth) = (opening + size(dice), size(dice));
        let opening = [opening, dice.between(4.0, 7.0)];
        let options = if is_plain { ArchOptions::default() } else { ArchOptions { inner: Some(one), trim: two } };
        mesh.arch(x, y, z, [width, 9.0, depth], opening, 12.0, color, options);
        if round % 10 == 0 {
            mesh.plane(color);
        }
    });
}

#[test]
fn far_box_muted_figure_matches_game() {
    check("farBox", 107, |mesh, dice, _| {
        let first_vertex = mesh.vertex_count();
        let [x, y, z] = spot(dice, 20.0);
        let radii = sizes(dice, 1.0);
        let color = paint(dice);
        mesh.mute(|mesh| {
            mesh.ball(x, y, z, radii, 34.0, color, 14);
        });
        mesh.add_far_box(first_vertex);
        mesh.placed(x, z, dice.between(-3.0, 3.0), |mesh| {
            mesh.block(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, [8.0, 9.0, 10.0]);
        });
    });
}

#[test]
fn relief_random_sizes_matches_game() {
    check("relief", 108, |mesh, dice, round| {
        let [x, y, z] = spot(dice, 20.0);
        let color = paint(dice);
        let (width, height, depth) = (size(dice), size(dice), size(dice) / 20.0);
        let faces = SlabFaces::from_bits((round % 8) as u8);
        add_wall_slab(mesh, WallSlab { faces, ..WallSlab::new(x, y, width, height, z, z + depth, color) });
        let (width, height) = (size(dice), size(dice));
        add_wall_slab(mesh, WallSlab::new(x, y, width, height, z, z + 1.0, color));
        let reach = size(dice);
        let outline: [[f64; 2]; 6] = std::array::from_fn(|i| [x + js::cos(i as f64) * reach, y + js::sin(i as f64) * size(dice)]);
        add_flat_polygon(mesh, Polygon::new(&outline, z, color));
        add_flat_polygon(mesh, Polygon { material: 7.0, uv_size: Some([3.0, 2.0]), alpha: 90.0, ..Polygon::new(&outline, z, color) });
        let radii = [size(dice) / 5.0, size(dice) / 5.0];
        add_medallion(mesh, [x, y, z], radii, Medallion::Oval(color), 0.2, 8);
        let radii = [size(dice) / 5.0, size(dice) / 5.0];
        add_medallion(mesh, [x, y, z], radii, Medallion::GiltEmblem, 0.1, 10);
    });
}

#[test]
fn inscription_all_letters_matches_game() {
    const WORDS: [&str; 5] = ["АЯЙЖ-ШЩ", "ПОДЪЁМ 1947", "ЦЫПЛЁНОК", "ЭХ ЮЗЕФ БГ", "КМНРСТУ ЧЬ0"];
    check("inscription", 109, |mesh, dice, round| {
        let (origin, direction, outward) = (spot(dice, 20.0), spot(dice, 1.0), spot(dice, 1.0));
        let height = dice.between(0.3, 9.0);
        mesh.inscription(WORDS[round as usize % 5], origin, direction, outward, height, 11.0, paint(dice));
    });
}

#[test]
fn at_over_vertex_limit_starts_new_part() {
    // Arrange
    let mut mesh = MeshBuilder::with_settings(MeshSettings { far_detail: Some(1.0), vertex_limit: Some(100), near: None });

    // Act
    for i in 0..30 {
        let i = f64::from(i);
        mesh.at(i, 1.0, i).block(0.0, 0.0, 0.0, 3.0, 3.0, 3.0, 1.0, [1.0, 2.0, 3.0]);
    }
    let built = mesh.finish();

    // Assert
    let mut digest = Digest::new();
    built.parts.iter().for_each(|part| digest_mesh(&mut digest, part));
    digest.number(built.parts.len() as f64);
    assert_print("limited", &digest);
}

fn digest_prop(digest: &mut Digest, mesh: &PropMesh) {
    let floats = |values: Vec<f64>| values.into_iter().map(|value| value as f32).collect::<Vec<_>>();
    digest.numbers(&floats(mesh.positions.concat())).numbers(&floats(mesh.normals.concat())).numbers(&floats(mesh.colors.concat()));
    digest.numbers(&mesh.indices);
}

#[test]
fn facade_trim_every_kind_matches_game() {
    let names = ["straightPediment", "triangularPediment", "curvedPediment", "windowSill", "keystone", "mascaron"];
    for (trim, name) in FacadeTrim::ALL.into_iter().zip(names) {
        // Arrange
        let mut mesh = PropMesh::default();

        // Act
        trim.draw(&mut mesh);

        // Assert
        let mut digest = Digest::new();
        digest_prop(&mut digest, &mesh);
        assert_print(name, &digest);
    }
}

#[test]
fn prop_shapes_random_sizes_match_game() {
    // Arrange
    let mut dice = Dice::new(77);
    let mut digest = Digest::new();
    let tint = |dice: &mut Dice| {
        let [r, g, b] = paint(dice);
        [r, g, b, 0.5]
    };

    // Act
    for round in 0..60 {
        let dice = &mut dice;
        let mut mesh = PropMesh::default();
        let base = spot(dice, 20.0);
        mesh.block(base, sizes(dice, 1.0), tint(dice));
        mesh.tapered_block(base, sizes(dice, 1.0), tint(dice), [0.5, 0.7]);
        mesh.cylinder(base, &profile_of(dice, 5), tint(dice), 8, [1.0, 1.0]);
        mesh.cylinder(base, &profile_of(dice, 5), tint(dice), 11, [0.5, 2.0]);
        let step = if round % 2 == 1 { 1.0 } else { -1.0 };
        let rings: [[[f64; 3]; 7]; 4] = std::array::from_fn(|ring| {
            std::array::from_fn(|i| [js::cos(i as f64) * size(dice), js::sin(i as f64) * 3.0, ring as f64 * step])
        });
        mesh.loft(Loft { rings: &rings, color: tint(dice), with_caps: round % 3 != 0 });
        digest_prop(&mut digest, &mesh);
    }

    // Assert
    assert_print("props", &digest);
}

#[test]
fn view_mesh_buffer_short_indices_matches_game() {
    // Arrange
    let mut dice = Dice::new(78);
    let counts = [300, 77, 5];
    let layout = mesh_column_layout(&counts);
    let bytes: Vec<u8> = (0..layout.iter().map(|column| column.length * column.number_size).sum()).map(|_| dice.below(256) as u8).collect();

    // Act
    let mesh = view_mesh_buffer(&counts, &bytes).unwrap();

    // Assert
    let mut digest = Digest::new();
    digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs);
    for indices in &mesh.indices {
        match indices {
            PackedIndices::Short(indices) => digest.numbers(indices),
            PackedIndices::Long(indices) => digest.numbers(indices),
        };
    }
    for columns in [layout, mesh_column_layout(&[70000, 4])] {
        let flat: Vec<[f64; 3]> =
            columns.iter().map(|column| [column.length, column.stride, column.number_size].map(|n| n as f64)).collect();
        digest.numbers(&flat.concat());
    }
    assert_print("packed", &digest);
}

#[test]
fn inflate_node_output_returns_source() {
    // Arrange
    let packed = &reference()["packed"];
    let hex = packed["deflated"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();

    // Act
    let text = inflate(&bytes).unwrap();

    // Assert
    assert_eq!(text, packed["source"].as_str().unwrap().as_bytes());
}

#[test]
fn inflate_damaged_bytes_returns_error() {
    // Act
    let result = inflate(&[0xff, 1, 2]);

    // Assert
    assert_eq!(result, Err(InflateError));
}
