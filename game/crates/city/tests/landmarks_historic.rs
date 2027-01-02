//! Сверка храмов, дворцов, вокзалов и дальних памятников со старой игрой бит в бит.
//! Отпечатки снимает `node game/tools/landmarks-historic-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod landmark_kit;

use city::landmarks::historic_buildings as historic;
use city::landmarks::{ioannovsky_convent, nakhimov_school};
use shared::geometry::MeshBuilder;

/// Отпечаток снят ещё и только вокруг места памятника: x, y, радиус.
fn assert_matches(name: &str, build: impl Fn(&mut MeshBuilder)) {
    let prints: serde_json::Value = serde_json::from_str(include_str!("landmarks_historic.json")).unwrap();
    let print = prints.as_array().unwrap().iter().find(|print| print["name"] == name).unwrap();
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
}
