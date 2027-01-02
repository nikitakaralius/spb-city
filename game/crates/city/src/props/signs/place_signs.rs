use std::collections::HashSet;

use canvas::{Canvas, TextAlign};
use shared::city::{TILE_SIZE, hash01};
use shared::js::{max, min};

use super::lights::shop_light;
use super::sheet::{ROW, Slot};
use super::walls::find_street_wall;
use super::{HouseFacades, SignPlacer, SignWall};
use crate::geometry::FacadeGrid;
use crate::tiles::tile_origin;

const FONTS: [&str; 5] =
    ["600 26px Arial", "700 26px Georgia", "700 27px \"Trebuchet MS\"", "800 25px Verdana", "700 28px \"Arial Narrow\""];
const PALE: &str = "#f1efe9";
const BOARD_COLORS: [&str; 7] = ["#14181c", PALE, "#7c1f1c", "#1d3a2c", "#1c2f55", "#2b211b", "#c8892a"];
const OLD_HOUSE_COLORS: [&str; 3] = ["#26313a", "#3a2f28", "#4a1d22"];
const NEW_HOUSE_COLORS: [&str; 3] = ["#17191d", "#23392f", "#5a1a24"];
const TEXT_ON_PALE: [&str; 3] = ["#1b1b1b", "#9c1f1a", "#1f4d33"];

/// Надпись и доска под неё.
struct Sign {
    font: &'static str,
    label: String,
    colors: Colors,
    /// Ширина доски в картинке.
    pixels: f64,
    /// Размеры доски и её низ на стене.
    width: f64,
    height: f64,
    base: f64,
}

#[derive(Clone, Copy)]
struct Colors {
    board: &'static str,
    text: &'static str,
}

impl Colors {
    fn pick(roll: f64, second_roll: f64, is_old_house: bool) -> Self {
        let number = ((roll * 97.0) % 1.0 * 10.0) as usize;
        let own = if is_old_house { OLD_HOUSE_COLORS } else { NEW_HOUSE_COLORS };
        let board = BOARD_COLORS.get(number).copied().unwrap_or_else(|| own[number - BOARD_COLORS.len()]);
        Self { board, text: if board == PALE { TEXT_ON_PALE[(second_roll * 3.0) as usize] } else { "#fbf6e8" } }
    }
}

/// Свободное место для доски рядом с заведением.
fn find_center(wall: &SignWall, along: f64, width: f64) -> Option<f64> {
    [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0]
        .map(|shift| max(width / 2.0 + 0.25, min(wall.line.length - width / 2.0 - 0.25, along + shift * width)))
        .into_iter()
        .find(|&center| !wall.is_occupied(center, width))
}

/// Занято ли место рядом с вывеской. Участок самой вывески, он кончается на `own_end`, не считается.
fn is_taken_beside(wall: &SignWall, along: f64, gap: f64, own_end: f64) -> bool {
    wall.occupied.iter().any(|[from, to]| along > from - gap && along < to + gap && *to != own_end)
}

fn draw_board(canvas: &mut Canvas, sign: &Sign, Slot { left, top, .. }: Slot) {
    canvas.set_fill_style(sign.colors.board);
    canvas.fill_rect(left, top + 1.0, sign.pixels, ROW - 2.0);
    canvas.set_font(sign.font);
    canvas.set_fill_style(sign.colors.text);
    canvas.fill_text_within(&sign.label, left + 17.0, top + ROW / 2.0 + 1.0, sign.pixels - 30.0);
}

/// Маленькая вывеска поперёк стены: первая буква названия в рамке.
fn draw_blade(canvas: &mut Canvas, sign: &Sign, Slot { left, top, .. }: Slot) {
    let letter = sign.label.chars().find(|letter| letter.is_alphabetic() || letter.is_ascii_digit()).unwrap_or('•');
    canvas.set_fill_style(sign.colors.board);
    canvas.fill_rect(left, top + 1.0, ROW - 1.0, ROW - 2.0);
    canvas.set_fill_style(sign.colors.text);
    canvas.set_stroke_style(sign.colors.text);
    canvas.set_line_width(1.5);
    canvas.stroke_rect(left + 3.0, top + 4.0, ROW - 7.0, ROW - 8.0);
    canvas.set_font("700 25px Georgia");
    canvas.set_text_align(TextAlign::Center);
    canvas.fill_text(letter.encode_utf8(&mut [0; 4]), left + ROW / 2.0 - 0.5, top + ROW / 2.0 + 1.0);
    canvas.set_text_align(TextAlign::Left);
}

