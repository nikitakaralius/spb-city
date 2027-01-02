//! Карта города во весь экран: её тянут, приближают колёсиком и по нажатию переносятся в нужное место.

use std::rc::Rc;
use std::sync::Arc;

use canvas::{Canvas, LineJoin};
use indexmap::IndexMap;
use shared::city::City;
use shared::js::{clamp, exp, max};
use shared::math::length2;

use super::mini::{paint_arrow, paint_dot};
use super::paint::{MAP_HEIGHT, MAP_WIDTH, PIXELS_PER_METER, from_map, paint_city, to_map};
use super::pins::{Find, PIN_RADIUS, Pin, PinFace, gather};
use super::places::Station;
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, WHITE};
use crate::screen::layer::{Face, Place};
use crate::viewpoints::VIEWPOINTS;

const GROUND: &str = "#1b1d20";
const FIRST_ZOOM: f64 = 2.2;
const CLOSEST: f64 = 14.0;
const FARTHEST: f64 = 0.32;
/// При таком масштабе точка карты равна точке страницы такой ширины.
const USUAL_PAGE: f64 = 1400.0;
/// Если палец ушёл дальше, это уже не нажатие.
const PRESS_REACH: f64 = 6.0;
const OVERLAY_PAUSE: f64 = 220.0;

/// Сплошной цвет во всю страницу.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curtain {
    pub size: [f64; 2],
    pub color: &'static str,
}

impl Face for Curtain {
    const RATIO: Option<f64> = Some(1.0 / 16.0);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.size[0], self.size[1]), 0.0, self.color);
    }
}

/// Рисунок всего города. Город за игру не меняется, рисунок тоже.
struct CityPicture(Arc<City>);

impl PartialEq for CityPicture {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Face for CityPicture {
    const RATIO: Option<f64> = Some(1.0);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [MAP_WIDTH, MAP_HEIGHT.round()]
    }

    fn paint(&self, brush: &mut Brush) {
        paint_city(&mut brush.canvas, &self.0);
    }
}

/// Имя с обводкой: читается и на домах, и на воде.
#[derive(Clone, Debug, PartialEq)]
struct Name {
    text: String,
    ink: Ink,
}

impl Face for Name {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of(&self.text, &self.ink) + 4.0, self.ink.size * 1.4 + 4.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let middle = self.ink.size * 0.7 + 2.0;
        // шрифт и выравнивание ставит сам текст, поэтому обводка идёт вторым разом
        brush.text(&self.text, 2.0, middle, &self.ink);
        brush.canvas.set_line_join(LineJoin::Round);
        brush.canvas.set_stroke_style(GROUND);
        brush.canvas.set_line_width(4.0);
        brush.canvas.stroke_text(&self.text, 2.0, middle);
        brush.text(&self.text, 2.0, middle, &self.ink);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mark {
    Metro,
    Viewpoint,
    Player,
}

impl Face for Mark {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        match self {
            Self::Metro => [17.0; 2],
            Self::Viewpoint => [8.0; 2],
            Self::Player => [34.0; 2],
        }
    }

    fn paint(&self, brush: &mut Brush) {
        match self {
            Self::Metro => {
                brush.canvas.set_fill_style("#2f6fd0");
                paint_dot(&mut brush.canvas, [8.5; 2], 8.5);
                brush.text("М", 8.5, 9.0, &Ink::new(11.0, 800, WHITE).centered());
            }
            Self::Viewpoint => {
                brush.canvas.set_fill_style("#ffce54");
                paint_dot(&mut brush.canvas, [4.0; 2], 4.0);
            }
            Self::Player => {
                brush.canvas.save();
                brush.canvas.translate(17.0, 17.0);
                paint_arrow(&mut brush.canvas, 1.0, ["#ff5a3c", "#fff"], 2.0);
                brush.canvas.restore();
            }
        }
    }
}

/// Холст соседей поверх карты.
struct Overlay {
    canvas: Rc<Canvas>,
    number: u64,
    size: [f64; 2],
}

impl PartialEq for Overlay {
    fn eq(&self, other: &Self) -> bool {
        (self.number, self.size) == (other.number, other.size)
    }
}

