//! Вывески заведений, магазины панельных домов, таблички с адресами и свет витрин и окон.

mod address_plates;
mod lights;
mod panel_shops;
mod place_signs;
mod sheet;
mod walls;

use canvas::Canvas;

use crate::tiles::{BuildingHits, CityPlan, RoadSegment, TileMesh, is_sleeping_district, road_segments, tile_origin};

pub use lights::{FacadeLight, LightKind, window_lights};
pub use sheet::SIZE as SIGN_SHEET;
use sheet::SignSheet;
use walls::{LitWall, SignWall, collect_walls};

/// Доски с вывесками и картинка на них.
#[derive(Clone, Debug, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct SignBoards {
    pub mesh: TileMesh,
    /// По четыре бита на канал, ширина 2048.
    pub pixels: Vec<u16>,
    pub image_height: u32,
}

pub struct TileSigns {
    pub lights: Vec<FacadeLight>,
    pub boards: Option<SignBoards>,
}

/// Одна плитка, пока на ней расставляют вывески.
struct SignPlacer<'a> {
    plan: &'a CityPlan,
    tile: usize,
    hits: &'a BuildingHits,
    roads: Vec<RoadSegment>,
    sheet: SignSheet<'a>,
    lights: Vec<FacadeLight>,
}

/// Вывески плитки и свет от них. Ничего, если на плитке нет домов.
/// `canvas`: холст [`SIGN_SHEET`] на [`SIGN_SHEET`], всё прежнее на нём стирается.
/// `has_own_facade`: обмерен ли фасад дома у этого ребра, тогда вывески на нём рисует он сам.
pub fn build_signs<'a>(
    canvas: &'a mut Canvas,
    plan: &'a CityPlan,
    tile: usize,
    hits: &'a BuildingHits,
    has_own_facade: impl Fn(usize, usize) -> bool,
) -> Option<TileSigns> {
    if plan.buildings_in(tile).is_empty() {
        return None;
    }
    let origin = tile_origin(tile);
    let roads = road_segments(plan.roads_in(tile));
    let mut walls = collect_walls(plan, tile, has_own_facade);
    let mut placer = SignPlacer { plan, tile, hits, roads, sheet: SignSheet::new(canvas, origin), lights: vec![] };
    placer.place_signs(&mut walls);
    if is_sleeping_district(origin[0] + 250.0, origin[1] + 250.0) {
        placer.place_panel_shops(&mut walls);
    }
    placer.place_address_plates(&mut walls);
    let SignPlacer { sheet, lights, .. } = placer;
    let boards = (sheet.mesh.vertex_count() > 0).then(|| (sheet.pack(), sheet.used_height()));
    let boards = boards.zip(sheet.mesh.finish()).map(|((pixels, image_height), mesh)| SignBoards { mesh, pixels, image_height });
    let lights = lights.into_iter().map(FacadeLight::rounded).collect();
    Some(TileSigns { lights, boards })
}
