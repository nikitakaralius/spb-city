use render::water::{Sea, WakeBoat, wake_height};
use shared::city::tile_index_at;

use super::barriers::Hull;
use super::tile_shape::TileShape;
use crate::physics::ground::{self, CityGround, Roof, Surface, TramPush};
use crate::traffic::ships::ShipTraffic;
use crate::traffic::trams::StreetTram;
use crate::water::{BoatWaters, can_boat_be_at};

/// С такой водой трамваев на улицах нет.
const TRAMS_GONE: f64 = -0.2;
/// Вода уже на улицах: катер ходит между домами.
const STREETS_UNDER: f64 = 0.9;
const NEAR_HULLS: f64 = 60.0;
const BUS: [f64; 2] = [5.9, 1.3];
const TRAM: [f64; 2] = [6.6, 1.3];
const FESTIVAL_SHIP: [f64; 2] = [17.0, 4.0];
/// Крыша дома из соседней плитки может нависать на столько.
const OVERHANG: f64 = 30.0;

/// Что стоит на улицах. Ответы по умолчанию у пустого города.
pub trait Streets {
    /// Плитка, если она уже построена.
    fn tile(&self, _tile: usize) -> Option<&TileShape> {
        None
    }

    /// Не пускает шаг сквозь битые и стоящие машины. `feet`: высота ног, выше 1.2 игрок перепрыгивает.
    fn push_from_cars(&self, _from: [f64; 2], to: [f64; 2], _feet: f64) -> [f64; 2] {
        to
    }

    fn push_from_scenes(&self, at: [f64; 2]) -> [f64; 2] {
        at
    }

    fn push_from_props(&self, at: [f64; 2], _feet: f64) -> [f64; 2] {
        at
    }
}

/// Город вокруг игрока в этом кадре.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub ground: &'a CityGround,
    pub streets: &'a dyn Streets,
    pub sea: &'a Sea,
    pub water_level: f64,
    /// Сейчас зима: снег, а каналы подо льдом.
    pub is_winter: bool,
    pub ships: &'a ShipTraffic,
    /// Корабль праздника на Неве: x, y, курс.
    pub festival_ship: Option<[f64; 3]>,
    pub trams: &'a [StreetTram],
    /// Автобусы потока: x, y, курс.
    pub buses: &'a [[f64; 3]],
    /// Суда, от которых расходятся волны.
    pub wakes: &'a [WakeBoat],
}

/// Вода для катера. `standing`: высота, на которой стоит тело, от неё зависит, какие стены мешают.
struct Waters<'a> {
    ground: &'a CityGround,
    standing: f64,
}

impl BoatWaters for Waters<'_> {
    fn is_water(&self, x: f64, y: f64) -> bool {
        self.ground.is_water(x, y)
    }

    fn is_inside_pier(&self, x: f64, y: f64) -> bool {
        self.ground.piers.contains(x, y)
    }

    fn is_blocked(&self, x: f64, y: f64, is_flood: bool) -> bool {
        self.ground.is_water_blocked(x, y, is_flood)
    }

    fn is_inside_building(&self, x: f64, y: f64) -> bool {
        self.ground.is_inside_building(x, y)
    }

    fn road_deck_height(&self, x: f64, y: f64, limit: f64) -> f64 {
        self.ground.deck_height(x, y, limit).unwrap_or(f64::NEG_INFINITY)
    }

    fn push_out_of_walls(&self, x: f64, y: f64, radius: f64) -> [f64; 2] {
        let pushed = self.ground.push_out_of_walls(x, y, radius, self.standing, f64::NEG_INFINITY);
        [pushed.x, pushed.y]
    }
}

/// Крыша над точкой, в том числе нависающая из соседней плитки.
pub fn roof_height(streets: &dyn Streets, x: f64, y: f64) -> Option<f64> {
    let probes = [[0.0, 0.0], [OVERHANG, 0.0], [-OVERHANG, 0.0], [0.0, OVERHANG], [0.0, -OVERHANG]];
    let tiles = probes.map(|[dx, dy]| tile_index_at(x + dx, y + dy));
    let is_first = |&(index, tile): &(usize, &Option<usize>)| !tiles[..index].contains(tile);
    let near = tiles.iter().enumerate().filter(is_first).filter_map(|(_, tile)| streets.tile((*tile)?));
    near.filter_map(|tile| tile.roof_height(x, y)).reduce(f64::max)
}

