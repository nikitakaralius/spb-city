//! Внешность и стойка прохожих: те же проверки, что в `client/tests/engine/crowd-look.test.ts`.

use world::people::accessories::Thing;
use world::people::clips::{Clip, HandSide, HoldLevel};
use world::people::crowd::appearance::Appearance;
use world::people::crowd::companions::make_companions;
use world::people::crowd::pedestrians::PedestrianKind;
use world::people::crowd::person::{People, Person};
use world::people::crowd::stance::choose_stance;

fn describe(mut person: Person, is_winter: bool) -> (PedestrianKind, u32, f64, Clip, Clip) {
    let look = Appearance::describe(&mut person, is_winter, 0.0);
    (look.kind, look.things, look.cut, look.walk_clip, look.stand_clip)
}

/// Внешность без вещей с обычной походкой.
fn plain_look() -> Appearance {
    let look = Appearance::describe(&mut Person::new(0.02, 1.0), false, 0.0);
    Appearance {
        kind: PedestrianKind::Guy,
        walk_clip: Clip::Walk,
        stand_clip: Clip::Stand,
        things: 0,
        briefcase: 0,
        has_jacket: false,
        ..look
    }
}

#[test]
fn describe_in_summer_keeps_look() {
    let look = describe(Person::new(0.12, 1.0), false);
    assert_eq!(look, (PedestrianKind::Lady, 49152, 208.0, Clip::FemaleWalk, Clip::Stand));
}

#[test]
fn describe_in_winter_adds_warm_clothes() {
    let look = describe(Person::new(0.12, 1.0), true);
    assert_eq!(look, (PedestrianKind::Lady, 57348, 20672.0, Clip::FemaleWalk, Clip::Stand));
}

#[test]
fn describe_sitting_leaves_big_things() {
    let look = describe(Person { is_sitting: true, ..Person::new(0.47, 1.0) }, false);
    assert_eq!(look, (PedestrianKind::Lady, 49280, 208.0, Clip::PhoneWalk, Clip::PhoneStand));
}

#[test]
fn describe_on_ice_is_fisher_without_rod() {
    let look = describe(Person { is_ice_fisher: true, ..Person::new(0.8, 1.0) }, true);
    assert_eq!(look, (PedestrianKind::Fisher, 8192, 4416.0, Clip::Walk, Clip::Fish));
}

#[test]
fn describe_short_is_kid() {
    let look = describe(Person::new(0.35, 0.7), false);
    assert_eq!(look, (PedestrianKind::Child, 0, 1164.0, Clip::Run, Clip::Stand));
}

#[test]
fn choose_stance_in_rain_opens_umbrella() {
    // Arrange
    let mut person = Person::new(0.02, 1.0);
    person.steps.amount = 1.0;
    // Act
    let stance = choose_stance(&mut person, &plain_look(), false, 1.0);
    // Assert
    assert_eq!((stance.walk_clip, stance.stand_clip), (Clip::UmbrellaWalk, Clip::UmbrellaStand));
    assert_ne!(stance.parts & Thing::Umbrella.bit(), 0);
}

#[test]
fn choose_stance_holding_child_in_rain_keeps_hand_instead_of_umbrella() {
    // Arrange
    let mut person = Person { hand: Some(HandSide::Left), leads_child: true, ..Person::new(0.02, 1.0) };
    person.steps.amount = 1.0;
    // Act
    let stance = choose_stance(&mut person, &plain_look(), false, 1.0);
    // Assert
    let (walk, stand) = (Clip::HoldWalk(HoldLevel::Parent, HandSide::Left), Clip::HoldStand(HoldLevel::Parent, HandSide::Left));
    assert_eq!((stance.walk_clip, stance.stand_clip), (walk, stand));
    assert_eq!(stance.parts & Thing::Umbrella.bit(), 0);
}

#[test]
fn make_companions_by_roll_brings_child_partner_friends_or_nobody() {
    for (roll, count) in [(0.01, 1), (0.1, 1), (0.35, 2), (0.41, 0)] {
        // Arrange
        let mut people = People::new();
        let leader = people.add(Person { walk_speed: 1.0, ..Person::new(0.5, 1.0) });
        // Act
        let companions = make_companions(&mut people, leader, &mut || roll);
        // Assert
        assert_eq!(companions.len(), count, "жребий {roll}");
        assert_eq!(people.get(leader).unwrap().mate, companions.first().copied());
        assert_eq!(companions.first().is_some_and(|&id| people.get(id).unwrap().is_kid), roll < 0.05);
    }
}
