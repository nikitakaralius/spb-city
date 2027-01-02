//! Поиск места: улицы, дома, станции, видовые точки и события города.

use indexmap::IndexMap;
use shared::js::min;
use shared::math::length2;
use world::physics::ground::CityGround;

use super::addresses::{Addresses, HouseMatch};
use super::places::{Station, metro_stations};
use crate::viewpoints::VIEWPOINTS;

const KINDS: [&str; 19] = [
    "улица",
    "ул",
    "проспект",
    "просп",
    "пр-т",
    "пр",
    "набережная",
    "наб",
    "переулок",
    "пер",
    "площадь",
    "пл",
    "линия",
    "дом",
    "д",
    "шоссе",
    "ш",
    "бульвар",
    "бул",
];
const STREET_KINDS: [&str; 7] = ["улица", "проспект", "набережная", "переулок", "площадь", "шоссе", "бульвар"];

/// Что случится, если выбрать строку.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CityEvent {
    ScarletSails,
    Fireworks,
    Tram,
    Motorcade,
    Colonnade,
    Metro,
}

impl CityEvent {
    pub const ALL: [Self; 6] = [Self::ScarletSails, Self::Fireworks, Self::Tram, Self::Motorcade, Self::Colonnade, Self::Metro];

    pub const fn title(self) -> &'static str {
        match self {
            Self::ScarletSails => "Алые паруса",
            Self::Fireworks => "Салют",
            Self::Tram => "Прокатиться на трамвае",
            Self::Motorcade => "Кортеж",
            Self::Colonnade => "Подняться на колоннаду Исаакия",
            Self::Metro => "Спуститься в метро",
        }
    }
}

/// Куда ведёт строка поиска.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Event(CityEvent),
    /// Номер в [`VIEWPOINTS`].
    Viewpoint(usize),
    Station(usize),
    House(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub title: String,
    pub target: Target,
}

fn event(event: CityEvent) -> Found {
    Found { title: event.title().to_owned(), target: Target::Event(event) }
}

/// Без точек, заглавных букв и слов «улица», «дом» и подобных.
fn normalize(address: &str) -> String {
    let plain = address.to_lowercase().replace('ё', "е").replace(['.', ','], " ");
    plain.split_whitespace().filter(|word| !KINDS.contains(word)).collect::<Vec<_>>().join(" ")
}

const fn is_digit(letter: char) -> bool {
    letter.is_ascii_digit()
}

/// «5 корпус 2» и «5,к.2» становятся «5 к2».
fn join_annexe(query: &str) -> String {
    let text = query.trim_end();
    let before = text.trim_end_matches(is_digit);
    let annexe = &text[before.len()..];
    let head = before.trim_end();
    let head = head.strip_suffix('.').unwrap_or(head);
    let lower = head.to_lowercase();
    let word = ["корпус", "корп", "к"].into_iter().find(|word| lower.ends_with(word));
    let Some(word) = word.filter(|_| !annexe.is_empty()) else { return query.to_owned() };
    let letters = head.chars().count() - word.chars().count();
    let house: String = head.chars().take(letters).collect();
    let house = house.trim_end();
    let house = house.strip_suffix(',').unwrap_or(house).trim_end();
    if house.ends_with(is_digit) { format!("{house} к{annexe}") } else { query.to_owned() }
}

/// «5 линия» становится «5-я линия».
fn add_ordinal(query: &str) -> String {
    let words: Vec<&str> = query.split_whitespace().collect();
    let is_numbered = |word: &str| ["лини", "советск", "красноарм"].iter().any(|start| word.to_lowercase().starts_with(start));
    let fix = |(index, word): (usize, &&str)| {
        if !words.get(index + 1).is_some_and(|next| is_numbered(next)) {
            return (*word).to_owned();
        }
        let bare = word.strip_suffix(['я', 'й', 'Я', 'Й']).map_or(*word, |bare| bare.strip_suffix('-').unwrap_or(bare));
        if bare.ends_with(is_digit) { format!("{bare}-я") } else { (*word).to_owned() }
    };
    words.iter().enumerate().map(fix).collect::<Vec<_>>().join(" ")
}

/// Похоже ли на номер дома до конца строки: «57», «57 к3», «5/2 лит а».
fn is_house(text: &str) -> bool {
    let digits = text.trim_start_matches(is_digit);
    if digits.len() == text.len() || digits.starts_with("-я") || digits.starts_with("-й") {
        return false;
    }
    let is_short = |word: &str| word.chars().all(|letter| is_digit(letter) || ('а'..='я').contains(&letter));
    let rest: Vec<&str> = text.split(' ').skip(1).collect();
    match rest[..] {
        [] => true,
        [only] => is_short(only),
        [kind, letter] => ["к", "корп", "лит", "с"].contains(&kind) && is_short(letter),
        _ => false,
    }
}

