use shared::city::tile_index_at;
use shared::js;
use shared::math::length2;

use super::CityGround;
use super::cells::{around, share_along};

/// Дом, на который смотрят: улица с номером и название, если есть.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Address {
    pub street: String,
    pub name: String,
}

impl CityGround {
    /// Название ближайшей улицы не дальше `max_distance` от её края.
    pub fn street_name(&self, x: f64, y: f64, max_distance: f64) -> Option<&str> {
        let mut nearest = max_distance;
        let mut name = 0;
        for &road in self.roads_near(x, y, 0).iter() {
            let road = &self.city.roads[road];
            if road.name_index == 0 {
                continue;
            }
            for index in 0..road.point_count().saturating_sub(1) {
                let (from, to) = (road.point(index), road.point(index + 1));
                let along = [to[0] - from[0], to[1] - from[1]];
                let t = share_along([x, y], from, along);
                let distance = length2(from[0] + along[0] * t - x, from[1] + along[1] * t - y) - road.width / 2.0;
                if distance < nearest {
                    nearest = distance;
                    name = road.name_index;
                }
            }
        }
        (name > 0).then(|| self.city.name(name))
    }

    /// Адрес и название дома, на который смотрят из точки с курсом `yaw`.
    pub fn address_in_front(&self, x: f64, y: f64, yaw: f64) -> Option<Address> {
        let buildings = &self.city.buildings;
        let look = [js::sin(yaw), js::cos(yaw)];
        let mut best_score = 28.0;
        let mut found = None;
        for (column, row) in around() {
            let tile = tile_index_at(x + f64::from(column) * 250.0, y + f64::from(row) * 250.0);
            for building in buildings.in_tile(tile) {
                let name = buildings.name.get(&building).copied().unwrap_or(0);
                if buildings.house_number[building].is_none() && name == 0 {
                    continue;
                }
                let points = buildings.outline_of(building);
                let first = buildings.point(points.start);
                if (first[0] - x).abs() > 140.0 || (first[1] - y).abs() > 140.0 {
                    continue;
                }
                for index in points.clone() {
                    let from = buildings.point(index);
                    let to = buildings.point(if index + 1 < points.end { index + 1 } else { points.start });
                    let along = [to[0] - from[0], to[1] - from[1]];
                    let t = share_along([x, y], from, along);
                    let wall = [from[0] + along[0] * t - x, from[1] + along[1] * t - y];
                    let distance = length2(wall[0], wall[1]);
                    let turned = 5.0 - (5.0 * (wall[0] * look[0] + wall[1] * look[1])) / distance;
                    let score = distance + if distance > 1.0 { turned } else { 0.0 };
                    if score < best_score {
                        best_score = score;
                        found = Some((building, name));
                    }
                }
            }
        }
        let (building, name) = found?;
        let street = buildings.house_number[building].map(|number| {
            let street = self.city.name(usize::from(buildings.street[building]));
            format!("{street}, {}", self.city.house_numbers[number as usize])
        });
        let name = if name > 0 { self.city.name(name) } else { "" };
        Some(Address { street: street.unwrap_or_default(), name: name.to_owned() })
    }
}
