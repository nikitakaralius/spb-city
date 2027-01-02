use shared::city::{Road, hash01};
use shared::js::{max, min};
use shared::traffic::{CityUsage, road_mid_point};

/// Какая доля мест у этой дороги занята.
pub fn parking_occupancy(usage: &CityUsage, road: &Road) -> f64 {
    let [x, y] = road_mid_point(road);
    let around = usage.around(x, y);
    let by_place = around.center * 0.74 + max(0.0, 1.0 - around.center - around.industrial) * 0.46 + around.industrial * 0.16;
    min(0.8, by_place * min(1.0, 0.45 + around.density) * (0.65 + 0.7 * hash01(road.index as f64, 78.0)))
}
