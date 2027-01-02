use std::sync::Arc;

use city::tiles::{Parapet, StreetModel, WaterStairs};
use render::grass::GrassLand;
use render::night::{LampSources, LampTile};
use shared::city::Road;

use super::Town;
use super::tile::TownStreet;
use crate::people::crowd::person::YardPath;
use crate::people::sitters::tile_sitters::SittingTile;
use crate::physics::ground::CityGround;
use crate::physics::loose::{EmbankmentWall, PropTile};
use crate::physics::standing::ParkedSpot;
use crate::player::TileShape;

/// Так далеко от своей плитки стоит машина, которой на стоянке больше нет.
const GONE: f64 = 1e9;

/// Плитки глазами соседей.
impl Town {
    /// Крыши, парапеты и спуски плитки для того, кто по ней ходит.
    pub fn shape(&self, tile: usize) -> Option<&TileShape> {
        let built = self.tiles.get(&tile)?;
        Some(built.shape.get_or_init(|| {
            let parapet = |&EmbankmentWall { from, to, thickness, top, outward }: &EmbankmentWall| Parapet {
                from,
                to,
                thickness,
                height: top,
                normal: outward,
            };
            let parapets = self.parapets().get(&tile).map_or(vec![], |walls| walls.iter().map(parapet).collect());
            let stairs = built.water_stairs.as_chunks::<4>().0.iter().map(|stairs| {
                let [x, y, normal_x, normal_y] = stairs.map(f64::from);
                WaterStairs { at: [x, y], normal: [normal_x, normal_y] }
            });
            TileShape::new(built.origin, parapets, stairs.collect(), built.roofs.as_ref(), &built.obstacles)
        }))
    }

    /// Места предметов и стоящие машины.
    pub fn prop_tiles(&self) -> Vec<&PropTile> {
        self.streets.values().map(|street| &street.props).collect()
    }

    /// Машину со стоянки увезли: пешеходу и предметам она больше не мешает.
    pub fn hide_parked(&mut self, spot: ParkedSpot) {
        let car = self.streets.get_mut(&spot.tile).and_then(|street| street.props.parked.cars.get_mut(spot.index));
        if let Some(car) = car {
            car.x = GONE;
        }
    }

    /// Мебель, на которой сидят люди.
    pub fn sitting_tiles(&self) -> Vec<SittingTile<'_>> {
        self.streets.values().map(TownStreet::sitting).collect()
    }

    /// Дорожки дворов для пешеходов.
    pub fn yards(&self) -> Vec<Arc<YardPath>> {
        self.streets.values().flat_map(|street| street.yards.iter().cloned()).collect()
    }

    /// Спуски к воде на плитке: по четыре числа, место на карте и куда от спуска вода.
    pub fn water_stairs(&self, tile: usize) -> Option<&[f32]> {
        self.tiles.get(&tile).map(|tile| tile.water_stairs.as_slice())
    }

    /// Фонари и витрины. Остальные огни дописывают соседи.
    pub fn lamp_sources(&self) -> LampSources<'_> {
        LampSources {
            tiles: self.tiles.values().map(|tile| LampTile { origin: tile.origin, lamps: &tile.lamps }).collect(),
            facades: self.streets.values().map(|street| street.lights.as_slice()).collect(),
            ..LampSources::default()
        }
    }
}

impl TownStreet {
    fn sitting(&self) -> SittingTile<'_> {
        SittingTile {
            index: self.index,
            revision: self.arrival,
            origin: self.origin,
            benches: self.models_of(StreetModel::Bench),
            playgrounds: self.models_of(StreetModel::Playground),
            seats: &self.seats,
            loose: &self.loose,
        }
    }
}

/// Где расти траве.
pub struct TownLawns<'a> {
    pub town: &'a Town,
    pub ground: &'a CityGround,
}

impl GrassLand for TownLawns<'_> {
    fn has_tile(&self, tile: usize) -> bool {
        self.town.streets.contains_key(&tile)
    }

    fn lawns(&self, tile: usize) -> Option<&[u8]> {
        self.town.streets.get(&tile).map(|street| street.lawns.as_slice())
    }

    fn roads_near(&self, x: f64, y: f64) -> Vec<&Road> {
        self.ground.roads_near(x, y, 1).iter().map(|&road| &self.ground.city.roads[road]).collect()
    }
}
