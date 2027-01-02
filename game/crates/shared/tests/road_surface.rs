//! Высота дороги под колёсами на придуманных мостах, как в `client/tests/city/road-surface.test.ts`.

use shared::city::Road;
use shared::driving::surface::{CarPlace, RaisedBridge, RoadSurface, follow_road};
use shared::driving::vehicles::vehicles;

fn bridge(points: &[f32], heights: &[f32], width: f64) -> Road {
    Road { points: points.to_vec(), heights: Some(heights.to_vec()), width, class: 1, is_bridge: true, ..Road::default() }
}

fn is_close(value: f64, expected: f64) -> bool {
    (value - expected).abs() < 1e-5
}

const LAND: fn(f64, f64) -> bool = |_, _| false;
const RIVER: fn(f64, f64) -> bool = |_, _| true;

#[test]
fn ground_across_grid_cells_has_no_steps() {
    // Arrange
    let points = [490.0, 490.0, 496.0, 496.0, 500.0, 500.0, 504.0, 504.0, 510.0, 510.0];
    let deck = Road { is_over_water: true, ..bridge(&points, &[0.0, 0.45, 0.75, 0.45, 0.0], 15.0) };
    let roads = [deck];
    let surface = RoadSurface::of_roads(&roads, 0, None);
    let mut level = 0.15;

    // Act + Assert
    for i in 0..=80 {
        let at = 490.0 + f64::from(i) * 0.25;
        let height = surface.ground(&roads, [at, at], level, RIVER, None).unwrap();
        assert!((height - level).abs() < 0.03, "{at}");
        level = height;
    }
    assert!(is_close(surface.ground(&roads, [500.0, 500.0], 0.9, RIVER, None).unwrap(), 0.9));
    assert!(is_close(surface.ground(&roads, [499.0, 501.0], 0.9, RIVER, None).unwrap(), 0.9));
    assert_eq!(surface.ground(&roads, [490.0, 510.0], 0.9, RIVER, None), None);
    assert_eq!(surface.ground(&roads, [490.0, 510.0], 0.9, LAND, None), Some(0.15));
}

#[test]
fn ground_other_deck_or_raised_leaf_gives_no_support() {
    // Arrange
    let low = bridge(&[0.0, -15.0, 0.0, 15.0], &[2.0, 2.0], 11.0);
    let high = Road { name_index: 1, ..bridge(&[-20.0, 0.0, 20.0, 0.0], &[8.0, 8.0], 11.0) };
    let roads = [low, high];
    let surface = RoadSurface::of_roads(&roads, 1, None);
    let open = RaisedBridge { start_bank: [-20.0, 0.0], end_bank: [20.0, 0.0], length: 40.0, leaf_start: 15.0, leaf_end: 25.0 };
    let ground = |x: f64, level: f64, raised| surface.ground(&roads, [x, 0.0], level, RIVER, raised);

    // Act + Assert
    assert!(is_close(ground(0.0, 2.15, None).unwrap(), 2.15));
    assert!(is_close(ground(0.0, 8.15, None).unwrap(), 8.15));
    assert_eq!(ground(0.0, 0.15, None), None);
    assert_eq!(ground(23.0, 8.15, None), None);
    assert_eq!(ground(0.0, 8.15, Some(&open)), None);
    assert!(is_close(ground(9.0, 8.15, Some(&open)).unwrap(), 8.15));
}

#[test]
fn follow_road_on_slope_repeats_it_for_every_vehicle() {
    let plane = |x: f64, y: f64| 4.0 + 0.06 * y - 0.03 * x;
    for profile in vehicles() {
        for heading in [0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::PI, 4.2] {
            // Arrange
            let car = CarPlace { x: 1.0, y: 2.0, heading, ground: 4.0 };

            // Act
            let rest = follow_road(car, profile, |x, y, _| Some(plane(x, y))).unwrap();

            // Assert
            assert!(is_close(rest.ground, plane(1.0, 2.0)));
            assert!(is_close(rest.pitch.tan(), 0.06 * heading.cos() - 0.03 * heading.sin()));
            assert!(is_close(rest.roll.tan(), -0.03 * heading.cos() - 0.06 * heading.sin()));
        }
    }
}

#[test]
fn follow_road_without_support_or_with_one_high_wheel_stays_flat() {
    // Arrange
    let car = CarPlace { x: 0.0, y: 0.0, heading: 0.0, ground: 4.0 };
    let profile = &vehicles()[0];

    // Act
    let lost = follow_road(car, profile, |_, _, _| None);
    let edge = follow_road(car, profile, |x, y, _| Some(if x > 0.0 && y > 0.0 { 4.65 } else { 4.0 })).unwrap();

    // Assert
    assert_eq!(lost, None);
    assert!(is_close(edge.ground, 4.0) && is_close(edge.pitch, 0.0) && is_close(edge.roll, 0.0));
}
