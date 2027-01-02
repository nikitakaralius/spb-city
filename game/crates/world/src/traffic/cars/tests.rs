//! Перекрёсток главной улицы с запада на восток и переулка с юга на север. Числа те же, что в проверках старой игры.

use std::collections::HashMap;
use std::sync::Arc;

use render::time_of_day::TimeOfDay;
use shared::city::{City, Road};
use shared::random::SeededRandom;
use shared::traffic::{RoadStop, TrafficSignals};

use super::*;

const MAIN: usize = 0;
const SIDE: usize = 1;

struct Crossroads {
    traffic: CarTraffic,
    standing: Vec<StandingCar>,
    time: f64,
}

fn rounded<const N: usize>(values: [f64; N]) -> [f64; N] {
    values.map(|value| (value * 1000.0).round() / 1000.0 + 0.0)
}

impl Crossroads {
    fn new(red_phase: Option<f64>) -> Self {
        let main =
            Road { index: MAIN, points: vec![-300.0, 0.0, 0.0, 0.0, 300.0, 0.0], width: 14.0, class: 1, lane_count: 4, ..Road::default() };
        let side =
            Road { index: SIDE, points: vec![0.0, -300.0, 0.0, 0.0, 0.0, 300.0], width: 7.0, class: 3, lane_count: 2, ..Road::default() };
        let stop = |phase| RoadStop {
            segment: 1,
            along: 0.0,
            stops_forward: true,
            stops_backward: true,
            forward_distance: 12.0,
            backward_distance: 12.0,
            phase,
        };
        let stops = red_phase.map(|phase| (MAIN, vec![stop(phase)]));
        let signals = TrafficSignals { stops: HashMap::from_iter(stops), posts: vec![] };
        let city = Arc::new(City { roads: vec![main, side], ..City::default() });
        Self { traffic: CarTraffic::new(city, &signals, |_| VehicleKind::Sedan), standing: vec![], time: 0.0 }
    }

    fn arc(&mut self, road: usize, part: usize, direction: i8) -> ArcId {
        let graph = &mut self.traffic.streets.graph;
        let edge = graph.road_edges(road).nth(part).unwrap();
        graph.arc_of(edge, direction)
    }

    fn lane_from(&mut self, road: usize) -> PathId {
        let arc = self.arc(road, 0, 1);
        self.traffic.streets.lane(arc, 0)
    }

    /// Машина едет прямо через перекрёсток, чтобы маршрут не зависел от случая.
    fn add_car(&mut self, road: usize, at: f64, speed: f64) -> u32 {
        let lane = self.lane_from(road);
        let options = CarOptions { color_seed: Some(0.5), ..CarOptions::default() };
        let mut car = self.traffic.build_car(lane, at, options, &mut SeededRandom::new(1));
        // от порядка номеров зависит, в какой шаг машина решает
        let (from, to) = (self.arc(road, 0, 1), self.arc(road, 1, 1));
        car.navigation = Navigation::Fixed(Arc::new([(from, NextArc { arc: to, turn: 0.0 })]));
        car.speed = speed;
        self.traffic.push(car)
    }

    fn park(&mut self, x: f64, y: f64, yaw: f64) {
        self.standing.push(StandingCar {
            x,
            y,
            z: 0.0,
            yaw,
            kind: VehicleKind::Sedan,
            color_seed: 0.5,
            has_lights_on: false,
            is_present: true,
            is_anchored: false,
            number: None,
            is_body_hidden: false,
            speed: 0.0,
            scale: None,
        });
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 40.0).round() as usize {
            self.time += 0.025;
            let mut around = StreetSurroundings {
                viewer: Viewer { eye_height: 100.0, ..Viewer::default() },
                player_car: None,
                people: &[],
                tram_passengers: &[],
                standing_cars: &self.standing,
                trams: &[],
                roads: &Arc::from([]),
                is_road_shut: &|_| false,
                density: 1.0,
                allows_motorcade: false,
                sky: &TimeOfDay::Day.sky(),
                time: self.time,
                clock: &mut || 0.0,
                random: &mut SeededRandom::new(1),
            };
            self.traffic.step(0.025, &mut around);
        }
    }

    fn car(&self, id: u32) -> &TrafficCar {
        self.traffic.car(id).unwrap()
    }
}

