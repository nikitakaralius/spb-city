use std::collections::HashSet;
use std::sync::LazyLock;

use super::Cell;

const SOURCE: &str = include_str!("../../../../../../client/src/weapon/crates/sealed.ts");

/// Клетки боя, где случайное место попало в глухой двор. Список считает `client/scripts/sealed-yards.ts`.
pub static SEALED: LazyLock<HashSet<Cell>> = LazyLock::new(|| {
    let list = SOURCE.split('\'').nth(1).unwrap_or_default();
    list.split(' ')
        .filter_map(|key| key.split_once(':'))
        .filter_map(|(column, row)| Some(Cell { column: column.parse().ok()?, row: row.parse().ok()? }))
        .collect()
});