impl Around<'_> {
    pub fn tile_at(&self, x: f64, y: f64) -> Option<&TileShape> {
        self.streets.tile(tile_index_at(x, y)?)
    }

    /// Каналы встали.
    pub fn is_frozen(&self) -> bool {
        self.is_winter && self.water_level < -1.0
    }

    /// Держит ли здесь лёд.
    pub fn is_on_ice(&self, x: f64, y: f64) -> bool {
        self.is_frozen() && self.sea.ice_cover(x, y) > 0.45
    }

    /// Вода на улицах: ни пешком, ни на машине.
    pub fn is_flooded(&self) -> bool {
        self.water_level > STREETS_UNDER
    }

    /// Поверхность воды с волной, без следов судов.
    pub fn wave(&self, x: f64, y: f64) -> f64 {
        self.water_level + self.sea.height(x, y)
    }

    /// Поверхность воды вместе со следами судов.
    pub fn water_surface(&self, x: f64, y: f64) -> f64 {
        self.wave(x, y) + wake_height(self.wakes, x, y)
    }

    pub fn can_boat_be_at(&self, standing: f64, [x, y]: [f64; 2]) -> bool {
        can_boat_be_at(&Waters { ground: self.ground, standing }, self.water_level, x, y)
    }

    /// Крыша вместе с трубами и окнами, в том числе нависающая из соседней плитки.
    pub fn roof_height(&self, x: f64, y: f64) -> Option<f64> {
        roof_height(self.streets, x, y)
    }

    /// Верх города в точке для того, кто на высоте `level`.
    pub fn surface(&self, x: f64, y: f64, level: f64) -> Surface {
        self.ground.surface(x, y, level, self.water_level, || {
            if tile_index_at(x, y).is_some_and(|tile| self.streets.tile(tile).is_none()) {
                return Roof::Loading;
            }
            self.roof_height(x, y).map_or(Roof::Missing, Roof::At)
        })
    }

    /// Внутри ли точка дома, памятника или земли: туда не должна попасть камера.
    pub fn is_solid(&self, x: f64, y: f64, height: f64) -> bool {
        self.ground.is_solid(x, y, height, self.water_level, || self.roof_height(x, y))
    }

    /// Суда рядом, а в наводнение и затопленные автобусы с трамваями.
    pub fn hulls_near(&self, [x, y]: [f64; 2]) -> Vec<Hull> {
        let hull = |x, y, heading, [half_length, half_width]: [f64; 2]| Hull { x, y, heading, half_length, half_width };
        let festival = self.festival_ship.map(|[x, y, heading]| hull(x, y, heading, FESTIVAL_SHIP));
        let ships = self.ships.ships.iter().chain(&self.ships.moored).map(|ship| {
            let spec = ship.kind.spec();
            hull(ship.x, ship.y, ship.heading, [spec.hull_length / 2.0, spec.half_width])
        });
        let buses = self.buses.iter().map(|&[x, y, heading]| hull(x, y, heading, BUS));
        let sections = self.trams.iter().filter_map(|tram| tram.place).flat_map(|place| place.sections);
        let drowned = buses.chain(sections.map(|section| hull(section.x, section.y, section.yaw, TRAM)));
        let drowned = drowned.filter(|_| self.is_flooded());
        let is_near = |hull: &Hull| (hull.x - x).abs() < NEAR_HULLS && (hull.y - y).abs() < NEAR_HULLS;
        festival.into_iter().chain(ships).chain(drowned).filter(is_near).collect()
    }

    /// Не пускает сквозь трамваи, в открытую дверь сажает.
    pub(super) fn push_from_trams(&self, at: [f64; 2], eyes: f64) -> TramContact {
        if self.water_level > TRAMS_GONE {
            return TramContact::To(at);
        }
        let body = |tram: &StreetTram| {
            let place = tram.place?;
            let sections = place.sections.map(|section| ground::TramSection { x: section.x, y: section.y, heading: section.yaw });
            let height = tram.height?;
            Some((tram.id, ground::StreetTram { sections, height, door_openness: tram.door_openness, distance: place.distance }))
        };
        let (ids, bodies): (Vec<_>, Vec<_>) = self.trams.iter().filter_map(body).unzip();
        match ground::push_from_trams(at, eyes, &bodies) {
            TramPush::To(at) => TramContact::To(at),
            TramPush::Boarded { tram, seat } => TramContact::Boarded { id: ids[tram], seat },
        }
    }
}

/// Чем кончилась встреча с трамваями.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TramContact {
    To([f64; 2]),
    Boarded { id: u32, seat: [f64; 2] },
}
