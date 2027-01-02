//! Летний сад: шпалеры и фонтаны.

use std::sync::LazyLock;

/// Фонтаны: место и радиус чаши.
pub const FOUNTAINS: [[f64; 3]; 6] =
    [[1027.4, 785.1, 2.1], [1027.9, 860.3, 3.5], [1060.0, 768.9, 4.2], [1044.7, 812.6, 5.7], [1075.1, 725.3, 4.4], [1151.9, 637.6, 2.3]];

/// Ломаные шпалер.
pub fn trellises() -> &'static [Vec<[f64; 2]>] {
    static TRELLISES: LazyLock<Vec<Vec<[f64; 2]>>> = LazyLock::new(|| {
        let encoded: Vec<i32> = serde_json::from_str(include_str!("../../data/summer-garden.json")).expect("таблица собрана скриптом");
        decode_delta_paths(&encoded)
    });
    &TRELLISES
}

/// Ломаные из сдвигов в дециметрах: сначала сколько чисел, потом сами сдвиги.
pub fn decode_delta_paths(encoded: &[i32]) -> Vec<Vec<[f64; 2]>> {
    let mut paths = vec![];
    let mut rest = encoded;
    while let Some((&count, tail)) = rest.split_first() {
        let (steps, next) = tail.split_at(count as usize);
        let mut point = [0, 0];
        let path = steps.as_chunks::<2>().0.iter().map(|step| {
            point = [point[0] + step[0], point[1] + step[1]];
            point.map(|v| f64::from(v) / 10.0)
        });
        paths.push(path.collect());
        rest = next;
    }
    paths
}
