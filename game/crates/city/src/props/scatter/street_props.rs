use shared::city::{Road, TILE_SIZE};
use shared::math::length2;

use super::{StreetSpace, build_curb_snow, place_cafes, scatter_loose_props, scatter_sidewalk_furniture, scatter_street_clutter};
use crate::landmarks::outer_landmarks::moscow_square::{TileSquare, place_square_flowerbeds};
use crate::landmarks::summer_garden::is_in_summer_garden;
use crate::places::{YardPlot, furnish_yards};
use crate::props::StreetKit;
use crate::tiles::{CityPlan, tile_origin};

/// Кафе, урны, лавки, клумбы, дворовая мелочь, сугробы и свободные предметы по свободным местам плитки.
pub fn place_street_props(plan: &CityPlan, tile: usize, yards: &[YardPlot], space: &mut impl StreetSpace, kit: &mut StreetKit<'_>) {
    const FOOTPATH: u8 = 6;
    let origin = tile_origin(tile);
    let [left, bottom] = origin;
    let roads = || plan.roads_in(tile).filter(|road| road.class < FOOTPATH);
    let is_square = |road: &Road| {
        let name = plan.city.name(road.name_index).to_lowercase();
        name.contains("площадь") || name.contains("мост")
    };
    place_cafes(origin, space, kit);
    scatter_street_clutter(roads(), origin, space, kit);
    scatter_sidewalk_furniture(roads(), origin, space, kit, is_square);
    place_square_flowerbeds(kit, TileSquare { x: left, y: bottom, size: TILE_SIZE });
    let middle = [left + 250.0, bottom + 250.0];
    let from_center = length2(middle[0], middle[1]);
    if from_center > 1500.0 && from_center < 15000.0 && !is_in_summer_garden(middle[0], middle[1]) {
        furnish_yards(yards, from_center > 4600.0, origin, space, kit);
    }
    build_curb_snow(kit.snow, roads(), origin, space);
    scatter_loose_props(roads(), origin, space, &mut kit.spots.loose);
}
