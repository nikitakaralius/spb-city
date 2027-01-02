//! Сверка памятников города со старой игрой бит в бит: вершины, цвета, дальняя сетка и стены.
//! Отпечатки снимает `node game/tools/city-landmarks-reference.ts`.
#![cfg(target_arch = "aarch64")]

use std::collections::BTreeMap;

use city::landmarks::city_landmarks::chariot::{ChariotStyle, add_chariot};
use city::landmarks::city_landmarks::colors::MONUMENT_BRONZE;
use city::landmarks::city_landmarks::kit::add_stroke_text;
use city::landmarks::city_landmarks::palace_bridge::{PalaceBridge, build_palace_bridge};
use city::landmarks::city_landmarks::sign_text::add_sign_text;
use city::landmarks::city_landmarks::{self as sights, is_at_new_station_site};
use city::landmarks::{elagin_palace, konstantinovsky_palace, lakhta_center, petrograd_monument, petrogradsky_islands, tall_masts};
use serde::Deserialize;
use shared::city::District;
use shared::digest::{Dice, Digest};
use shared::geometry::{BuiltMesh, MeshBuilder, MeshSettings};

#[derive(Deserialize)]
struct Reference {
    meshes: BTreeMap<String, MeshReference>,
    prints: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct MeshReference {
    near: [f64; 3],
    prints: [String; 3],
}

fn reference() -> Reference {
    serde_json::from_str(include_str!("city_landmarks.json")).unwrap()
}

fn digest_mesh(digest: &mut Digest, built: &BuiltMesh) {
    let mesh = &built.parts[0];
    digest.numbers(&mesh.positions).numbers(&mesh.normals).numbers(&mesh.colors).numbers(&mesh.uvs).numbers(&mesh.indices);
    if let Some(far) = &mesh.far_indices {
        digest.numbers(far);
    }
    for solid in &built.solids {
        digest.numbers(solid);
    }
}

/// Строит памятник с тремя настройками и отвечает, какие не сошлись.
fn mismatches(name: &str, reference: &MeshReference, draw: &dyn Fn(&mut MeshBuilder)) -> Vec<String> {
    let plain = MeshSettings { near: None, far_detail: None, vertex_limit: None };
    let settings = [
        plain,
        MeshSettings { far_detail: Some(1.0), ..plain },
        MeshSettings { near: Some(reference.near), far_detail: Some(3.0), ..plain },
    ];
    let checks = ["без дальней сетки", "с дальней сеткой", "только рядом"].into_iter().zip(settings).zip(&reference.prints);
    checks
        .filter_map(|((case, settings), expected)| {
            let mut mesh = MeshBuilder::with_settings(settings);
            draw(&mut mesh);
            let mut digest = Digest::new();
            digest_mesh(&mut digest, &mesh.finish());
            (digest.hex() != *expected).then(|| format!("{name} {case}"))
        })
        .collect()
}

type Landmark = Box<dyn Fn(&mut MeshBuilder)>;

fn add_texts(mesh: &mut MeshBuilder) {
    const LETTERS: &str = "АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ- 1a";
    mesh.at(300.0, -200.0, 25.0);
    for (y, direction) in [(2.0, 1.0), (5.0, -1.0)] {
        add_stroke_text(mesh, LETTERS, 1.0, y, 3.0, 1.5, 1.2, 0.1, 19.0, [200.0, 100.0, 50.0], direction);
    }
    add_sign_text(mesh, LETTERS, 8.0, 1.0, 2.0, 1.7, 0.2, 17.0, [10.0, 20.0, 30.0]);
}

fn add_chariots(mesh: &mut MeshBuilder) {
    let fanned = ChariotStyle { is_fanned: true, bronze: [90.0, 120.0, 80.0], ..ChariotStyle::default() };
    add_chariot(mesh, [100.0, 50.0, 30.0], 2.0, 20.0, 6, 1.4, fanned);
    add_chariot(mesh, [140.0, 50.0, -70.0], 1.0, 3.0, 3, 0.8, ChariotStyle::default());
}

fn metro_district() -> District {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../client/src/engine/page/traffic/metro.data.ts");
    let source = std::fs::read_to_string(path).unwrap();
    let packed = source.split(['"', '\'', '`']).max_by_key(|part| part.len()).unwrap();
    District::decode(packed).unwrap()
}

fn landmark_request() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../client/tests/engine/requests/landmarks.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn landmarks_each_matches_old_game() {
    // Arrange
    let reference = reference();
    let district = metro_district();
    let winter_palace: Vec<[f64; 4]> = serde_json::from_value(landmark_request()["win"].clone()).unwrap();
    let landmarks: Vec<(&str, Landmark)> = vec![
        ("academy_of_arts", Box::new(sights::academy_of_arts::add_academy_of_arts)),
        ("admiralty", Box::new(sights::admiralty::add_admiralty)),
        ("alexandrinsky_facade", Box::new(sights::alexandrinsky_facade::add_alexandrinsky_facade)),
        ("general_staff", Box::new(sights::general_staff::add_general_staff)),
        ("vosstaniya_station", Box::new(sights::vosstaniya_station::add_vosstaniya_station)),
        ("konstantinovsky_palace", Box::new(konstantinovsky_palace::add_konstantinovsky_palace)),
        ("anichkov_horse_tamers", Box::new(sights::anichkov_horse_tamers::add_anichkov_horse_tamers)),
        ("aurora_cruiser", Box::new(sights::aurora_cruiser::add_aurora_cruiser)),
        ("baltiysky_station", Box::new(sights::baltiysky_station::add_baltiysky_station)),
        ("bolsheokhtinsky_bridge", Box::new(sights::bolsheokhtinsky_bridge::add_bolsheokhtinsky_bridge)),
        ("cable_stayed_bridges", Box::new(sights::cable_stayed_bridges::add_cable_stayed_bridges)),
        ("cathedral_mosque", Box::new(sights::cathedral_mosque::add_cathedral_mosque)),
        ("chariots", Box::new(add_chariots)),
        ("chizhik_pyzhik", Box::new(sights::chizhik_pyzhik::add_chizhik_pyzhik)),
        ("peter_monument", Box::new(|mesh| sights::equestrian_monuments::add_peter_monument(mesh, MONUMENT_BRONZE))),
        ("alexander_third_monument", Box::new(|mesh| sights::equestrian_monuments::add_alexander_third_monument(mesh, MONUMENT_BRONZE))),
        ("alexander_nevsky_monument", Box::new(|mesh| sights::equestrian_monuments::add_alexander_nevsky_monument(mesh, MONUMENT_BRONZE))),
        ("finlyandsky_station_sign", Box::new(sights::finlyandsky_station_sign::add_finlyandsky_station_sign)),
        ("atrium_roofs", Box::new(sights::glass_roofs::add_atrium_roofs)),
        ("skylights", Box::new(sights::glass_roofs::add_skylights)),
        ("gorod_geroy_sign", Box::new(sights::gorod_geroy_sign::add_gorod_geroy_sign)),
        ("krestovsky_stadium", Box::new(sights::krestovsky_stadium::add_krestovsky_stadium)),
        ("lakhta_tower", Box::new(sights::lakhta_tower::add_lakhta_tower)),
        ("oktyabrsky_concert_hall", Box::new(sights::oktyabrsky_concert_hall::add_oktyabrsky_concert_hall)),
        ("palm_house", Box::new(sights::palm_house::add_palm_house)),
        ("parked_rail_cars", Box::new(sights::parked_rail_cars::add_parked_rail_cars)),
        ("petrovsky_stadium", Box::new(sights::petrovsky_stadium::add_petrovsky_stadium)),
        ("preobrazhensky_cathedral", Box::new(sights::preobrazhensky_cathedral::add_preobrazhensky_cathedral)),
        ("pulkovo_airport", Box::new(sights::pulkovo_airport::add_pulkovo_airport)),
        ("pushkinskaya_station", Box::new(sights::pushkinskaya_station::add_pushkinskaya_station)),
        ("singer_dome", Box::new(sights::singer_dome::add_singer_dome)),
        ("singer_house", Box::new(sights::singer_house::add_singer_house)),
        ("ska_arena", Box::new(sights::ska_arena::add_ska_arena)),
        ("pushkin_monument", Box::new(|mesh| sights::standing_monuments::add_pushkin_monument(mesh, MONUMENT_BRONZE))),
        ("lenin_monument", Box::new(sights::standing_monuments::add_lenin_monument)),
        ("summer_garden_fence", Box::new(sights::summer_garden_fence::add_summer_garden_fence)),
        ("television_tower", Box::new(sights::television_tower::add_television_tower)),
        ("universitetskaya_sphinxes", Box::new(sights::universitetskaya_sphinxes::add_universitetskaya_sphinxes)),
        ("victory_square", Box::new(sights::victory_square::add_victory_square)),
        ("new_metro_sites", Box::new(sights::new_metro_sites::add_new_metro_sites)),
        ("elagin_palace", Box::new(elagin_palace::add_elagin_palace)),
        ("lakhta_podiums", Box::new(lakhta_center::add_lakhta_podiums)),
        ("saint_isaacs_cathedral", Box::new(sights::saint_isaacs_cathedral::add_saint_isaacs_cathedral)),
        ("city_landmarks", Box::new(move |mesh| sights::add_city_landmarks(mesh, &winter_palace))),
        ("petrograd_monument", Box::new(petrograd_monument::add_petrograd_monument)),
        ("island_landmarks", Box::new(petrogradsky_islands::add_island_landmarks)),
        ("tall_masts", Box::new(tall_masts::add_tall_masts)),
        ("texts", Box::new(add_texts)),
        ("scarlet_sails_ship", Box::new(sights::scarlet_sails_ship::add_scarlet_sails_ship)),
        ("outskirts_sites", Box::new(move |mesh| sights::outskirts_sites::add_outskirts_sites(mesh, &district))),
    ];

    // Act
    let wrong: Vec<String> = landmarks.iter().flat_map(|(name, draw)| mismatches(name, &reference.meshes[*name], draw)).collect();

    // Assert
    assert!(wrong.is_empty(), "не сошлись: {wrong:#?}");
}

fn bridge_print(bridge: PalaceBridge) -> String {
    let mut digest = Digest::new();
    for mesh in [bridge.fixed_span, bridge.start_leaf, bridge.end_leaf] {
        digest_mesh(&mut digest, &mesh.finish());
    }
    digest.numbers(&bridge.start_hinge).numbers(&bridge.end_hinge).numbers(&bridge.axis);
    digest.numbers(&bridge.start_bank).numbers(&bridge.end_bank).numbers(&[bridge.length, bridge.leaf_start, bridge.leaf_end]);
    digest.hex()
}

#[test]
fn palace_bridge_with_and_without_profile_matches_old_game() {
    // Arrange
    let prints = reference().prints;
    let profile: Vec<[f64; 2]> = serde_json::from_value(landmark_request()["bridgeProfile"].clone()).unwrap();

    // Act
    let with_profile = bridge_print(build_palace_bridge(&profile));
    let without_profile = bridge_print(build_palace_bridge(&[]));

    // Assert
    assert_eq!(with_profile, prints["palace_bridge_with_profile"]);
    assert_eq!(without_profile, prints["palace_bridge_without_profile"]);
}

#[test]
fn new_station_site_near_and_far_points_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(40);
    let mut digest = Digest::new();

    // Act
    for [x, y] in [[-3066.0, -751.0], [-4748.0, -8915.0], [2512.0, -834.0], [0.0, 0.0]] {
        for _ in 0..50 {
            let spot = [x + dice.between(-9.0, 9.0), y + dice.between(-9.0, 9.0)];
            digest.number(u8::from(is_at_new_station_site(spot[0], spot[1])));
        }
    }

    // Assert
    assert_eq!(digest.hex(), reference().prints["new_station_site"]);
}
