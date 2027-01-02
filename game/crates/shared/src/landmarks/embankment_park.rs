//! Набережная парка 300-летия: площадки и цепи вдоль воды.

use crate::js;

const WEST_LINE: [[f64; 2]; 11] = [
    [-6679.0, 4822.0],
    [-6667.0, 4812.0],
    [-6638.0, 4794.0],
    [-6612.0, 4779.0],
    [-6598.0, 4771.0],
    [-6560.0, 4748.0],
    [-6536.0, 4736.0],
    [-6509.0, 4728.0],
    [-6489.0, 4725.0],
    [-6460.0, 4724.0],
    [-6437.0, 4724.0],
];

const EAST_LINE: [[f64; 2]; 13] = [
    [-6399.0, 4714.0],
    [-6380.0, 4704.0],
    [-6349.0, 4685.0],
    [-6316.0, 4660.0],
    [-6304.0, 4649.0],
    [-6264.0, 4610.0],
    [-6232.0, 4579.0],
    [-6209.0, 4564.0],
    [-6186.0, 4552.0],
    [-6148.0, 4539.5],
    [-6120.0, 4537.5],
    [-6092.0, 4541.0],
    [-6066.0, 4548.0],
];

/// Вертолётные площадки у Петропавловской крепости.
const HELIPADS: [[[f64; 2]; 4]; 2] = [
    [[-106.8, 1385.3], [-116.4, 1375.6], [-122.8, 1382.0], [-112.2, 1392.6]],
    [[-165.8, 1351.5], [-155.3, 1362.4], [-149.0, 1356.3], [-159.5, 1345.4]],
];

fn offset_line(line: &[[f64; 2]], offset: f64) -> Vec<[f64; 2]> {
    let shift = |(i, &[x, y]): (usize, &[f64; 2])| {
        let previous = line[i.saturating_sub(1)];
        let next = line.get(i + 1).copied().unwrap_or([x, y]);
        let (dx, dy) = (next[0] - previous[0], next[1] - previous[1]);
        let length = js::hypot(&[dx, dy]);
        [x + (dy / length) * offset, y - (dx / length) * offset]
    };
    line.iter().enumerate().map(shift).collect()
}

/// Где висят цепи: западная и восточная часть.
pub fn chain_lines() -> [Vec<[f64; 2]>; 2] {
    [offset_line(&WEST_LINE, -3.3), offset_line(&EAST_LINE, -3.3)]
}

/// Контуры мощёных мест.
pub fn paved_areas() -> Vec<Vec<[f64; 2]>> {
    let promenade = |line: &[[f64; 2]]| {
        let mut outline = offset_line(line, 5.2);
        outline.extend(offset_line(line, -3.3).into_iter().rev());
        outline
    };
    HELIPADS.iter().map(|pad| pad.to_vec()).chain([promenade(&WEST_LINE), promenade(&EAST_LINE)]).collect()
}
