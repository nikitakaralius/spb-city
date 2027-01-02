//! Старые проверки параплана на выдуманных местах: поле, река, дом поперёк пути, узкая улица.

use std::f64::consts::FRAC_PI_2;

use world::physics::ground::{Surface, SurfaceKind};
use world::player::{Flight, FlightControls, FlightStart, FlightWorld, Place};

const DT: f64 = 1.0 / 60.0;

struct Scene<Top>(Top);

impl<Top: Fn(f64, f64) -> Surface> FlightWorld for Scene<Top> {
    fn surface(&self, x: f64, y: f64, _: f64) -> Surface {
        (self.0)(x, y)
    }
}

const fn top(height: f64, kind: SurfaceKind) -> Surface {
    Surface { height, kind }
}

const GROUND: Surface = top(0.0, SurfaceKind::Ground);

fn field() -> impl FlightWorld {
    Scene(|_, _| GROUND)
}

/// Дом поперёк пути на север: высотой `height`, с `from` до `to`.
fn house_across(height: f64, from: f64, to: f64, kind: SurfaceKind) -> impl FlightWorld {
    Scene(move |_, y| if y > from && y < to { top(height, kind) } else { GROUND })
}

fn start(height: f64, yaw: f64) -> FlightStart {
    FlightStart::new(Place { x: 0.0, y: 0.0, height }, yaw)
}

#[derive(Clone, Copy)]
struct Point {
    time: f64,
    flight: Flight,
    landed: Option<SurfaceKind>,
}

/// Летит, пока не сядет или не выйдет время. Без `look` смотрит туда, куда поворачивает купол.
fn fly(flight: &mut Flight, world: &dyn FlightWorld, controls: FlightControls, look: Option<f64>, seconds: f64) -> Vec<Point> {
    let mut path = vec![];
    let mut view = flight.course;
    let mut time = 0.0;
    while time < seconds {
        let flown = flight.step(DT, world, FlightControls { look: look.unwrap_or(view), ..controls });
        view += flown.turned;
        path.push(Point { time, flight: *flight, landed: flown.landed });
        if flown.landed.is_some() {
            break;
        }
        time += DT;
    }
    path
}

fn keys(turn: f64, pitch: f64) -> FlightControls {
    FlightControls { turn, pitch, ..FlightControls::default() }
}

/// Падает без купола и раскрывает его на высоте `open_at`.
fn dive(world: &dyn FlightWorld, open_at: f64, height: f64, controls: FlightControls) -> Vec<Point> {
    let mut flight = Flight::new(FlightStart { is_open: false, opening: 0.4, ..start(height, 0.0) });
    let mut path: Vec<Point> = vec![];
    while path.last().is_none_or(|point| point.landed.is_none()) && path.len() < 6000 {
        if !path.is_empty() && flight.above <= open_at {
            flight.is_open = true;
        }
        let landed = flight.step(DT, world, controls).landed;
        path.push(Point { time: path.len() as f64 * DT, flight, landed });
    }
    path
}

fn end(path: &[Point]) -> Point {
    *path.last().unwrap()
}

#[test]
fn fly_from_320_crosses_half_kilometre_in_under_a_minute() {
    for pitch in [0.0, 1.0, -1.0] {
        // Act
        let Point { time, flight, landed } = end(&fly(&mut Flight::new(start(320.0, 0.0)), &field(), keys(0.0, pitch), None, 200.0));

        // Assert
        let Place { y, .. } = flight.place;
        assert_eq!(landed, Some(SurfaceKind::Ground));
        assert!(time > 28.0 && time < 64.0 && y > 480.0 && y < 750.0, "{pitch}: {time} {y}");
    }
}

#[test]
fn fly_any_controls_keeps_speed_and_sink_in_limits() {
    for controls in [keys(0.0, 1.0), keys(0.0, -1.0), keys(1.0, 1.0), keys(-1.0, -1.0)] {
        // Act
        let path = fly(&mut Flight::new(start(320.0, 0.0)), &field(), controls, None, 200.0);

        // Assert
        for Point { flight, .. } in path.iter().filter(|point| point.time > 4.0 && point.flight.above > 12.0) {
            assert!(flight.speed > 10.0 && flight.speed <= 24.5 && flight.sink > 3.5 && flight.sink <= 11.2, "{flight:?}");
        }
    }
}

