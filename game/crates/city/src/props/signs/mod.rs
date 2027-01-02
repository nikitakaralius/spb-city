//! Вывески заведений, магазины панельных домов, таблички с адресами и свет витрин и окон.

mod address_plates;
mod lights;
mod panel_shops;
mod place_signs;
mod sheet;
mod walls;

use canvas::{Canvas, Studio};

use crate::tiles::{BuildingHits, CityPlan, RoadSegment, TileMesh, is_sleeping_district, road_segments, tile_origin};

pub use lights::{FacadeLight, LightKind, window_lights};
use sheet::SignSheet;
use walls::{LitWall, SignWall, collect_walls};

/// Доски с вывесками и картинка на них.
#[derive(Clone, Debug)]
pub struct SignBoards {
    pub mesh: TileMesh,
    /// По четыре бита на канал, ширина 2048.
    pub pixels: Vec<u16>,
    pub image_height: u32,
}

pub struct TileSigns {
    pub lights: Vec<FacadeLight>,
    pub boards: Option<SignBoards>,
    /// Картинка вывесок, как она нарисована.
    pub canvas: Canvas,
}

/// Одна плитка, пока на ней расставляют вывески.
struct SignPlacer<'a> {
    plan: &'a CityPlan,
    tile: usize,
    hits: &'a BuildingHits,
    roads: Vec<RoadSegment>,
    sheet: SignSheet,
    lights: Vec<FacadeLight>,
}

/// Вывески плитки и свет от них. Ничего, если на плитке нет домов.
/// `has_own_facade`: обмерен ли фасад дома у этого ребра, тогда вывески на нём рисует он сам.
pub fn build_signs(
    studio: &Studio,
    plan: &CityPlan,
    tile: usize,
    hits: &BuildingHits,
    has_own_facade: impl Fn(usize, usize) -> bool,
) -> Option<TileSigns> {
    if plan.buildings_in(tile).is_empty() {
        return None;
    }
    let origin = tile_origin(tile);
    let roads = road_segments(plan.roads_in(tile));
    let mut walls = collect_walls(plan, tile, has_own_facade);
    let mut placer = SignPlacer { plan, tile, hits, roads, sheet: SignSheet::new(studio, origin), lights: vec![] };
    placer.place_signs(&mut walls);
    if is_sleeping_district(origin[0] + 250.0, origin[1] + 250.0) {
        placer.place_panel_shops(&mut walls);
    }
    placer.place_address_plates(&mut walls);
    let SignPlacer { sheet, lights, .. } = placer;
    let boards = (sheet.mesh.vertex_count() > 0).then(|| (sheet.pack(), sheet.used_height()));
    let SignSheet { canvas, mesh, .. } = sheet;
    let boards = boards.zip(mesh.finish()).map(|((pixels, image_height), mesh)| SignBoards { mesh, pixels, image_height });
    let lights = lights.into_iter().map(FacadeLight::rounded).collect();
    Some(TileSigns { lights, boards, canvas })
}
