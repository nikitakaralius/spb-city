//! Бой: таблица сверху, сбор, стрелка в круг, подсказки, наблюдение и карточка итогов.

use std::sync::LazyLock;

use play::battle::loot::HealingView;
use play::battle::scooters::Offer;
use play::battle::story::{Action, Button as Choice, Card, Hint, Page, StatValue, Table, WatchPanel};
use play::weapon::icons::{MEDKIT, icon};

use crate::screen::controls::{Ground, Spots};
use crate::screen::desk::{Desk, progress};
use crate::screen::draw::{Brush, DARK, Frame, Icon, Ink, KeyLook, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};
use crate::screen::pages::Hit;

const GROUND: &str = "rgba(14,16,19,.72)";
const ARROW: &str = "M12 2l8 18-8-4.500L4 20z";
const BUTTON: Ink = Ink::new(15.0, 600, WHITE);
const KEY: KeyLook = KeyLook { ink: Ink::new(12.0, 600, WHITE), ground: "rgba(255,255,255,.18)", height: 22.0, padding: 6.0, radius: 6.0 };
const SCOOTER: &str = "#5fd9e6";
const GREEN: &str = "#3ddc84";

static CROSS: LazyLock<Icon> = LazyLock::new(|| Icon::parse(MEDKIT));

#[derive(Clone, Copy, PartialEq)]
struct Push {
    label: &'static str,
    key: &'static str,
    is_main: bool,
    is_hot: bool,
    /// Стрелка вместо слов: крупный знак, клавиша под стать.
    is_arrow: bool,
}

impl Push {
    const fn ink(&self) -> Ink {
        let size = if self.is_arrow { 24.0 } else { BUTTON.size };
        Ink { size, ..BUTTON }.colored(if self.is_main { DARK } else { WHITE })
    }

    const fn key_look(&self) -> KeyLook {
        KeyLook {
            ink: KEY.ink.colored(if self.is_main { DARK } else { WHITE }),
            ground: if self.is_main { "rgba(20,23,26,.16)" } else { KEY.ground },
            ..KEY
        }
    }
}

impl Face for Push {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let key = if self.key.is_empty() { 0.0 } else { ruler.key_width(self.key, &KEY) + if self.is_arrow { 6.0 } else { 10.0 } };
        let width = ruler.width_of(self.label, &self.ink()) + key;
        if self.is_arrow { [(width + 16.0).max(62.0), 48.0] } else { [width + 32.0, 44.0] }
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        let ground = match (self.is_main, self.is_hot) {
            (true, false) => YELLOW,
            (true, true) => "#ffd973",
            (false, false) => "rgba(255,255,255,.12)",
            (false, true) => "rgba(255,255,255,.22)",
        };
        brush.fill(Frame::new(0.0, 0.0, width, height), 11.0, ground);
        let (ink, look) = (self.ink(), self.key_look());
        let gap = if self.is_arrow { 6.0 } else { 10.0 };
        let key = if self.key.is_empty() { 0.0 } else { brush.key_width(self.key, &look) + gap };
        let text = brush.width_of(self.label, &ink);
        let mut x = (width - key - text) / 2.0;
        if self.is_arrow && self.label == "›" {
            x += brush.key(self.key, x, height / 2.0, &look) + gap;
            brush.text(self.label, x, height / 2.0, &ink);
        } else {
            x += brush.text(self.label, x, height / 2.0, &ink) + gap;
            if key > 0.0 {
                brush.key(self.key, x, height / 2.0, &look);
            }
        }
    }
}

/// Кнопки в ряд с серединой в точке. Возвращает их общую ширину.
struct Buttons<'a, 'b, 'c> {
    desk: &'a mut Desk<'b>,
    spots: &'c mut Spots<Hit>,
    count: usize,
}

const BUTTON_GAP: f64 = 8.0;

impl Buttons<'_, '_, '_> {
    fn width(desk: &mut Desk, list: &[Choice]) -> f64 {
        list.iter().map(|one| push_of(one).size(desk.ruler())[0] + BUTTON_GAP).sum::<f64>() - BUTTON_GAP
    }

    fn put(&mut self, push: Push, at: [f64; 2], action: Action, opacity: f64) -> Frame {
        let [width, height] = push.size(self.desk.ruler());
        let frame = Frame::new(at[0], at[1], width, height);
        let push = Push { is_hot: self.spots.is_hot(frame), ..push };
        self.desk.put_one("battle-button", self.count, push, Place::new(at[0], at[1], [0.0, 0.0]).faded(opacity));
        self.spots.add(frame, Hit::Fight(action));
        self.count += 1;
        frame
    }

    fn row(&mut self, list: &[Choice], [mut x, y]: [f64; 2], opacity: f64) {
        for one in list {
            x = self.put(push_of(one), [x, y], one.action, opacity).right() + BUTTON_GAP;
        }
    }
}

