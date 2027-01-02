//! Кнопки, ползунки и строка ввода: из них собраны меню и карта.

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, DARK, Frame, Icon, Ink, Shadow, WHITE};
use crate::screen::layer::{Face, Place};

const PALE: &str = "#dfe3e7";
const HOVER: &str = "rgba(255,255,255,.1)";

/// Места, на которые можно нажать в этом кадре, и что тогда случится.
#[derive(Debug)]
pub struct Spots<T> {
    spots: Vec<(Frame, T)>,
    /// Указатель; `None`: мышью водят не по экрану.
    pub pointer: Option<[f64; 2]>,
}

impl<T> Default for Spots<T> {
    fn default() -> Self {
        Self { spots: Vec::new(), pointer: None }
    }
}

impl<T: Clone> Spots<T> {
    pub fn clear(&mut self) {
        self.spots.clear();
    }

    pub fn is_hot(&self, frame: Frame) -> bool {
        self.pointer.is_some_and(|at| frame.has(at))
    }

    pub fn add(&mut self, frame: Frame, action: T) {
        self.spots.push((frame, action));
    }

    /// Что под точкой: последнее положенное сверху.
    pub fn find(&self, at: [f64; 2]) -> Option<(Frame, T)> {
        self.spots.iter().rev().find(|(frame, _)| frame.has(at)).cloned()
    }
}

/// Ровная подложка.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub size: [f64; 2],
    pub radius: f64,
    pub color: &'static str,
}

impl Face for Ground {
    const SHADOW: Option<Shadow> = Some(Shadow::PANEL);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.size[0], self.size[1]), self.radius, self.color);
    }
}

/// Линейка между рядами.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule(pub f64);

impl Face for Rule {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.0, 1.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, self.0, 1.0), 0.0, "rgba(255,255,255,.09)");
    }
}

/// Плитка меню: значок, подпись в одну-две строки и клавиша в углу.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub size: [f64; 2],
    pub icon: Icon,
    pub icon_height: f64,
    pub title: String,
    pub text: f64,
    pub key: &'static str,
    pub is_on: bool,
    pub is_hot: bool,
}

impl Face for Tile {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size;
        let color = if self.is_on {
            DARK
        } else if self.is_hot {
            WHITE
        } else {
            PALE
        };
        if self.is_on || self.is_hot {
            brush.fill(Frame::new(0.0, 0.0, width, height), 12.0, if self.is_on { WHITE } else { HOVER });
        }
        let top = if self.icon_height > 24.0 { 15.0 } else { 11.0 };
        let icon = self.icon_height * self.icon.size[0] / self.icon.size[1];
        brush.icon(&self.icon, [(width - icon) / 2.0, top], self.icon_height, color);
        let ink = Ink::new(self.text, 500, color).centered();
        let line = self.text * 1.2;
        for (row, text) in brush.wrap(&self.title, width - 6.0, &ink).iter().enumerate() {
            brush.text(text, width / 2.0, top + self.icon_height + 6.0 + line * (row as f64 + 0.5), &ink);
        }
        if !self.key.is_empty() {
            brush.canvas.set_global_alpha(0.45);
            brush.text(self.key, width - 7.0, 12.0, &Ink::new(10.0, 600, color).right());
            brush.canvas.set_global_alpha(1.0);
        }
    }
}

/// Кнопка со словами, значком или тем и другим.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub size: [f64; 2],
    pub radius: f64,
    pub icon: Option<Icon>,
    pub text: String,
    pub ink: Ink,
    /// Клавиша слева от слов.
    pub key: &'static str,
    /// Огонёк справа: настройка заметно грузит видеокарту.
    pub is_heavy: bool,
    /// Высота значка.
    pub icon_size: f64,
    pub ground: Option<&'static str>,
}

impl Button {
    pub fn plain(size: [f64; 2], text: impl Into<String>, ink: Ink) -> Self {
        Self { size, radius: 8.0, icon: None, text: text.into(), ink, key: "", is_heavy: false, icon_size: 21.0, ground: None }
    }
}

impl Face for Button {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size;
        if let Some(ground) = self.ground {
            brush.fill(Frame::new(0.0, 0.0, width, height), self.radius, ground);
        }
        let icon = self.icon.as_ref().map_or(0.0, |_| self.icon_size);
        let key = if self.key.is_empty() { 0.0 } else { brush.width_of(self.key, &self.ink) + 7.0 };
        let text = brush.width_of(&self.text, &self.ink);
        let heavy = if self.is_heavy { 11.0 } else { 0.0 };
        let mut x = (width - icon - key - text - heavy) / 2.0;
        if let Some(own) = &self.icon {
            brush.icon(own, [x, (height - self.icon_size) / 2.0], self.icon_size, self.ink.color);
            x += icon;
        }
        x += brush.text(&self.text, x, height / 2.0, &self.ink);
        if key > 0.0 {
            brush.canvas.set_global_alpha(0.55);
            brush.text(self.key, x + 7.0, height / 2.0, &self.ink);
            brush.canvas.set_global_alpha(1.0);
        }
        if self.is_heavy {
            brush.disc([x + 8.0, height / 2.0], 3.0, "#ff8a4c");
        }
    }
}

