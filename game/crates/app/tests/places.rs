//! Станции, адреса и поиск отвечают то же, что старая игра. Эталон снимает `game/tools/places-reference.ts`.

use std::path::Path;
use std::sync::{Arc, LazyLock};

use app::screen::map::addresses::Addresses;
use app::screen::map::search::{PlaceSearch, Target};
use app::screen::source::read;
use app::viewpoints::VIEWPOINTS;
use serde_json::Value;
use shared::city::City;
use world::physics::ground::CityGround;

/// Сценок, брига и подземного метро здесь нет, поэтому нет и строк, которые к ним ведут.
const NOT_HERE: [&str; 3] = ["Находка рядом", "Алые паруса", "Спуститься в метро"];
/// С восьми строк поиск перестаёт добирать дома по имени: место выброшенной строки занимает следующая.
const FULL: usize = 8;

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
                    Target::Viewpoint(index) => VIEWPOINTS[index].name.to_owned(),
                };
                (found.title, target)
            })
            .collect();
        let text = |value: &Value| value.as_str().map_or_else(|| value.to_string(), str::to_owned);
        let whole = row[1].as_array().unwrap();
        let old = whole.iter().map(|one| (text(&one[0]), text(&one[1])));
        let old: Vec<_> = old.filter(|(title, _)| !NOT_HERE.contains(&title.as_str())).collect();
        let freed = if whole.len() >= FULL { whole.len() - old.len() } else { 0 };
        assert_eq!(own[..old.len().min(own.len())], old, "запрос «{query}»");
        assert!(own.len() <= old.len() + freed, "лишние строки по запросу «{query}»: {:?}", &own[old.len()..]);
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

#[test]
fn stand_sampled_houses_match_old_game() {
    // Arrange
    let ground = open_ground();
    let addresses = Addresses::new(&ground);

    for row in rows("spots") {
        // Act
        let stand = addresses.stand(row[0].as_u64().unwrap() as usize);

        // Assert
        let own = [stand.at[0], stand.at[1], stand.yaw, stand.pitch];
        assert!(own.iter().enumerate().all(|(index, &side)| is_close(side, &row[2][index])), "дом {}: {own:?} и {}", row[0], row[2]);
    }
}

#[test]
fn viewpoints_table_matches_old_game() {
    // Arrange
    let source = include_str!("../../../../client/src/engine/page/city/viewpoints.ts");

    // Act
    let old = read(source, "const VIEWPOINTS: Viewpoint[]");

    // Assert
    assert_eq!(old.list().len(), VIEWPOINTS.len());
    for (own, old) in VIEWPOINTS.iter().zip(old.list()) {
        let old = old.list();
        assert_eq!((own.name, own.search_words), (old[0].text(), old.get(5).map_or("", |words| words.text())));
        assert_eq!([own.x, own.y, own.heading], [1, 2, 3].map(|index| old[index].number()), "{}", own.name);
        assert_eq!(own.pitch.unwrap_or_default(), old.get(4).map_or(0.0, |pitch| pitch.number()), "{}", own.name);
    }
}