const fn push_of(button: &Choice) -> Push {
    let key = match button.key {
        Some(key) => key,
        None => "",
    };
    Push { label: button.label, key, is_main: button.is_main, is_hot: false, is_arrow: false }
}

#[derive(Clone, PartialEq, Eq)]
struct TableFace {
    table: Table,
    /// Подложка есть у самой таблицы; на сборе она общая с кнопками.
    has_ground: bool,
}

const HEADING: Ink = Ink::new(14.0, 600, "rgba(255,255,255,.8)");
const SMALL: Ink = Ink::new(13.0, 400, "rgba(255,255,255,.75)");

impl TableFace {
    const fn number(is_main: bool) -> Ink {
        Ink::new(if is_main { 32.0 } else { 24.0 }, 700, WHITE).centered()
    }

    fn widths(&self, ruler: &mut Brush) -> Vec<f64> {
        let cell = |cell: &play::battle::story::TableCell| {
            let text = ruler.width_of(&cell.value, &Self::number(cell.is_main)).max(ruler.width_of(cell.label, &SMALL));
            (text + 24.0).max(if cell.is_main { 148.0 } else { 92.0 })
        };
        self.table.cells.iter().map(cell).collect()
    }
}

impl Face for TableFace {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let cells: f64 = self.widths(ruler).iter().sum();
        let title = ruler.width_of(&self.table.title, &HEADING);
        [cells.max(title + 20.0) + 16.0, 20.0 + if title > 0.0 { 23.0 } else { 0.0 } + 51.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        if self.has_ground {
            brush.fill(Frame::new(0.0, 0.0, width, height), 14.0, GROUND);
        }
        brush.text(&self.table.title, width / 2.0, 18.0, &HEADING.centered());
        let widths = self.widths(brush);
        let mut x = (width - widths.iter().sum::<f64>()) / 2.0;
        for (index, (cell, own)) in self.table.cells.iter().zip(widths).enumerate() {
            if index > 0 {
                brush.fill(Frame::new(x, height - 61.0, 1.0, 51.0), 0.0, "rgba(255,255,255,.14)");
            }
            let ink = Self::number(cell.is_main);
            let middle = height - 10.0 - 16.0 - 3.0 - ink.size / 2.0;
            brush.text(&cell.value, x + own / 2.0, middle, &ink.colored(if cell.is_hot { YELLOW } else { WHITE }));
            brush.text(cell.label, x + own / 2.0, height - 18.0, &SMALL.centered());
            x += own;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Plank {
    size: [f64; 2],
    radius: f64,
    color: &'static str,
}

impl Face for Plank {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.size[0], self.size[1]), self.radius, self.color);
    }
}

#[derive(Clone, PartialEq)]
struct Words {
    text: String,
    ink: Ink,
}

impl Face for Words {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of(&self.text, &self.ink), self.ink.size * 1.3]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text(&self.text, 0.0, self.ink.size * 0.65, &self.ink);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Arrow;

impl Face for Arrow {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [26.0, 26.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.icon(&Icon::path(ARROW), [0.0, 0.0], 26.0, WHITE);
    }
}

#[derive(Clone, PartialEq, Eq)]
struct HintFace {
    hint: Hint,
    /// В самолёте клавиша крупная и жёлтая.
    is_plane: bool,
}

impl HintFace {
    const TITLE: Ink = Ink::new(17.0, 600, WHITE);
    const BIG: Ink = Ink::new(32.0, 700, WHITE);

    const fn key(&self) -> (KeyLook, Ink) {
        if self.is_plane {
            (
                KeyLook { ink: Ink::new(18.0, 600, DARK), ground: YELLOW, height: 36.0, padding: 14.0, radius: 9.0 },
                Ink { size: 24.0, ..Self::TITLE },
            )
        } else {
            (KEY, Self::TITLE)
        }
    }
}

