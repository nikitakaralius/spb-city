use crate::geometry::FacadeGrid;

pub fn is_balcony_bay(bay: u32, is_main: bool) -> bool {
    matches!((bay % 6, is_main), (0 | 4, true) | (1 | 4, false))
}

/// Столбец балконов: с какой секции начинается и сколько их занимает.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BalconyColumn {
    pub first_bay: u32,
    pub span: u32,
}

/// Где на стене столбцы балконов и лоджий. `open_ends`: у стены свободен левый, правый край.
pub fn balcony_columns(kind: u8, is_main: bool, grid: &FacadeGrid, roll: f64, open_ends: [bool; 2]) -> Vec<BalconyColumn> {
    let bays = grid.bay_count;
    let has_entrance = |bay: u32| is_main && bay % 6 == 2 && bays - bay > 1;
    let fits = |column: &BalconyColumn| {
        let end = column.first_bay + column.span;
        end <= bays
            && (open_ends[0] || f64::from(column.first_bay) * grid.bay_width >= 1.4)
            && (open_ends[1] || f64::from(bays - end) * grid.bay_width >= 1.4)
            && !(column.first_bay..end).any(has_entrance)
    };
    let column = |first_bay, span| BalconyColumn { first_bay, span };
    let every = |first: u32, step: usize, span: u32| (first..bays).step_by(step).map(move |bay| column(bay, span)).collect();
    let columns: Vec<BalconyColumn> = match kind {
        3 if is_main => vec![],
        3 => every(1, 3, 1),
        0..6 if bays < 4 => vec![column(bays >> 1, 1)],
        4 => (0..bays).filter(|&bay| is_balcony_bay(bay, is_main)).map(|bay| column(bay, 1)).collect(),
        5 => every(if is_main { 4 } else { 1 }, if is_main || roll > 0.5 { 6 } else { 3 }, 2),
        6 if bays < 4 => vec![column(u32::from(bays > 2), 1)],
        6 if bays < 8 => {
            let middle = (roll > 0.6 && bays > 5).then(|| column(bays >> 1, 1));
            [column(0, 1), column(bays - 1, 1)].into_iter().chain(middle).collect()
        }
        6 => every(0, 4, if roll > 0.5 { 1 } else { 2 }),
        7 => {
            let pattern = (roll * 5.0).trunc();
            let variant = (roll * 25.0) % 5.0;
            if pattern == 1.0 || pattern == 3.0 || (pattern == 2.0 && variant < 3.0) {
                vec![]
            } else if bays < 4 {
                vec![column(bays >> 1, 1)]
            } else {
                every(1, if variant < 2.0 { 4 } else { 5 }, if variant as u32 & 1 == 1 { 2 } else { 1 })
            }
        }
        _ => vec![],
    };
    columns.into_iter().filter(fits).collect()
}
