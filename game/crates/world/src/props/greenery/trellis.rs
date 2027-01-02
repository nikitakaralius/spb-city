//! Живая изгородь по шпалерам Летнего сада.

use std::sync::LazyLock;

use shared::js;
use shared::math::length2;
use shared::places::summer_garden::trellises;

const SECTION: f64 = 1.2;

/// Кусок изгороди на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HedgeSection {
    pub at: [f64; 2],
    pub yaw: f64,
    pub height: f64,
}

/// Все куски сада по порядку.
pub fn hedge_sections() -> &'static [HedgeSection] {
    static SECTIONS: LazyLock<Vec<HedgeSection>> =
        LazyLock::new(|| trellises().iter().flat_map(|path| path.windows(2)).flat_map(split).collect());
    &SECTIONS
}

fn split(edge: &[[f64; 2]]) -> Vec<HedgeSection> {
    let ([x, y], [end_x, end_y]) = (edge[0], edge[1]);
    let (dx, dy) = (end_x - x, end_y - y);
    let length = length2(dx, dy);
    if length < 0.3 {
        return vec![];
    }
    let count = js::max(1.0, js::round(length / SECTION)) as u32;
    let yaw = js::atan2(dy, dx);
    let height = if (y + end_y) / 2.0 > 640.0 { 2.25 } else { 1.05 };
    let section = |index: u32| {
        let t = (f64::from(index) + 0.5) / f64::from(count);
        HedgeSection { at: [x + dx * t, y + dy * t], yaw, height }
    };
    (0..count).map(section).collect()
}
