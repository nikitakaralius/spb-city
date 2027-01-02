use gpu::scene::Store;

use super::draw::{Brush, Frame};
use super::layer::{Face, Layer, Place};

/// Стол, на который раскладывают панели одного кадра.
pub struct Desk<'a> {
    pub layer: &'a mut Layer,
    pub store: &'a mut Store,
    /// Миллисекунды.
    pub now: f64,
}

impl Desk<'_> {
    pub const fn width(&self) -> f64 {
        self.layer.size()[0]
    }

    pub const fn height(&self) -> f64 {
        self.layer.size()[1]
    }

    pub fn center(&self) -> [f64; 2] {
        self.layer.size().map(|side| side / 2.0)
    }

    pub fn put(&mut self, name: &'static str, face: impl Face, place: Place) -> Frame {
        self.layer.put(self.store, (name, 0), face, place)
    }

    /// Одна из нескольких одинаковых панелей.
    pub fn put_one(&mut self, name: &'static str, index: usize, face: impl Face, place: Place) -> Frame {
        self.layer.put(self.store, (name, index), face, place)
    }

    pub const fn ruler(&mut self) -> &mut Brush {
        self.layer.ruler()
    }
}

/// Доля пути от `since` длиной `length` миллисекунд, от 0 до 1.
pub fn progress(now: f64, since: f64, length: f64) -> f64 {
    ((now - since) / length).clamp(0.0, 1.0)
}

/// Значение между ключевыми кадрами: пары «доля, значение» по порядку.
pub fn keyframes(part: f64, frames: &[(f64, f64)]) -> f64 {
    let after = frames.iter().position(|&(at, _)| at >= part).unwrap_or(frames.len() - 1);
    let before = after.saturating_sub(1);
    let ((from, low), (to, high)) = (frames[before], frames[after]);
    if to > from { low + (high - low) * ((part - from) / (to - from)).clamp(0.0, 1.0) } else { high }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyframes_between_two_mixes_them() {
        // Arrange
        let frames = [(0.0, 0.0), (0.5, 10.0), (1.0, 4.0)];

        // Act
        let values = [0.0, 0.25, 0.5, 0.75, 2.0].map(|part| keyframes(part, &frames));

        // Assert
        assert_eq!(values, [0.0, 5.0, 10.0, 7.0, 4.0]);
    }
}
