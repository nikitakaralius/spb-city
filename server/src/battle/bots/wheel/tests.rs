use std::f32::consts::FRAC_PI_2;

use super::*;
use crate::battle::bots::field::{Buckets, Deck, Field, bounds_of};
use crate::protocol::Mode;
use crate::random::Dice;
use crate::wire::Angle;

fn driver(y: f32, speed: f32) -> (Bot, Ride) {
    let mut bot = Bot::new(1, &mut Dice::new(3));
    bot.mode = Mode::Car;
    bot.place = Point::new(16.0, y);
    bot.height = 0.15;
    bot.yaw = 0.0;
    (
        bot,
        Ride {
            vy: speed,
            ..Ride::default()
        },
    )
}

fn step(field: Field, cars: Vec<&Parked>, from: f32, speed: f32) -> (Bot, Ride) {
    let (mut bot, mut ride) = driver(from, speed);
    let wheel = Wheel {
        ground: &Ground::new(field),
        streets: &Streets::new(&[]),
    };
    wheel.step(
        &mut bot,
        &mut ride,
        0.05,
        &Traffic {
            cars,
            ..Traffic::default()
        },
        None,
    );
    (bot, ride)
}

#[test]
fn curbside_car_stops_both_bumpers_across_bucket_edges() {
    // Кузов достаёт до соседнего квадрата, а центр ещё не в нём.
    for (from, speed, target) in [(22.5, 18.0, 27.2), (25.5, -18.0, 20.8)] {
        let field = Field::vacant(32).with_still(Point::new(16.0, target), 0.0);
        assert!(field.stills.at(Point::new(16.0, from + speed * 0.05)).is_empty());
        let (bot, ride) = step(field, vec![], from, speed);
        assert_eq!(bot.place.y, from);
        assert_eq!((ride.vx, ride.vy, ride.spin), (0.0, 0.0, 0.0));
    }
}

#[test]
fn empty_and_occupied_cars_block_with_their_side_but_not_across_floors() {
    fn advance(cars: Vec<&Parked>) -> f32 {
        step(Field::vacant(32), cars, 20.0, 18.0).0.place.y
    }
    for driver in [0, 2] {
        let mut other = Parked {
            number: 2,
            driver,
            x: 18.7,
            y: 23.6,
            height: 0.15,
            yaw: Angle(FRAC_PI_2),
        };
        assert_eq!(advance(vec![&other]), 20.0);
        other.height = 5.0;
        assert!(advance(vec![&other]) > 20.8);
        assert!(advance(vec![]) > 20.8);
    }
}

#[test]
fn reverse_out_of_an_overlap_and_pass_close_beside_a_car() {
    let near = |x| Field::vacant(32).with_still(Point::new(x, 24.0), 0.0);
    assert!(step(near(16.0), vec![], 20.0, -4.0).0.place.y < 20.0);
    assert_eq!(step(near(16.0), vec![], 20.0, 4.0).0.place.y, 20.0);
    for x in [14.1, 17.9, 42.0] {
        assert!(step(near(x), vec![], 20.0, 18.0).0.place.y > 20.8);
    }
}

#[test]
fn cars_below_a_bridge_leave_its_deck_clear() {
    let mut field = Field::vacant(32).with_still(Point::new(16.0, 24.6), 0.0);
    let deck = Deck {
        from: Point::new(16.0, 5.0),
        to: Point::new(16.0, 40.0),
        low: 5.0,
        high: 5.0,
        half: 4.0,
    };
    field.decks = Buckets::new([deck].into_iter(), |d| bounds_of(d.from, d.to, d.half));
    let wheel = Wheel {
        ground: &Ground::new(field),
        streets: &Streets::new(&[]),
    };
    let (mut bot, mut ride) = driver(20.0, 18.0);
    bot.height = 5.15;
    wheel.step(&mut bot, &mut ride, 0.05, &Traffic::default(), None);
    assert!(bot.place.y > 20.8);
}

#[test]
fn turning_the_corner_of_the_body_into_a_parked_car_is_blocked() {
    for side in [-1.0, 1.0] {
        let field = Field::vacant(32).with_still(Point::new(16.0 + side * 1.92, 22.0), 0.0);
        let wheel = Wheel {
            ground: &Ground::new(field),
            streets: &Streets::new(&[]),
        };
        let (mut bot, mut ride) = driver(20.0, 0.0);
        ride.spin = side * 1.2;
        wheel.roll(&mut bot, &mut ride, 0.05, &[]);
        assert_eq!((bot.yaw, ride.spin), (0.0, 0.0));
        ride.spin = -side * 1.2;
        wheel.roll(&mut bot, &mut ride, 0.05, &[]);
        assert!(bot.yaw * side < 0.0);
    }
}

#[test]
fn a_long_tick_cannot_skip_a_parked_car() {
    let field = Field::vacant(32).with_still(Point::new(16.0, 27.2), 0.0);
    let wheel = Wheel {
        ground: &Ground::new(field),
        streets: &Streets::new(&[]),
    };
    let (mut bot, mut ride) = driver(20.0, 21.0);
    wheel.step(&mut bot, &mut ride, 0.6, &Traffic::default(), None);
    assert!((21.0..=27.2 - 4.35).contains(&bot.place.y));
    assert_eq!(ride.vy, 0.0);
}