impl Face for Overlay {
    const RATIO: Option<f64> = Some(1.0);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        brush.canvas.draw_image(&self.canvas, 0.0, 0.0);
    }
}

/// Какое место города где на странице.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    page: [f64; 2],
    center: [f64; 2],
    zoom: f64,
}

impl Sight {
    /// Точек страницы в точке карты.
    fn scale(&self) -> f64 {
        self.zoom * self.page[0] / USUAL_PAGE
    }

    fn offset(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x - self.page[0] / 2.0, y - self.page[1] / 2.0].map(|side| side / self.scale())
    }

    fn page_of_map(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let scale = self.scale();
        [self.page[0] / 2.0 + (x - self.center[0]) * scale, self.page[1] / 2.0 + (y - self.center[1]) * scale]
    }

    /// Точка страницы для места города.
    pub fn place(&self, at: [f64; 2]) -> [f64; 2] {
        self.page_of_map(to_map(at))
    }

    /// Место города под точкой страницы.
    pub fn city(&self, at: [f64; 2]) -> [f64; 2] {
        let [x, y] = self.offset(at);
        from_map([x + self.center[0], y + self.center[1]])
    }

    /// Точек страницы в метре.
    pub fn meter(&self) -> f64 {
        self.scale() * PIXELS_PER_METER
    }

    fn zoom_at(&mut self, at: [f64; 2], factor: f64) {
        let before = self.offset(at);
        self.zoom = clamp(self.zoom * factor, FARTHEST, CLOSEST);
        let after = self.offset(at);
        self.center = [0, 1].map(|axis| self.center[axis] + before[axis] - after[axis]);
    }

    fn shift(&mut self, [dx, dy]: [f64; 2]) {
        self.center[0] -= dx / self.scale();
        self.center[1] -= dy / self.scale();
    }

    fn has(&self, [x, y]: [f64; 2], margin: f64) -> bool {
        x >= -margin && y >= -margin && x <= self.page[0] + margin && y <= self.page[1] + margin
    }
}

/// Что игрок выбрал на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MapChoice {
    Place([f64; 2]),
    /// Номер находки.
    Find(usize),
}

/// Что показать на карте, кроме самого города.
pub struct MapView<'a> {
    pub at: [f64; 2],
    pub yaw: f64,
    /// Пусто, если в метро нельзя.
    pub stations: &'a [Station],
    pub finds: &'a [Find],
}

/// Рисует поверх карты на холсте размером со страницу.
pub type Overlays<'a> = &'a mut dyn FnMut(&mut Canvas, &Sight);

/// Где палец и как далеко он ушёл от начала.
#[derive(Clone, Copy, Debug)]
struct Drag {
    from: [f64; 2],
    moved: f64,
}

pub struct BigMap {
    sight: Sight,
    fingers: IndexMap<u64, [f64; 2]>,
    drag: Option<Drag>,
    pins: Vec<Pin>,
    overlay: Option<Rc<Canvas>>,
    overlay_sight: Sight,
    overlay_at: f64,
    number: u64,
}

impl BigMap {
    /// Открывает карту на игроке.
    pub fn open(at: [f64; 2]) -> Self {
        let sight = Sight { page: [USUAL_PAGE, 900.0], center: to_map(at), zoom: FIRST_ZOOM };
        Self {
            sight,
            fingers: IndexMap::new(),
            drag: None,
            pins: Vec::new(),
            overlay: None,
            overlay_sight: sight,
            overlay_at: f64::NEG_INFINITY,
            number: 0,
        }
    }

    pub const fn sight(&self) -> &Sight {
        &self.sight
    }

    pub fn press(&mut self, finger: u64, at: [f64; 2]) {
        self.fingers.insert(finger, at);
        self.drag = (self.fingers.len() == 1).then_some(Drag { from: at, moved: 0.0 });
    }

    pub fn wheel(&mut self, at: [f64; 2], down: f64) {
        self.sight.zoom_at(at, exp(-down * 0.0015));
    }

    pub fn zoom_at(&mut self, at: [f64; 2], factor: f64) {
        self.sight.zoom_at(at, factor);
    }

    fn pinch(&self) -> (f64, [f64; 2]) {
        let (a, b) = (self.fingers[0], self.fingers[1]);
        (length2(a[0] - b[0], a[1] - b[1]), [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0])
    }

