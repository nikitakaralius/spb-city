use play::road::Roads;
use play::road::dodge::{Lane, Obstacle, dodge};
use play::road::driver::{Driven, Order};
use play::road::graph::Street;
use play::road::path::{corner_speed, walk_path};
use play::road::route::PathPoint;
use shared::random::SeededRandom;

use crate::town::{Road, grid, road};

fn roads(list: &[Road]) -> Roads {
    Roads::new(list.iter().map(|road| Street { points: &road.points, width: road.width, class: road.class }))
}

fn north() -> Road {
    road(&[[0.0, 0.0], [0.0, 100.0]])
}

fn corner() -> Roads {
    roads(&[road(&[[0.0, 0.0], [0.0, 40.0]]), road(&[[0.0, 40.0], [40.0, 40.0]])])
}

fn places(points: &[[f64; 2]]) -> Vec<PathPoint> {
    points.iter().map(|&place| PathPoint { place, part: 0 }).collect()
}

#[test]
fn nearest_beside_or_past_road_gives_place_on_axis() {
    let roads = roads(&[north()]);
    let spot = |x, y| roads.nearest(x, y, 1).map(|spot| spot.place);
    assert_eq!(
        [spot(3.0, 40.0), spot(0.0, 110.0), spot(0.0, -6.0), spot(500.0, 500.0)],
        [Some([0.0, 40.0]), Some([0.0, 100.0]), Some([0.0, 0.0]), None]
    );
    assert!(
        (roads.outside(3.0, 40.0, 0) - (3.0 - 4.05)).abs() < 1e-9
            && roads.nearest(50.0, 50.0, 1).is_none()
            && roads.nearest(50.0, 50.0, 2).is_some()
    );
}

#[test]
fn nearest_inside_wide_road_but_closer_to_narrow_axis_picks_wide() {
    let wide = Road { width: 30.0, ..north() };
    let narrow = Road { width: 4.0, ..road(&[[14.0, 0.0], [14.0, 100.0]]) };
    let roads = roads(&[wide, narrow]);
    assert_eq!(roads.parts[roads.nearest(9.0, 50.0, 1).unwrap().part].width, 30.0);
}

#[test]
fn part_by_width_and_class_leaves_room_for_parked() {
    let looks = [(10.0, 1, 4.05, 3.75), (10.0, 2, 4.05, 1.95), (6.0, 2, 2.05, 1.75), (1.0, 1, 0.5, 0.5)];
    for (width, class, half, clean) in looks {
        let part = roads(&[Road { width, class, ..north() }]).parts[0];
        assert!((part.half - half).abs() < 1e-9 && (part.clean - clean).abs() < 1e-9);
    }
}

#[test]
fn distance_goes_along_streets_by_shorter_way() {
    // Arrange
    let block = roads(&[road(&[[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0], [0.0, 0.0]])]);
    let apart = roads(&[north(), road(&[[40.0, 0.0], [40.0, 100.0]])]);
    let left = |roads: &Roads, goal: [f64; 2], from: [f64; 2]| {
        let route = roads.lead(goal[0], goal[1]).unwrap();
        roads.distance(&route, &roads.nearest(from[0], from[1], 1).unwrap())
    };

    // Act
    let distances = [left(&block, [100.0, 30.0], [0.0, 20.0]), left(&roads(&[north()]), [0.0, 80.0], [0.0, 30.0])];

    // Assert
    assert!((distances[0] - 150.0).abs() < 1e-9 && (distances[1] - 50.0).abs() < 1e-9);
    assert!(left(&apart, [40.0, 50.0], [0.0, 50.0]) > 1e6);
}

#[test]
fn lead_grid_reaches_crossings_from_near_to_far() {
    let roads = roads(&grid());
    let route = roads.lead(10.0, 0.0).unwrap();
    let costs: Vec<f64> = route.reached.iter().map(|&node| route.far[node]).collect();
    assert!(costs.len() > 40 && costs.is_sorted());
}

#[test]
fn path_around_corner_goes_through_crossing_to_goal() {
    // Arrange
    let roads = corner();
    let route = roads.lead(20.0, 40.0).unwrap();

    // Act
    let points = roads.path(&route, &roads.nearest(1.0, 10.0, 1).unwrap(), None, 90.0);

    // Assert
    assert_eq!(points.iter().map(|point| point.place).collect::<Vec<_>>(), [[0.0, 10.0], [0.0, 40.0], [20.0, 40.0]]);
}

#[test]
fn sample_any_case_is_on_road_within_range() {
    // Arrange
    let roads = roads(&grid());
    let route = roads.lead(0.0, 0.0).unwrap();
    let mut random = SeededRandom::new(3);

    // Act
    let found: Vec<[f64; 2]> = (0..50).filter_map(|_| roads.sample(&route, 75.0, 190.0, &mut random)).collect();

    // Assert
    let far = |[x, y]: [f64; 2]| roads.distance(&route, &roads.nearest(x, y, 1).unwrap());
    assert!(found.len() > 40 && found.iter().all(|&place| (74.9..=190.1).contains(&far(place))));
}

#[test]
fn dodge_obstacle_on_lane_moves_to_free_side() {
    // Arrange
    let points = places(&[[0.0, 0.0], [0.0, 60.0]]);
    let lane = Lane { room: 3.0, wish: 2.0, current: 2.0 };

    // Act
    let free = dodge(&points, &[], 30.0, lane);
    let busy = dodge(&points, &[Obstacle { x: 2.0, y: 12.0, size: 1.0 }], 30.0, lane);

    // Assert
    assert!((free - 2.0).abs() < 0.31 && busy < 0.0, "{free} {busy}");
}

#[test]
fn corner_on_path_slows_car_down() {
    let (straight, bent) = (places(&[[0.0, 0.0], [0.0, 60.0]]), places(&[[0.0, 0.0], [0.0, 20.0], [20.0, 20.0]]));
    assert!(corner_speed(&straight) == f64::INFINITY && corner_speed(&bent) < 22.0);
    assert_eq!(walk_path(&bent, 30.0), ([10.0, 20.0], [1.0, 0.0]));
}

#[test]
fn drive_and_keep_on_road_hold_car_inside_street() {
    // Arrange
    let roads = roads(&[north()]);
    let mut body = Driven { x: 4.4, y: 20.0, vx: 3.0, vy: 10.0, ..Driven::default() };
    let order = Order { aim: [0.0, 60.0], speed: 12.0, ..Order::default() };

    // Act
    for _ in 0..120 {
        let steering = body.drive(&order, 1.0 / 60.0);
        (body.vx, body.vy, body.w) = (steering.vx, steering.vy, steering.w);
        body.keep_on_road(|x, y| roads.nearest(x, y, 1), 1.0 / 60.0);
        (body.x, body.y, body.yaw) = (body.x + body.vx / 60.0, body.y + body.vy / 60.0, body.yaw + body.w / 60.0);
    }

    // Assert
    assert!(roads.outside(body.x, body.y, 1) < 0.0 && body.y > 35.0, "{body:?}");
}
