//! Появление кортежа: машины встают на маршрут, место им освобождают, а впереди едут медленные, которых он обгонит.

use shared::js::{cos, sin};
use shared::math::length2;
use shared::random::Random;

use super::route_plan::RoutePlan;
use super::{LINEUP, LineupCar, SPACING, SPEED};
use crate::traffic::cars::{BodyScale, CarOptions, CarTraffic, ConvoyRole, Navigation, TrafficCar, Viewer, route_point};
use crate::traffic::models::VehicleKind;
use crate::traffic::streets::PathId;

/// Кортеж и медленные машины перед ним, пока их нет в потоке.
impl CarTraffic {
    fn build_convoy_car(&mut self, place: usize, look: &LineupCar, plan: &RoutePlan, random: &mut dyn Random) -> TrafficCar {
        let &LineupCar { kind, color_seed, scale } = look;
        let options = CarOptions { kind: Some(kind), color_seed: Some(color_seed), is_bus: false };
        let mut car = self.build_car(plan.route[0], 0.0, options, random);
        let half_length = match kind {
            VehicleKind::Minibus => 2.75,
            VehicleKind::PoliceSedan | VehicleKind::PoliceCrossover => 2.3,
            _ => 2.25,
        };
        car.half_length = half_length * scale.height * scale.length;
        if kind != VehicleKind::Minibus {
            car.half_width = 0.95 * scale.height * scale.width;
        }
        let length = |path: PathId| self.streets.path(path).length;
        let (mut at, mut i) = (plan.lead_at - place as f64 * SPACING, 0);
        while at > length(plan.route[i]) {
            at -= length(plan.route[i]);
            i += 1;
        }
        let first = i.saturating_sub(2);
        car.route_distance = plan.route[first..i].iter().fold(at, |at, &path| at + length(path));
        car.route = plan.route[first..].to_vec();
        car.navigation = Navigation::Convoy;
        car.convoy = Some(ConvoyRole { place: place as u32, scale, speed: SPEED, stuck_time: 0.0 });
        car.speed = SPEED * 0.8;
        car
    }

    /// Убирает машины с места кортежа, а подальше от игрока и прямо перед ним.
    fn clear_place(&mut self, convoy: &[TrafficCar], viewer: &Viewer) {
        let point = |car: &TrafficCar, ahead: f64| {
            let point = route_point(&self.streets, &car.route, car.route_distance + ahead);
            [point.x, point.y]
        };
        let places: Vec<[f64; 2]> = convoy.iter().map(|car| point(car, 0.0)).collect();
        let front = [12.0, 24.0, 36.0, 48.0].map(|ahead| point(&convoy[0], ahead));
        for index in (0..self.cars().len()).rev() {
            let car = &self.cars()[index];
            let to_car = |at: &[f64; 2]| length2(at[0] - car.x, at[1] - car.y);
            let is_ahead = front.iter().any(|at| to_car(at) < 7.0) && length2(car.x - viewer.x, car.y - viewer.y) > 210.0;
            if is_ahead || places.iter().any(|at| to_car(at) < 9.0) {
                self.remove(index);
            }
        }
    }

    /// Попутные машины позади игрока, которым кортеж и так встретится.
    fn count_cars_ahead(&self, heading: [f64; 2], viewer: &Viewer) -> usize {
        let is_ahead = |car: &&TrafficCar| {
            let (dx, dy) = (car.x - viewer.x, car.y - viewer.y);
            !car.is_in_motorcade()
                && !car.is_bus
                && sin(car.yaw) * heading[0] + cos(car.yaw) * heading[1] > 0.5
                && dx * heading[0] + dy * heading[1] < -20.0
                && length2(dx, dy) < 150.0
        };
        self.cars().iter().filter(is_ahead).count()
    }

    fn add_slow_cars(&mut self, plan: &RoutePlan, lead_distance: f64, viewer: &Viewer, random: &mut dyn Random) {
        let heading = self.streets.graph.heading_at_start(plan.arc);
        let mut ahead = self.count_cars_ahead(heading, viewer);
        let mut offset = 145.0;
        for _ in 0..40 {
            if offset >= lead_distance - 70.0 || ahead >= 5 {
                break;
            }
            let (mut at, mut i) = (plan.lead_at + offset, 0);
            while i < plan.route.len() && at > self.streets.path(plan.route[i]).length {
                at -= self.streets.path(plan.route[i]).length;
                i += 1;
            }
            let Some(&path) = plan.route.get(i) else { break };
            let path = self.streets.path(path);
            if path.cluster.is_none() && !path.is_connector() && at >= 4.0 && at <= path.length - 6.0 {
                let lane = self.streets.lane(path.arc, 0);
                let mut car = self.build_car(lane, at, CarOptions::default(), random);
                let is_taken = length2(car.x - viewer.x, car.y - viewer.y) < 70.0
                    || self.cars().iter().any(|other| length2(other.x - car.x, other.y - car.y) < 8.0)
                    || self.guide.is_on_rails(car.x, car.y);
                if !is_taken {
                    car.saved_speed_factor = Some(car.speed_factor);
                    car.speed_factor *= 0.45;
                    car.speed = 6.0;
                    self.push(car);
                    ahead += 1;
                }
            }
            offset += 14.0 + random.unit() * 7.0;
        }
    }

    /// Ставит кортеж на маршрут и отвечает номерами его машин с головы.
    pub(super) fn launch_convoy(&mut self, plan: &RoutePlan, lead_distance: f64, viewer: &Viewer, random: &mut dyn Random) -> Vec<u32> {
        let convoy: Vec<TrafficCar> =
            LINEUP.iter().enumerate().map(|(place, look)| self.build_convoy_car(place, look, plan, random)).collect();
        self.clear_place(&convoy, viewer);
        let ids = convoy.into_iter().map(|car| self.push(car)).collect();
        self.add_slow_cars(plan, lead_distance, viewer, random);
        ids
    }
}

impl LineupCar {
    pub(super) const fn new(kind: VehicleKind, color_seed: f64, [height, length, width]: [f64; 3]) -> Self {
        Self { kind, color_seed, scale: BodyScale { height, length, width } }
    }
}