    pub fn drag(&mut self, finger: u64, at: [f64; 2]) {
        let Some(&before) = self.fingers.get(&finger) else { return };
        if self.fingers.len() == 2 {
            let (reach, middle) = self.pinch();
            self.fingers.insert(finger, at);
            let (wider, moved) = self.pinch();
            self.sight.zoom_at(moved, wider / if reach > 0.0 { reach } else { 1.0 });
            self.sight.shift([moved[0] - middle[0], moved[1] - middle[1]]);
            return;
        }
        self.fingers.insert(finger, at);
        if let Some(drag) = &mut self.drag {
            drag.moved = max(drag.moved, length2(at[0] - drag.from[0], at[1] - drag.from[1]));
            self.sight.shift([at[0] - before[0], at[1] - before[1]]);
        }
    }

    /// Отпускает палец. Если он почти не двигался, это выбор места. Слипшиеся находки от нажатия расходятся.
    pub fn release(&mut self, finger: u64) -> Option<MapChoice> {
        let at = self.fingers.shift_remove(&finger)?;
        self.drag.take().filter(|drag| drag.moved < PRESS_REACH)?;
        let pin = self.pins.iter().find(|pin| length2(pin.at[0] - at[0], pin.at[1] - at[1]) < 15.0);
        match pin.map(|pin| pin.finds.as_slice()) {
            Some([only]) => Some(MapChoice::Find(*only)),
            Some(_) if self.sight.zoom < CLOSEST - 0.1 => {
                self.sight.zoom_at(at, 3.0);
                None
            }
            _ => Some(MapChoice::Place(self.sight.city(at))),
        }
    }

    fn show_stations(&self, desk: &mut Desk, stations: &[Station]) {
        if self.sight.zoom <= 1.2 {
            return;
        }
        let ink = Ink::new(12.0, 600, WHITE);
        let mut named: Vec<[f64; 3]> = Vec::new();
        for (index, station) in stations.iter().enumerate() {
            let [x, y] = self.sight.place([station.x, station.y]);
            if !self.sight.has([x, y], 0.0) {
                continue;
            }
            desk.put_one("map-metro", index, Mark::Metro, Place::new(x, y, [0.5, 0.5]));
            if self.sight.zoom <= 4.0 {
                continue;
            }
            let width = desk.ruler().width_of(&station.name, &ink);
            if !named.iter().any(|label| (label[0] - x).abs() < (label[2] + width) / 2.0 && (label[1] - y).abs() < 14.0) {
                named.push([x, y, width]);
                let name = Name { text: station.name.clone(), ink };
                desk.put_one("map-metro-name", index, name, Place::new(x, y + 18.0, [0.5, 0.5]));
            }
        }
    }

    fn show_finds(&mut self, desk: &mut Desk, finds: &[Find]) {
        let sight = self.sight;
        let places = finds.iter().enumerate().map(|(index, find)| (index, sight.place(find.at)));
        self.pins = gather(places.filter(|(_, at)| sight.has(*at, PIN_RADIUS)));
        for (index, pin) in self.pins.iter().enumerate() {
            let is_found = pin.finds.iter().all(|&find| finds[find].is_found);
            let [x, y] = pin.at;
            desk.put_one("map-find", index, PinFace { count: pin.finds.len(), is_found }, Place::new(x, y, [0.5, 0.5]));
            if let (&[only], true) = (pin.finds.as_slice(), is_found && sight.zoom > 3.0) {
                let name = Name { text: finds[only].title.clone(), ink: Ink::new(12.0, 600, WHITE) };
                desk.put_one("map-find-name", index, name, Place::new(x, y + 17.0, [0.5, 0.5]));
            }
        }
    }

