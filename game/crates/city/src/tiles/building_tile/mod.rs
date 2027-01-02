//! Плитка города, как её видно издали и вблизи: дома, земля, вода, мосты, деревья.

mod banks;
mod buildings;
mod edge;
mod loggias;
mod relief;
mod shape;
mod trees;
mod walls;

use std::ops::Range;

use canvas::Canvas;
use shared::city::TILE_SIZE;

pub use banks::{Parapet, WaterStairs};
use buildings::{Site, add_buildings};
pub use walls::WallSet;

use self::banks::{Banks, add_land};
use self::trees::Planting;
use super::ground_mask::{MaskDetail, pack_mask, paint_ground_mask};
use super::size_split::sort_by_size;
use super::{BuildingHits, CityPlan, SizeSplit, TileMesh, TileMeshBuilder, road_segments, tile_origin};
use crate::facades;
use crate::geometry::add_box;
use crate::geometry::houses::{Dormer, RoofItem, RoofParts, add_roof_caps};
use crate::geometry::roads::add_road;
use crate::landmarks::nevsky_bridge::build_bridge_approach;
use crate::landmarks::outer_landmarks::moscow_square::Plant;
use crate::landmarks::summer_garden::{garden_hedges, overlaps_summer_garden};
use crate::places::{build_railway_bridge, tile_yards};
use crate::props::{FenceSegment, Fences, Lamp, street_lamps};

/// Ответ генератора: дома и земля плитки.
#[derive(Clone, Debug, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct BuildingTile {
    pub tile: usize,
    /// Угол плитки в городе, от него отсчитаны сетки.
    pub origin: [f64; 2],
    /// Самая верхняя точка.
    pub top: f64,
    pub walls: WallSet,
    /// Те же стены, но только с карнизом.
    pub cornices: WallSet,
    /// Всё, кроме стен: крыши, земля, мосты, берега, суша.
    pub mesh: Option<TileMesh>,
    /// Сколько номеров точек занимают крыши и украшения домов.
    pub building_index_count: usize,
    /// То же вместе с землёй, дальше идёт суша.
    pub index_count: usize,
    pub sizes: SizeSplit,
    /// Плоские крышки вместо крыш, `None`: этой игре не нужны.
    pub roof_caps: Option<Range<usize>>,
    pub land: Option<TileMesh>,
    /// Маска земли 256 на 256, по пять бит на цвет.
    pub ground_image: Vec<u16>,
    pub plants: Vec<Plant>,
    pub roof_items: Vec<RoofItem>,
    pub dormers: Vec<Dormer>,
    pub lamps: Vec<Lamp>,
    pub parapets: Vec<Parapet>,
    pub water_stairs: Vec<WaterStairs>,
    pub fences: Vec<FenceSegment>,
}

/// Строит плитку. `mask_canvas` квадратный, 256 на 256.
pub(super) fn build(plan: &CityPlan, fences: &Fences, mask_canvas: &mut Canvas, tile: usize) -> BuildingTile {
    let origin = tile_origin(tile);
    let roads = road_segments(plan.roads_in(tile));
    let hits = BuildingHits::new(plan, tile);

    let mut mesh = TileMeshBuilder::for_tile();
    mesh.walls = Some(vec![]);
    let mut roofs = RoofParts::new(plan.draws_roof_caps);
    let top = add_buildings(&mut mesh, &mut roofs, &Site { plan, tile, roads: &roads });
    let walls = WallSet::new(&mesh.walls.take().unwrap_or_default());

    let ponds = plan.city.water.get(&tile).map_or(&[][..], Vec::as_slice);
    let mut land = TileMeshBuilder::for_tile();
    add_land(&mut land, ponds, origin);

    let mut ground = TileMeshBuilder::for_tile();
    let fences = fences.build(&mut ground, origin);
    let mut banks = Banks { plan, tile, mesh: &mut ground, parapets: vec![], stairs: vec![] };
    banks.build(ponds);
    let Banks { parapets, stairs: water_stairs, .. } = banks;
    if overlaps_summer_garden(origin[0], origin[1], TILE_SIZE) {
        garden_hedges(origin, TILE_SIZE).iter().for_each(|hedge| add_box(&mut ground, hedge));
    }
    build_railway_bridge(&mut ground, plan, tile);
    for road in plan.roads_in(tile) {
        if (road.is_bridge || road.heights.is_some()) && !plan.is_skipped_bridge(road) {
            add_road(&mut ground, plan, road, tile);
        }
    }
    build_bridge_approach(&mut ground, origin);

    let yards = tile_yards(plan, tile, &hits);
    let mask = paint_ground_mask(mask_canvas, plan, tile, &yards, MaskDetail::Far);
    let plants = Planting::new(plan, tile, &roads, &hits, &mask, &yards).plant_all();

    let building_index_count = mesh.indices.len();
    mesh.join(ground);
    let index_count = mesh.indices.len();
    let sizes = sort_by_size(&mut mesh, building_index_count);
    let land = land.finish();
    if let Some(land) = &land {
        mesh.add_mesh(land);
    }
    let roof_caps = plan.draws_roof_caps.then(|| add_roof_caps(&mut mesh, &roofs, origin));
    facades::compact(tile, &mut mesh);
    BuildingTile {
        tile,
        origin,
        top,
        cornices: walls.with_cornices(),
        walls,
        mesh: mesh.finish(),
        building_index_count,
        index_count,
        sizes,
        roof_caps,
        land,
        ground_image: pack_mask(&mask),
        plants,
        roof_items: roofs.items,
        dormers: roofs.dormers,
        lamps: street_lamps(plan, tile, &hits),
        parapets,
        water_stairs,
        fences,
    }
}
