//! Дворцы, соборы и корабли центра совпадают со старой игрой до каждого числа.
//! Отпечатки снимает `node game/tools/landmarks-centre-sights-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod landmark_kit;

use city::landmarks::central_buildings::*;
use landmark_kit::print_landmark;
use shared::geometry::MeshBuilder;

const PRINTS: &str = include_str!("landmarks_centre_sights.json");

fn check(name: &str, build: impl Fn(&mut MeshBuilder)) {
    let prints: serde_json::Value = serde_json::from_str(PRINTS).unwrap();
    let near = serde_json::from_value(prints[name]["near"].clone()).unwrap();
    assert_eq!(print_landmark(build, near), prints[name]["print"].as_str().unwrap(), "{name} не совпал со старой игрой");
}

macro_rules! sights {
    ($($test:ident: $name:literal => $build:expr;)+) => {
        $(#[test]
        fn $test() {
            check($name, $build);
        })+
    };
}

sights! {
    add_central_landmarks_matches_old_game: "central-buildings" => add_central_landmarks;
    add_alexander_column_matches_old_game: "alexander-column" => add_alexander_column;
    add_circus_matches_old_game: "circus" => add_circus;
    add_kunstkamera_matches_old_game: "kunstkamera" => add_kunstkamera;
    add_mariinsky_palace_matches_old_game: "mariinsky-palace" => add_mariinsky_palace;
    add_mikhailovsky_palace_matches_old_game: "mikhailovsky-palace" => add_mikhailovsky_palace;
    add_peter_paul_fortress_matches_old_game: "peter-paul-fortress" => add_peter_paul_fortress;
    add_trinity_bridge_matches_old_game: "trinity-bridge" => add_trinity_bridge;
    add_vladimir_cathedral_matches_old_game: "vladimir-cathedral" => add_vladimir_cathedral;
}
