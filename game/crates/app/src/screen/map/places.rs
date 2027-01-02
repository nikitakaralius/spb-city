//! Станции метро на карте.

use shared::city::{City, project_lon_lat};

const METRO: u8 = 4;
/// Станции, которых нет в карте.
const MISSING: [(&str, f64, f64); 2] = [("Фрунзенская", 30.31748, 59.90628), ("Парк Победы", 30.32182, 59.86633)];

#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub name: String,
    pub x: f64,
    pub y: f64,
}

/// «Невский проспект - 2» это второй вход той же станции.
fn without_entrance(name: &str) -> &str {
    let digits = name.trim_end_matches(|letter: char| letter.is_ascii_digit());
    let Some(before) = digits.trim_end().strip_suffix('-').filter(|_| digits.len() < name.len()) else { return name };
    before.trim_end()
}

pub fn metro_stations(city: &City) -> Vec<Station> {
    let mut stations: Vec<Station> = Vec::new();
    for node in city.street_nodes.iter().filter(|node| node.kind == METRO && node.value > 0) {
        let name = without_entrance(city.name(node.value as usize));
        if !stations.iter().any(|station| station.name == name) {
            stations.push(Station { name: name.to_owned(), x: node.x, y: node.y });
        }
    }
    let order = |station: &Station| station.name.to_lowercase().replace('ё', "е");
    stations.sort_by_key(order);
    for (name, longitude, latitude) in MISSING {
        if !stations.iter().any(|station| station.name == name) {
            let [x, y] = project_lon_lat(longitude, latitude);
            stations.push(Station { name: name.to_owned(), x, y });
        }
    }
    stations
}
