//! Видовые точки, станции метро и рассказы о местах.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use shared::city::{City, project_lon_lat};
use shared::math::length2;

use crate::screen::source::read;

const VIEWPOINT_SOURCE: &str = include_str!("../../../../../../client/src/engine/page/city/viewpoints.ts");
const FACT_SOURCE: &str = include_str!("../../../../../../client/src/engine/page/ui/place-facts.ts");
const METRO: u8 = 4;
/// Станции, которых нет в карте.
const MISSING: [(&str, f64, f64); 2] = [("Фрунзенская", 30.31748, 59.90628), ("Парк Победы", 30.32182, 59.86633)];

/// Видовая точка: откуда и куда смотреть.
#[derive(Clone, Debug, PartialEq)]
pub struct Viewpoint {
    pub name: String,
    pub x: f64,
    pub y: f64,
    /// Градусы по часовой стрелке от севера.
    pub heading: f64,
    pub pitch: Option<f64>,
    /// По каким ещё словам её ищут.
    pub words: Option<String>,
}

pub static VIEWPOINTS: LazyLock<Vec<Viewpoint>> = LazyLock::new(|| {
    let read_one = |row: &crate::screen::source::Literal| {
        let row = row.list();
        Viewpoint {
            name: row[0].text().to_owned(),
            x: row[1].number(),
            y: row[2].number(),
            heading: row[3].number(),
            pitch: row.get(4).map(|pitch| pitch.number()),
            words: row.get(5).map(|words| words.text().to_owned()),
        }
    };
    read(VIEWPOINT_SOURCE, "const VIEWPOINTS: Viewpoint[]").list().iter().map(read_one).collect()
});

static FACTS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    let facts = read(FACT_SOURCE, "const PLACE_FACTS: Record<string, string>");
    facts.fields().iter().map(|(name, fact)| (name.clone(), fact.text().to_owned())).collect()
});

pub fn fact_of(place: &str) -> Option<&'static str> {
    FACTS.get(place).map(String::as_str)
}

/// Видовая точка, о которой пора рассказать. `shown`: о какой рассказывают сейчас, она держится чуть дальше.
pub fn notice([x, y]: [f64; 2], shown: &str) -> Option<&'static Viewpoint> {
    let reach = |place: &Viewpoint| {
        let radius = match place.name.as_str() {
            "Лахта Центр" => 260.0,
            "Петропавловская крепость" => 150.0,
            "Чижик-Пыжик" => 25.0,
            name if name.starts_with('«') => 260.0,
            _ => 70.0,
        };
        radius * if place.name == shown { 1.4 } else { 1.0 }
    };
    let mut nearest = None;
    let mut best = f64::INFINITY;
    for place in VIEWPOINTS.iter() {
        let distance = length2(place.x - x, place.y - y);
        if distance < reach(place) && distance < best {
            (nearest, best) = (Some(place), distance);
        }
    }
    nearest
}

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
