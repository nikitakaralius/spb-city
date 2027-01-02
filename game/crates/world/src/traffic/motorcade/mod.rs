//! Кортеж: сам появляется раз в несколько минут, едет с сиреной, и ему уступают.

mod convoy;
mod giving_way;
mod launch;
mod road_choice;
mod route_plan;
#[cfg(test)]
mod tests;

use shared::math::length2;
use shared::random::Random;

use self::convoy::is_behind;
pub use self::convoy::keep_spacing;
use self::giving_way::stop_giving_way;
pub use self::giving_way::{PullOver, pull_over};
pub(super) use self::road_choice::ConvoyGuide;
use self::road_choice::RoadChoice;
pub use self::route_plan::MotorcadeCall;
use super::cars::{BodyScale, CarTraffic, StreetSurroundings, Viewer};
use super::models::VehicleKind;

const SPEED: f64 = 16.5;
/// Расстояние между машинами кортежа.
const SPACING: f64 = 14.0;
const FIRST_DELAY: f64 = 75.0;
const SILENT_DISTANCE: f64 = 1e9;

struct LineupCar {
    kind: VehicleKind,
    color_seed: f64,
    scale: BodyScale,
}

/// Машины кортежа по порядку.
const LINEUP: [LineupCar; 7] = [
    LineupCar::new(VehicleKind::PoliceSedan, 0.9, [1.03, 1.03, 1.0]),
    LineupCar::new(VehicleKind::Sedan, 0.14, [1.04, 1.13, 1.05]),
    LineupCar::new(VehicleKind::Crossover, 0.15, [1.07, 1.08, 1.05]),
    LineupCar::new(VehicleKind::Sedan, 0.16, [1.05, 1.24, 1.06]),
    LineupCar::new(VehicleKind::Crossover, 0.17, [1.07, 1.08, 1.05]),
    LineupCar::new(VehicleKind::Minibus, 0.18, [0.93, 0.95, 1.0]),
    LineupCar::new(VehicleKind::PoliceCrossover, 0.8, [1.03, 1.0, 1.0]),
];

struct Convoy {
    /// Номера машин с головы.
    cars: Vec<u32>,
    elapsed: f64,
    /// Сколько секунд стоит первая машина.
    stuck: f64,
}

/// Кортеж на дороге или ожидание следующего.
pub struct Motorcade {
    convoy: Option<Convoy>,
    /// Сколько секунд до следующего.
    pub countdown: f64,
    is_announced: bool,
}

impl Default for Motorcade {
    fn default() -> Self {
        Self { convoy: None, countdown: FIRST_DELAY, is_announced: false }
    }
}

impl Motorcade {
    /// Номера машин кортежа с головы, пусто: его сейчас нет.
    pub fn cars(&self) -> &[u32] {
        self.convoy.as_ref().map_or(&[], |convoy| &convoy.cars)
    }

    pub fn is_on_road(&self) -> bool {
        self.convoy.is_some()
    }
}

/// Откуда слышна сирена.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Siren {
    /// Ближайшая машина кортежа, нет: сирена молчит.
    pub at: Option<[f64; 2]>,
    pub distance: f64,
}

/// Что сообщить игроку после шага.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotorcadeNews {
    /// Нет, если о сирене новостей нет.
    pub siren: Option<Siren>,
    /// Кортеж подъехал: «Кортеж. Весь город подождёт».
    pub is_passing_by: bool,
}

impl MotorcadeNews {
    pub(super) fn add(&mut self, later: Self) {
        self.siren = later.siren.or(self.siren);
        self.is_passing_by |= later.is_passing_by;
    }
}

const SILENCE: MotorcadeNews = MotorcadeNews { siren: Some(Siren { at: None, distance: SILENT_DISTANCE }), is_passing_by: false };

impl CarTraffic {
    /// Огни кортежа для шейдеров: x и z первой и последней машины.
    pub fn motorcade_lights(&self) -> [f64; 4] {
        let ends = [self.motorcade().cars().first(), self.motorcade().cars().last()];
        let [Some(leader), Some(tail)] = ends.map(|id| id.and_then(|id| self.car(*id))) else { return [0.0, 1e6, 0.0, 1e6] };
        [leader.x, -leader.y, tail.x, -tail.y]
    }

    fn remove_convoy(&mut self) {
        for index in (0..self.cars().len()).rev() {
            if self.cars()[index].is_in_motorcade() {
                self.remove(index);
            }
        }
    }