impl Face for HintFace {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let (look, ink) = self.key();
        let mut sizes = vec![];
        if !self.hint.big.is_empty() {
            sizes.push([ruler.width_of(&self.hint.big, &Self::BIG), 32.0]);
        }
        if !self.hint.title.is_empty() {
            sizes.push([ruler.width_of(self.hint.title, &Self::TITLE), 20.0]);
        }
        if let Some(key) = self.hint.key {
            sizes.push([ruler.key_width(key.key, &look) + 8.0 + ruler.width_of(key.label, &ink), look.height]);
        }
        let width = sizes.iter().map(|size| size[0]).fold(0.0, f64::max);
        [width + 40.0, sizes.iter().map(|size| size[1] + 8.0).sum::<f64>() - 8.0 + 24.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 14.0, if self.hint.is_hot { "rgba(196,38,24,.88)" } else { GROUND });
        let mut y = 12.0;
        if !self.hint.big.is_empty() {
            brush.text(&self.hint.big, width / 2.0, y + 16.0, &Self::BIG.centered());
            y += 40.0;
        }
        if !self.hint.title.is_empty() {
            brush.text(self.hint.title, width / 2.0, y + 10.0, &Self::TITLE.centered());
            y += 28.0;
        }
        if let Some(key) = self.hint.key {
            let (look, ink) = self.key();
            let whole = brush.key_width(key.key, &look) + 8.0 + brush.width_of(key.label, &ink);
            let x = (width - whole) / 2.0;
            let pressed = brush.key(key.key, x, y + look.height / 2.0, &look);
            brush.text(key.label, x + pressed + 8.0, y + look.height / 2.0, &ink);
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Watched {
    title: &'static str,
    name: String,
    health: Option<u8>,
}

impl Face for Watched {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [180.0, if self.health.is_some() { 58.0 } else { 42.0 }]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text(self.title, 90.0, 7.0, &SMALL.centered());
        brush.text_in(&self.name, 90.0, 30.0, 180.0, &Ink::new(20.0, 700, WHITE).centered());
        if let Some(health) = self.health {
            brush.fill(Frame::new(16.0, 46.0, 148.0, 12.0), 0.0, "rgba(255,255,255,.22)");
            brush.fill(Frame::new(16.0, 46.0, 148.0 * f64::from(health) / 100.0, 12.0), 0.0, "#ff5a45");
        }
    }
}

/// Затемнение под карточкой; у победы середина светится.
#[derive(Clone, Copy, PartialEq)]
struct Veil {
    page: [f64; 2],
    is_victory: bool,
}

impl Face for Veil {
    const RATIO: Option<f64> = Some(0.125);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.page
    }

    fn paint(&self, brush: &mut Brush) {
        if !self.is_victory {
            brush.fill(Frame::new(0.0, 0.0, self.page[0], self.page[1]), 0.0, "rgba(11,12,14,.5)");
            return;
        }
        let mut image = brush.canvas.image_data();
        let half = [image.width, image.height].map(|side| f64::from(side) / 2.0);
        for (at, dot) in image.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (at % image.width as usize, at / image.width as usize);
            let distance = shared::js::hypot(&[(x as f64 + 0.5) / half[0] - 1.0, (y as f64 + 0.5) / half[1] - 1.0]) / 2f64.sqrt();
            let part = (distance / 0.7).min(1.0);
            let [from, to] = [[255.0, 206.0, 84.0, 0.22 * 255.0], [11.0, 12.0, 14.0, 0.3 * 255.0]];
            *dot = std::array::from_fn(|i| (from[i] + (to[i] - from[i]) * part).round() as u8);
        }
        brush.canvas.put_image_data(&image, 0, 0);
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Sheet {
    card: Card,
    is_victory: bool,
    /// Ширина ряда кнопок под словами.
    buttons: u32,
}

impl Sheet {
    const HEADING: Ink = Ink::new(17.0, 600, "rgba(255,255,255,.8)");
    const TEXT: Ink = Ink::new(17.0, 400, "rgba(255,255,255,.85)");
    const VALUE: Ink = Ink::new(22.0, 700, WHITE);
    const LABEL: Ink = Ink::new(14.0, 400, "rgba(255,255,255,.7)");

    const fn big(&self) -> Ink {
        if self.is_victory { Ink::new(72.0, 750, YELLOW) } else { Ink::new(52.0, 750, WHITE) }
    }

    fn lines(&self, ruler: &mut Brush) -> [Vec<String>; 2] {
        let big = self.big();
        let of = |ruler: &mut Brush, text: &str, room: f64, ink: &Ink| if text.is_empty() { vec![] } else { ruler.wrap(text, room, ink) };
        [of(ruler, &self.card.big, big.size * 12.0, &big), of(ruler, &self.card.text, 408.0, &Self::TEXT)]
    }

