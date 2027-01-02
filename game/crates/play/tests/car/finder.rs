use canvas::Studio;
use play::car::{Advice, CarFinder, FoundCar, Offer, draw_shared};
use shared::view::CameraMatrices;

const PLAYER: [f64; 2] = [0.0, 0.0];

fn parked() -> Option<FoundCar> {
    Some(FoundCar { x: 0.0, y: 30.0, z: 0.0 })
}

fn offer(finder: CarFinder, parked: Option<FoundCar>, can_board: bool) -> Option<Offer> {
    finder.offer(parked, PLAYER, true, can_board, true, &CameraMatrices::default())
}

#[test]
fn offer_car_is_marked_and_far_shows_distance() {
    // Act
    let shown = offer(CarFinder::default(), parked(), false);

    // Assert
    assert!(matches!(shown, Some(Offer::Mark { distance: 30, is_hurried: false, .. })), "{shown:?}");
}

#[test]
fn offer_player_is_beside_car_offers_to_sit() {
    // Act
    let shown = offer(CarFinder::default(), parked(), true);

    // Assert
    assert_eq!(shown, Some(Offer::Board));
}

#[test]
fn offer_no_parked_car_shows_nothing() {
    // Act
    let shown = offer(CarFinder::default(), None, true);

    // Assert
    assert_eq!(shown, None);
}

#[test]
fn offer_shared_car_shows_mark_only_when_advised() {
    // Arrange
    let advised = |reach, is_hurried| CarFinder { is_shared: true, advice: Advice { reach, is_hurried } };

    // Act
    let shown = [advised(0.0, false), advised(20.0, false), advised(70.0, false), advised(300.0, true)]
        .map(|finder| offer(finder, parked(), false).map(|offer| matches!(offer, Offer::Mark { is_hurried: true, .. })));

    // Assert
    assert_eq!(shown, [None, None, Some(false), Some(true)]);
}

#[test]
fn draw_shared_cars_within_map_paints_three_nearest() {
    // Arrange
    let free = [90.0, 40.0, 70.0, 50.0, 60.0, 500.0].map(|y| FoundCar { x: 0.0, y, z: 0.0 });
    let mut canvas = Studio::with_builtin_fonts().canvas(40, 200);
    canvas.translate(20.0, 150.0);

    // Act
    draw_shared(&mut canvas, &free, PLAYER, 0.0, 1.0, 100.0);

    // Assert
    let image = canvas.image_data().data;
    let is_painted = |up: usize| image[((150 - up) * 40 + 20) * 4 + 3] > 0;
    assert_eq!([40, 50, 60, 72, 92].map(is_painted), [true, true, true, false, false]);
}
