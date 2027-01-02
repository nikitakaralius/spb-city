use shared::js;

use crate::weapon::projection::Size;

/// Что за плитка: вещь по счёту, «забрать всё» или выход.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellKind {
    Thing(usize),
    All,
    Close,
}

/// Плитка меню, в точках от его левого верхнего угла.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuCell {
    pub kind: CellKind,
    pub x: f64,
    pub y: f64,
    pub size: Size,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub size: Size,
    pub cells: Vec<MenuCell>,
}

const TILE: Size = Size { width: 128.0, height: 76.0 };
const GAP: f64 = 8.0;
const EDGE: f64 = 14.0;
const FOOT: f64 = 46.0;
const FEWEST: usize = 2;
/// Насколько мимо плитки можно промахнуться.
const SLACK: f64 = 14.0;
const ROOM: Size = Size { width: 0.94, height: 0.6 };

fn span_of(count: usize) -> f64 {
    count as f64 * TILE.width + (count as f64 - 1.0) * GAP
}

/// Меню рюкзака: сверху оружие широкими плитками, ниже мелочь, под ними «забрать всё» и выход. `is_narrow`: экран стоит боком к высоте.
pub fn lay_out_menu(guns: usize, small: usize, is_narrow: bool) -> Layout {
    let most = if is_narrow { 3 } else { 4 };
    let wide = if is_narrow { most } else { most / 2 };
    let columns = (guns * wide).max(small).min(most).max(FEWEST);
    let broad = wide.min(columns);
    let per_row = columns / broad;
    let step = TILE.height + GAP;
    let top = EDGE + guns.div_ceil(per_row) as f64 * step;
    let bottom = top + small.div_ceil(columns) as f64 * step;
    let width = span_of(columns) + EDGE * 2.0;
    let place = |index: usize, place: usize, in_row: usize, span: usize, from: f64| MenuCell {
        kind: CellKind::Thing(index),
        x: EDGE + (place % in_row) as f64 * (span_of(span) + GAP),
        y: from + (place / in_row) as f64 * step,
        size: Size { width: span_of(span), height: TILE.height },
    };
    let mut cells: Vec<MenuCell> = (0..guns).map(|i| place(i, i, per_row, broad, EDGE)).collect();
    cells.extend((0..small).map(|i| place(guns + i, i, columns, 1, top)));
    let all = Size { width: width - EDGE * 2.0 - FOOT - GAP, height: FOOT };
    cells.push(MenuCell { kind: CellKind::All, x: EDGE, y: bottom, size: all });
    cells.push(MenuCell { kind: CellKind::Close, x: width - EDGE - FOOT, y: bottom, size: Size { width: FOOT, height: FOOT } });
    Layout { size: Size { width, height: bottom + FOOT + EDGE }, cells }
}

/// Во сколько раз уменьшить меню, чтобы оно влезло на экран.
pub fn menu_scale(menu: Size, screen: Size) -> f64 {
    js::min(js::min(1.0, (screen.width * ROOM.width) / menu.width), (screen.height * ROOM.height) / menu.height)
}

/// Плитка под курсором, почти попал тоже считается.
pub fn cell_at(layout: &Layout, [x, y]: [f64; 2]) -> Option<&MenuCell> {
    let beyond = |from: f64, size: f64, at: f64| js::max(js::max(from - at, 0.0), at - from - size);
    let miss = |cell: &MenuCell| js::hypot(&[beyond(cell.x, cell.size.width, x), beyond(cell.y, cell.size.height, y)]);
    layout.cells.iter().reduce(|near, cell| if miss(cell) < miss(near) { cell } else { near }).filter(|cell| miss(cell) <= SLACK)
}
