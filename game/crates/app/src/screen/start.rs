//! Стартовый экран: имя города, ник, вход в игру и загрузка.

use play::net::nickname::PLACEHOLDER;

use super::command::Command;
use super::controls::{Spots, Typing};
use super::desk::Desk;
use super::draw::{Brush, DARK, Frame, Ink, Shadow, WHITE, YELLOW};
use super::layer::{Face, Place};
use super::pages::Hit;

const DIM: &str = "rgba(18,21,25,.72)";

/// Что сейчас на стартовом экране.
#[derive(Clone, Debug, PartialEq)]
pub struct StartView {
    pub is_battle: bool,
    /// Доля загруженного и слово о ней; `None`: можно играть.
    pub loading: Option<(f64, String)>,
    /// Сети нет: боя не будет.
    pub is_alone: bool,
    /// Надпись кнопки, которая возвращает на место прошлой прогулки.
    pub way_back: Option<String>,
}

/// Темнота снизу: на ней читаются слова.
#[derive(Clone, Copy, PartialEq)]
struct Dusk([f64; 2]);

impl Face for Dusk {
    const RATIO: Option<f64> = Some(0.25);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.0
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.0;
        let mut shade = brush.canvas.create_linear_gradient(0.0, height, 0.0, height * 0.4);
        shade.add_color_stop(0.0, "rgba(14,17,21,.72)");
        shade.add_color_stop(1.0, "rgba(14,17,21,0)");
        brush.canvas.set_fill_style(&shade);
        brush.canvas.fill_rect(0.0, 0.0, width, height);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Title {
    text: &'static str,
    size: f64,
}

impl Title {
    const fn ink(&self) -> Ink {
        Ink::new(self.size, 750, WHITE).spaced(-0.045)
    }
}

impl Face for Title {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 4.0, blur: 40.0, strength: 0.35 });

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of(self.text, &self.ink()), self.size * 1.3]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text(self.text, 0.0, self.size * 0.65, &self.ink());
    }
}

/// Слова по середине, в несколько почти равных строк, если не влезли.
#[derive(Clone, PartialEq)]
struct Words {
    text: String,
    ink: Ink,
    room: f64,
}

impl Face for Words {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [self.room, ruler.wrap(&self.text, self.room, &self.ink).len() as f64 * self.ink.size * 1.35]
    }

    fn paint(&self, brush: &mut Brush) {
        for (row, line) in brush.balance(&self.text, self.room, &self.ink).iter().enumerate() {
            brush.text(line, self.room / 2.0, (row as f64 + 0.5) * self.ink.size * 1.35, &self.ink.centered());
        }
    }
}

/// Кнопка входа со строкой помельче.
#[derive(Clone, PartialEq)]
struct Entry {
    title: String,
    details: &'static str,
    is_main: bool,
    is_hot: bool,
}

/// Улица в надписи бывает и длиннее: хвост прячется.
const LONGEST_ENTRY: f64 = 560.0;
const ENTRY: Ink = Ink::new(18.0, 650, WHITE);
const DETAILS: Ink = Ink::new(13.0, 500, "rgba(255,255,255,.85)");

impl Face for Entry {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let text = ruler.width_of(&self.title, &ENTRY).max(ruler.width_of(self.details, &DETAILS));
        [(text + if self.is_main { 68.0 } else { 52.0 }).min(LONGEST_ENTRY), 54.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        let ground = match (self.is_main, self.is_hot) {
            (true, false) => YELLOW,
            (true, true) => "#ffd973",
            (false, false) => DIM,
            (false, true) => "rgba(18,21,25,.9)",
        };
        brush.fill(Frame::new(0.0, 0.0, width, height), 14.0, ground);
        let ink = ENTRY.colored(if self.is_main { DARK } else { WHITE }).centered();
        if self.details.is_empty() {
            brush.text_in(&self.title, width / 2.0, height / 2.0, width - 52.0, &ink);
        } else {
            brush.text(&self.title, width / 2.0, 18.0, &ink);
            brush.text(self.details, width / 2.0, 38.0, &DETAILS.centered());
        }
    }
}

#[derive(Clone, PartialEq)]
struct Nickname {
    text: String,
    is_focused: bool,
    has_caret: bool,
    width: f64,
}

