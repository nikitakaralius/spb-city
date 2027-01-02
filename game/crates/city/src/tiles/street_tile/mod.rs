//! Уличная сетка плитки, её видно вблизи: дороги, тротуары, разметка, машины на стоянках, предметы, провода, вывески.

mod arch_gates;
mod balconies;
mod blocks;
mod icicles;
mod mapped_objects;
mod markings;
mod models;
mod parking;
mod parking_bans;
mod parks;
mod passages;
mod pictures;
mod ribbons;
mod road_outline;
mod site;
mod street_props;
mod window_trim;
mod wires;
mod yards;

use canvas::Canvas;
use shared::driving::obstacles::{Corridor, Furniture};

pub use models::{Instance, StreetModel, StreetModels};
pub use parking::ParkedCar;
pub use pictures::YardPath;

use self::site::Site;
use super::ground_mask::{MaskDetail, paint_ground_mask};
use super::{BuildingHits, CityPlan, TileMesh, TileMeshBuilder, obstacle_cells, road_segments, tile_origin};
use crate::facades::{self, TakenSlots};
use crate::geometry::roads::lift_tracks_onto_bridges;
use crate::landmarks::statue_models::{StatueModels, statue_models};
use crate::places::{build_site_fences, tile_yards};
use crate::props::signs::{FacadeLight, LightKind, SignBoards, build_signs, window_lights};
use crate::props::{KitSpots, LooseProps, StreetKit, street_lamps};

/// Ответ генератора: улица плитки.
#[derive(Clone, Debug, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct StreetTile {
    pub tile: usize,
    /// Угол плитки в городе. Сетки улицы отсчитаны от него же, предметы `solids` от середины плитки.
    pub origin: [f64; 2],
    /// Дороги, тротуары, бордюры.
    pub ground: Option<TileMesh>,
    /// Разметка, рельсы, провода.
    pub decals: Option<TileMesh>,
    pub snow: Option<TileMesh>,
    /// Предметы, сквозь которые не проехать.
    pub solids: Option<TileMesh>,
    /// Клетки, занятые предметами. `None`, если предметов нет.
    pub solid_cells: Option<Vec<u32>>,
    /// Предметы готовых моделей.
    pub models: StreetModels,
    pub parked_cars: Vec<ParkedCar>,
    /// То, что можно сдвинуть.
    pub loose: LooseProps,
    /// Стулья кафе: точка, высота, поворот.
    pub seats: Vec<[f64; 4]>,
    /// Вазоны: точка, высота, размер, случайное число.
    pub vases: Vec<[f64; 5]>,
    /// Дорожки, по которым ходят люди.
    pub yard_paths: Vec<YardPath>,
    /// Свет витрин, крылец и окон.
    pub lights: Vec<FacadeLight>,
    pub signs: Option<SignBoards>,
    /// Маска земли 1024 на 1024, по пять бит на цвет.
    pub ground_image: Vec<u16>,
    /// Где газон: по биту на точку маски.
    pub grass_mask: Vec<u8>,
}

impl StreetTile {
    /// Модели памятников, если они на плитке есть.
    pub fn statues(&self) -> Option<&'static StatueModels> {
        let has_any = |model| !self.models.get(model).is_empty();
        (has_any(StreetModel::Statue) || has_any(StreetModel::Bust)).then(statue_models)
    }
}

/// Сетки, из которых складывается улица.
struct Meshes {
    ground: TileMeshBuilder,
    decals: TileMeshBuilder,
    snow: TileMeshBuilder,
    solids: TileMeshBuilder,
}

impl Meshes {
    fn new() -> Self {
        Self {
            ground: TileMeshBuilder::for_tile(),
            decals: TileMeshBuilder::for_tile(),
            snow: TileMeshBuilder::for_tile(),
            solids: TileMeshBuilder::for_street(),
        }
    }

    fn kit<'a>(&'a mut self, spots: &'a mut KitSpots, lanes: &'a Corridor, origin: [f64; 2]) -> StreetKit<'a> {
        StreetKit {
            solids: &mut self.solids,
            snow: &mut self.snow,
            decals: &mut self.decals,
            spots,
            loose_origin: Some(origin),
            lanes: Some((lanes, origin)),
        }
    }
}

/// Холсты плитки: маска земли и картинка вывесок.
pub(super) struct Canvases<'a> {
    pub mask: &'a mut Canvas,
    pub signs: &'a mut Canvas,
}

