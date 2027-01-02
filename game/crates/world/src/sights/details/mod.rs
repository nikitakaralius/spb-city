//! Мелочи вокруг мест: строятся, когда игрок подошёл. Здесь сами постройки, их стены и расчистки от деревьев и проводов.

mod austrian_square;
mod datsan_yard;
mod embankment;
mod fortress;
mod kit;
mod southern;

use shared::landmarks::elagin_palace::{self, BIRD_FEEDERS, SPIT_PARAPET};
use shared::landmarks::{Clearing, LocalDetail, southern_details};

pub use kit::add_lattice_panel;

/// Все мелочи. Сетку для `build` заводят с `lattice_panel: Some(add_lattice_panel)`.
pub fn details() -> Vec<LocalDetail> {
    let mut details = vec![datsan_yard::detail()];
    details.extend(fortress::details());
    details.extend(elagin_palace::details());
    details.extend(embankment::details());
    details.extend(southern::details());
    details.push(austrian_square::detail());
    details
}

/// Места, где плитка не ставит деревья, предметы и провода.
pub fn clearings() -> Vec<Clearing> {
    let mut clearings = datsan_yard::clearings().to_vec();
    clearings.extend(fortress::clearings());
    clearings.extend(elagin_palace::clearings());
    clearings.extend(embankment::clearings());
    clearings.extend(southern_details::clearings());
    clearings.extend(datsan_yard::strelna_clearings());
    clearings.push(Clearing { wire_radius: Some(6.0), ..Clearing::new(52.0, 2352.0, 3.4) });
    clearings
}

/// Стены всех мелочей: от x, y до x, y.
pub fn walls() -> Vec<[f64; 4]> {
    [fortress::walls(), elagin_walls(), embankment::walls(), austrian_square::walls(), southern::walls(), datsan_yard::walls()].concat()
}

fn elagin_walls() -> Vec<[f64; 4]> {
    let parapet = SPIT_PARAPET.windows(2).map(|pair| [pair[0][0], pair[0][1], pair[1][0], pair[1][1]]);
    let lions = [[-4427.8, 4581.6], [-4421.3, 4556.0]].into_iter().flat_map(|[x, y]| {
        [
            [x - 1.0, y - 1.0, x + 1.0, y - 1.0],
            [x + 1.0, y - 1.0, x + 1.0, y + 1.0],
            [x + 1.0, y + 1.0, x - 1.0, y + 1.0],
            [x - 1.0, y + 1.0, x - 1.0, y - 1.0],
        ]
    });
    let feeders = BIRD_FEEDERS.into_iter().flat_map(|[x, y]| [[x - 0.1, y, x + 0.1, y], [x, y - 0.1, x, y + 0.1]]);
    parapet.chain(lions).chain(feeders).collect()
}
