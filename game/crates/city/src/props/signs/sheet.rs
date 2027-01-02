use canvas::{Canvas, TextBaseline};
use shared::js::min;

use super::walls::LitWall;
use crate::tiles::TileMeshBuilder;
use crate::tiles::ground_mask::wipe;

pub const SIZE: u32 = 2048;
pub(super) const ROW: f64 = 40.0;
const SIGN: i16 = 24;

/// Первое свободное место в картинке: вывески стоят рядами.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct FreeSpot {
    x: f64,
    row: u32,
}

/// Место одной вывески в картинке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slot {
    pub left: f64,
    pub top: f64,
    pub width: f64,
}

impl FreeSpot {
    /// Занимает место шириной `width`, следующее начнётся через `advance`. Ничего, если картинка кончилась.
    fn claim(&mut self, width: f64, advance: f64) -> Option<Slot> {
        if self.x + width > f64::from(SIZE) {
            *self = Self { x: 0.0, row: self.row + 1 };
        }
        if f64::from(self.row + 1) * ROW > f64::from(SIZE) {
            return None;
        }
        let slot = Slot { left: self.x, top: f64::from(self.row) * ROW, width };
        self.x += advance;
        Some(slot)
    }
}

/// Картинка с вывесками плитки и доски, на которые она натянута.
pub(super) struct SignSheet<'a> {
    pub canvas: &'a mut Canvas,
    pub mesh: TileMeshBuilder,
    free: FreeSpot,
    origin: [f64; 2],
}

impl<'a> SignSheet<'a> {
    pub fn new(canvas: &'a mut Canvas, origin: [f64; 2]) -> Self {
        wipe(canvas);
        canvas.set_text_baseline(TextBaseline::Middle);
        Self { canvas, mesh: TileMeshBuilder::for_tile(), free: FreeSpot::default(), origin }
    }

    pub fn claim(&mut self, width: f64, advance: f64) -> Option<Slot> {
        self.free.claim(width, advance)
    }

    /// Доска вдоль стены. `out`: насколько она отстоит от стены.
    pub fn add_board(&mut self, wall: &LitWall, center: f64, [width, height]: [f64; 2], base: f64, out: f64, slot: Slot) {
        let (start, end) = (wall.outside(center - width / 2.0, out), wall.outside(center + width / 2.0, out));
        let (bottom, top) = (slot.top + ROW - 1.0, slot.top + 1.0);
        let corners = [
            (start, base, [slot.left, bottom]),
            (end, base, [slot.left + slot.width, bottom]),
            (end, base + height, [slot.left + slot.width, top]),
            (start, base + height, [slot.left, top]),
        ];
        self.add_picture(corners, wall.normal());
    }

    /// Четырёхугольник с куском картинки: место на карте, высота и точка картинки.
    pub fn add_picture(&mut self, corners: [([f64; 2], f64, [f64; 2]); 4], [nx, ny]: [f64; 2]) {
        let [a, b, c, d] = corners.map(|([x, y], height, [u, v])| {
            let at = [x - self.origin[0], height, -(y - self.origin[1])];
            self.mesh.add_vertex(at, SIGN, [nx, 0.0, -ny], [200.0; 3], [u / 2.0, v / 2.0])
        });
        self.mesh.add_quad(a, b, c, d);
    }

    /// Сколько строк картинки занято.
    pub fn used_height(&self) -> u32 {
        min(f64::from(SIZE), f64::from(self.free.row + 1) * ROW) as u32
    }

    /// Занятая часть картинки, по четыре бита на канал.
    pub fn pack(&self) -> Vec<u16> {
        let pixels = self.canvas.get_image_data(0, 0, SIZE, self.used_height()).data;
        let pack = |channels: &[u8; 4]| channels.iter().fold(0, |packed, channel| packed << 4 | u16::from(channel >> 4));
        pixels.as_chunks::<4>().0.iter().map(pack).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claim_ряд_полон_начинает_следующий() {
        // Arrange
        let mut free = FreeSpot { x: f64::from(SIZE) - 100.0, row: 2 };

        // Act
        let slot = free.claim(101.0, 103.0);

        // Assert
        assert_eq!(slot, Some(Slot { left: 0.0, top: 3.0 * ROW, width: 101.0 }));
        assert_eq!(free, FreeSpot { x: 103.0, row: 3 });
    }

    #[test]
    fn claim_картинка_полна_места_нет() {
        // Arrange
        let mut free = FreeSpot { x: f64::from(SIZE), row: SIZE / ROW as u32 - 1 };

        // Act
        let slot = free.claim(10.0, 12.0);

        // Assert
        assert_eq!(slot, None);
    }
}
