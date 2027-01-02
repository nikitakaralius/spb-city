use city::tiles::{Surroundings, ViewCorridor};
use shared::landmarks::Clearing;

use crate::sights::details;

/// Места уличных сценок, файл пишет `game/tools/town-places.ts`:
/// x, y и радиус, где плитка ничего не ставит; x, y и откуда на сценку смотрят.
type ScenePlaces = (Vec<[f64; 3]>, Vec<[f64; 4]>);

/// Что об игре знает генератор плиток. `draws_roof_caps`: слабый Android.
pub fn city_surroundings(is_mobile: bool, draws_roof_caps: bool) -> Surroundings {
    let (clearings, corridors): ScenePlaces =
        serde_json::from_str(include_str!("places.json")).expect("таблица сценок лежит рядом с кодом");
    let scenes = clearings.into_iter().map(|[x, y, radius]| Clearing::new(x, y, radius));
    Surroundings {
        clear_spots: scenes.chain(details::clearings()).collect(),
        view_corridors: corridors
            .into_iter()
            .map(|[x, y, from_x, from_y]| ViewCorridor { place: [x, y], viewer: [from_x, from_y] })
            .collect(),
        skips_diameter_lamps: !is_mobile,
        draws_roof_caps,
    }
}