/// Ползунок: доля от 0 до 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slider {
    pub width: f64,
    pub part: f64,
    /// Толщина кружка, за который тянут.
    pub knob: f64,
}

impl Slider {
    pub const KNOB: f64 = 16.0;

    /// Какую долю показывает место указателя.
    pub fn part_at(frame: Frame, x: f64) -> f64 {
        ((x - frame.x - Self::KNOB / 2.0) / (frame.width - Self::KNOB)).clamp(0.0, 1.0)
    }
}

impl Face for Slider {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.width, 26.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 11.0, self.width, 4.0), 2.0, "rgba(255,255,255,.24)");
        brush.fill(Frame::new(0.0, 11.0, self.width * self.part, 4.0), 2.0, WHITE);
        let knob = self.knob / 2.0 + (self.width - self.knob) * self.part;
        brush.disc([knob, 13.0], self.knob / 2.0, WHITE);
    }
}

/// Строка ввода.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub size: [f64; 2],
    pub text: String,
    pub placeholder: &'static str,
    /// Виден ли сейчас курсор.
    pub has_caret: bool,
    pub ground: &'static str,
    pub text_size: f64,
}

impl Face for Field {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size;
        let ink = Ink::new(self.text_size, 500, WHITE);
        let frame = Frame::new(0.0, 0.0, width, height);
        brush.fill(frame, 12.0, self.ground);
        let room = width - 28.0;
        brush.clip(Frame::new(14.0, 0.0, room + 2.0, height), 0.0);
        let written = brush.width_of(&self.text, &ink);
        // длинный текст сдвигается, чтобы был виден его конец
        let x = 14.0 - (written - room + 2.0).max(0.0);
        if self.text.is_empty() {
            brush.canvas.set_global_alpha(0.6);
            brush.text(self.placeholder, 14.0, height / 2.0, &ink);
            brush.canvas.set_global_alpha(1.0);
        }
        brush.text(&self.text, x, height / 2.0, &ink);
        if self.has_caret {
            brush.fill(Frame::new(x + written + 1.0, height / 2.0 - self.text_size * 0.6, 1.5, self.text_size * 1.2), 0.0, WHITE);
        }
        brush.canvas.restore();
    }
}

/// Что набрано в строке и стоит ли в ней курсор.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typing {
    pub text: String,
    pub is_focused: bool,
    /// Самая длинная строка в знаках, 0: любая.
    pub longest: usize,
}

impl Typing {
    pub fn add(&mut self, text: &str) {
        self.text.extend(text.chars().filter(|letter| !letter.is_control()));
        if self.longest > 0 {
            self.text = self.text.chars().take(self.longest).collect();
        }
    }

    /// Стирает последний знак, `is_word`: последнее слово.
    pub fn erase(&mut self, is_word: bool) {
        if is_word {
            let kept = self.text.trim_end().rfind(' ').map_or(0, |at| at + 1);
            self.text.truncate(kept);
        } else {
            self.text.pop();
        }
    }

    /// Мигает раз в секунду.
    pub fn has_caret(&self, now: f64) -> bool {
        self.is_focused && now % 1060.0 < 530.0
    }
}

/// Кладёт панель левым верхним углом в точку и, если на неё можно нажать, запоминает это.
pub fn put_button<T: Clone>(
    desk: &mut Desk,
    spots: &mut Spots<T>,
    (name, index): (&'static str, usize),
    frame: Frame,
    action: Option<T>,
    face: impl FnOnce(bool) -> Button,
) {
    let is_hot = action.is_some() && spots.is_hot(frame);
    desk.put_one(name, index, face(is_hot), Place::new(frame.x, frame.y, [0.0, 0.0]));
    if let Some(action) = action {
        spots.add(frame, action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_erase_word_keeps_previous_ones() {
        // Arrange
        let mut typing = Typing { longest: 12, ..Typing::default() };

        // Act
        typing.add("Невский 28\n и ещё");
        typing.erase(false);
        typing.erase(true);

        // Assert
        assert_eq!(typing.text, "Невский ");
    }

    #[test]
    fn find_overlapping_spots_takes_the_upper_one() {
        // Arrange
        let mut spots = Spots::default();
        spots.add(Frame::new(0.0, 0.0, 100.0, 100.0), 1);
        spots.add(Frame::new(10.0, 10.0, 10.0, 10.0), 2);

        // Act
        let found = [[15.0, 15.0], [50.0, 50.0], [200.0, 0.0]].map(|at| spots.find(at).map(|(_, action)| action));

        // Assert
        assert_eq!(found, [Some(2), Some(1), None]);
    }
}
