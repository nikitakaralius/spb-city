pub mod academy_of_arts;
pub mod admiralty;
pub mod alexandrinsky_facade;
pub mod anichkov_horse_tamers;
pub mod aurora_cruiser;
pub mod baltiysky_station;
pub mod bolsheokhtinsky_bridge;
pub mod cable_stayed_bridges;
pub mod cathedral_mosque;
pub mod chariot;
pub mod chizhik_pyzhik;
pub mod colors;
pub mod equestrian_monuments;
pub mod finlyandsky_station_sign;
pub mod football_pitch;
pub mod general_staff;
pub mod glass_roofs;
pub mod gorod_geroy_sign;
pub mod kit;
pub mod krestovsky_stadium;
pub mod lakhta_tower;
pub mod new_metro_sites;
pub mod oktyabrsky_concert_hall;
pub mod outskirts_sites;
pub mod palace_bridge;
pub mod palm_house;
pub mod parked_rail_cars;
pub mod petrovsky_stadium;
pub mod preobrazhensky_cathedral;
pub mod pulkovo_airport;
pub mod pushkinskaya_station;
pub mod saint_isaacs_cathedral;
pub mod scarlet_sails_ship;
pub mod sign_text;
pub mod singer_dome;
pub mod singer_house;
pub mod ska_arena;
pub mod standing_monuments;
pub mod summer_garden_fence;
pub mod television_tower;
pub mod universitetskaya_sphinxes;
pub mod victory_square;
pub mod vosstaniya_station;

use self::academy_of_arts::add_academy_of_arts;
use self::admiralty::add_admiralty;
use self::alexandrinsky_facade::add_alexandrinsky_facade;
use self::anichkov_horse_tamers::add_anichkov_horse_tamers;
use self::aurora_cruiser::add_aurora_cruiser;
use self::baltiysky_station::add_baltiysky_station;
use self::bolsheokhtinsky_bridge::add_bolsheokhtinsky_bridge;
use self::cable_stayed_bridges::add_cable_stayed_bridges;
use self::cathedral_mosque::add_cathedral_mosque;
use self::chizhik_pyzhik::add_chizhik_pyzhik;
use self::colors::{COPPER_GREEN, LAMP_GOLD, MONUMENT_BRONZE};
use self::equestrian_monuments::{add_alexander_nevsky_monument, add_alexander_third_monument, add_peter_monument};
use self::finlyandsky_station_sign::add_finlyandsky_station_sign;
use self::general_staff::add_general_staff;
use self::glass_roofs::{add_atrium_roofs, add_skylights};
use self::gorod_geroy_sign::add_gorod_geroy_sign;
use self::kit::PEDESTAL_GRANITE;
use self::krestovsky_stadium::add_krestovsky_stadium;
use self::lakhta_tower::add_lakhta_tower;
use self::oktyabrsky_concert_hall::add_oktyabrsky_concert_hall;
use self::palm_house::add_palm_house;
use self::parked_rail_cars::add_parked_rail_cars;
use self::petrovsky_stadium::add_petrovsky_stadium;
use self::preobrazhensky_cathedral::add_preobrazhensky_cathedral;
use self::pulkovo_airport::add_pulkovo_airport;
use self::pushkinskaya_station::add_pushkinskaya_station;
use self::saint_isaacs_cathedral::add_saint_isaacs_cathedral;
use self::singer_dome::add_singer_dome;
use self::singer_house::add_singer_house;
use self::ska_arena::add_ska_arena;
use self::standing_monuments::{add_lenin_monument, add_pushkin_monument};
use self::summer_garden_fence::add_summer_garden_fence;
use self::television_tower::add_television_tower;
use self::universitetskaya_sphinxes::add_universitetskaya_sphinxes;
use self::victory_square::add_victory_square;
use self::vosstaniya_station::add_vosstaniya_station;
use super::bronze_horseman::build_bronze_horseman;
use super::cathedrals::{add_naval_cathedral, add_smolny_cathedral, add_trinity_cathedral};
use super::central_buildings::{
    add_alexander_column, add_central_landmarks, add_circus, add_kunstkamera, add_mariinsky_palace, add_mikhailovsky_palace,
    add_peter_paul_fortress, add_trinity_bridge, add_vladimir_cathedral,
};
use super::central_sights::{
    build_alexandrinsky_theatre, build_eliseyev_emporium, build_kazan_cathedral, build_peter_and_paul_cathedral, build_rostral_columns,
    build_savior_on_blood,
};
use super::economics_university::{add_bank_bridge, add_economics_university};
use super::facade_kit::build_winter_palace_facades;
use super::famous_buildings::amusement_park::build_amusement_park;
use super::famous_buildings::anichkov_palace::build_anichkov_palace;
use super::famous_buildings::bolshoy_dom::build_bolshoy_dom;
use super::famous_buildings::gostiny_dvor::build_gostiny_dvor;
use super::famous_buildings::hero_city_obelisk::build_hero_city_obelisk;
use super::famous_buildings::hotels::{build_hotel_moskva, build_pribaltiyskaya_hotel};
use super::famous_buildings::lighthouse_column::build_lighthouse_column;
use super::famous_buildings::mariinsky_theatre::build_mariinsky_theatre;
use super::famous_buildings::mikhailovsky_castle::build_mikhailovsky_castle;
use super::famous_buildings::moscow_station::build_moscow_station;
use super::famous_buildings::vitebsky_station::build_vitebsky_station;
use super::ships::build_ships_and_soviet_house;
use super::stock_exchange::add_stock_exchange;
use super::summer_garden::{build_garden_fountains, build_garden_sculptures};
use super::triumphal_gates::{build_catherine_monument, build_moscow_triumphal_gate, build_narva_gate};
use shared::city::project_lon_lat;
use shared::geometry::MeshBuilder;
use shared::math::length2;

