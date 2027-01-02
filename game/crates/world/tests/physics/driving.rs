//! Гараж, места в салоне и круг, который выталкивают из стен и машин.

use std::f64::consts::{FRAC_PI_2, PI};

use shared::driving::vehicles::vehicles;
use world::physics::contacts::{Contacts, Hit};
use world::physics::driving::{CabinPose, Crew, Garage, NewVehicle, Occupant};

const CAR: CabinPose = CabinPose { x: 24.0, y: -8.0, height: 0.15, yaw: 0.0 };

fn pushed(contacts: &Contacts, x: f64, y: f64) -> (Hit, [f64; 2]) {
    let pressed = contacts.press(x, y, 1.0);
    (pressed.hit, pressed.push.map(|push| (push * 1e6).round() / 1e6))
}

#[test]
fn touching_full_cabin_finds_only_person_it_belongs_to() {
    for model in 0..vehicles().len() {
        for yaw in [0.0, FRAC_PI_2, PI, -FRAC_PI_2] {
            // Arrange
            let rows = (0..5).map(|seat| Occupant { id: seat as i32 + 1, driver: 1, seat, model }).collect();
            let mut crew = Crew { rows, ..Crew::default() };

            // Act
            crew.project([(1, CabinPose { yaw, ..CAR })]);

            // Assert
            assert_eq!(crew.bodies.len(), 5);
            for body in &crew.bodies {
                for part in [body.head, body.chest, body.knees] {
                    let touched = crew.touching([part.x, part.y], part.height, 0.0, 0.005);
                    assert_eq!(touched.iter().map(|found| found.who.id).collect::<Vec<_>>(), [body.who.id]);
                }
            }
            assert!(crew.touching([CAR.x, CAR.y], 3.0, 0.0, 0.2).is_empty());
        }
    }
}

#[test]
fn project_car_without_known_seats_has_driver() {
    // Arrange
    let mut crew = Crew::default();

    // Act
    crew.project([(7, CAR)]);

    // Assert
    assert_eq!(crew.bodies.iter().map(|body| (body.who.driver, body.who.seat)).collect::<Vec<_>>(), [(7, 0)]);
}

#[test]
fn select_another_vehicle_needs_room_and_own_cabin() {
    // Arrange
    let next = &vehicles()[1];
    let select = |is_shared, is_blocked| {
        let mut garage = Garage::default();
        let answer = garage.select(next, is_shared, |_| is_blocked);
        (answer, garage.model())
    };

    // Act
    let answers = [select(false, false), select(true, false), select(false, true)];

    // Assert
    assert_eq!(answers, [(NewVehicle::Changed, 1), (NewVehicle::SharedCabin, 0), (NewVehicle::NoRoom, 0)]);
}

#[test]
fn press_circle_pushes_out_of_wall_post_and_box() {
    // Arrange
    let mut contacts = Contacts::default();
    contacts.add_wall([-5.0, 0.0, 5.0, 0.0]);
    contacts.add_box([50.0, 0.0], FRAC_PI_2, [2.0, 1.0], Hit::Car(None));

    // Act
    let answers = [(0.0, 0.25), (0.0, 1.5), (52.5, 0.0), (50.0, 1.75)].map(|(x, y)| pushed(&contacts, x, y));

    // Assert
    let expected = [(Hit::Solid, [0.0, 0.75]), (Hit::Nothing, [0.0, 0.0]), (Hit::Car(None), [0.5, 0.0]), (Hit::Car(None), [0.0, 0.25])];
    assert_eq!(answers, expected);
}