#[test]
fn step_turn_right_banks_gradually_and_levels_out() {
    // Arrange
    let mut flight = Flight::new(start(320.0, 0.0));
    fly(&mut flight, &field(), keys(0.0, 0.0), None, 2.0);
    let course = flight.course;

    // Act
    let early = end(&fly(&mut flight, &field(), keys(1.0, 0.0), None, 0.1)).flight.bank;
    let late = end(&fly(&mut flight, &field(), keys(1.0, 0.0), None, 1.4)).flight.bank;
    let turned = flight.course;
    let released = end(&fly(&mut flight, &field(), keys(0.0, 0.0), None, 3.0)).flight.bank;

    // Assert
    assert!(early > 0.0 && early < 0.25 && late > 0.5 && late <= 0.7 && turned > course + 0.5, "{early} {late} {turned}");
    assert!(released.abs() < 0.03, "{released}");
}

#[test]
fn step_look_aside_leads_course_to_look_without_swinging() {
    // Arrange
    let mut flight = Flight::new(start(320.0, 0.0));
    fly(&mut flight, &field(), keys(0.0, 0.0), None, 2.0);

    // Act
    let path = fly(&mut flight, &field(), keys(0.0, 0.0), Some(0.9), 8.0);

    // Assert
    assert!((end(&path).flight.course - 0.9).abs() < 0.05);
    assert!(path.iter().all(|point| point.flight.course < 1.05));
}

#[test]
fn fly_opened_in_fall_from_roof_lands_softly_even_from_low_height() {
    for height in [5.0, 12.0, 25.0] {
        // Act
        let jump = FlightStart { speed: 7.0, sink: 12.0, opening: 0.4, ..start(height, 0.0) };
        let Point { time, flight, landed } = end(&fly(&mut Flight::new(jump), &field(), keys(0.0, 0.0), None, 200.0));

        // Assert
        assert_eq!(landed, Some(SurfaceKind::Ground));
        assert!(flight.sink < 3.0 && time > 0.8, "{height}: {} {time}", flight.sink);
    }
}

#[test]
fn fall_without_canopy_reaches_ground_in_ten_seconds_and_hits_hard() {
    // Act
    let Point { time, flight, .. } = end(&dive(&field(), -1.0, 320.0, keys(0.0, 0.0)));

    // Assert
    assert!(time < 10.0 && flight.sink > 40.0 && flight.canopy == 0.0, "{time} {flight:?}");
}

#[test]
fn fall_canopy_opened_near_ground_saves_from_thirty_metres_but_not_from_ten() {
    // Act
    let [in_time, late] = [30.0, 10.0].map(|open_at| end(&dive(&field(), open_at, 320.0, keys(0.0, 0.0))).flight.sink);

    // Assert
    assert!(in_time < 3.0 && late > 20.0, "{in_time} {late}");
}

#[test]
fn fall_keys_held_carries_body_that_way() {
    // Act
    let [ahead, back, right, left] = [keys(0.0, 1.0), keys(0.0, -1.0), keys(1.0, 0.0), keys(-1.0, 0.0)]
        .map(|controls| end(&dive(&field(), -1.0, 320.0, controls)).flight.place);
    let aside = end(&dive(&field(), -1.0, 320.0, FlightControls { look: FRAC_PI_2, ..keys(0.0, 1.0) })).flight.place;

    // Assert
    assert!(ahead.y > 350.0 && back.y < -80.0 && right.x > 180.0 && left.x < -180.0);
    assert!(aside.x > 350.0 && aside.y.abs() < 40.0);
}

#[test]
fn fall_forward_looking_down_falls_faster_but_not_so_far() {
    // Act
    let [level, down] =
        [-0.2, -1.4].map(|gaze| end(&dive(&field(), -1.0, 320.0, FlightControls { gaze, ..keys(0.0, 1.0) })));

    // Assert
    assert!(down.time < level.time - 2.0 && down.flight.place.y < level.flight.place.y / 2.0);
}

