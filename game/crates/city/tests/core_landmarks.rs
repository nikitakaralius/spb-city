//! Общая сверка первого задания памятников с `client/tests/golden/engine/landmarks.json`.
//! Отпечатки считаются как в `client/tests/support/worker-stand.ts`: md5 от ключей, чисел и массивов по порядку ключей.
#![cfg(target_arch = "aarch64")]

use city::landmarks::cells::{CellCollector, CellLevel};
use city::landmarks::core_scene::{CoreLandmarks, LandmarkTag, build_core_landmarks};
use serde::Deserialize;
use serde_json::{Value, json};
use shared::geometry::{MeshBuilder, PackedIndices, PackedMesh};
use shared::landmarks::TopsPatch;
use shared::math::length2;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    win: Vec<[f64; 4]>,
    bridge_profile: Vec<[f64; 2]>,
    near: [f64; 2],
    at: [f64; 2],
    tags: Vec<RequestTag>,
}

#[derive(Deserialize)]
struct RequestTag {
    x: f64,
    y: f64,
    r: f64,
}

/// Ответ старой игры, каким его видит отпечаток.
enum Node {
    Number(f64),
    Empty,
    Object(Vec<(String, Node)>),
    Array {
        kind: &'static str,
        length: usize,
        bytes: Vec<u8>,
    },
    /// Содержимое буфера отпечаток не смотрит.
    Buffer,
}

fn object<const N: usize>(fields: [(&str, Node); N]) -> Node {
    Node::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn list(items: impl IntoIterator<Item = Node>) -> Node {
    Node::Object(items.into_iter().enumerate().map(|(index, item)| (index.to_string(), item)).collect())
}

fn numbers(values: &[f64]) -> Node {
    list(values.iter().copied().map(Node::Number))
}

fn walls(solids: &[[f64; 4]]) -> Node {
    list(solids.iter().map(|wall| numbers(wall)))
}

macro_rules! array {
    ($kind:literal, $values:expr) => {{
        let values = $values;
        Node::Array { kind: $kind, length: values.len(), bytes: values.iter().flat_map(|value| value.to_le_bytes()).collect() }
    }};
}

/// Число текстом, как в JS. Когда две кратчайшие записи одинаково близки, JS берёт чётную, а Rust нет.
fn js_text(value: f64) -> String {
    match value {
        0.0 => "0".to_owned(),
        _ if value.abs() < 1e-6 => format!("{value:e}"),
        _ => {
            let shortest = value.to_string();
            let digits = shortest.split_once('.').map_or(0, |(_, fraction)| fraction.len());
            let nearest = format!("{value:.digits$}");
            if nearest.parse() == Ok(value) { nearest } else { shortest }
        }
    }
}

fn walk(node: &mut Node, text: &mut Vec<u8>) {
    match node {
        Node::Number(value) => text.extend(js_text(*value).bytes()),
        Node::Empty => text.extend(b"null"),
        Node::Buffer => {}
        Node::Array { kind, length, bytes } => {
            text.extend(format!("{kind}{length}").bytes());
            text.append(bytes);
        }
        Node::Object(fields) => {
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            for (key, value) in fields {
                text.extend(key.bytes());
                walk(value, text);
            }
        }
    }
}

fn print(mut node: Node) -> String {
    let mut text = Vec::new();
    walk(&mut node, &mut text);
    format!("{:x}", md5::compute(text))[..12].to_owned()
}

fn tops_print(tops: &TopsPatch) -> String {
    let keys: Vec<f64> = tops.cells.iter().map(|&([x, y], _)| (f64::from(y) + 32768.0) * 65536.0 + f64::from(x) + 32768.0).collect();
    let heights: Vec<f32> = tops.cells.iter().map(|&(_, height)| height).collect();
    print(object([("keys", array!("Float64Array", keys)), ("heights", array!("Float32Array", heights))]))
}

fn shape_print(builder: MeshBuilder) -> String {
    let mut built = builder.finish();
    let mesh = built.parts.remove(0);
    let geometry = object([
        ("positions", array!("Float32Array", mesh.positions)),
        ("normals", array!("Int8Array", mesh.normals)),
        ("colors", array!("Uint8Array", mesh.colors)),
        ("uvs", array!("Float32Array", mesh.uvs)),
        ("indices", array!("Uint32Array", mesh.indices)),
    ]);
    print(object([("g", geometry), ("solids", walls(&built.solids))]))
}

fn tags_print(tags: &[LandmarkTag]) -> String {
    print(list(tags.iter().map(|tag| {
        let mut fields = vec![("x", tag.x), ("y", tag.y), ("r", tag.radius)];
        match tag.top {
            Some([x, height, z]) => {
                fields.extend([("topHeight", height), ("topX", x), ("topZ", z)].map(|(key, value)| (key, f64::from(value))))
            }
            None => fields.push(("topHeight", 0.0)),
        }
        Node::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), Node::Number(value))).collect())
    })))
}

