//! Сверка мелочей вокруг мест со старой игрой бит в бит. Отпечатки снимает `node game/tools/sights-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::BTreeMap;

use shared::digest::Digest;
use shared::geometry::MeshBuilder;
use world::sights::{bridge_walls, details};

fn assert_print(name: &str, digest: &Digest) {
    let prints: BTreeMap<String, String> = serde_json::from_str(include_str!("sights/details.json")).unwrap();
    assert_eq!(digest.hex(), prints[name], "{name}");
}

#[test]
fn details_built_match_old_game() {
    let details = details::details();

    for (index, detail) in details.iter().enumerate() {
        let mut builder = MeshBuilder::new();
        builder.lattice_panel = Some(details::add_lattice_panel);
        (detail.build)(&mut builder, [detail.x, detail.y]);
        let built = builder.finish();
        let mesh = &built.parts[0];
        let mut digest = Digest::new();
        let [near, middle, far] = detail.visible_from;
        digest.numbers(&[detail.x, detail.y, detail.radius, near, middle, far]);
        digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
        assert_print(&format!("detail {index}"), &digest);
    }
}

#[test]
fn clearings_collected_match_old_game() {
    let mut digest = Digest::new();

    for spot in details::clearings() {
        digest.numbers(&[spot.x, spot.y, spot.radius, spot.wire_radius.unwrap_or(-1.0)]);
    }

    assert_print("clearings", &digest);
}

#[test]
fn walls_collected_match_old_game() {
    let (mut walls, mut bridge) = (Digest::new(), Digest::new());

    details::walls().iter().for_each(|wall| _ = walls.numbers(wall));
    for wall in bridge_walls() {
        bridge.numbers(&[wall.from[0], wall.from[1], wall.to[0], wall.to[1], wall.top, wall.bottom]);
    }

    assert_print("walls", &walls);
    assert_print("bridge walls", &bridge);
}
