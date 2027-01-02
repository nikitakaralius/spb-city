//! Набор предметов улиц и дворов: урны, знаки, киоски, клумбы, кафе, гаражи.

mod cafe;
mod clutter;
mod planters;
mod sidewalk;
mod snow;
mod yard;

use super::loose::LooseProps;
use shared::driving::obstacles::Corridor;

use super::coat::{Coat, matte};
use super::shapes::Frame;
use crate::tiles::{MeshMark, TileMeshBuilder, cells_under};

pub(crate) const IRON: Coat = matte(38.0, 42.0, 42.0);
pub(crate) const FLOWERS: [Coat; 5] = [
    matte(206.0, 58.0, 74.0),
    matte(232.0, 176.0, 52.0),
    matte(226.0, 120.0, 160.0),
    matte(236.0, 232.0, 226.0),
    matte(150.0, 84.0, 180.0),
];

/// Место: точка плитки и высота.
pub type Spot = [f64; 3];

/// Предмет, который ставят на улицу или во двор.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    LitterBin,
    RoadSign,
    AdvertColumn,
    LightBox,
    Cabinet,
    ParkingMeter,
    Scooters,
    GarbageBins,
    Cafe { tables: u32 },
    BikeRack,
    ChainPosts { posts: u32 },
    Vase,
    FlowerBed,
    FlowerBowl,
    FlowerRing,
    Planter,
    Kiosk,
    Clock,
    VentPavilion,
    Roadworks,
    SandwichBoard,
    Mailbox,
    TyreBed,
    Swan,
    RugBeater,
    Laundry,
    DominoTable,
    Garages { count: u32 },
    TransformerBooth,
    Dovecote,
    BasketballHoop,
}

impl Prop {
    /// Предметы, которые карта ставит и на проезжую часть: такие там не рисуются.
    fn avoids_lanes(self) -> bool {
        matches!(
            self,
            Self::GarbageBins
                | Self::ChainPosts { .. }
                | Self::BikeRack
                | Self::Roadworks
                | Self::Kiosk
                | Self::Cafe { .. }
                | Self::Laundry
                | Self::RugBeater
                | Self::TyreBed
                | Self::FlowerBed
                | Self::DominoTable
                | Self::Garages { .. }
                | Self::TransformerBooth
        )
    }
}

/// Что плитка рисует отдельно от сетки.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KitSpots {
    /// Стулья кафе: точка, высота, поворот.
    pub seats: Vec<[f64; 4]>,
    /// Вазоны: точка (вторая ось на юг), высота, размер, случайное число.
    pub vases: Vec<[f64; 5]>,
    /// Свободные предметы, их можно сдвинуть.
    pub loose: LooseProps,
}

/// Стоит ли на полосе то, что нарисовано после отметки.
fn stands_on_lane(mesh: &TileMeshBuilder, mark: MeshMark, lanes: &Corridor, origin: [f64; 2]) -> bool {
    let covers =
        |triangles: &[u32]| !triangles.is_empty() && lanes.covers_cell(cells_under(mesh.positions(), triangles).into_iter(), origin);
    lanes.is_near(mesh.positions_since(mark), origin) && mesh.triangles_since(mark).into_iter().any(covers)
}

/// Набор предметов плитки.
pub struct StreetKit<'a> {
    pub solids: &'a mut TileMeshBuilder,
    pub snow: &'a mut TileMeshBuilder,
    pub decals: &'a mut TileMeshBuilder,
    pub spots: &'a mut KitSpots,
    /// Угол плитки на карте: урны и самокаты тогда уходят в свободные предметы, а не в сетку.
    pub loose_origin: Option<[f64; 2]>,
    /// Полосы плитки и её угол: на них не остаётся крупных предметов.
    pub lanes: Option<(&'a Corridor, [f64; 2])>,
}

impl StreetKit<'_> {
    /// Ставит предмет. `seed`: случайное число от 0 до 1, от него зависят цвета и размеры.
    pub fn place(&mut self, prop: Prop, spot: Spot, yaw: f64, seed: f64) {
        let Some((lanes, origin)) = self.lanes.filter(|_| prop.avoids_lanes()) else {
            self.draw(prop, spot, yaw, seed);
            return;
        };
        let mark = self.solids.mark();
        let (seats, vases) = (self.spots.seats.len(), self.spots.vases.len());
        self.draw(prop, spot, yaw, seed);
        if stands_on_lane(self.solids, mark, lanes, origin) {
            self.solids.rewind(mark);
            self.spots.seats.truncate(seats);
            self.spots.vases.truncate(vases);
        }
    }

    fn draw(&mut self, prop: Prop, [x, y, z]: Spot, yaw: f64, seed: f64) {
        let frame = Frame::new([x, y], yaw);
        match prop {
            Prop::LitterBin => self.litter_bin(&frame, z, seed),
            Prop::RoadSign => self.road_sign(&frame, z, seed),
            Prop::AdvertColumn => self.advert_column(&frame, z, seed),
            Prop::LightBox => self.light_box(&frame, z, seed),
            Prop::Cabinet => self.cabinet(&frame, z, seed),
            Prop::ParkingMeter => self.parking_meter(&frame, z),
            Prop::Scooters => self.scooters(&frame, z, seed),
            Prop::GarbageBins => self.garbage_bins(&frame, z, seed),
            Prop::Cafe { tables } => self.cafe(&frame, z, seed, tables),
            Prop::BikeRack => self.bike_rack(&frame, z, seed),
            Prop::ChainPosts { posts } => self.chain_posts(&frame, z, posts),
            Prop::Vase => self.vase(&frame, z, seed),
            Prop::FlowerBed => self.flower_bed(&frame, z, seed),
            Prop::FlowerBowl => self.flower_bowl(&frame, z, seed),
            Prop::FlowerRing => self.flower_ring(&frame, z, seed),
            Prop::Planter => self.planter(&frame, z, seed),
            Prop::Kiosk => self.kiosk(&frame, z, seed),
            Prop::Clock => self.clock(&frame, z),
            Prop::VentPavilion => self.vent_pavilion(&frame, z, seed),
            Prop::Roadworks => self.roadworks(&frame, z),
            Prop::SandwichBoard => self.sandwich_board(&frame, z, seed),
            Prop::Mailbox => self.mailbox(&frame, z),
            Prop::TyreBed => self.tyre_bed(&frame, z, seed),
            Prop::Swan => self.swan(&frame, z, seed),
            Prop::RugBeater => self.rug_beater(&frame, z, seed),
            Prop::Laundry => self.laundry(&frame, z, seed),
            Prop::DominoTable => self.domino_table(&frame, z, seed),
            Prop::Garages { count } => self.garages(&frame, z, seed, count),
            Prop::TransformerBooth => self.transformer_booth(&frame, z, seed),
            Prop::Dovecote => self.dovecote(&frame, z, seed),
            Prop::BasketballHoop => self.basketball_hoop(&frame, z),
        }
    }
}
