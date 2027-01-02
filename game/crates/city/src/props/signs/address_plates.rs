use shared::city::hash01;
use shared::js::{clamp, min};
use shared::math::length2;

use super::sheet::{ROW, Slot};
use super::walls::LitWall;
use super::{HouseFacades, SignPlacer, SignWall};
use crate::geometry::FacadeGrid;

const PLATE_HEIGHT: f64 = 0.27;

const SHORT_WORDS: [(&str, &str); 7] = [
    ("улица", "ул."),
    ("проспект", "пр."),
    ("набережная", "наб."),
    ("переулок", "пер."),
    ("площадь", "пл."),
    ("бульвар", "бул."),
    ("шоссе", "ш."),
];

/// Название улицы покороче, как на табличках.
pub fn short_street_name(street: &str) -> String {
    SHORT_WORDS.iter().fold(street.to_owned(), |name, (full, short)| name.replacen(full, short, 1))
}

/// Номер дома без литеры.
fn without_letter(number: &str) -> &str {
    let starts_letter = |(at, _): &(usize, char)| number[*at..].chars().take(3).flat_map(char::to_lowercase).eq("лит".chars());
    number.char_indices().find(starts_letter).map_or(number, |(at, _)| number[..at].trim_end())
}

struct Plate<'a> {
    street: String,
    number: &'a str,
    /// Ширина названия улицы и всей таблички в картинке.
    street_width: f64,
    width: f64,
}

/// Место для таблички между окнами.
fn find_center(wall: &SignWall, bay_width: f64, width: f64, is_blocked: impl Fn(f64) -> bool) -> Option<f64> {
    let length = wall.line.length;
    [bay_width, length - bay_width, 2.0 * bay_width, length - 2.0 * bay_width, width / 2.0 + 0.2].into_iter().find(|&center| {
        center - width / 2.0 > 0.1 && center + width / 2.0 < length - 0.1 && !wall.is_occupied(center, width) && !is_blocked(center)
    })
}

impl<Houses: HouseFacades> SignPlacer<'_, Houses> {
    /// Таблички с улицей и номером дома.
    pub(super) fn place_address_plates(&mut self, walls: &mut [SignWall]) {
        let city = &self.plan.city;
        for walls in walls.chunk_by_mut(|a, b| a.building == b.building) {
            let building = walls[0].building;
            let street = usize::from(city.buildings.street[building]);
            let Some(number) = city.buildings.house_number[building].filter(|_| street > 0) else { continue };
            let Some(wall) = self.find_address_wall(street, walls) else { continue };
            let number = without_letter(&city.house_numbers[number as usize]);
            if number.is_empty() || number.encode_utf16().count() > 9 {
                continue;
            }
            let plate = self.measure_plate(short_street_name(city.name(street)), number);
            let width = (plate.width / ROW) * PLATE_HEIGHT;
            if width > wall.line.length - 0.6 {
                continue;
            }
            let roll = hash01(self.houses.seed(building), 1.0);
            let grid = FacadeGrid::new(wall.line.length, wall.height, wall.style, roll, self.houses.facade_kind(building));
            let is_blocked = |center| wall.line.is_blocked(self.hits, center, width);
            let Some(center) = find_center(wall, grid.bay_width, width, is_blocked) else { continue };
            wall.occupy(center, width / 2.0);
            let Some(slot) = self.sheet.claim(plate.width, plate.width + 2.0) else { break };
            self.draw_plate(&plate, slot);
            let base = if wall.is_old() { grid.first_floor + grid.floor_height - 0.41 } else { min(wall.height - 0.7, 3.12) };
            self.sheet.add_board(&wall.line, center, [width, PLATE_HEIGHT], base, 0.17, slot);
        }
    }

    /// Стена дома, которая смотрит на улицу из его адреса.
    fn find_address_wall<'w>(&self, street: usize, walls: &'w mut [SignWall]) -> Option<&'w mut SignWall> {
        let mut best_distance = 34.0;
        let mut best = None;
        for road in self.plan.roads_in(self.tile).filter(|road| road.name_index == street) {
            for i in 1..road.point_count() {
                let (from, to) = (road.point(i - 1), road.point(i));
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let squared = dx * dx + dy * dy;
                let squared = if squared == 0.0 { 1.0 } else { squared };
                for (number, wall) in walls.iter().enumerate() {
                    let LitWall { start, direction: [wall_x, wall_y], length } = wall.line;
                    if length < 4.0 {
                        continue;
                    }
                    let (x, y) = (start[0] + (wall_x * length) / 2.0, start[1] + (wall_y * length) / 2.0);
                    let t = clamp(((x - from[0]) * dx + (y - from[1]) * dy) / squared, 0.0, 1.0);
                    let (ex, ey) = (from[0] + dx * t - x, from[1] + dy * t - y);
                    let distance = length2(ex, ey);
                    if distance < best_distance && (ex * wall_y - ey * wall_x) / distance > 0.6 {
                        best_distance = distance;
                        best = Some(number);
                    }
                }
            }
        }
        best.map(|number| &mut walls[number])
    }

    fn measure_plate<'n>(&mut self, street: String, number: &'n str) -> Plate<'n> {
        let canvas = &mut self.sheet.canvas;
        canvas.set_font("700 32px Arial");
        let number_width = canvas.measure_text(number);
        canvas.set_font("600 19px Arial");
        let street_width = min(210.0, canvas.measure_text(&street));
        Plate { street, number, street_width, width: (street_width + number_width + 36.0).ceil() }
    }

    fn draw_plate(&mut self, plate: &Plate<'_>, Slot { left, top, .. }: Slot) {
        let canvas = &mut self.sheet.canvas;
        canvas.set_fill_style("#f4f5f3");
        canvas.fill_rect(left, top + 1.0, plate.width, ROW - 2.0);
        canvas.set_fill_style("#1d3f7a");
        canvas.fill_rect(left + 2.0, top + 3.0, plate.width - 4.0, ROW - 6.0);
        canvas.set_fill_style("#f4f5f3");
        canvas.set_font("600 19px Arial");
        canvas.fill_text_within(&plate.street, left + 10.0, top + ROW / 2.0 + 1.0, plate.street_width);
        canvas.set_font("700 32px Arial");
        canvas.fill_text(plate.number, left + plate.street_width + 22.0, top + ROW / 2.0 + 2.0);
    }
}

#[cfg(test)]
mod tests {
    use super::without_letter;

    #[test]
    fn without_letter_номер_с_литерой_остаётся_только_номер() {
        for (number, expected) in [("12 лит. А", "12"), ("7 к2 ЛИТЕРА Б", "7 к2"), ("15/3", "15/3"), ("лит Д", "")] {
            assert_eq!(without_letter(number), expected);
        }
    }
}