impl<Houses: HouseFacades> SignPlacer<'_, Houses> {
    /// Вывески заведений из данных города.
    pub(super) fn place_signs(&mut self, walls: &mut [SignWall]) {
        let [left, bottom] = tile_origin(self.tile);
        let (columns, rows) = (left..left + TILE_SIZE, bottom..bottom + TILE_SIZE);
        let mut seen = HashSet::new();
        for place in self.plan.points_of_interest.in_tile(self.tile) {
            if !columns.contains(&place.x) || !rows.contains(&place.y) {
                continue;
            }
            let found = find_street_wall(self.plan, self.houses, &self.roads, walls, [place.x, place.y]);
            let Some((wall, along)) = found else { continue };
            if !seen.insert(format!("{}{}{}", place.name, wall.line.start[0] as i32, wall.line.start[1] as i32)) {
                continue;
            }
            let (roll, second_roll) = (hash01(place.x * 3.0, place.y * 5.0), hash01(place.x * 7.0, place.y));
            let sign = self.measure_sign(wall, &place.name, roll, second_roll);
            let width = sign.width;
            if width < 1.0 {
                continue;
            }
            let Some(center) = find_center(wall, along, width) else { continue };
            if wall.line.is_blocked(self.hits, center, width) {
                continue;
            }
            let own_end = center + width / 2.0 + 0.15;
            wall.occupied.push([center - width / 2.0 - 0.15, own_end]);
            let Some(slot) = self.sheet.claim(sign.pixels, sign.pixels.ceil() + 2.0) else { break };
            draw_board(&mut self.sheet.canvas, &sign, slot);
            if !wall.has_own_facade {
                self.sheet.add_board(&wall.line, center, [width, sign.height], sign.base, 0.17, slot);
            }
            self.add_light(wall, &sign, center, own_end, &place.name, second_roll);
            self.add_blade(wall, &sign, center, own_end, second_roll);
        }
    }

    fn measure_sign(&mut self, wall: &SignWall, title: &str, roll: f64, second_roll: f64) -> Sign {
        let font = FONTS[(roll * 5.0) as usize];
        let label = if second_roll > 0.6 { title.to_uppercase() } else { title.to_owned() };
        self.sheet.canvas.set_font(font);
        let pixels = min(500.0, self.sheet.canvas.measure_text(&label)) + 34.0;
        let base_height = self.plan.city.buildings.base_height_quarters[wall.building];
        let is_panel_house = wall.style == 3 && self.houses.facade_kind(wall.building) == 7 && base_height < 4;
        let house_roll = hash01(self.houses.seed(wall.building), 1.0);
        let grid = FacadeGrid::new(wall.line.length, wall.height, wall.style, house_roll, if is_panel_house { 7 } else { 0 });
        let (height, base) = if wall.is_old() {
            let height = max(0.4, min(0.62, grid.floor_height * 0.32 - 0.62));
            (height, grid.first_floor + grid.floor_height - 0.14 - height)
        } else if is_panel_house {
            let height = grid.floor_height * 0.17;
            (height, grid.first_floor + grid.floor_height * 0.9 - height / 2.0)
        } else {
            (0.62, min(wall.height - 0.9, 3.0))
        };
        let width = min((pixels / ROW) * height, wall.line.length - 0.5);
        Sign { font, label, colors: Colors::pick(roll, second_roll, wall.is_old()), pixels, width, height, base }
    }

    /// Свет над вывеской и, если есть место, у двери. У обмеренных фасадов свет свой.
    fn add_light(&mut self, wall: &mut SignWall, sign: &Sign, center: f64, own_end: f64, title: &str, roll: f64) {
        let door = center + sign.width / 2.0 + 0.5;
        let has_door = door < wall.line.length - 0.35
            && sign.base > 2.3
            && !is_taken_beside(wall, door, 0.25, own_end)
            && wall.line.has_room_outside(self.hits, door, 0.3);
        let light = shop_light(&wall.line, center, sign.width, sign.base, title, roll, has_door.then_some(door));
        if light.kind.code() != 0 {
            wall.occupy(door, 0.3);
        }
        if !wall.has_own_facade {
            self.lights.push(light);
        }
    }

    /// Вывеска поперёк стены старого дома.
    fn add_blade(&mut self, wall: &SignWall, sign: &Sign, center: f64, own_end: f64, roll: f64) {
        let along = center - sign.width / 2.0 - 0.35;
        let is_wanted = wall.is_old()
            && (roll * 13.0) % 1.0 < 0.45
            && along > 0.4
            && sign.base > 2.75
            && !is_taken_beside(wall, along, 0.1, own_end)
            && wall.line.has_room_outside(self.hits, along, 0.2);
        if !is_wanted {
            return;
        }
        let Some(slot) = self.sheet.claim(ROW, ROW + 1.0) else { return };
        draw_blade(&mut self.sheet.canvas, sign, slot);
        if wall.has_own_facade {
            return;
        }
        let (low, high) = (sign.base - 0.12, sign.base - 0.12 + 0.72);
        for side in [1.0, -1.0] {
            let (left, right) = if side > 0.0 { (0.88, 0.16) } else { (0.16, 0.88) };
            let corner = |out: f64, height: f64, u: f64, v: f64| {
                (wall.line.outside(along + side * 0.03, out), height, [slot.left + u, slot.top + v])
            };
            let corners = [
                corner(right, low, ROW - 1.0, ROW - 1.0),
                corner(left, low, 0.0, ROW - 1.0),
                corner(left, high, 0.0, 1.0),
                corner(right, high, ROW - 1.0, 1.0),
            ];
            let [dx, dy] = wall.line.direction;
            self.sheet.add_picture(corners, [dx * side, dy * side]);
        }
    }
}
