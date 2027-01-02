use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, KeyLook, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};

const GROUND: &str = "rgba(14,16,19,.72)";
const TEXT: Ink = Ink::new(16.0, 600, WHITE);
const KEY: KeyLook =
    KeyLook { ink: Ink::new(14.0, 700, super::super::draw::DARK), ground: YELLOW, height: 25.0, padding: 9.0, radius: 7.0 };

/// Предложение под прицелом: клавиша и что она сделает. Без клавиши это новость.
#[derive(Clone, Debug, PartialEq)]
pub struct Prompt {
    pub key: Option<&'static str>,
    pub text: String,
    /// Цвет клавиши.
    pub color: &'static str,
    /// Цвет плашки.
    pub ground: &'static str,
}

impl Prompt {
    pub fn action(key: &'static str, text: impl Into<String>) -> Self {
        Self { key: Some(key), text: text.into(), color: YELLOW, ground: GROUND }
    }

    pub fn news(text: impl Into<String>) -> Self {
        Self { key: None, text: text.into(), color: YELLOW, ground: GROUND }
    }

    pub fn colored(self, color: &'static str) -> Self {
        Self { color, ..self }
    }

    pub fn over(self, ground: &'static str) -> Self {
        Self { ground, ..self }
    }

    /// Ставит серединой в долю `down` высоты страницы.
    pub fn put(self, desk: &mut Desk, name: &'static str, down: f64) -> Frame {
        let place = Place::new(desk.width() / 2.0, desk.height() * down, [0.5, 0.5]);
        desk.put(name, self, place)
    }

    fn key_room(&self, brush: &mut Brush) -> f64 {
        self.key.map_or(0.0, |key| brush.key_width(key, &KEY) + 10.0)
    }
}

impl Face for Prompt {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [self.key_room(ruler) + ruler.width_of(&self.text, &TEXT) + 32.0, 44.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 12.0, self.ground);
        if let Some(key) = self.key {
            brush.key(key, 16.0, height / 2.0, &KEY.on(self.color));
        }
        let x = 16.0 + self.key_room(brush);
        brush.text(&self.text, x, height / 2.0, &TEXT);
    }
}