/// Делит запрос на улицу и номер дома.
fn split_house(query: &str) -> (&str, String) {
    for (at, _) in query.char_indices() {
        let house = query[at..].trim_start();
        if is_house(house) {
            // строка из одного номера это не адрес
            return if at == 0 { (query, String::new()) } else { (&query[..at], house.replace(' ', "")) };
        }
    }
    (query, String::new())
}

fn starts_number(number: &str) -> Option<f64> {
    let digits: String = number.trim_start().chars().take_while(|letter| is_digit(*letter)).collect();
    digits.parse().ok()
}

fn starts_with_any(query: &str, words: &[&str]) -> bool {
    words.iter().any(|word| query.starts_with(word))
}

/// Дома по улицам и всё, что ищут в городе.
pub struct PlaceSearch {
    by_street: IndexMap<usize, Vec<usize>>,
    pub stations: Vec<Station>,
}

impl PlaceSearch {
    pub fn new(ground: &CityGround) -> Self {
        let buildings = &ground.city.buildings;
        let mut by_street: IndexMap<usize, Vec<usize>> = IndexMap::new();
        for building in (0..buildings.count).filter(|&building| buildings.house_number[building].is_some()) {
            by_street.entry(buildings.street[building].into()).or_default().push(building);
        }
        Self { by_street, stations: metro_stations(&ground.city) }
    }

    fn station(&self, index: usize) -> Found {
        Found { title: format!("Метро «{}»", self.stations[index].name), target: Target::Station(index) }
    }

    /// Улицы, в названии которых есть запрос: сначала точные, большие и близкие к центру.
    fn streets(&self, ground: &CityGround, text: &str, street: &str) -> Vec<(usize, &[usize])> {
        let city = &ground.city;
        let lower = text.to_lowercase();
        let kind = STREET_KINDS.iter().filter_map(|kind| lower.find(kind).map(|at| (at, *kind))).min().map(|(_, kind)| kind);
        let mut matches = Vec::new();
        for (&name_index, houses) in &self.by_street {
            let name = city.name(name_index);
            let normalized = normalize(name);
            let Some(position) = normalized.find(street) else { continue };
            let position = normalized[..position].chars().count() as f64;
            let is_exact = normalized == street;
            let [x, y] = city.buildings.first_point_of(houses[0]);
            let by_name = if is_exact { -9.0 } else { position + normalized.chars().count() as f64 * 0.01 };
            let by_distance = if is_exact { length2(x, y) / 4000.0 } else { 0.0 };
            let by_kind = if kind.is_some_and(|kind| name.to_lowercase().contains(kind)) { 4.0 } else { 0.0 };
            matches.push((by_name - min(5.0, houses.len() as f64 / 60.0) + by_distance - by_kind, name_index, houses.as_slice()));
        }
        matches.sort_by(|a, b| a.0.total_cmp(&b.0));
        matches.into_iter().map(|(_, name_index, houses)| (name_index, houses)).collect()
    }

