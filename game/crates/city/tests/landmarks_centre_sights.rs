//! Дворцы, соборы и корабли центра совпадают со старой игрой до каждого числа.
//! Отпечатки снимает `node game/tools/landmarks-centre-sights-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod landmark_kit;

use city::geometry::TileBox;
use city::landmarks::central_buildings::*;
use city::landmarks::statue_models::statue_models;
use city::landmarks::summer_garden::*;
use city::landmarks::*;
use city::tiles::{TileMeshBuilder, cap_height_near_bridge};
use landmark_kit::print_landmark;
use shared::digest::{Dice, Digest};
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
    add_smolny_cathedral_matches_old_game: "smolny-cathedral" => cathedrals::add_smolny_cathedral;
    add_trinity_cathedral_matches_old_game: "trinity-cathedral" => cathedrals::add_trinity_cathedral;
    add_naval_cathedral_matches_old_game: "naval-cathedral" => cathedrals::add_naval_cathedral;
    build_ships_and_soviet_house_matches_old_game: "ships" => ships::build_ships_and_soviet_house;
    add_stock_exchange_matches_old_game: "stock-exchange" => stock_exchange::add_stock_exchange;
    build_alexandrinsky_theatre_matches_old_game: "alexandrinsky-theatre" => central_sights::build_alexandrinsky_theatre;
    build_eliseyev_emporium_matches_old_game: "eliseyev-emporium" => central_sights::build_eliseyev_emporium;
    build_kazan_cathedral_matches_old_game: "kazan-cathedral" => central_sights::build_kazan_cathedral;
    build_peter_and_paul_cathedral_matches_old_game: "peter-and-paul-cathedral" => central_sights::build_peter_and_paul_cathedral;
    build_rostral_columns_matches_old_game: "rostral-columns" => central_sights::build_rostral_columns;
    build_savior_on_blood_matches_old_game: "savior-on-blood" => central_sights::build_savior_on_blood;
    build_garden_fountains_matches_old_game: "garden-fountains" => summer_garden::build_garden_fountains;
    build_garden_sculptures_matches_old_game: "garden-sculptures" => summer_garden::build_garden_sculptures;
    build_bronze_horseman_matches_old_game: "bronze-horseman" => |mesh| bronze_horseman::build_bronze_horseman(mesh, -100.0, -200.0);
    build_narva_gate_matches_old_game: "narva-gate" => |mesh| triumphal_gates::build_narva_gate(mesh, [96.0, 130.0, 116.0], [142.0, 120.0, 110.0], [214.0, 170.0, 70.0]);
    build_moscow_triumphal_gate_matches_old_game: "moscow-gate" => |mesh| triumphal_gates::build_moscow_triumphal_gate(mesh, [142.0, 120.0, 110.0], [214.0, 170.0, 70.0]);
    build_catherine_monument_matches_old_game: "catherine-monument" => |mesh| triumphal_gates::build_catherine_monument(mesh, [70.0, 80.0, 74.0], [214.0, 170.0, 70.0]);
}

fn check_digest(name: &str, digest: &Digest) {
    let prints: serde_json::Value = serde_json::from_str(PRINTS).unwrap();
    assert_eq!(digest.hex(), prints[name].as_str().unwrap(), "{name} не совпало со старой игрой");
}

#[test]
fn garden_questions_match_old_game_at_twenty_thousand_points() {
    let (mut dice, mut digest) = (Dice::new(7), Digest::new());

    for _ in 0..20000 {
        let (x, y, size) = (dice.between(880.0, 1270.0), dice.between(280.0, 1000.0), dice.between(1.0, 300.0));
        digest.number(is_in_summer_garden(x, y)).number(overlaps_summer_garden(x - 300.0, y, size));
        digest.number(is_near_hedge_or_fountain(x, y, size / 60.0)).number(avoid_tree_variant(dice.unit()));
    }

    check_digest("garden-spots", &digest);
}

#[test]
fn garden_mask_layers_match_old_game() {
    let mut digest = Digest::new();

    for (color, outlines) in garden_mask_layers() {
        digest.numbers(&color);
        for outline in outlines {
            digest.numbers(outline.as_flattened());
        }
    }

    check_digest("garden-mask", &digest);
}

#[test]
fn garden_hedges_match_old_game_in_every_tile() {
    let mut digest = Digest::new();

    for origin in [800.0, 1050.0].into_iter().flat_map(|x| [250.0, 500.0, 750.0].map(|y| [x, y])) {
        for hedge in garden_hedges(origin, 250.0) {
            let TileBox { center: [x, y], base_y, angle, half: [length, width], height, color: [r, g, b], material } = hedge;
            digest.numbers(&[x, y, base_y, angle, length, width, height, r, g, b, material.into()]);
        }
    }

    check_digest("garden-hedges", &digest);
}

#[test]
fn garden_benches_match_old_game() {
    let mut digest = Digest::new();

    for bench in garden_benches(|x, _| x > 1020.0) {
        digest.numbers(&[bench.x, bench.y, bench.turn, bench.noise]);
    }

    check_digest("garden-benches", &digest);
}

#[test]
fn statue_models_match_old_game() {
    let mut digest = Digest::new();

    for model in [&statue_models().statue, &statue_models().bust] {
        digest.numbers(&model.positions).numbers(&model.normals).numbers(&model.colors).numbers(&model.indices);
    }

    check_digest("statue-models", &digest);
}

#[test]
fn build_bridge_approach_matches_old_game_in_every_tile() {
    let mut digest = Digest::new();

    for origin in [4500.0, 5000.0].into_iter().flat_map(|x| [-1500.0, -1000.0].map(|y| [x, y])) {
        let mut mesh = TileMeshBuilder::for_tile();
        nevsky_bridge::build_bridge_approach(&mut mesh, origin);
        if let Some(mesh) = mesh.finish() {
            digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
        }
    }

    check_digest("bridge-approach", &digest);
}

#[test]
fn cap_height_near_bridge_matches_old_game_at_twenty_thousand_points() {
    let (mut dice, mut digest) = (Dice::new(8), Digest::new());

    for _ in 0..20000 {
        let at = [dice.between(4550.0, 5050.0), dice.between(-1520.0, -1180.0)];
        digest.number(cap_height_near_bridge(at, dice.between(3.0, 8.0)));
    }

    check_digest("bridge-height-cap", &digest);
}
