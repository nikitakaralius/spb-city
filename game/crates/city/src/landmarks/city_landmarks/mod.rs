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
