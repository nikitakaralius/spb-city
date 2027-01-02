use super::waves::{CITY_HEIGHT, CITY_TOP, CITY_WIDTH};
use shared::city::CITY_MIN_X;
use shared::js;
use shared::math::length2;

const CELL: f64 = 50.0;

/// Клеток по ширине города: клетка 50 метров.
pub const SEA_MAP_WIDTH: usize = (CITY_WIDTH / CELL) as usize;
pub const SEA_MAP_HEIGHT: usize = (CITY_HEIGHT / CELL) as usize;

const CELLS: usize = SEA_MAP_WIDTH * SEA_MAP_HEIGHT;

/// Карта воды: где простор, а где узко, и куда течёт. Строки с севера на юг.
#[derive(Clone, Debug, PartialEq)]
pub struct SeaMap {
    /// открытость от 0 до 255, по байту на клетку
    openness: Vec<u8>,
    /// открытость, течение на восток и на север (127.5 это ноль), 255
    pixels: Vec<u8>,
}

/// Среднее по семи соседям вдоль строк или столбцов.
fn blur(input: &[f32], [step, line_step]: [usize; 2], [length, lines]: [usize; 2]) -> Vec<f32> {
    let mut output = vec![0.0; input.len()];
    for line in 0..lines {
        let at = |i: usize| line * line_step + i * step;
        let mut sum = 0.0;
        for i in 0..length + 3 {
            if i < length {
                sum += f64::from(input[at(i)]);
            }
            if i >= 7 {
                sum -= f64::from(input[at(i - 7)]);
            }
            if i >= 3 {
                output[at(i - 3)] = (sum / 7.0) as f32;
            }
        }
    }
    output
}

/// Течение вдоль рек: каждая линия тянет клетки вокруг себя.
fn flow_of(lines: &[impl AsRef<[f64]>]) -> [Vec<f32>; 2] {
    let (mut flow_x, mut flow_y) = (vec![0f32; CELLS], vec![0f32; CELLS]);
    for line in lines {
        let points = line.as_ref();
        for at in (0..points.len().saturating_sub(2)).step_by(2) {
            let (x, y) = (points[at], points[at + 1]);
            let (dx, dy) = (points[at + 2] - x, points[at + 3] - y);
            let length = length2(dx, dy);
            if length == 0.0 || length.is_nan() {
                continue;
            }
            let steps = (length / 60.0).ceil();
            for k in 0..steps as u32 {
                let t = (f64::from(k) + 0.5) / steps;
                let column = ((x + dx * t - CITY_MIN_X) / CELL).floor() as i64;
                let row = ((CITY_TOP - y - dy * t) / CELL).floor() as i64;
                for down in -7..8i64 {
                    for right in -7..8i64 {
                        let (Ok(column), Ok(row)) = (usize::try_from(column + right), usize::try_from(row + down)) else { continue };
                        if column >= SEA_MAP_WIDTH || row >= SEA_MAP_HEIGHT {
                            continue;
                        }
                        let squared = (right * right + down * down) as f64;
                        let weight = length / steps / (1.0 + squared * squared * 0.3);
                        let cell = row * SEA_MAP_WIDTH + column;
                        flow_x[cell] = (f64::from(flow_x[cell]) + dx / length * weight) as f32;
                        flow_y[cell] = (f64::from(flow_y[cell]) + dy / length * weight) as f32;
                    }
                }
            }
        }
    }
    [flow_x, flow_y]
}

