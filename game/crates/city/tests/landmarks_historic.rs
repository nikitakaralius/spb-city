//! Сверка храмов, дворцов, вокзалов и дальних памятников со старой игрой бит в бит.
//! Отпечатки снимает `node game/tools/landmarks-historic-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod landmark_kit;

use city::landmarks::economics_university::{add_bank_bridge, add_economics_university};
use city::landmarks::famous_buildings as famous;
use city::landmarks::historic_buildings as historic;
use city::landmarks::outer_landmarks as outer;
use city::landmarks::outer_landmarks::moscow_square::{Plant, TileSquare, plant_moscow_square};
use city::landmarks::outer_landmarks::western_diameter::{DiameterSection, add_western_diameter_details};
use city::landmarks::{ioannovsky_convent, nakhimov_school};
use shared::city::hash01;
use shared::digest::{Dice, Digest};
use shared::geometry::{DRAWN_VERTEX_LIMIT, MeshBuilder, MeshSettings};

fn reference(name: &str) -> serde_json::Value {
    let prints: Vec<serde_json::Value> = serde_json::from_str(include_str!("landmarks_historic.json")).unwrap();
    prints.into_iter().find(|print| print["name"] == name).unwrap()
}

/// Отпечаток снят ещё и только вокруг места памятника: x, y, радиус.
fn assert_matches(name: &str, build: impl Fn(&mut MeshBuilder)) {
    let print = reference(name);
    let near = [0, 1, 2].map(|i| print["near"][i].as_f64().unwrap());
    assert_eq!(landmark_kit::print_landmark(build, near), print["print"], "{name} не совпал со старой игрой");
}

macro_rules! matches_old_game {
    ($($test:ident: $name:literal, $draw:expr;)*) => {
        $(
            #[test]
            fn $test() {
                assert_matches($name, $draw);
            }
        )*
    };
}

matches_old_game! {
    orthodox_churches_built_match_old_game: "OrthodoxChurches", historic::orthodox_churches::add_orthodox_churches;
    steeple_churches_built_match_old_game: "SteepleChurches", historic::steeple_churches::add_steeple_churches;
    catherine_church_built_matches_old_game: "CatherineChurch", historic::nevsky_churches::add_catherine_church;
    armenian_church_built_matches_old_game: "ArmenianChurch", historic::nevsky_churches::add_armenian_church;
    choral_synagogue_built_matches_old_game: "ChoralSynagogue", historic::choral_synagogue::add_choral_synagogue;
    duma_tower_built_matches_old_game: "DumaTower", historic::duma_tower::add_duma_tower;
    red_cathedral_built_matches_old_game: "RedCathedral", historic::red_cathedral::add_red_cathedral;
    tolstoy_square_house_built_matches_old_game: "TolstoySquareHouse", historic::tolstoy_square_house::add_tolstoy_square_house;
    summer_palace_built_matches_old_game: "SummerPalace", historic::summer_palace::add_summer_palace;
    mosque_portal_built_matches_old_game: "MosquePortal", historic::mosque_portal::add_mosque_portal;
    buddhist_datsan_built_matches_old_game: "BuddhistDatsan", historic::buddhist_datsan::add_buddhist_datsan;
    chesme_church_built_matches_old_game: "ChesmeChurch", historic::chesme_church::add_chesme_church;
    mosque_minarets_built_match_old_game: "MosqueMinarets", historic::mosque_minarets::add_mosque_minarets;
    new_holland_arch_built_matches_old_game: "NewHollandArch", historic::new_holland_arch::add_new_holland_arch;
    hermitage_atlantes_built_match_old_game: "HermitageAtlantes", historic::atlantes::add_hermitage_atlantes;
    beloselsky_palace_built_matches_old_game: "BeloselskyPalace", historic::atlantes::add_beloselsky_palace;
    prince_vladimir_cathedral_built_matches_old_game: "PrinceVladimirCathedral", historic::prince_vladimir_cathedral::add_prince_vladimir_cathedral;
    nakhimov_school_built_matches_old_game: "NakhimovSchool", nakhimov_school::add_nakhimov_school;
    ioannovsky_convent_built_matches_old_game: "IoannovskyConvent", ioannovsky_convent::add_ioannovsky_convent;
    marble_palace_built_matches_old_game: "MarblePalaceFacades", historic::palaces::add_marble_palace_facades;
    tauride_palace_built_matches_old_game: "TauridePalace", historic::palaces::add_tauride_palace;
    academy_of_sciences_built_matches_old_game: "AcademyOfSciencesPortico", historic::palaces::add_academy_of_sciences_portico;
    finland_station_built_matches_old_game: "FinlandStation", historic::finland_station::add_finland_station;
    hotel_moskva_built_matches_old_game: "HotelMoskva", famous::hotels::build_hotel_moskva;
    pribaltiyskaya_hotel_built_matches_old_game: "PribaltiyskayaHotel", famous::hotels::build_pribaltiyskaya_hotel;
    lighthouse_column_built_matches_old_game: "LighthouseColumn", famous::lighthouse_column::build_lighthouse_column;
    amusement_park_built_matches_old_game: "AmusementPark", famous::amusement_park::build_amusement_park;
    anichkov_palace_built_matches_old_game: "AnichkovPalace", famous::anichkov_palace::build_anichkov_palace;
    bolshoy_dom_built_matches_old_game: "BolshoyDom", famous::bolshoy_dom::build_bolshoy_dom;
    gostiny_dvor_built_matches_old_game: "GostinyDvor", famous::gostiny_dvor::build_gostiny_dvor;
    hero_city_obelisk_built_matches_old_game: "HeroCityObelisk", famous::hero_city_obelisk::build_hero_city_obelisk;
    mariinsky_theatre_built_matches_old_game: "MariinskyTheatre", famous::mariinsky_theatre::build_mariinsky_theatre;
    mikhailovsky_castle_built_matches_old_game: "MikhailovskyCastle", famous::mikhailovsky_castle::build_mikhailovsky_castle;
    moscow_station_built_matches_old_game: "MoscowStation", famous::moscow_station::build_moscow_station;
    vitebsky_station_built_matches_old_game: "VitebskyStation", famous::vitebsky_station::build_vitebsky_station;
    bank_bridge_built_matches_old_game: "BankBridge", add_bank_bridge;
    economics_university_built_matches_old_game: "EconomicsUniversity", add_economics_university;
    ladozhsky_station_built_matches_old_game: "LadozhskyStation", outer::ladozhsky_station::add_ladozhsky_station;
    national_library_built_matches_old_game: "NationalLibrary", outer::national_library::add_national_library;
    sea_terminal_built_matches_old_game: "SeaTerminal", outer::sea_terminal::add_sea_terminal;
    sevkabel_port_built_matches_old_game: "SevkabelPort", outer::sevkabel_port::add_sevkabel_port;
    sevkabel_yard_built_matches_old_game: "SevkabelYard", outer::sevkabel_port::add_sevkabel_yard;
    historic_landmarks_built_together_match_old_game: "HistoricLandmarks", historic::add_historic_landmarks;
    landmark_shells_built_together_match_old_game: "LandmarkShells", outer::add_landmark_shells;
    landmark_ground_built_together_matches_old_game: "LandmarkGround", outer::add_landmark_ground;
    western_diameter_built_matches_old_game: "WesternDiameter", |mesh| add_western_diameter_details(mesh, &diameter_sections());
}