    fn show_viewpoints(&self, desk: &mut Desk) {
        let ink = Ink::new(13.0, 600, WHITE);
        let mut boxes: Vec<Frame> = Vec::new();
        for (index, place) in VIEWPOINTS.iter().enumerate() {
            let [x, y] = self.sight.place([place.x, place.y]);
            let label = Frame::new(x + 9.0, y - 9.1, desk.ruler().width_of(place.name, &ink), 18.2);
            if self.sight.has([x, y], 4.0) {
                desk.put_one("map-place", index, Mark::Viewpoint, Place::new(x, y, [0.5, 0.5]));
            }
            let is_taken =
                |other: &Frame| label.x < other.right() && other.x < label.right() && label.y < other.bottom() && other.y < label.bottom();
            if boxes.iter().any(is_taken) {
                continue;
            }
            boxes.push(label);
            if label.right() > 0.0 && self.sight.has([x, y], 300.0) {
                let name = Name { text: place.name.to_owned(), ink };
                desk.put_one("map-place-name", index, name, Place::new(label.x - 2.0, y, [0.0, 0.5]));
            }
        }
    }

    fn show_overlay(&mut self, desk: &mut Desk, paint: Overlays) {
        let size = self.sight.page;
        if self.overlay_sight != self.sight || desk.now - self.overlay_at > OVERLAY_PAUSE {
            let [width, height] = size.map(|side| max(1.0, side) as u32);
            let mut canvas = desk.layer.studio().canvas(width, height);
            paint(&mut canvas, &self.sight);
            self.number += 1;
            (self.overlay, self.overlay_sight, self.overlay_at) = (Some(Rc::new(canvas)), self.sight, desk.now);
        }
        if let Some(canvas) = &self.overlay {
            let overlay = Overlay { canvas: Rc::clone(canvas), number: self.number, size };
            desk.put("map-overlay", overlay, Place::new(0.0, 0.0, [0.0, 0.0]));
        }
    }

    pub fn show(&mut self, desk: &mut Desk, city: &Arc<City>, view: &MapView, overlay: Option<Overlays>) {
        self.sight.page = [desk.width(), desk.height()];
        desk.put("map-ground", Curtain { size: self.sight.page, color: GROUND }, Place::new(0.0, 0.0, [0.0, 0.0]));
        let [x, y] = self.sight.page_of_map([0.0, 0.0]);
        desk.put("map-city", CityPicture(Arc::clone(city)), Place::new(x, y, [0.0, 0.0]).scaled(self.sight.scale()));
        self.show_stations(desk, view.stations);
        self.show_finds(desk, view.finds);
        self.show_viewpoints(desk);
        if let Some(paint) = overlay {
            self.show_overlay(desk, paint);
        }
        let [x, y] = self.sight.place(view.at);
        desk.put("map-player", Mark::Player, Place::new(x, y, [0.5, 0.5]).turned(view.yaw));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened() -> BigMap {
        BigMap::open([588.0, -425.0])
    }

    #[test]
    fn wheel_over_a_place_keeps_it_under_the_pointer() {
        // Arrange
        let mut map = opened();
        let pointer = [300.0, 700.0];
        let before = map.sight.city(pointer);

        // Act
        map.wheel(pointer, -400.0);

        // Assert
        let after = map.sight.city(pointer);
        assert!(map.sight.zoom > FIRST_ZOOM);
        assert!((before[0] - after[0]).abs() < 1e-6 && (before[1] - after[1]).abs() < 1e-6);
    }

    #[test]
    fn release_after_a_still_press_chooses_the_place() {
        // Arrange
        let mut map = opened();
        map.press(0, [700.0, 450.0]);
        map.drag(0, [702.0, 450.0]);

        // Act
        let choice = map.release(0);

        // Assert
        let Some(MapChoice::Place([x, y])) = choice else { panic!("выбрано {choice:?}") };
        assert!((x - 588.0).abs() < 1e-6 && (y + 425.0).abs() < 1e-6);
    }

    #[test]
    fn release_after_a_drag_only_moves_the_map() {
        // Arrange
        let mut map = opened();
        map.press(0, [700.0, 450.0]);
        map.drag(0, [500.0, 450.0]);

        // Act
        let choice = map.release(0);

        // Assert
        assert_eq!(choice, None);
        assert!(map.sight.city([700.0, 450.0])[0] > 588.0);
    }

    #[test]
    fn drag_with_two_fingers_apart_zooms_in() {
        // Arrange
        let mut map = opened();
        map.press(1, [600.0, 450.0]);
        map.press(2, [800.0, 450.0]);

        // Act
        map.drag(2, [1000.0, 450.0]);

        // Assert
        assert!((map.sight.zoom - FIRST_ZOOM * 2.0).abs() < 1e-9);
    }
}
