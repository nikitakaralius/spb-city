//! Модели машин, общественного транспорта и судов: сетки считаются один раз при запуске.

// 0.318 и 3.14 здесь размеры в метрах, а не части числа пи
#![allow(clippy::approx_constant)]

mod cabin;
mod car_body;
mod car_specs;
mod faces;
mod far_car;
mod kit;
mod service_cars;
mod transit;
mod trucks;
mod vessels;

use shared::geometry::PropMesh;

pub use cabin::{Cabin, Screen};
pub use car_body::{CarBody, CarSpec, build_car_body};
pub use car_specs::*;
pub use far_car::build_far_car;
pub use kit::{Color, Detail, Finish, Model, Point, Sheet};
pub use transit::{TRAM_DOOR_WIDTH, TRAM_DOOR_Z, build_gull, build_tram_door_leaf, build_tram_salon};
pub use vessels::{Vessel, build_vessel};

use service_cars::Patrol;
use transit::{BusKind, TramCar};

/// Вид транспорта. Порядок тот же, что в записях машин: номер уходит соседям по сети.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VehicleKind {
    Sedan,
    Crossover,
    Hatchback,
    Van,
    Minibus,
    PoliceSedan,
    PoliceVan,
    PoliceCrossover,
    Wagon,
    Classic,
    Taxi,
    CarSharing,
    UtilityTruck,
    BoxTruck,
    Bus,
    Trolleybus,
    TramLead,
    TramTrailer,
    TrolleyPole,
    ExcursionBoat,
    CruiseShip,
    Hydrofoil,
    Tugboat,
    SandBarge,
    Sailboat,
    MooredSailboat,
    LargeSedan,
    Ambulance,
    BoxyCrossover,
    OldLargeSedan,
    OldOffroader,
    Rowboat,
    Oar,
}

impl VehicleKind {
    pub const ALL: [Self; 33] = {
        use VehicleKind::*;
        [
            Sedan,
            Crossover,
            Hatchback,
            Van,
            Minibus,
            PoliceSedan,
            PoliceVan,
            PoliceCrossover,
            Wagon,
            Classic,
            Taxi,
            CarSharing,
            UtilityTruck,
            BoxTruck,
            Bus,
            Trolleybus,
            TramLead,
            TramTrailer,
            TrolleyPole,
            ExcursionBoat,
            CruiseShip,
            Hydrofoil,
            Tugboat,
            SandBarge,
            Sailboat,
            MooredSailboat,
            LargeSedan,
            Ambulance,
            BoxyCrossover,
            OldLargeSedan,
            OldOffroader,
            Rowboat,
            Oar,
        ]
    };

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    /// Паспорт легковой или грузовой машины; у автобусов, вагонов и судов его нет.
    pub fn car_spec(self) -> Option<&'static CarSpec> {
        Some(match self {
            Self::Sedan => &SEDAN,
            Self::Crossover => &CROSSOVER,
            Self::Hatchback => &HATCHBACK,
            Self::Van => &CARGO_VAN,
            Self::Minibus => &MINIBUS,
            Self::Wagon => &WAGON,
            Self::Classic => &CLASSIC,
            Self::Taxi => &TAXI,
            Self::CarSharing => &CAR_SHARING,
            Self::UtilityTruck => &trucks::UTILITY_TRUCK,
            Self::BoxTruck => &trucks::BOX_TRUCK,
            Self::LargeSedan => &LARGE_SEDAN,
            Self::BoxyCrossover => &BOXY_CROSSOVER,
            Self::OldLargeSedan => &OLD_LARGE_SEDAN,
            Self::OldOffroader => &OLD_OFFROADER,
            _ => return None,
        })
    }

    /// Сетка этого вида. Полная подробность есть только у машин, у остальных она равна обычной.
    pub fn build(self, detail: Detail) -> PropMesh {
        if let Some(spec) = self.car_spec() {
            return car_body::build_car(*spec, detail);
        }
        let is_low = detail.is_low();
        let vessel = |vessel| build_vessel(vessel, is_low);
        match self {
            Self::PoliceSedan => service_cars::build_patrol_car(Patrol::Sedan, detail),
            Self::PoliceVan => service_cars::build_police_van(detail),
            Self::PoliceCrossover => service_cars::build_patrol_car(Patrol::Crossover, detail),
            Self::Ambulance => service_cars::build_ambulance(detail),
            Self::Bus => transit::build_bus(BusKind::Bus, is_low),
            Self::Trolleybus => transit::build_bus(BusKind::Trolleybus, is_low),
            Self::TramLead => transit::build_tram_car(TramCar::Lead, is_low),
            Self::TramTrailer => transit::build_tram_car(TramCar::Trailer, is_low),
            Self::TrolleyPole => transit::build_trolley_pole(is_low),
            Self::ExcursionBoat => vessel(Vessel::ExcursionBoat),
            Self::CruiseShip => vessel(Vessel::CruiseShip),
            Self::Hydrofoil => vessel(Vessel::Hydrofoil),
            Self::Tugboat => vessel(Vessel::Tugboat),
            Self::SandBarge => vessel(Vessel::SandBarge),
            Self::Sailboat => vessel(Vessel::Sailboat),
            Self::MooredSailboat => vessel(Vessel::FurledSailboat),
            Self::Rowboat => vessel(Vessel::Rowboat),
            Self::Oar => vessel(Vessel::Oar),
            _ => unreachable!("машины с паспортом уже собраны"),
        }
    }
}