/// Три отрезка эстакады со случайными изгибами: юг, север и середина, где панелей нет.
fn diameter_sections() -> Vec<DiameterSection> {
    let mut dice = Dice::new(5);
    let section = |start_y| {
        let mut points = vec![[dice.between(-4000.0, 4000.0), start_y]];
        let mut heights = vec![dice.between(0.0, 30.0)];
        for i in 0..12 {
            let [x, y] = points[i];
            points.push([x + dice.between(-150.0, 150.0), y + dice.between(-60.0, 60.0)]);
            heights.push(dice.between(0.0, 30.0));
        }
        points.push([points[12][0] + 0.1, points[12][1] + 0.1]);
        heights.push(7.0);
        DiameterSection { points, heights, deck_width: dice.between(12.0, 30.0) }
    };
    [-9000.0, 5200.0, 0.0].map(section).into()
}

/// Куски, на которые сборка режется по пределу вершин. Потемнеть успевает только последний.
fn print_in_parts(build: impl Fn(&mut MeshBuilder)) -> String {
    let settings = MeshSettings { far_detail: Some(1.0), vertex_limit: Some(DRAWN_VERTEX_LIMIT), ..MeshSettings::default() };
    let mut builder = MeshBuilder::with_settings(settings);
    build(&mut builder);
    let built = builder.finish();
    assert!(built.parts.len() > 1);
    let mut digest = Digest::new();
    for part in &built.parts {
        landmark_kit::digest_mesh(&mut digest, part);
    }
    for solid in &built.solids {
        digest.numbers(solid);
    }
    digest.hex()
}

#[test]
fn historic_landmarks_split_by_vertex_limit_match_old_game() {
    // Act
    let print = print_in_parts(historic::add_historic_landmarks);

    // Assert
    assert_eq!(print, reference("HistoricLandmarksInParts")["print"]);
}

#[test]
fn plant_moscow_square_over_random_trees_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(6);
    let mut digest = Digest::new();
    let is_free = |x: f64, y: f64| hash01(x.floor(), y.floor()) > 0.3;
    let corners =
        [[0.0, -10000.0], [300.0, -9800.0], [500.0, -9700.0], [2000.0, 1500.0], [-1000.0, 3000.0], [-500.0, 3000.0], [5000.0, 5000.0]];
    for [x, y] in corners {
        let random_tree =
            |_| Plant { x: dice.between(0.0, 500.0), z: -dice.between(0.0, 500.0), height: dice.between(3.0, 20.0), variant: dice.unit() };
        let mut plants: Vec<Plant> = (0..2000).map(random_tree).collect();

        // Act
        plant_moscow_square(&mut plants, TileSquare { x, y, size: 500.0 }, is_free);

        digest.numbers(plants.iter().flat_map(|plant| [plant.x, plant.z, plant.height, plant.variant]).collect::<Vec<f64>>().as_slice());
    }

    // Assert
    assert_eq!(digest.hex(), reference("MoscowSquare")["print"]);
}