    fn dismiss_motorcade(&mut self, random: &mut dyn Random) {
        for car in self.cars_mut().iter_mut().filter(|car| car.siren_yield.is_some()) {
            stop_giving_way(car);
        }
        self.motorcade_mut().convoy = None;
        self.motorcade_mut().countdown = random.between(200.0, 420.0);
    }

    /// Вызывает кортеж, `false`: рядом нет подходящей улицы.
    pub fn start_motorcade(&mut self, call: MotorcadeCall, around: &mut StreetSurroundings<'_>) -> bool {
        if self.motorcade().is_on_road() {
            self.remove_convoy();
            self.dismiss_motorcade(around.random);
        }
        let choice = &mut RoadChoice { streets: &mut self.streets, guide: &mut self.guide, is_road_shut: around.is_road_shut };
        let Some(plan) = choice.plan_route(&around.viewer, around.roads, &call) else { return false };
        self.guide.chosen.clear();
        self.guide.arcs.clone_from(&plan.arcs);
        let cars = self.launch_convoy(&plan, call.lead_distance, &around.viewer, around.random);
        self.motorcade_mut().convoy = Some(Convoy { cars, elapsed: 0.0, stuck: 0.0 });
        self.motorcade_mut().is_announced = false;
        true
    }

    fn wait_for_motorcade(&mut self, dt: f64, around: &mut StreetSurroundings<'_>) {
        if !around.allows_motorcade {
            return;
        }
        self.motorcade_mut().countdown -= dt;
        if self.motorcade().countdown < 0.0 {
            self.motorcade_mut().countdown = 30.0;
            if length2(around.viewer.x - 900.0, around.viewer.y + 500.0) < 4600.0 && self.is_warm() {
                self.start_motorcade(MotorcadeCall::default(), around);
            }
        }
    }

    /// Сирена слышна от ближайшей машины.
    fn nearest_siren(&self, convoy: &Convoy, viewer: &Viewer) -> Siren {
        let mut nearest = Siren { at: None, distance: SILENT_DISTANCE };
        for car in convoy.cars.iter().filter_map(|id| self.car(*id)) {
            let distance = length2(car.x - viewer.x, car.y - viewer.y);
            if distance < nearest.distance {
                nearest = Siren { at: Some([car.x, car.y]), distance };
            }
        }
        nearest
    }

    /// Пора ли кортежу исчезнуть: он далеко, застрял за спиной или доехал.
    fn is_motorcade_over(&self, convoy: &Convoy, distance: f64, viewer: &Viewer) -> bool {
        let mut cars = convoy.cars.iter().filter_map(|id| self.car(*id));
        let Some(leader) = self.car(convoy.cars[0]) else { return true };
        let has_finished = leader.has_arrived || (leader.is_route_final && leader.speed < 0.5);
        convoy.elapsed > 12.0
            && (distance > 470.0
                || (convoy.elapsed > 240.0 && distance > 200.0)
                || (convoy.stuck > 40.0 && distance > 60.0 && cars.all(|car| is_behind(viewer, car)))
                || (has_finished && distance > 150.0))
    }

    pub(super) fn step_motorcade(&mut self, dt: f64, around: &mut StreetSurroundings<'_>) -> MotorcadeNews {
        let Some(mut convoy) = self.motorcade_mut().convoy.take() else {
            self.wait_for_motorcade(dt, around);
            return MotorcadeNews::default();
        };
        convoy.cars.retain(|id| self.car(*id).is_some());
        convoy.elapsed += dt;
        if convoy.cars.is_empty() {
            self.dismiss_motorcade(around.random);
            return SILENCE;
        }
        let viewer = around.viewer;
        self.give_way_to_convoy(&convoy.cars, convoy.stuck, dt, &viewer);
        let is_stuck = self.car(convoy.cars[0]).is_some_and(|leader| leader.speed < 0.8);
        convoy.stuck = if is_stuck { convoy.stuck + dt } else { 0.0 };
        self.clear_jams(&convoy.cars, dt, &viewer);
        self.space_convoy(&convoy.cars);
        let nearest = self.nearest_siren(&convoy, &viewer);
        let is_passing_by = nearest.distance < 75.0 && !self.motorcade().is_announced;
        self.motorcade_mut().is_announced |= is_passing_by;
        if self.is_motorcade_over(&convoy, nearest.distance, &viewer) {
            self.remove_convoy();
            self.dismiss_motorcade(around.random);
            return MotorcadeNews { is_passing_by, ..SILENCE };
        }
        let distance = if convoy.stuck > 8.0 { SILENT_DISTANCE } else { nearest.distance };
        self.motorcade_mut().convoy = Some(convoy);
        MotorcadeNews { siren: Some(Siren { distance, ..nearest }), is_passing_by }
    }
}