/// Порядок шагов важен: от него зависят номера вершин и то, кто первым займёт место.
pub(super) fn build(plan: &CityPlan, canvases: Canvases<'_>, tile: usize) -> StreetTile {
    const FOOTPATH: u8 = 6;
    let origin = tile_origin(tile);
    let hits = BuildingHits::new(plan, tile);
    let yard_plots = tile_yards(plan, tile, &hits);
    let mut mask = paint_ground_mask(canvases.mask, plan, tile, &yard_plots, MaskDetail::Near);
    let site = Site {
        plan,
        tile,
        origin,
        roads: plan.roads_in(tile).filter(|road| road.class < FOOTPATH).collect(),
        segments: road_segments(plan.roads_in(tile)),
        hits: &hits,
        facades: plan.buildings_in(tile).filter_map(|number| Some((number, facades::of_house(plan, number)?))).collect(),
    };
    let tracks = lift_tracks_onto_bridges(site.roads.iter().copied(), plan.tram_in(tile));
    let mut meshes = Meshes::new();

    let city_blocks = blocks::cut(&site, &road_outline::outline_roads(&site, &tracks));
    blocks::add_ground(&mut meshes.ground, &site, &city_blocks);
    ribbons::add_road_surfaces(&mut meshes.decals, &site, &tracks);
    passages::add_passages(&mut meshes.ground, &site);

    let lanes = Corridor::new(site.roads.iter().copied());
    let mut spots = KitSpots::default();
    let bans = parking_bans::ParkingBans::new(&site);
    let mut cars = parking::park_along_roads(&site, &bans);
    yards::fill_yards(&site, &bans, &mut cars, &mut meshes.kit(&mut spots, &lanes, origin));

    let mut models = StreetModels::default();
    let mut taken = TakenSlots::default();
    balconies::place_porches_and_balconies(&site, &mut taken, &mut models);
    window_trim::place_window_trim(&site, &mut taken, &mut models);
    icicles::add_icicles(&mut meshes.snow, &site);
    balconies::remove_porches_under_roads(&site, &mut models);
    mapped_objects::place_mapped_objects(&site, &mut models);
    markings::add_markings(&meshes.ground, &mut meshes.decals, &site, &mut models);

    let is_lawn = |at: [f64; 2]| pictures::is_lawn(&mask, origin, at);
    parks::place_benches(&site, is_lawn, &mut models);
    arch_gates::add_arch_gates(&mut meshes.solids, &site);
    build_site_fences(&mut meshes.solids, plan, tile, &hits);

    let lamps = street_lamps(plan, tile, &hits);
    let mut space = street_props::tile_space(&site, &lamps, &models, &cars, is_lawn);
    crate::props::scatter::place_street_props(plan, tile, &yard_plots, &mut space, &mut meshes.kit(&mut spots, &lanes, origin));
    wires::add_power_wires(&mut meshes.decals, &site);
    parks::place_playgrounds(&site, &mut models);
    street_props::scatter_around_playgrounds(&site, &models, &mut space, &mut spots.loose);
    wires::add_contact_network(&mut meshes.ground, &mut meshes.decals, &site, &city_blocks, &tracks);

    spots.loose.retain(|prop| !lanes.blocks_loose(prop.kind as u32, prop.at[0], prop.at[1]));
    for (model, furniture) in [(StreetModel::BusStop, Furniture::Stop), (StreetModel::Bench, Furniture::Bench)] {
        models.retain(model, |item| !lanes.blocks_furniture(furniture, item.place(origin), item.at[1], item.angle));
    }

    let has_own_facade = |building: usize, edge: usize| site.facade_at(building, edge).is_some();
    let signs = build_signs(canvases.signs, plan, tile, &hits, has_own_facade);
    let (mut lights, signs) = signs.map_or_else(Default::default, |signs| (signs.lights, signs.boards));
    lights.extend(models.get(StreetModel::Porch).iter().map(|porch| {
        let normal = [shared::js::sin(porch.angle), -shared::js::cos(porch.angle)];
        FacadeLight { at: porch.place(origin), normal, height: 2.45, extent: 0.0, kind: LightKind::Porch }
    }));
    lights.extend(window_lights(plan, tile, &lamps, &lights));

    cars.retain(|car| !car.is_inside_building(&site));
    let grass_mask = pictures::grass_bits(&mask);
    let ground_image = pictures::pack_blurred(&mut mask);
    facades::add_close_details(plan, tile, &mut meshes.ground, origin);
    let solids = meshes.solids.finish();
    StreetTile {
        tile,
        origin,
        ground: meshes.ground.finish(),
        decals: meshes.decals.finish(),
        snow: meshes.snow.finish(),
        solid_cells: solids.as_ref().map(obstacle_cells),
        solids,
        yard_paths: pictures::yard_paths(&site),
        models,
        parked_cars: cars,
        loose: spots.loose,
        seats: spots.seats,
        vases: spots.vases,
        lights,
        signs,
        ground_image,
        grass_mask,
    }
}