    fn value_width(ruler: &mut Brush, value: &StatValue) -> f64 {
        match value {
            StatValue::Text(text) => ruler.width_of(text, &Self::VALUE),
            StatValue::Rival(rival) => {
                let gun = rival.weapon.name().map_or(0.0, |name| gun_size(&Icon::parse(icon(name)))[0] + 10.0);
                ruler.width_of(&rival.name, &Self::VALUE) + gun
            }
        }
    }

    fn stat_widths(&self, ruler: &mut Brush) -> Vec<f64> {
        self.card.stats.iter().map(|stat| Self::value_width(ruler, &stat.value).max(ruler.width_of(stat.label, &Self::LABEL))).collect()
    }
}

/// Силуэт оружия высотой 22, но не шире 90.
fn gun_size(gun: &Icon) -> [f64; 2] {
    let ratio = gun.size[0] / gun.size[1];
    let height = 22.0_f64.min(90.0 / ratio);
    [height * ratio, height]
}

const STAT_GAP: f64 = 36.0;

impl Face for Sheet {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let [big, text] = self.lines(ruler);
        let ink = self.big();
        let widest = big.iter().map(|line| ruler.width_of(line, &ink)).fold(0.0, f64::max);
        let stats = self.stat_widths(ruler);
        let stats_width = stats.iter().sum::<f64>() + STAT_GAP * (stats.len() as f64 - 1.0).max(0.0);
        let wide = [376.0, widest, stats_width, f64::from(self.buttons)];
        let mut height = 56.0 + 44.0 + 16.0;
        height += if self.card.title.is_empty() { 0.0 } else { 29.0 };
        height += big.len() as f64 * ink.size * 1.08 + 8.0;
        height += if text.is_empty() { 0.0 } else { text.len() as f64 * 23.0 + 8.0 };
        height += if stats.is_empty() { 0.0 } else { 74.0 };
        [wide.into_iter().fold(0.0, f64::max).ceil() + 64.0, height]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        let whole = Frame::new(0.0, 0.0, width, height);
        brush.fill(whole, 20.0, "rgba(14,16,19,.88)");
        if self.is_victory {
            brush.border(whole.shrunk(1.0), 20.0, 2.0, YELLOW);
        }
        let middle = width / 2.0;
        let mut y = 28.0;
        if !self.card.title.is_empty() {
            brush.text(&self.card.title, middle, y + 10.0, &Self::HEADING.centered());
            y += 29.0;
        }
        let [big, text] = self.lines(brush);
        let ink = self.big();
        for line in &big {
            brush.text(line, middle, y + ink.size * 0.54, &ink.centered());
            y += ink.size * 1.08;
        }
        y += 8.0;
        for line in &text {
            brush.text(line, middle, y + 11.5, &Self::TEXT.centered());
            y += 23.0;
        }
        y += if text.is_empty() { 12.0 } else { 20.0 };
        let widths = self.stat_widths(brush);
        let mut x = (width - widths.iter().sum::<f64>() - STAT_GAP * (widths.len() as f64 - 1.0).max(0.0)) / 2.0;
        for (stat, own) in self.card.stats.iter().zip(widths) {
            brush.text(stat.label, x + own / 2.0, y + 8.0, &Self::LABEL.centered());
            let value = Self::value_width(brush, &stat.value);
            let (left, middle) = (x + (own - value) / 2.0, y + 36.0);
            match &stat.value {
                StatValue::Text(text) => {
                    brush.text(text, left, middle, &Self::VALUE);
                }
                StatValue::Rival(rival) => {
                    let written = brush.text(&rival.name, left, middle, &Self::VALUE);
                    if let Some(name) = rival.weapon.name() {
                        let gun = Icon::parse(icon(name));
                        let [_, tall] = gun_size(&gun);
                        brush.icon(&gun, [left + written + 10.0, middle - tall / 2.0], tall, WHITE);
                    }
                }
            }
            x += own + STAT_GAP;
        }
    }
}

/// Помнит, когда появилась карточка.
#[derive(Debug, Default)]
pub struct BattlePanel {
    card_since: Option<f64>,
}