fn mesh_counts(mesh: &PackedMesh) -> Vec<f64> {
    let counts = mesh.indices.iter().map(|indices| match indices {
        PackedIndices::Short(indices) => indices.len(),
        PackedIndices::Long(indices) => indices.len(),
    });
    std::iter::once(mesh.normals.len() / 4).chain(counts).map(|count| count as f64).collect()
}

fn cell_nodes(collector: &mut CellCollector, source: f64) -> Vec<Node> {
    let cells = collector.cells.values_mut().map(|cell| {
        let far = cell
            .take(CellLevel::Far)
            .map_or(Node::Empty, |mesh| object([("meshCounts", numbers(&mesh_counts(&mesh))), ("b", Node::Buffer)]));
        object([
            ("y", Node::Number(f64::from(cell.key[0] * 4096 + cell.key[1]))),
            ("indexCount", Node::Number(cell.index_count as f64)),
            ("src", Node::Number(source)),
            ("x", Node::Number(cell.x)),
            ("z", Node::Number(cell.z)),
            ("b", numbers(&cell.bounds)),
            ("rangeClass", Node::Number(source)),
            ("packedMesh", far),
        ])
    });
    cells.collect()
}

fn level_answers(scene: &mut CoreLandmarks) -> Vec<Value> {
    let mut answers = Vec::new();
    for (id, cell) in scene.city_cells.cells.values_mut().chain(scene.metro_cells.cells.values_mut()).enumerate() {
        for (number, level) in [(0.0, CellLevel::Detailed), (1.0, CellLevel::Middle)] {
            if let Some(mesh) = cell.take(level) {
                answers.push(json!({
                    "cellId": print(Node::Number(id as f64)),
                    "level": print(Node::Number(number)),
                    "counts": print(numbers(&mesh_counts(&mesh))),
                    "b": print(Node::Buffer),
                }));
            }
        }
    }
    answers
}

#[test]
fn build_core_landmarks_around_centre_matches_old_game() {
    // Arrange
    let request: Request = serde_json::from_str(include_str!("../../../../client/tests/engine/requests/landmarks.json")).unwrap();
    let golden: Value = serde_json::from_str(include_str!("../../../../client/tests/golden/engine/landmarks.json")).unwrap();
    let mut tags: Vec<LandmarkTag> =
        request.tags.iter().map(|tag| LandmarkTag { x: tag.x, y: tag.y, radius: tag.r, lowest_top: 0.0, top: None }).collect();
    let [x, y] = request.at;
    let is_near = |center: [f64; 2], level: CellLevel| {
        let [dx, dy] = [center[0] - x, center[1] + y].map(|distance| (distance.abs() - 110.0).max(0.0));
        length2(dx, dy) < request.near[level as usize]
    };

    // Act
    let mut scene = build_core_landmarks(&request.win, &request.bridge_profile, &mut tags, &is_near);
    let bridge = &scene.palace_bridge;
    let span = &bridge.fixed_span;
    let bridge_node = object([
        ("startHinge", numbers(&bridge.start_hinge)),
        ("endHinge", numbers(&bridge.end_hinge)),
        ("axis", numbers(&bridge.axis)),
        ("startBank", numbers(&bridge.start_bank)),
        ("endBank", numbers(&bridge.end_bank)),
        ("bridgeLength", Node::Number(bridge.length)),
        ("leafStart", Node::Number(bridge.leaf_start)),
        ("leafEnd", Node::Number(bridge.leaf_end)),
        ("at", numbers(&[span.origin_x, span.origin_y, span.cos_angle, span.sin_angle])),
    ]);
    let mut cells = cell_nodes(&mut scene.city_cells, 0.0);
    cells.extend(cell_nodes(&mut scene.metro_cells, 1.0));
    let mut answers = vec![json!({
        "solids": print(list(scene.solids.iter().map(|solids| walls(solids)))),
        "tops": tops_print(&scene.tops),
        "palaceBridge": print(bridge_node),
        "fixedSpan": shape_print(scene.palace_bridge.fixed_span.clone()),
        "startLeaf": shape_print(scene.palace_bridge.start_leaf.clone()),
        "endLeaf": shape_print(scene.palace_bridge.end_leaf.clone()),
        "ship": shape_print(scene.ship.clone()),
        "tags": tags_print(&tags),
        "cells": print(list(cells)),
    })];
    answers.extend(level_answers(&mut scene));
    answers.extend([json!({ "near": print(Node::Number(1.0)) }), json!({ "end": print(Node::Number(1.0)) })]);

    // Assert
    assert_eq!(Value::from(answers), golden);
}