impl SeaMap {
    /// `mask`: вода белая, точка на 25 метров, то есть вдвое подробнее карты. `flow_lines`: реки, x и y подряд.
    pub fn new(mask: &[u8], mask_width: usize, flow_lines: &[impl AsRef<[f64]>]) -> Self {
        let mut openness = vec![0f32; CELLS];
        for row in 0..SEA_MAP_HEIGHT {
            for column in 0..SEA_MAP_WIDTH {
                let source = row * 2 * mask_width + column * 2;
                let sum: u32 = [0, 1, mask_width, mask_width + 1].iter().map(|shift| u32::from(mask[source + shift])).sum();
                openness[row * SEA_MAP_WIDTH + column] = (f64::from(sum) / 1020.0) as f32;
            }
        }
        let openness = blur(&openness, [1, SEA_MAP_WIDTH], [SEA_MAP_WIDTH, SEA_MAP_HEIGHT]);
        let openness = blur(&openness, [SEA_MAP_WIDTH, 1], [SEA_MAP_HEIGHT, SEA_MAP_WIDTH]);
        let [flow_x, flow_y] = flow_of(flow_lines);
        let (mut bytes, mut pixels) = (Vec::with_capacity(CELLS), Vec::with_capacity(CELLS * 4));
        for cell in 0..CELLS {
            let open = js::clamp((f64::from(openness[cell]) - 0.13) / 0.5, 0.0, 1.0);
            let (x, y) = (f64::from(flow_x[cell]), f64::from(flow_y[cell]));
            let length = length2(x, y);
            let inverse = if length > 0.5 { 1.0 / length } else { 0.0 };
            let open = js::to_u8(open * 255.0);
            bytes.push(open);
            pixels.extend([open, js::to_u8(127.5 + x * inverse * 127.0), js::to_u8(127.5 + y * inverse * 127.0), 255]);
        }
        Self { openness: bytes, pixels }
    }

    /// Точки картинки для шейдеров, по четыре байта.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Простор от 0 в канале до 1 в заливе.
    pub(super) fn openness(&self, x: f64, y: f64) -> f64 {
        let u = js::min(SEA_MAP_WIDTH as f64 - 1.001, js::max(0.0, (x - CITY_MIN_X) / CELL - 0.5));
        let v = js::min(SEA_MAP_HEIGHT as f64 - 1.001, js::max(0.0, (CITY_TOP - y) / CELL - 0.5));
        let (column, row) = (u as usize, v as usize);
        let (right, down) = (u - column as f64, v - row as f64);
        let at = row * SEA_MAP_WIDTH + column;
        let byte = |shift: usize| f64::from(self.openness[at + shift]);
        ((byte(0) * (1.0 - right) + byte(1) * right) * (1.0 - down)
            + (byte(SEA_MAP_WIDTH) * (1.0 - right) + byte(SEA_MAP_WIDTH + 1) * right) * down)
            / 255.0
    }

    fn flow_in(&self, column: usize, row: usize) -> [f64; 2] {
        let at = (row * SEA_MAP_WIDTH + column) * 4;
        [1, 2].map(|part| f64::from(self.pixels[at + part]) / 127.5 - 1.0)
    }

    /// Течение в ближайшей клетке карты.
    pub(super) fn flow(&self, x: f64, y: f64) -> [f64; 2] {
        let column = js::clamp(((x - CITY_MIN_X) / CELL).floor(), 0.0, SEA_MAP_WIDTH as f64 - 1.0);
        let row = js::clamp(((CITY_TOP - y) / CELL).floor(), 0.0, SEA_MAP_HEIGHT as f64 - 1.0);
        self.flow_in(column as usize, row as usize)
    }

    /// Течение; None там, где вода стоит, и за краем карты.
    pub fn stream(&self, x: f64, y: f64) -> Option<[f64; 2]> {
        let (column, row) = (((x - CITY_MIN_X) / CELL).floor(), ((CITY_TOP - y) / CELL).floor());
        if !(0.0..SEA_MAP_WIDTH as f64).contains(&column) || !(0.0..SEA_MAP_HEIGHT as f64).contains(&row) {
            return None;
        }
        let flow = self.flow_in(column as usize, row as usize);
        (flow[0] * flow[0] + flow[1] * flow[1] >= 0.05).then_some(flow)
    }
}