#[test]
fn fall_over_sight_opens_by_itself_and_lands_behind() {
    // Act
    let path = dive(&house_across(40.0, 20.0, 120.0, SurfaceKind::Sight), -1.0, 200.0, keys(0.0, 0.0));

    // Assert
    let is_clear = |point: &Point| point.flight.place.y < 20.0 || point.flight.place.y > 120.0 || point.flight.place.height > 40.0;
    assert!(path.iter().all(is_clear));
    assert!(end(&path).landed.is_some() && end(&path).flight.is_open);
}

#[test]
fn land_on_river_and_roof_tells_where() {
    // Arrange
    let river = Scene(|_, _| top(-1.5, SurfaceKind::Water));
    let roof = house_across(20.0, -500.0, 500.0, SurfaceKind::Roof);

    // Act
    let wet = end(&fly(&mut Flight::new(start(30.0, 0.0)), &river, keys(0.0, 0.0), None, 200.0));
    let high = end(&fly(&mut Flight::new(start(60.0, 0.0)), &roof, keys(0.0, 0.0), None, 200.0));

    // Assert
    assert_eq!(wet.landed, Some(SurfaceKind::Water));
    assert_eq!((high.landed, high.flight.place.height), (Some(SurfaceKind::Roof), 20.0));
}

#[test]
fn step_house_ahead_never_enters_it() {
    // Arrange
    let house = house_across(60.0, 100.0, 400.0, SurfaceKind::Roof);
    for yaw in [0.0, 0.3, -0.7, 1.2] {
        // Act
        let path = fly(&mut Flight::new(start(55.0, yaw)), &house, keys(0.0, 1.0), None, 200.0);

        // Assert
        assert!(path.iter().all(|point| point.flight.place.y <= 100.0 || point.flight.place.height >= 58.0), "курс {yaw}");
        assert_eq!(end(&path).landed, Some(SurfaceKind::Ground));
    }
}

#[test]
fn step_along_narrow_street_reaches_ground() {
    // Arrange
    let canyon = Scene(|x: f64, _| if x.abs() > 7.0 { top(25.0, SurfaceKind::Roof) } else { GROUND });

    // Act
    let path = fly(&mut Flight::new(start(24.0, 0.6)), &canyon, keys(0.0, 0.0), None, 200.0);

    // Assert
    assert!(path.iter().all(|point| point.flight.place.x.abs() <= 7.0));
    assert_eq!(end(&path).landed, Some(SurfaceKind::Ground));
}

#[test]
fn step_tile_still_loading_waits_above_it() {
    // Arrange
    let mut flight = Flight::new(start(50.0, 0.0));

    // Act
    let waiting = end(&fly(&mut flight, &Scene(|_, _| top(0.0, SurfaceKind::Loading)), keys(0.0, 0.0), None, 20.0));
    let landed = end(&fly(&mut flight, &field(), keys(0.0, 0.0), None, 200.0)).landed;

    // Assert
    assert!(waiting.flight.place.height > 30.0 && waiting.landed.is_none());
    assert_eq!(landed, Some(SurfaceKind::Ground));
}

#[test]
fn step_trapped_between_towers_of_sight_leaves_it_and_lands() {
    // Arrange
    let court = |x: f64, y: f64| match x.abs().max(y.abs()) {
        far if far < 10.0 => top(30.0, SurfaceKind::Sight),
        far if far < 24.0 => top(50.0, SurfaceKind::Sight),
        _ => GROUND,
    };

    // Act
    let path = fly(&mut Flight::new(start(45.0, 0.0)), &Scene(court), keys(0.0, 0.0), None, 90.0);

    // Assert
    assert_eq!(end(&path).landed, Some(SurfaceKind::Ground));
    assert!(path.iter().all(|Point { flight, .. }| flight.place.height >= court(flight.place.x, flight.place.y).height));
}
