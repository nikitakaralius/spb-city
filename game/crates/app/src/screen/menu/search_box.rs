//! Строка поиска и то, что нашлось.

use world::physics::ground::CityGround;

use crate::screen::command::Command;
use crate::screen::controls::{Field, Spots, Typing};
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, WHITE};
use crate::screen::layer::{Face, Place};
use crate::screen::map::addresses::{Addresses, Stand};
use crate::screen::map::search::{Found, PlaceSearch, Target};
use crate::viewpoints::VIEWPOINTS;

const ROW: f64 = 35.0;
const PADDING: f64 = 6.0;
/// С таким наклоном смотрят с видовой точки, у которой нет своего.
const USUAL_PITCH: f64 = 0.04;

#[derive(Clone, Debug, PartialEq)]
struct Results {
    titles: Vec<String>,
    hot: Option<usize>,
    width: f64,
    ground: &'static str,
}

impl Face for Results {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.width, self.titles.len().max(1) as f64 * ROW + PADDING * 2.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 12.0, self.ground);
        if self.titles.is_empty() {
            brush.text("Такого адреса на карте нет", 16.0, height / 2.0, &Ink::new(15.0, 500, "#c3c8cd"));
        }
        for (row, title) in self.titles.iter().enumerate() {
            let frame = Frame::new(PADDING, PADDING + row as f64 * ROW, width - PADDING * 2.0, ROW);
            if self.hot == Some(row) {
                brush.fill(frame, 8.0, "rgba(255,255,255,.12)");
            }
            brush.text_in(title, frame.x + 10.0, frame.center()[1], frame.width - 20.0, &Ink::new(15.0, 500, WHITE));
        }
    }
}

/// Где и какой быть строке поиска.
#[derive(Clone, Copy, Debug)]
pub struct BoxLook {
    pub at: [f64; 2],
    pub width: f64,
    pub list_width: f64,
    pub field: &'static str,
    pub list: &'static str,
    pub room: f64,
}

pub struct SearchBox {
    pub typing: Typing,
    places: Option<PlaceSearch>,
    found: Vec<Found>,
    asked: Option<String>,
    /// С какой строки показан список.
    first: usize,
    rows: usize,
}

impl Default for SearchBox {
    fn default() -> Self {
        Self { typing: Typing::default(), places: None, found: Vec::new(), asked: None, first: 0, rows: 1 }
    }
}

impl SearchBox {
    /// Станции и дома города. Первый вызов собирает их.
    pub fn places(&mut self, ground: &CityGround) -> &PlaceSearch {
        self.places.get_or_insert_with(|| PlaceSearch::new(ground))
    }

    pub fn focus(&mut self) {
        self.typing.is_focused = true;
    }

    pub fn leave(&mut self) {
        self.typing = Typing::default();
        self.asked = None;
        self.first = 0;
    }

    fn refresh(&mut self, ground: &CityGround) {
        if self.asked.as_ref() != Some(&self.typing.text) {
            self.places(ground);
            let places = self.places.as_ref().expect("только что собраны");
            self.found = places.find(ground, &self.typing.text);
            self.asked = Some(self.typing.text.clone());
            self.first = 0;
        }
    }

    /// Высота списка найденного, который поместится в `room`.
    pub fn list_height(&mut self, ground: &CityGround, room: f64) -> f64 {
        self.refresh(ground);
        let most = ((room - PADDING * 2.0) / ROW).floor().max(1.0);
        (self.found.len().max(1) as f64).min(most) * ROW + PADDING * 2.0
    }

    pub fn scroll(&mut self, down: f64) {
        let last = self.found.len().saturating_sub(self.rows);
        let step = (down.abs() / ROW).ceil() as usize;
        self.first = if down > 0.0 { (self.first + step).min(last) } else { self.first.saturating_sub(step) };
    }

    /// Просьба, которую даёт строка списка.
    pub fn choose(&mut self, ground: &CityGround, index: usize) -> Option<(String, Command)> {
        self.refresh(ground);
        let Found { title, target } = self.found.get(index)?.clone();
        let command = match target {
            Target::Event(event) => Command::Event(event),
            Target::Viewpoint(index) => Command::Stand(stand_at_viewpoint(index)),
            Target::Station(index) => {
                let station = &self.places.as_ref()?.stations[index];
                Command::Ride { name: station.name.clone(), at: [station.x, station.y] }
            }
            Target::House(building) => Command::Stand(Addresses::new(ground).stand(building)),
        };
        Some((title, command))
    }

    /// Показывает строку, а под ней список, если в строке стоит курсор. Возвращает нижний край.
    pub fn show<T: Clone>(
        &mut self,
        desk: &mut Desk,
        spots: &mut Spots<T>,
        ground: &CityGround,
        look: &BoxLook,
        (focus, choose): (T, impl Fn(usize) -> T),
    ) -> f64 {
        let frame = Frame::new(look.at[0], look.at[1], look.width, 44.0);
        let field = Field {
            size: [frame.width, frame.height],
            text: self.typing.text.clone(),
            placeholder: "Адрес или место",
            has_caret: self.typing.has_caret(desk.now),
            ground: look.field,
            text_size: 15.0,
        };
        desk.put("search", field, Place::new(frame.x, frame.y, [0.0, 0.0]));
        spots.add(frame, focus);
        if !self.typing.is_focused {
            return frame.bottom();
        }
        self.refresh(ground);
        self.rows = (((look.room - PADDING * 2.0) / ROW).floor() as usize).max(1);
        let last = (self.first + self.rows).min(self.found.len());
        let titles: Vec<String> = self.found[self.first..last].iter().map(|found| found.title.clone()).collect();
        let top = frame.bottom() + PADDING;
        let inner = look.list_width - PADDING * 2.0;
        let row_frame = |row: usize| Frame::new(frame.x + PADDING, top + PADDING + row as f64 * ROW, inner, ROW);
        let hot = (0..titles.len()).find(|&row| spots.is_hot(row_frame(row)));
        (0..titles.len()).for_each(|row| spots.add(row_frame(row), choose(self.first + row)));
        let results = Results { titles, hot, width: look.list_width, ground: look.list };
        desk.put("search-results", results, Place::new(frame.x, top, [0.0, 0.0])).bottom()
    }
}

pub fn stand_at_viewpoint(index: usize) -> Stand {
    let place = &VIEWPOINTS[index];
    Stand { at: [place.x, place.y], yaw: place.heading.to_radians(), pitch: place.pitch.unwrap_or(USUAL_PITCH) }
}