/// Новые станции метро строит этот модуль, обычный вход рядом с ними не нужен.
pub fn is_at_new_station_site(x: f64, y: f64) -> bool {
    [
        [-3066.0, -751.0],
        [-3032.0, -713.0],
        [-4771.0, -8926.0],
        [-4748.0, -8915.0],
        [-2818.0, -6679.0],
        [-2806.0, -6687.0],
        [2473.5, -827.5],
        [2512.0, -834.0],
    ]
    .iter()
    .any(|spot| length2(spot[0] - x, spot[1] - y) < 6.0)
}

/// Все крупные памятники, стадионы, мосты и вокзалы. `winter_palace` это стены Зимнего дворца отрезками x, y, x, y.
/// Порядок важен: сборщик помнит место прошлого памятника, от порядка зависят номера вершин.
pub fn add_city_landmarks(mesh: &mut MeshBuilder, winter_palace: &[[f64; 4]]) {
    let horseman = project_lon_lat(30.30223, 59.93641);
    build_ships_and_soviet_house(mesh);
    add_alexander_column(mesh);
    add_mikhailovsky_palace(mesh);
    add_trinity_bridge(mesh);
    add_peter_paul_fortress(mesh);
    add_saint_isaacs_cathedral(mesh);
    build_peter_and_paul_cathedral(mesh);
    add_admiralty(mesh);
    build_savior_on_blood(mesh);
    build_rostral_columns(mesh);
    build_bronze_horseman(mesh, horseman[0], horseman[1]);
    build_kazan_cathedral(mesh);
    build_eliseyev_emporium(mesh);
    add_smolny_cathedral(mesh);
    add_naval_cathedral(mesh);
    add_trinity_cathedral(mesh);
    add_anichkov_horse_tamers(mesh);
    add_bank_bridge(mesh);
    add_economics_university(mesh);
    add_universitetskaya_sphinxes(mesh);
    add_aurora_cruiser(mesh);
    build_hero_city_obelisk(mesh);
    add_general_staff(mesh);
    add_kunstkamera(mesh);
    add_mariinsky_palace(mesh);
    add_circus(mesh);
    add_vladimir_cathedral(mesh);
    build_mikhailovsky_castle(mesh);
    add_singer_dome(mesh);
    add_lakhta_tower(mesh);
    add_television_tower(mesh);
    add_chizhik_pyzhik(mesh);
    build_winter_palace_facades(mesh, winter_palace);
    build_moscow_triumphal_gate(mesh, PEDESTAL_GRANITE, LAMP_GOLD);
    build_narva_gate(mesh, COPPER_GREEN, PEDESTAL_GRANITE, LAMP_GOLD);
    add_petrovsky_stadium(mesh);
    add_oktyabrsky_concert_hall(mesh);
    add_cable_stayed_bridges(mesh);
    add_bolsheokhtinsky_bridge(mesh);
    add_victory_square(mesh);
    add_palm_house(mesh);
    add_pulkovo_airport(mesh);
    add_ska_arena(mesh);
    add_krestovsky_stadium(mesh);
    add_cathedral_mosque(mesh);
    build_alexandrinsky_theatre(mesh);
    add_alexandrinsky_facade(mesh);
    build_catherine_monument(mesh, MONUMENT_BRONZE, LAMP_GOLD);
    add_baltiysky_station(mesh);
    add_academy_of_arts(mesh);
    build_mariinsky_theatre(mesh);
    build_gostiny_dvor(mesh);
    add_pushkinskaya_station(mesh);
    build_vitebsky_station(mesh);
    add_preobrazhensky_cathedral(mesh);
    add_stock_exchange(mesh);
    build_moscow_station(mesh);
    add_finlyandsky_station_sign(mesh);
    build_hotel_moskva(mesh);
    build_pribaltiyskaya_hotel(mesh);
    build_anichkov_palace(mesh);
    build_bolshoy_dom(mesh);
    build_lighthouse_column(mesh);
    build_amusement_park(mesh);
    add_gorod_geroy_sign(mesh);
    add_singer_house(mesh);
    add_parked_rail_cars(mesh);
    add_peter_monument(mesh, MONUMENT_BRONZE);
    add_alexander_third_monument(mesh, MONUMENT_BRONZE);
    add_alexander_nevsky_monument(mesh, MONUMENT_BRONZE);
    add_pushkin_monument(mesh, MONUMENT_BRONZE);
    add_lenin_monument(mesh);
    build_garden_fountains(mesh);
    build_garden_sculptures(mesh);
    add_atrium_roofs(mesh);
    add_skylights(mesh);
    add_vosstaniya_station(mesh);
    add_central_landmarks(mesh);
    add_summer_garden_fence(mesh);
}