    /// Строки поиска по запросу, самые подходящие сверху.
    pub fn find(&self, ground: &CityGround, text: &str) -> Vec<Found> {
        let city = &ground.city;
        let query = normalize(&add_ordinal(&join_annexe(text)));
        let query = query.as_str();
        if query.chars().count() < 2 {
            let places = VIEWPOINTS.iter().enumerate();
            let places = places.map(|(index, place)| Found { title: place.name.to_owned(), target: Target::Viewpoint(index) });
            return CityEvent::ALL.map(event).into_iter().chain(places).collect();
        }
        let mut results = Vec::new();
        if "прокатиться на трамвае".starts_with(query) || query.starts_with("трамва") {
            results.push(event(CityEvent::Tram));
        }
        if starts_with_any(query, &["колонна", "исаак", "подня", "смотров"]) {
            results.push(event(CityEvent::Colonnade));
        }
        if starts_with_any(query, &["корт", "сирен", "мигал", "полиц", "депут"]) {
            results.push(event(CityEvent::Motorcade));
        }
        if ["метр", "метро"].contains(&query) || starts_with_any(query, &["спуст", "эскал"]) {
            results.push(event(CityEvent::Metro));
        }
        if starts_with_any(query, &["салют", "фейерв", "новый год", "праздн"]) {
            results.push(event(CityEvent::Fireworks));
        }
        if "алые паруса".starts_with(query) || starts_with_any(query, &["парус", "бриг"]) {
            results.push(event(CityEvent::ScarletSails));
        }
        let mut first = 0;
        let has_query = |title: &str| {
            let title = normalize(title).replace(['«', '»', '"', '-'], " ");
            format!(" {title}").contains(&format!(" {query}"))
        };
        for (index, place) in VIEWPOINTS.iter().enumerate() {
            if !has_query(place.name) && !has_query(place.search_words) {
                continue;
            }
            let found = Found { title: place.name.to_owned(), target: Target::Viewpoint(index) };
            if normalize(place.name).starts_with(query) {
                results.insert(first, found);
                first += 1;
            } else {
                results.push(found);
            }
        }
        if query == "метро" {
            return [event(CityEvent::Metro)].into_iter().chain((0..self.stations.len()).map(|index| self.station(index))).collect();
        }
        let station_query = query.strip_prefix("метро ").or_else(|| query.strip_prefix("м ")).unwrap_or(query);
        for (index, station) in self.stations.iter().enumerate() {
            if results.len() < 4 && normalize(&station.name).starts_with(station_query) {
                results.push(self.station(index));
            }
        }
        let (street, house) = split_house(query);
        let mut closest = Vec::new();
        for (name_index, houses) in self.streets(ground, text, street).into_iter().take(if house.is_empty() { 7 } else { 4 }) {
            let name = city.name(name_index);
            if house.is_empty() {
                results.push(Found { title: name.to_owned(), target: Target::House(houses[houses.len() >> 1]) });
                continue;
            }
            let number = |building: usize| city.buildings.house_number[building].map_or("", |at| city.house_numbers[at as usize].as_str());
            let matching: Vec<HouseMatch> = houses
                .iter()
                .map(|&building| {
                    let label = number(building).to_owned();
                    let normalized = label.to_lowercase().replace(|letter: char| letter.is_whitespace() || letter == ',', "");
                    HouseMatch { building, label, normalized }
                })
                .filter(|found| found.normalized.starts_with(&house))
                .collect();
            for (building, label) in Addresses::new(ground).pick(&matching, &house) {
                results.insert(first, Found { title: format!("{name}, {label}"), target: Target::House(building) });
                first += 1;
            }
            if matching.is_empty() && results.is_empty() {
                let wanted = starts_number(&house).unwrap_or_default();
                let away = |building: usize| starts_number(number(building)).map_or(f64::INFINITY, |own| (own - wanted).abs());
                let mut near = houses.to_vec();
                near.sort_by(|&a, &b| away(a).total_cmp(&away(b)));
                closest.extend(
                    near.into_iter()
                        .take(3)
                        .map(|building| Found {
                            title: format!("{name}, {} (рядом)", number(building)), target: Target::House(building)
                        }),
                );
            }
        }
        if results.len() < 4 {
            for (&building, &name_index) in &city.buildings.name {
                let name = city.name(name_index);
                if normalize(name).contains(query) {
                    results.push(Found { title: name.to_owned(), target: Target::House(building) });
                    if results.len() > 7 {
                        break;
                    }
                }
            }
        }
        if results.is_empty() {
            results = closest;
        }
        results.truncate(9);
        results
    }

    /// Ближайшая станция: туда ведёт «Спуститься в метро».
    pub fn nearest_station(&self, [x, y]: [f64; 2]) -> Option<&Station> {
        let distance = |station: &Station| length2(station.x - x, station.y - y);
        self.stations.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_annexe_different_spellings_become_one() {
        // Arrange
        let spellings = ["Блюхера 57 корпус 3", "Блюхера 57, к. 3", "Блюхера 57к3", "Парк 3"];

        // Act
        let joined = spellings.map(join_annexe);

        // Assert
        assert_eq!(joined, ["Блюхера 57 к3", "Блюхера 57 к3", "Блюхера 57 к3", "Парк 3"]);
    }

    #[test]
    fn split_house_ordinal_street_keeps_its_number() {
        // Arrange
        let queries = ["5-я советская 12 к2", "невский 28", "5-я советская", "57", "блюхера57"];

        // Act
        let split = queries.map(split_house);

        // Assert
        let expected = [("5-я советская", "12к2"), ("невский", "28"), ("5-я советская", ""), ("57", ""), ("блюхера", "57")];
        assert_eq!(split, expected.map(|(street, house)| (street, house.to_owned())));
    }
}