impl BattlePanel {
    /// Таблица, сбор, стрелка, подсказка и наблюдение. `is_plane`: игрок ещё в самолёте, `is_air`: уже летит.
    pub fn show(&mut self, desk: &mut Desk, spots: &mut Spots<Hit>, page: &Page, [is_plane, is_air]: [bool; 2]) {
        let middle = desk.width() / 2.0;
        let mut y = 18.0;
        if let Some(gathering) = &page.gathering {
            let table = TableFace { table: page.table.clone().unwrap_or_default(), has_ground: false };
            let [table_width, table_height] = table.size(desk.ruler());
            let row = Buttons::width(desk, &gathering.buttons);
            let note = Words { text: gathering.note.clone(), ink: SMALL };
            let note_size = if gathering.note.is_empty() { [0.0, 0.0] } else { note.size(desk.ruler()) };
            let width = (row.max(note_size[0]) + 20.0).max(table_width);
            let height = table_height + 6.0 + 44.0 + if note_size[0] > 0.0 { 8.0 + note_size[1] } else { 0.0 } + 12.0;
            let plank = Plank { size: [width, height], radius: 16.0, color: GROUND };
            spots.add(desk.put("battle-gather", plank, Place::new(middle, y, [0.5, 0.0])), Hit::Nothing);
            desk.put("battle-table", table, Place::new(middle, y, [0.5, 0.0]));
            Buttons { desk, spots, count: 0 }.row(&gathering.buttons, [middle - row / 2.0, y + table_height + 6.0], 1.0);
            if note_size[0] > 0.0 {
                desk.put("battle-note", note, Place::new(middle, y + table_height + 58.0, [0.5, 0.0]));
            }
            y += height + 8.0;
        } else if let Some(table) = &page.table {
            let face = TableFace { table: table.clone(), has_ground: true };
            y = desk.put("battle-table", face, Place::new(middle, y, [0.5, 0.0])).bottom() + 8.0;
        }
        if let Some(way) = &page.way_back {
            let words = Words { text: format!("{} м", way.meters), ink: Ink::new(20.0, 600, WHITE) };
            let text = words.size(desk.ruler())[0];
            let width = 14.0 + 26.0 + 12.0 + text.max(64.0) + 18.0;
            let size = [width, 46.0];
            let at = Place::new(middle, y, [0.5, 0.0]);
            let frame = desk.put("battle-back", Plank { size, radius: 14.0, color: "#d8371f" }, at);
            // подложка дышит: темнеет и светлеет
            let breath = (1.0 - shared::js::cos(desk.now / 900.0 * std::f64::consts::PI)) / 2.0;
            desk.put("battle-back-dark", Plank { size, radius: 14.0, color: "#a82412" }, at.faded(breath));
            desk.put("battle-arrow", Arrow, Place::new(frame.x + 27.0, frame.center()[1], [0.5, 0.5]).turned(way.turn));
            desk.put("battle-meters", words, Place::new(frame.right() - 18.0, frame.center()[1], [1.0, 0.5]));
        }
        if let Some(hint) = &page.hint {
            let face = HintFace { hint: hint.clone(), is_plane };
            let place = match (is_plane, is_air) {
                (true, _) => Place::new(middle, desk.height() * 0.84, [0.5, 0.5]),
                (_, true) => Place::new(middle, desk.height() - 24.0, [0.5, 1.0]),
                _ => Place::new(middle, desk.height() * 0.66, [0.5, 0.5]),
            };
            desk.put("battle-hint", face, place);
        }
        if let Some(watch) = &page.watch {
            Self::show_watch(desk, spots, watch);
        }
    }

    fn show_watch(desk: &mut Desk, spots: &mut Spots<Hit>, watch: &WatchPanel) {
        let who = Watched { title: watch.title, name: watch.name.clone(), health: watch.health };
        let arrow = |label, key| Push { label, key, is_main: false, is_hot: false, is_arrow: true };
        let [previous, next] = [arrow("‹", "A"), arrow("›", "D")];
        let side = if watch.has_others { previous.size(desk.ruler())[0] + 10.0 } else { 0.0 };
        let row = Buttons::width(desk, &watch.buttons);
        let inner = side * 2.0 + 180.0;
        let size = [inner + 14.0 + row + 20.0, 78.0];
        let ground = Plank { size, radius: 16.0, color: GROUND };
        let frame = desk.put("battle-watch", ground, Place::new(desk.width() / 2.0, desk.height() - 24.0, [0.5, 1.0]));
        spots.add(frame, Hit::Nothing);
        let middle = frame.center()[1];
        desk.put("battle-who", who, Place::new(frame.x + 10.0 + side, middle, [0.0, 0.5]));
        let mut buttons = Buttons { desk, spots, count: 10 };
        if watch.has_others {
            buttons.put(previous, [frame.x + 10.0, middle - 24.0], Action::Previous, 1.0);
            buttons.put(next, [frame.x + 20.0 + side + 180.0, middle - 24.0], Action::Next, 1.0);
        }
        buttons.row(&watch.buttons, [frame.x + 10.0 + inner + 14.0, middle - 22.0], 1.0);
    }

