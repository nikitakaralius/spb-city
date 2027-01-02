use shared::js;

use crate::weapon::modules::{Rack, Side};
use crate::weapon::names::{OptionName, Slot};
use crate::weapon::projection::Size;

/// Плитка модуля на крестовине. Место её середины считается от середины экрана.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    pub slot: Slot,
    pub option: OptionName,
    pub x: f64,
    pub y: f64,
}

pub const TILE: Size = Size { width: 128.0, height: 76.0 };
const GAP: f64 = 8.0;
const ACROSS: f64 = 0.38;
const UP: f64 = 0.34;
const FARTHEST: [f64; 2] = [560.0, 300.0];
/// Когда сбоку два столбика, первый стоит ближе к краю экрана.
const WIDER: [f64; 2] = [0.42, 660.0];
/// Ближе к середине ничего не выбрано: можно отвести курсор и передумать.
const DEAD_ZONE: f64 = 60.0;

/// На маленьком экране плитки меньше.
pub fn scale_for(Size { width, height }: Size) -> f64 {
    js::min(js::min(1.0, width / 1000.0), height / 640.0)
}

/// Крестовина вокруг оружия: вверху и внизу модули в ряд, по бокам столбиком, ещё один ряд в нижнем левом углу.
pub fn lay_out(rack: &Rack, screen: Size) -> Vec<Tile> {
    let scale = scale_for(screen);
    let is_crowded = rack.values().filter(|row| row.side == Side::Left).count() > 1;
    let [share, farthest] = if is_crowded { WIDER } else { [ACROSS, FARTHEST[0]] };
    let across = js::min(screen.width * share, farthest);
    let up = js::min(screen.height * UP, FARTHEST[1]);
    let column = (TILE.width + GAP) * scale;
    let tiles = rack.iter().enumerate().flat_map(|(index, (&slot, row))| {
        let before = rack.values().take(index).filter(|other| other.side == row.side).count() as f64;
        let [arm_x, y] = match row.side {
            Side::Up => [0.0, -up],
            Side::Down => [0.0, up],
            Side::Left => [-across, 0.0],
            Side::Right => [across, 0.0],
            Side::Corner => [-across, up],
        };
        let x = arm_x - js::sign(arm_x) * before * column;
        let in_row = !matches!(row.side, Side::Left | Side::Right);
        let middle = if row.side == Side::Corner { 0.0 } else { (row.options.len() as f64 - 1.0) / 2.0 };
        let size = if in_row { TILE.width } else { TILE.height };
        row.options.iter().enumerate().map(move |(i, option)| {
            let step = (i as f64 - middle) * (size + GAP) * scale;
            let [right, down] = if in_row { [step, 0.0] } else { [0.0, step] };
            Tile { slot, option: option.name, x: x + right, y: y + down }
        })
    });
    tiles.collect()
}

/// Плитка, к которой ближе всего курсор.
pub fn nearest_tile(tiles: &[Tile], [x, y]: [f64; 2]) -> Option<&Tile> {
    if js::hypot(&[x, y]) < DEAD_ZONE {
        return None;
    }
    let away = |tile: &Tile| js::hypot(&[tile.x - x, tile.y - y]);
    tiles.iter().reduce(|best, tile| if away(tile) < away(best) { tile } else { best })
}
