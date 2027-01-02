use std::sync::Arc;

use shared::city::{City, Road};
use shared::random::SeededRandom;
use shared::traffic::TrafficSignals;

use super::{CarTraffic, PullOver, keep_spacing, pull_over};
use crate::traffic::cars::{CarOptions, TrafficCar};
use crate::traffic::models::VehicleKind;

fn one_way_street() -> CarTraffic {
    let road = |index, points: Vec<f32>| Road { index, points, width: 12.0, class: 1, lane_count: 4, is_one_way: true, ..Road::default() };
    let roads = vec![road(0, vec![0.0, 0.0, 100.0, 0.0]), road(1, vec![100.0, 0.0, 200.0, 0.0])];
    let signals = TrafficSignals { stops: Default::default(), posts: vec![] };
    CarTraffic::new(Arc::new(City { roads, ..City::default() }), &signals, |_| VehicleKind::Sedan)
}

fn car_in_lane(traffic: &mut CarTraffic, lane: i32) -> TrafficCar {
    let edge = traffic.streets.graph.road_edges(0).next().unwrap();
    let arc = traffic.streets.graph.arc_of(edge, 1);
    traffic.streets.graph.set_lane_count(arc, 3);
    let lane = traffic.streets.lane(arc, lane);
    traffic.build_car(lane, 10.0, CarOptions::default(), &mut SeededRandom::new(1))
}

#[test]
fn car_moves_to_nearest_curb_of_one_way_street() {
    // Arrange
    let mut traffic = one_way_street();
    let cars = [0, 2].map(|lane| car_in_lane(&mut traffic, lane));

    // Act
    let shifts = cars.map(|car| (pull_over(&traffic.streets, &car).shift * 1000.0).round() / 1000.0);

    // Assert
    assert_eq!(shifts, [0.63, -2.85]);
}

#[test]
fn car_at_crossing_stays_in_lane() {
    // Arrange
    let mut traffic = one_way_street();
    let mut car = car_in_lane(&mut traffic, 0);
    let edge = traffic.streets.graph.road_edges(1).next().unwrap();
    let next = traffic.streets.graph.arc_of(edge, 1);
    let next = traffic.streets.lane(next, 0);
    car.path = traffic.streets.connect(car.path, next);

    // Act
    let pull_over = pull_over(&traffic.streets, &car);

    // Assert
    assert_eq!(pull_over, PullOver { shift: 0.0, has_room: true });
}

#[test]
fn leaders_slow_down_and_tail_speeds_up_when_it_falls_behind() {
    // Arrange
    let places = [0.0, -14.0, -60.0].map(|x| [x, 0.0]);

    // Act
    let speeds = keep_spacing(&places);

    // Assert
    assert_eq!(speeds.iter().map(|speed| (speed * 1000.0).round() / 1000.0).collect::<Vec<_>>(), [12.245, 8.25, 20.625]);
}