    /// Карточка поверх всего, даже меню.
    pub fn show_card(&mut self, desk: &mut Desk, spots: &mut Spots<Hit>, page: &Page, is_victory: bool) {
        let Some(card) = &page.card else {
            self.card_since = None;
            return;
        };
        let opacity = progress(desk.now, *self.card_since.get_or_insert(desk.now), 350.0);
        let whole = [desk.width(), desk.height()];
        desk.put("card-veil", Veil { page: whole, is_victory }, Place::new(0.0, 0.0, [0.0, 0.0]).faded(opacity));
        spots.add(Frame::new(0.0, 0.0, whole[0], whole[1]), Hit::Nothing);
        let row = Buttons::width(desk, &card.buttons);
        let sheet = Sheet { card: card.clone(), is_victory, buttons: row.max(0.0).ceil() as u32 };
        let size = sheet.size(desk.ruler());
        let middle = Place::new(whole[0] / 2.0, whole[1] / 2.0, [0.5, 0.5]).faded(opacity);
        let color = if is_victory { "rgba(60,48,20,.35)" } else { "rgba(14,16,19,.01)" };
        desk.put("card-shade", Ground { size, radius: 20.0, color }, middle);
        let frame = desk.put("card", sheet, middle);
        let at = [frame.center()[0] - row / 2.0, frame.bottom() - 28.0 - 44.0];
        Buttons { desk, spots, count: 20 }.row(&card.buttons, at, opacity);
    }
}

#[derive(Clone, PartialEq)]
struct Cure {
    time: String,
    /// Сколько точек полосы закрашено.
    done: u32,
}

impl Face for Cure {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [230.0, 49.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let whole = Frame::new(0.0, 0.0, 230.0, 49.0);
        brush.clip(whole, 12.0);
        brush.fill(whole, 0.0, GROUND);
        let ink = Ink::new(16.0, 600, WHITE);
        brush.icon(&CROSS, [14.0, 12.0], 20.0, GREEN);
        brush.text("Лечение", 44.0, 22.0, &ink);
        brush.text(&self.time, 216.0, 22.0, &ink.colored("rgba(255,255,255,.75)").right());
        brush.fill(Frame::new(0.0, 44.0, f64::from(self.done), 5.0), 0.0, GREEN);
        brush.canvas.restore();
    }
}

pub fn show_healing(desk: &mut Desk, healing: &HealingView) {
    if let (Some((done, _)), Some(time)) = (healing.progress, healing.time_left()) {
        let cure = Cure { time, done: (done * 230.0).round() as u32 };
        desk.put("cure", cure, Place::new(desk.width() / 2.0, desk.height() * 0.78, [0.5, 0.5]));
    }
}

#[derive(Clone, PartialEq)]
struct Scooter {
    text: &'static str,
    charge: Option<String>,
    is_empty: bool,
}

impl Scooter {
    const INK: Ink = Ink::new(16.0, 600, WHITE);
    const KEY: KeyLook = KeyLook { ink: Ink::new(14.0, 700, DARK), ground: SCOOTER, height: 25.0, padding: 9.0, radius: 7.0 };
}

impl Face for Scooter {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let key = if self.is_empty { 0.0 } else { ruler.key_width("F", &Self::KEY) + 10.0 };
        let charge = self.charge.as_ref().map_or(0.0, |charge| ruler.width_of(charge, &Self::INK) + 10.0);
        [32.0 + key + ruler.width_of(self.text, &Self::INK) + charge, 44.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 12.0, GROUND);
        let mut x = 16.0;
        if !self.is_empty {
            x += brush.key("F", x, 22.0, &Self::KEY) + 10.0;
        }
        let ink = if self.is_empty { Self::INK.colored("#c9ccd1") } else { Self::INK };
        x += brush.text(self.text, x, 22.0, &ink) + 10.0;
        if let Some(charge) = &self.charge {
            brush.text(charge, x, 22.0, &Self::INK.colored(SCOOTER));
        }
    }
}

pub fn show_scooter(desk: &mut Desk, offer: &Offer) {
    let face = Scooter { text: offer.text(), charge: offer.percent(), is_empty: *offer == Offer::Empty };
    desk.put("scooter", face, Place::new(desk.width() / 2.0, desk.height() * 0.7, [0.5, 0.5]));
}