impl Face for Nickname {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.width, 46.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let frame = Frame::new(0.0, 0.0, self.width, 46.0);
        brush.fill(frame, 12.0, "rgba(14,17,21,.55)");
        let (edge, color) = if self.is_focused { (2.0, YELLOW) } else { (1.0, "rgba(255,255,255,.22)") };
        brush.border(frame.shrunk(edge / 2.0), 12.0, edge, color);
        let ink = Ink::new(16.0, 600, WHITE).centered();
        if self.text.is_empty() && !self.is_focused {
            brush.text(PLACEHOLDER, self.width / 2.0, 23.0, &ink.colored("rgba(255,255,255,.65)"));
            return;
        }
        let written = brush.text_in(&self.text, self.width / 2.0, 23.0, self.width - 32.0, &ink);
        if self.has_caret {
            brush.fill(Frame::new((self.width + written) / 2.0 + 1.0, 13.0, 1.5, 20.0), 0.0, WHITE);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Progress {
    width: f64,
    part: f64,
    /// Место блика, он идёт сам: видно, что не зависло.
    glint: f64,
}

impl Face for Progress {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.width, 4.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let frame = Frame::new(0.0, 0.0, self.width, 4.0);
        brush.clip(frame, 2.0);
        brush.fill(frame, 0.0, "rgba(255,255,255,.25)");
        brush.fill(Frame { width: self.width * self.part, ..frame }, 0.0, YELLOW);
        let long = self.width * 0.4;
        let from = long * (self.glint * 3.5 - 1.0);
        let mut shade = brush.canvas.create_linear_gradient(from, 0.0, from + long, 0.0);
        shade.add_color_stop(0.0, "rgba(255,255,255,0)");
        shade.add_color_stop(0.5, "rgba(255,255,255,.75)");
        shade.add_color_stop(1.0, "rgba(255,255,255,0)");
        brush.canvas.set_fill_style(&shade);
        brush.canvas.fill_rect(from, 0.0, long, 4.0);
        brush.canvas.restore();
    }
}

const GAP: f64 = 12.0;

/// Ряд кнопок с их ширинами и ширина всего ряда.
type EntryRow = (f64, Vec<(Entry, Hit, f64)>);

/// Кнопки рядами по середине: что не влезло, уходит в ряд ниже. Отвечает, где верх.
fn put_entries(desk: &mut Desk, spots: &mut Spots<Hit>, bottom: f64, entries: Vec<(Entry, Hit)>) -> f64 {
    let room = desk.width() - 40.0;
    let mut rows: Vec<EntryRow> = vec![];
    for (entry, hit) in entries {
        let width = entry.size(desk.ruler())[0];
        match rows.last_mut().filter(|(taken, _)| taken + GAP + width <= room) {
            Some((taken, row)) => {
                *taken += GAP + width;
                row.push((entry, hit, width));
            }
            None => rows.push((width, vec![(entry, hit, width)])),
        }
    }
    let (mut y, mut index) = (bottom, 0);
    for (taken, row) in rows.into_iter().rev() {
        y -= 54.0;
        let mut x = (desk.width() - taken) / 2.0;
        for (entry, hit, width) in row {
            let frame = Frame::new(x, y, width, 54.0);
            desk.put_one("start-entry", index, Entry { is_hot: spots.is_hot(frame), ..entry }, Place::new(x, y, [0.0, 0.0]));
            spots.add(frame, hit);
            (x, index) = (x + width + GAP, index + 1);
        }
        y -= GAP;
    }
    y + GAP
}

/// Раскладывает экран снизу вверх.
pub fn show(desk: &mut Desk, spots: &mut Spots<Hit>, nickname: &Typing, view: &StartView) {
    let page = [desk.width(), desk.height()];
    desk.put("start-dusk", Dusk(page), Place::new(0.0, 0.0, [0.0, 0.0]));
    let middle = page[0] / 2.0;
    let mut bottom = page[1] * 0.91;
    if let Some((part, words)) = &view.loading {
        let text = Words { text: words.clone(), ink: Ink::new(14.0, 500, WHITE), room: 400.0 };
        bottom = desk.put("start-words", text, Place::new(middle, bottom, [0.5, 1.0])).y - 10.0;
        let glint = (desk.now / 1300.0).fract();
        let progress = Progress { width: 320.0, part: *part, glint };
        bottom = desk.put("start-progress", progress, Place::new(middle, bottom, [0.5, 1.0])).y;
    } else {
        let entry = |title: &str, details, is_main| Entry { title: title.to_owned(), details, is_main, is_hot: false };
        let cross = Hit::Do(Command::Battle(!view.is_battle));
        let mut entries = match (view.is_battle, view.is_alone) {
            (true, true) => vec![(entry("Гулять по городу", "", true), cross)],
            (true, false) => vec![(entry("В бой", "", true), Hit::Play), (entry("Гулять по городу", "", false), cross)],
            (false, _) => {
                vec![(entry("Играть", "", true), Hit::Play), (entry("Батл-рояль", "самолёт, 20 бойцов, одна жизнь", false), cross)]
            }
        };
        entries.extend(view.way_back.iter().map(|title| (entry(title, "", false), Hit::Return)));
        bottom = put_entries(desk, spots, bottom, entries) - 14.0;
        if !view.is_alone {
            let field = Nickname {
                text: nickname.text.clone(),
                is_focused: nickname.is_focused,
                has_caret: nickname.has_caret(desk.now),
                width: 260.0,
            };
            let frame = desk.put("start-nickname", field, Place::new(middle, bottom, [0.5, 1.0]));
            spots.add(frame, Hit::Nickname);
            bottom = frame.y;
        }
    }
    let (title, about) = match (view.is_battle, view.is_alone) {
        (false, _) => ("Петербург", "Весь город 1:1 прямо в браузере"),
        (true, false) => ("Батл-рояль", "Прыгай из самолёта над Петербургом, ищи оружие и останься последним"),
        (true, true) => ("Батл-рояль", "Бой идёт по сети, а сейчас она выключена. По городу можно гулять и без неё"),
    };
    let about = if cfg!(target_arch = "wasm32") { about } else { about.trim_end_matches(" прямо в браузере") };
    let words = Words { text: about.to_owned(), ink: Ink::new(18.0, 500, WHITE), room: 612.0_f64.min(page[0] - 40.0) };
    bottom = desk.put("start-about", words, Place::new(middle, bottom - 24.0, [0.5, 1.0])).y;
    let size = (page[0] * 0.11).clamp(54.0, 150.0);
    desk.put("start-title", Title { text: title, size }, Place::new(middle, bottom - 6.0, [0.5, 1.0]));
}
