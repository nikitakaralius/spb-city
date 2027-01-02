use shared::js::{int32, max, min, or};

use super::TileMesh;

const CELLS: i32 = 2600;

/// Клетки, занятые препятствиями на уровне пешехода, по возрастанию. Младший бит: слой.
pub fn obstacle_cells(mesh: &TileMesh) -> Vec<u32> {
    cells_under(&mesh.positions, &mesh.indices)
}

/// То же для части треугольников сетки улицы.
pub fn cells_under(positions: &[i16], indices: &[u32]) -> Vec<u32> {
    let mut is_taken = vec![0u64; (CELLS * CELLS * 2 / 64) as usize + 1];
    let corner = |index: u32| {
        let at = index as usize * 4;
        [0, 1, 2].map(|axis| f64::from(positions[at + axis]))
    };
    for triangle in indices.as_chunks::<3>().0 {
        let [a, b, c] = [corner(triangle[0]), corner(triangle[1]), corner(triangle[2])];
        let material = positions[triangle[0] as usize * 4 + 3];
        let heights = [a[1], b[1], c[1]];
        if heights.iter().all(|&y| y > 165.0) || heights.iter().all(|&y| y < 50.0) || material == 30 {
            continue;
        }
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let longest = (0..3).fold(0.0, |longest, k| max(longest, max(max(ab[k].abs(), ac[k].abs()), (ab[k] - ac[k]).abs())));
        let steps = min(40.0, or((longest / 18.0).ceil(), 1.0));
        let layer = i32::from(material == 29);
        for i in 0..=steps as i32 {
            for j in 0..=steps as i32 - i {
                let at = |axis: usize| (ab[axis] * f64::from(i) + ac[axis] * f64::from(j)) / steps;
                let y = a[1] + at(1);
                if !(50.0..=165.0).contains(&y) {
                    continue;
                }
                let column = int32((a[0] + at(0) + 26000.0) / 20.0);
                let row = int32((a[2] + at(2) + 26000.0) / 20.0);
                if (0..CELLS).contains(&column) && (0..CELLS).contains(&row) {
                    let cell = ((row * CELLS + column) * 2 + layer) as usize;
                    is_taken[cell / 64] |= 1 << (cell % 64);
                }
            }
        }
    }
    let cells_of = |(word, &bits): (usize, &u64)| (0..64).filter(move |bit| bits >> bit & 1 == 1).map(move |bit| word as u32 * 64 + bit);
    is_taken.iter().enumerate().filter(|(_, bits)| **bits != 0).flat_map(cells_of).collect()
}
