//! Станции, адреса и поиск отвечают то же, что старая игра. Эталон снимает `game/tools/places-reference.ts`.

use std::path::Path;
use std::sync::{Arc, LazyLock};

use app::screen::map::addresses::Addresses;
use app::screen::map::places::VIEWPOINTS;
use app::screen::map::search::{PlaceSearch, Target};
use serde_json::Value;
use shared::city::City;
use world::physics::ground::CityGround;

/// Находки держатся на уличных сценках, а их здесь нет.
const FINDS: &str = "Находка рядом";

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("places.json")).expect("эталон читается"));

fn open_ground() -> CityGround {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/data");
    let read = |name: &str| std::fs::read(folder.join(name)).expect("карта на месте");
    CityGround::new(Arc::new(City::decode(&read("city.bin"), &read("roads/routes.json")).expect("карта читается")))
}

fn rows(name: &str) -> &'static [Value] {
    REFERENCE[name].as_array().expect("таблица в эталоне")
}

fn is_close(own: f64, old: &Value) -> bool {
    old.as_f64().is_some_and(|old| (own - old).abs() < 1e-6)
}

#[test]
fn metro_stations_whole_city_match_old_game() {
    // Arrange
    let ground = open_ground();

    // Act
    let stations = PlaceSearch::new(&ground).stations;

    // Assert
    let names: Vec<&str> = stations.iter().map(|station| station.name.as_str()).collect();
    assert_eq!(names, rows("stations").iter().map(|row| row[0].as_str().unwrap()).collect::<Vec<_>>());
    for (station, row) in stations.iter().zip(rows("stations")) {
        assert!(is_close(station.x, &row[1]) && is_close(station.y, &row[2]), "{}", station.name);
    }
}

#[test]
fn find_every_query_matches_old_game() {
    // Arrange
    let ground = open_ground();
    let search = PlaceSearch::new(&ground);

    for row in rows("searches") {
        let query = row[0].as_str().unwrap();

        // Act
        let found = search.find(&ground, query);

        // Assert
        let own: Vec<(String, String)> = found
            .into_iter()
            .map(|found| {
                let target = match found.target {
                    Target::Event(_) => String::new(),
                    Target::House(building) => building.to_string(),
                    Target::Station(index) => search.stations[index].name.clone(),
                    Target::Viewpoint(index) => VIEWPOINTS[index].name.clone(),
                };
                (found.title, target)
            })
            .collect();
        let text = |value: &Value| value.as_str().map_or_else(|| value.to_string(), str::to_owned);
        let old = row[1].as_array().unwrap().iter().map(|one| (text(&one[0]), text(&one[1])));
        assert_eq!(own, old.filter(|(title, _)| title != FINDS).collect::<Vec<_>>(), "запрос «{query}»");
    }
}

#[test]
fn spot_sampled_houses_match_old_game() {
    // Arrange
    let ground = open_ground();
    let addresses = Addresses::new(&ground);

    for row in rows("spots") {
        // Act
        let spot = addresses.spot(row[0].as_u64().unwrap() as usize);

        // Assert
        assert_eq!(spot.is_none(), row[1].is_null(), "дом {}", row[0]);
        if let Some(spot) = spot {
            let own = [spot.at[0], spot.at[1], spot.facade[0], spot.facade[1], spot.distance];
            assert!(own.iter().enumerate().all(|(index, &side)| is_close(side, &row[1][index])), "дом {}: {own:?} и {}", row[0], row[1]);
        }
    }
}
