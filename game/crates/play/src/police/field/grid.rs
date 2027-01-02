const REACH: f64 = 62.0;

pub const CELL: f64 = 1.5;
/// Клеток от середины до края.
pub const SIDE: i32 = (REACH / CELL).ceil() as i32;
pub const WIDTH: i32 = SIDE * 2 + 1;
/// Сначала четыре прямых шага, потом четыре по диагонали.
pub const STEPS: [[i32; 2]; 8] = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];

/// Номер клетки, если она внутри сетки.
pub fn cell_in(column: i32, row: i32) -> Option<usize> {
    let is_inside = (0..WIDTH).contains(&column) && (0..WIDTH).contains(&row);
    is_inside.then(|| (row * WIDTH + column) as usize)
}

pub fn column_and_row(cell: usize) -> (i32, i32) {
    (cell as i32 % WIDTH, cell as i32 / WIDTH)
}
