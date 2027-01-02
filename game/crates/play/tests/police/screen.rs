use std::f64::consts::FRAC_PI_2;

use play::police::screen::{BarOwner, LifeBars, ShotArrow, Stars};
use play::police::wanted::Wanted;
use shared::math::Mat4;
use shared::view::CameraMatrices;

use crate::town::{Stand, Town, wall};

fn camera() -> CameraMatrices {
    let mut projection = Mat4::default();
    (projection.elements[0], projection.elements[5]) = (0.1, 0.1);
    CameraMatrices { world: Mat4::default(), projection }
}

fn wounded(id: u32, y: f64) -> BarOwner {
    BarOwner { id, health: 40.0, is_driving: false, x: 0.0, y, height: 0.0 }
}

#[test]
fn life_bars_wounded_in_sight_nearest_first() {
    // Arrange
    let mut stand = Stand::new(Town::with_walls(&[wall(-5.0, 5.0, 40.0, 45.0)]));
    let cops = [
        wounded(1, 30.0),
        wounded(2, 10.0),
        wounded(3, 50.0),
        BarOwner { health: 100.0, ..wounded(4, 5.0) },
        BarOwner { is_driving: true, ..wounded(5, 5.0) },
    ];
    let mut bars = LifeBars::default();

    // Act
    let shown = bars.show(&stand.beat(), &camera(), &cops, 0.0);

    // Assert
    assert_eq!(shown.iter().map(|bar| bar.scale).collect::<Vec<_>>(), [1.0, 0.4]);
}

#[test]
fn life_bars_house_appears_bar_goes_out_after_next_look() {
    // Arrange
    let mut stand = Stand::new(Town::default());
    let mut bars = LifeBars::default();
    bars.show(&stand.beat(), &camera(), &[wounded(1, 30.0)], 0.0);
    stand.town.is_blind = true;

    // Act
    let shown = [199.0, 200.0].map(|now| bars.show(&stand.beat(), &camera(), &[wounded(1, 30.0)], now).len());

    // Assert
    assert_eq!(shown, [1, 0]);
}

#[test]
fn shot_arrow_points_at_shooter_and_fades_in_second() {
    // Arrange
    let mut arrow = ShotArrow::default();
    let before = arrow.look([0.0, 0.0], 0.0);

    // Act
    arrow.struck([10.0, 0.0]);
    let (turn, opacity) = arrow.look([0.0, 0.0], 0.0).unwrap();
    arrow.step(1.1);

    // Assert
    assert!((turn - FRAC_PI_2).abs() < 1e-12 && opacity == 1.0);
    assert_eq!((before, arrow.look([0.0, 0.0], 0.0)), (None, None));
}

#[test]
fn stars_new_level_marks_fresh_ones() {
    // Arrange
    let mut stars = Stars::default();
    stars.show(&Wanted { level: 1, ..Wanted::default() });

    // Act
    stars.show(&Wanted { level: 3, unseen: 4.0, ..Wanted::default() });

    // Assert
    assert_eq!([0, 1, 2, 3].map(|index| stars.star(index)), [(true, false), (true, true), (true, true), (false, false)]);
    assert_eq!((stars.is_lost, stars.label().as_str()), (true, "Розыск: 3 из 5"));
}