#[test]
fn lane_ends_before_crossing_to_leave_room_for_turn() {
    // Arrange
    let mut street = Crossroads::new(None);

    // Act
    let lanes = [MAIN, SIDE].map(|road| street.lane_from(road));

    // Assert
    let ends = lanes.map(|lane| {
        let path = street.traffic.streets.path(lane);
        let last = path.points.last().unwrap();
        rounded([path.length, last[0], last[1], last[2]])
    });
    assert_eq!(ends, [[291.3, -7.7, -5.2, 0.0], [287.8, 1.9, -11.2, 0.0]]);
}

#[test]
fn right_turn_slows_car_down() {
    // Arrange
    let mut street = Crossroads::new(None);
    let from = street.lane_from(MAIN);
    let arc = street.arc(SIDE, 0, -1);
    let to = street.traffic.streets.lane(arc, 0);

    // Act
    let connector = street.traffic.streets.connect(from, to);

    // Assert
    let path = street.traffic.streets.path(connector);
    let turn = path.connector.unwrap();
    let limits: Vec<_> = path.speed_limits.iter().map(|limit| rounded([limit.at, limit.speed])).collect();
    assert_eq!(rounded([path.length, turn.turn, turn.turn_radius]), [10.628, -1.571, 5.298]);
    assert_eq!(limits, [[7.406, 3.491], [6.775, 3.509], [8.035, 3.512], [6.135, 3.569], [8.666, 3.57], [9.958, 3.787], [4.805, 3.812]]);
}

#[test]
fn car_crawls_to_red_light_until_green() {
    // Arrange
    let mut street = Crossroads::new(Some(0.0));
    let id = street.add_car(MAIN, 200.0, 12.0);

    // Act
    street.run(16.0);
    let waiting = rounded([street.car(id).x, street.car(id).speed]);
    street.run(5.0);

    // Assert
    assert_eq!(waiting, [-17.135, 3.453]);
    assert_eq!(rounded([street.car(id).x, street.car(id).speed]), [17.597, 11.164]);
}

#[test]
fn side_road_yields_to_main() {
    // Arrange
    let mut street = Crossroads::new(None);
    let main = street.add_car(MAIN, 240.0, 10.0);
    let side = street.add_car(SIDE, 262.0, 7.0);

    // Act
    street.run(3.0);

    // Assert
    let (main_car, side_car) = (street.car(main), street.car(side));
    assert_eq!(side_car.waiting, Waiting::Busy(main));
    assert_eq!(rounded([main_car.x, main_car.speed, side_car.y, side_car.speed]), [-24.708, 12.457, -17.069, 4.016]);
}

#[test]
fn car_goes_around_parked_one_and_returns() {
    // Arrange
    let mut street = Crossroads::new(None);
    let id = street.add_car(MAIN, 100.0, 8.0);
    let &TrafficCar { x, y, yaw, .. } = street.car(id);
    street.park(x + 35.0, y - 1.7, yaw);

    // Act
    street.run(2.5);
    let aside = rounded([street.car(id).x, street.car(id).side_shift]);
    street.run(5.0);

    // Assert
    assert_eq!(aside, [-174.638, -0.6]);
    assert_eq!(rounded([street.car(id).x, street.car(id).side_shift]), [-112.007, 0.0]);
}

#[test]
fn car_waits_behind_one_parked_across_its_lane() {
    // Arrange
    let mut street = Crossroads::new(None);
    let id = street.add_car(MAIN, 100.0, 8.0);
    let &TrafficCar { x, y, yaw, .. } = street.car(id);
    street.park(x + 35.0, y - 0.6, yaw);

    // Act
    street.run(7.5);

    // Assert
    let car = street.car(id);
    assert!(car.x < x + 35.0 - 4.0 && car.speed < 0.5, "{} {}", car.x, car.speed);
    assert_eq!(car.side_shift, 0.0);
}
