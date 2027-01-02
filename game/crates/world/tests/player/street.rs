//! Настоящий город под ногами и то, что в нём расставил проход.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use canvas::Studio;
use city::geometry::houses::{Dormer, RoofItem};
use city::tiles::{BuildingTile, CityGenerator, CityPlan, Parapet, Surroundings, ViewCorridor, WaterStairs};
use render::water::Sea;
use serde_json::Value;
use shared::city::{City, hash01};
use shared::js::{cos, fround, round, sin};
use shared::landmarks::Clearing;
use world::physics::ground::CityGround;
use world::player::{Around, Streets, TileShape};
use world::town::{RoofMesh, RoofObstacle};
use world::traffic::ships::ShipTraffic;
use world::traffic::trams::StreetTram;

fn client_file(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client").join(name)).unwrap()
}

static CITY: LazyLock<Arc<City>> =
    LazyLock::new(|| Arc::new(City::open(&client_file("data/city.bin"), &client_file("data/roads/routes.json")).unwrap()));

pub fn open_ground() -> CityGround {
    CityGround::new(Arc::clone(&CITY))
}

/// Плитки с крышами, парапетами и спусками, построенные как в игре.
pub fn build_tiles(numbers: impl Iterator<Item = usize>) -> HashMap<usize, TileShape> {
    let request: Value = serde_json::from_slice(&client_file("tests/engine/requests/city.json")).unwrap();
    let rows = |name: &str| -> Vec<Vec<f64>> { serde_json::from_value(request[name].clone()).unwrap() };
    let clearing = |spot: Vec<f64>| Clearing {
        wire_radius: spot.get(3).copied().filter(|&radius| radius > 0.0),
        ..Clearing::new(spot[0], spot[1], spot[2])
    };
    let corridor = |spot: Vec<f64>| ViewCorridor { place: [spot[0], spot[1]], viewer: [spot[2], spot[3]] };
    let around = Surroundings {
        clear_spots: rows("clearSpots").into_iter().map(clearing).collect(),
        view_corridors: rows("viewCorridors").into_iter().map(corridor).collect(),
        skips_diameter_lamps: request["skipDiameterLamps"].as_bool().unwrap(),
        draws_roof_caps: request["cap"].as_bool().unwrap(),
    };
    let plan = CityPlan::open(&client_file("data/city.bin"), &client_file("data/roads/routes.json"), around).unwrap();
    let mut generator = CityGenerator::new(Arc::new(plan), Studio::fingerprint());
    numbers.map(|tile| (tile, shape_of(&generator.building_tile(tile)))).collect()
}

fn dormer(&Dormer { at, angle, is_antenna }: &Dormer) -> RoofObstacle {
    let ([x, y, z], angle) = (at.map(fround), fround(angle));
    if is_antenna {
        RoofObstacle { at: [x, z], angle, half: [0.12; 2], top: y + 3.4 }
    } else {
        RoofObstacle { at: [x - sin(angle) * 0.75, z - cos(angle) * 0.75], angle, half: [0.8, 0.9], top: y + 1.2 }
    }
}

fn chimney(item: &RoofItem) -> RoofObstacle {
    let ([x, y, z], packed) = (item.at.map(fround), fround(item.packed()));
    let kind = round(packed);
    let jitter = hash01(x * 9.0, z * 9.0);
    let [width, height, depth] = match kind as i32 {
        4 | 5 => [4.0 + jitter * 3.0, 2.4 + jitter, 3.2 + jitter * 2.0],
        1 => [1.9, 1.5 + jitter * 1.2, 0.7],
        ..=3 => [0.9, 1.5 + jitter * 1.2, 0.7],
        _ => [1.7, 1.3 + jitter * 0.5, 0.8],
    };
    RoofObstacle { at: [x, z], angle: (packed - kind) * 20.0, half: [width / 2.0 + 0.28, depth / 2.0 + 0.28], top: y + height * 1.08 }
}

fn shape_of(tile: &BuildingTile) -> TileShape {
    let pair = |at: [f64; 2]| at.map(fround);
    let parapet = |parapet: &Parapet| Parapet {
        from: pair(parapet.from),
        to: pair(parapet.to),
        thickness: fround(parapet.thickness),
        height: fround(parapet.height),
        normal: pair(parapet.normal),
    };
    let roofs = tile.mesh.as_ref().map(|mesh| {
        let start = tile.sizes.ground_details_end;
        let indices = mesh.indices[start..start + tile.building_index_count].to_vec();
        RoofMesh { positions: mesh.positions.clone(), normals: mesh.normals.clone(), indices }
    });
    let obstacles: Vec<_> = tile.dormers.iter().map(dormer).chain(tile.roof_items.iter().map(chimney)).collect();
    let stairs = tile.water_stairs.iter().map(|stairs| WaterStairs { at: pair(stairs.at), normal: pair(stairs.normal) });
    TileShape::new(tile.origin, tile.parapets.iter().map(parapet).collect(), stairs.collect(), roofs.as_ref(), &obstacles)
}

/// Улицы прохода: плитки построены заранее, машин и вещей нет.
#[derive(Default)]
pub struct Built(pub HashMap<usize, TileShape>);

impl Streets for Built {
    fn tile(&self, tile: usize) -> Option<&TileShape> {
        self.0.get(&tile)
    }
}

pub struct Town {
    pub ground: CityGround,
    pub streets: Built,
    pub sea: Sea,
    pub water_level: f64,
    pub is_winter: bool,
    pub ships: ShipTraffic,
    pub festival_ship: Option<[f64; 3]>,
    pub trams: Vec<StreetTram>,
    pub buses: Vec<[f64; 3]>,
}

impl Town {
    pub fn new(ground: CityGround, streets: Built) -> Self {
        Self {
            ground,
            streets,
            sea: Sea::default(),
            water_level: -2.2,
            is_winter: false,
            ships: ShipTraffic::default(),
            festival_ship: None,
            trams: vec![],
            buses: vec![],
        }
    }

    pub fn around(&self) -> Around<'_> {
        Around {
            ground: &self.ground,
            streets: &self.streets,
            sea: &self.sea,
            water_level: self.water_level,
            is_winter: self.is_winter,
            ships: &self.ships,
            festival_ship: self.festival_ship,
            trams: &self.trams,
            buses: &self.buses,
            wakes: &[],
        }
    }
}
