//! Стройка памятников: что приходит игре при каждой просьбе, вместе с содержимым сеток.
//! Отпечатки снимает `node game/tools/landmarks-construction-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::sync::LazyLock;

use city::landmarks::cells::CellLevel;
use city::landmarks::construction::*;
use city::landmarks::core_scene::build_core_landmarks;
use city::landmarks::outer_landmarks::western_diameter::DiameterSection;
use serde_json::{Value, json};
use shared::city::District;
use shared::digest::Digest;
use shared::geometry::{CompressedMesh, PackedMesh, shuffle_mesh_bytes};
use shared::landmarks::TopsPatch;

static PRINTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("landmarks_construction.json")).unwrap());
static REQUEST: LazyLock<Value> = LazyLock::new(|| client_json("tests/engine/requests/landmarks.json"));

fn client_file(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../../../client/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn client_json(path: &str) -> Value {
    serde_json::from_str(&client_file(path)).unwrap()
}

fn field<T: serde::de::DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn plan() -> LandmarkPlan {
    let metro = client_file("src/engine/page/traffic/metro.data.ts");
    let packed = metro.split(['"', '\'', '`']).max_by_key(|part| part.len()).unwrap();
    let sections: Vec<(Vec<f64>, Vec<f64>, f64)> = field(&REQUEST["diameterSections"]);
    let sections = sections.into_iter().map(|(points, heights, deck_width)| DiameterSection {
        points: points.as_chunks::<2>().0.to_vec(),
        heights,
        deck_width,
    });
    LandmarkPlan {
        winter_palace: field(&REQUEST["win"]),
        district: District::decode(packed).unwrap(),
        diameter_sections: sections.collect(),
    }
}

const VIEW: NearView = NearView { at: [-200.0, 100.0], ranges: [500.0, 1100.0] };

fn source_number(source: LandmarkSource) -> u8 {
    match source {
        LandmarkSource::Core => 0,
        LandmarkSource::NewMetro => 1,
        LandmarkSource::Outskirts => 2,
        LandmarkSource::Shells => 3,
        LandmarkSource::Ground => 4,
        LandmarkSource::WesternDiameter => 5,
    }
}

fn counts_of(mesh: &PackedMesh) -> Vec<f64> {
    mesh.counts().into_iter().map(|count| count as f64).collect()
}

/// Число клеток, число подробных видов и отпечаток всего, что в них лежит.
fn print_cells(cells: Vec<LandmarkCell>) -> Value {
    let mut digest = Digest::new();
    let mut levels = 0;
    let mut cells: Vec<_> = cells.into_iter().map(|LandmarkCell { source, cell }| (source, cell)).collect();
    for (source, cell) in &mut cells {
        let [x, z] = cell.key.map(f64::from);
        let [left, right, bottom, top, near, far] = cell.bounds;
        digest.numbers(&[
            x,
            z,
            cell.index_count as f64,
            source_number(*source).into(),
            cell.x,
            cell.z,
            source.range_class() as f64,
            left,
            right,
            bottom,
            top,
            near,
            far,
        ]);
        let far_mesh = cell.take(CellLevel::Far);
        digest.number(u8::from(far_mesh.is_some()));
        if let Some(mesh) = far_mesh {
            digest.numbers(&counts_of(&mesh)).numbers(&mesh.to_bytes());
        }
    }
    for (number, (_, cell)) in cells.iter_mut().enumerate() {
        for level in [CellLevel::Detailed, CellLevel::Middle] {
            if let Some(mesh) = cell.take(level) {
                levels += 1;
                digest.numbers(&[number as f64, level as usize as f64]).numbers(&counts_of(&mesh)).numbers(&mesh.to_bytes());
            }
        }
    }
    json!({ "cells": cells.len(), "levels": levels, "print": digest.hex() })
}

fn top_keys(tops: &TopsPatch) -> Vec<f64> {
    tops.cells.iter().map(|&([x, y], _)| (f64::from(y) + 32768.0) * 65536.0 + f64::from(x) + 32768.0).collect()
}

fn top_heights(tops: &TopsPatch) -> Vec<f32> {
    tops.cells.iter().map(|&(_, height)| height).collect()
}

#[test]
fn build_core_landmarks_from_palace_square_matches_old_game() {
    let core = build_core_landmarks(&plan().winter_palace, &[], &mut [], &|center, level| VIEW.needs(center, level));

    let collectors = [(LandmarkSource::Core, core.city_cells), (LandmarkSource::NewMetro, core.metro_cells)];
    let cells =
        collectors.into_iter().flat_map(|(source, collector)| collector.cells.into_values().map(move |cell| LandmarkCell { source, cell }));
    assert_eq!(print_cells(cells.collect()), PRINTS["core"]);
}

#[test]
fn build_distant_landmarks_each_source_matches_old_game() {
    let plan = plan();

    for (source, name) in LandmarkSource::DISTANT.into_iter().zip(["outskirts", "shells", "ground", "western-diameter"]) {
        let DistantLandmarks { solids, tops, cells } = build_distant_landmarks(source, &plan, VIEW);

        let mut walls = Digest::new();
        for solid in &solids {
            walls.numbers(solid);
        }
        walls.numbers(&top_keys(&tops)).numbers(&top_heights(&tops));
        let mut print = print_cells(cells);
        print["walls"] = walls.hex().into();
        assert_eq!(print, PRINTS[name], "{name}");
    }
}

/// Строит клетки из эталона и сравнивает числа, уже переставленные для сжатия.
fn assert_wanted_cells(name: &str, source: LandmarkSource, has_occlusion: bool) {
    let print = &PRINTS[name];
    let keys: Vec<[i32; 2]> = field(&print["keys"]);
    let circle = print.get("circle").map(field);
    let wanted = WantedCells { source, keys: keys.iter().copied().collect(), circle, has_occlusion };
    let mut digest = Digest::new();
    let mut levels = 0;

    for CellMesh { key, level, mesh } in build_wanted_cells(&plan(), wanted) {
        let number = keys.iter().position(|&wanted| wanted == key).unwrap();
        digest.numbers(&[number as f64, level as usize as f64]).numbers(&counts_of(&mesh));
        digest.numbers(&shuffle_mesh_bytes(&mesh.counts(), &mesh.to_bytes()));
        levels += 1;
        assert!(CompressedMesh::new(&mesh).unpack() == Ok(mesh), "{name}: после сжатия сетка другая");
    }

    assert_eq!((levels, digest.hex().into()), (print["levels"].as_u64().unwrap(), print["print"].clone()), "{name}");
}

#[test]
fn build_wanted_cells_of_core_in_circle_with_occlusion_matches_old_game() {
    assert_wanted_cells("wanted-core", LandmarkSource::Core, true);
}

#[test]
fn build_wanted_cells_of_shells_matches_old_game() {
    assert_wanted_cells("wanted-shells", LandmarkSource::Shells, false);
}

#[test]
fn build_preview_around_player_matches_old_game() {
    let preview = build_preview(&plan(), VIEW.at, 450.0);

    let mut digest = Digest::new();
    for PreviewCell { x, z, bounds: [left, right, bottom, top, near, far], mesh } in &preview {
        digest.numbers(&[*x, *z, *left, *right, *bottom, *top, *near, *far]).numbers(&counts_of(mesh)).numbers(&mesh.to_bytes());
    }
    assert_eq!(json!({ "cells": preview.len(), "print": digest.hex() }), PRINTS["preview"]);
}

#[test]
fn distant_landmark_boxes_match_old_game() {
    let boxes = distant_landmark_boxes(&plan());

    let mut digest = Digest::new();
    for (source, boxes) in &boxes {
        digest.number(source_number(*source));
        for rectangle in boxes {
            digest.numbers(rectangle);
        }
    }
    assert_eq!(digest.hex(), PRINTS["boxes"].as_str().unwrap());
}
