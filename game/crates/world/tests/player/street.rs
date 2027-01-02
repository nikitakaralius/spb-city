//! Настоящий город под ногами и то, что в нём расставил проход.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use canvas::Studio;
use city::tiles::{CityGenerator, CityPlan, Surroundings, ViewCorridor};
use render::water::Sea;
use serde_json::Value;
use shared::city::City;
use shared::landmarks::Clearing;
use world::physics::ground::CityGround;
use world::player::{Around, Streets, TileShape};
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
    numbers.map(|tile| (tile, TileShape::new(&generator.building_tile(tile)))).collect()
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
