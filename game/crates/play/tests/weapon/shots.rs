//! Полёт пули, попадания, пятна и метка убийства.

use std::f64::consts::{FRAC_PI_2, PI};

use play::kill::{Kill, KillMark, is_head, reward_of};
use play::shots::*;
use play::weapon::names::WeaponName;
use serde_json::{Value, json};
use shared::js::{atan2, round};
use shared::math::{Vec2, Vec3};
use shared::random::SeededRandom;

use crate::golden::matches_golden;
use crate::rig::{EYE, Height, Man, Rig, Town, man};

const AHEAD: Vec3 = Vec3::new(0.0, 0.0, -1.0);
const DOWN: Vec3 = Vec3::new(0.0, -1.0, 0.0);
const BLOW: Blow = Blow { punch: 4.0, force: 1.0, pellets: 1 };

fn near(actual: f64, expected: f64, gap: f64, about: &str) {
    assert!((actual - expected).abs() < gap, "{about}: {actual} вместо {expected}");
}

fn with_roof(roof: Height) -> Town {
    Town { roof, ..Town::default() }
}

fn wall(y: f64, at: f64) -> f64 {
    if y > at { 20.0 } else { -1.0 }
}

fn river() -> Town {
    Town { roof: |_, _| -9.0, water: true, ground: None, water_level: -2.2, ..Town::default() }
}

fn thing(x: f64, z: f64, radius: f64) -> LooseThing {
    LooseThing { id: BodyId(1), place: Vec3::new(x, 1.72, z), inverse_mass: 1.0, radius }
}

fn car(x: f64, y: f64, yaw: f64, is_bus: bool, remote_height: Option<f64>) -> SolidCar {
    SolidCar { x, y, yaw, is_bus, remote_height }
}

#[test]
fn trace_every_surface_finds_it_at_its_distance() {
    let surfaces: [(&str, Town, Vec3, Option<Surface>, f64); 11] = [
        ("дом", with_roof(|_, y| wall(y, 10.0)), AHEAD, Some(Surface::Stone), 10.0),
        ("далёкий дом", with_roof(|_, y| wall(y, 300.0)), AHEAD, Some(Surface::Stone), 300.0),
        ("дом без крыши", Town { inside: |_, y| y > 10.0, ..Town::default() }, AHEAD, Some(Surface::Stone), 10.0),
        ("земля", Town::default(), DOWN, Some(Surface::Ground), 1.72),
        ("река", river(), DOWN, Some(Surface::Water), 3.92),
        ("река с дном", Town { ground: Some(-1.5), ..river() }, DOWN, Some(Surface::Water), 3.22),
        ("мост", Town { ground: Some(0.5), water: true, ..Town::default() }, DOWN, Some(Surface::Ground), 1.22),
        ("низкая стена", with_roof(|_, y| if y > 10.0 { 1.0 } else { -1.0 }), AHEAD, None, 350.0),
        ("пустота", Town::default(), AHEAD, None, 350.0),
        ("человек перед стеной", Town { men: vec![man(5.0)], ..with_roof(|_, y| wall(y, 10.0)) }, AHEAD, Some(Surface::Person), 4.73),
        ("человек за стеной", Town { men: vec![man(12.0)], ..with_roof(|_, y| wall(y, 10.0)) }, AHEAD, Some(Surface::Stone), 10.0),
    ];
    for (name, town, dir, surface, distance) in surfaces {
        // Arrange
        // Act
        let hit = trace(&town, EYE, dir, Trace::default());

        // Assert
        assert_eq!(hit.surface, surface, "{name}");
        near(hit.distance, distance, 0.01, name);
        near(hit.point.z, EYE.z + dir.z * distance, 0.01, name);
    }
}

#[test]
fn trace_cars_and_buses_have_their_own_size() {
    let cars = [
        (car(0.0, 10.0, FRAC_PI_2, false, None), 1.0, Some(9.1)),
        (car(0.0, 10.0, 0.0, false, None), 1.0, Some(7.8)),
        (car(0.95, 10.0, 0.0, false, None), 1.0, None),
        (car(0.0, 10.0, 0.0, false, None), 1.5, None),
        (car(0.0, 10.0, 0.0, true, None), 2.9, Some(4.1)),
        (car(1.25, 10.0, 0.0, true, None), 1.0, Some(4.1)),
        (car(0.0, 10.0, 0.0, true, None), 3.1, None),
        (car(0.0, 351.0, 0.0, false, None), 1.0, None),
        (car(0.0, 10.0, 0.0, false, Some(5.0)), 1.0, None),
        (car(0.0, 10.0, 0.0, false, Some(0.0)), 1.0, Some(7.8)),
    ];
    for (car, height, distance) in cars {
        // Arrange
        let town = Town { cars: vec![car], ..Town::default() };

        // Act
        let hit = trace(&town, Vec3::new(0.0, height, 0.0), AHEAD, Trace::default());

        // Assert
        assert_eq!(hit.surface, distance.map(|_| Surface::Metal), "{car:?} на высоте {height}");
        near(hit.distance, distance.unwrap_or(RANGE), 0.01, "расстояние");
    }
}

#[test]
fn trace_parked_car_range_and_ignored_people() {
    // Arrange
    let parked = Town { parked: |x, y| if y > 10.0 { [x + 1.0, y] } else { [x, y] }, ..Town::default() };
    let crowd = Town { men: vec![man(3.0)], things: vec![thing(0.0, -5.0, 0.4)], ..with_roof(|_, y| wall(y, 60.0)) };
    let blind = Trace { range: 90.0, sees_people: false, start: 0.0 };

    // Act
    let low = trace(&parked, Vec3::new(0.0, 1.4, 0.0), AHEAD, Trace::default());
    let high = trace(&parked, Vec3::new(0.0, 1.5, 0.0), AHEAD, Trace::default());
    let beyond = trace(&crowd, EYE, AHEAD, Trace { range: 50.0, ..blind });
    let behind = trace(&crowd, EYE, AHEAD, blind);

    // Assert
    assert_eq!([low.surface, high.surface, beyond.surface, behind.surface], [Some(Surface::Metal), None, None, Some(Surface::Stone)]);
    near(beyond.distance, 50.0, 1e-9, "предел");
    near(behind.distance, 60.0, 0.01, "стена за человеком");
}

#[test]
fn trace_things_are_hit_only_when_near_the_ray() {
    let things = [
        (thing(0.0, -5.0, 0.4), 8.0, Surface::Prop),
        (thing(0.0, -5.0, 0.4), 3.0, Surface::Person),
        (thing(0.29, -5.0, 0.4), 8.0, Surface::Person),
        (thing(0.27, -5.0, 0.4), 8.0, Surface::Prop),
        (thing(0.0, -0.2, 0.4), 8.0, Surface::Person),
        (thing(0.11, -5.0, 0.05), 8.0, Surface::Prop),
        (thing(0.0, 5.0, 0.4), 8.0, Surface::Person),
    ];
    for (body, distance, surface) in things {
        // Arrange
        let town = Town { things: vec![body], men: vec![man(distance)], ..Town::default() };

        // Act
        let hit = trace(&town, EYE, AHEAD, Trace::default());

        // Assert
        assert_eq!(hit.surface, Some(surface), "{body:?}");
    }
}

fn metal(distance: f64) -> Hit {
    Hit { surface: Some(Surface::Metal), distance, point: Vec3::new(0.0, 1.0, -distance), body: None, target: None }
}

#[test]
fn strike_metal_is_quieter_far_away_and_for_pellets() {
    for (distance, pellets, loudness) in [(0.5, 1, 0.5), (25.0, 1, 0.25), (0.0, 9, 0.5 / 3.0)] {
        // Arrange
        let mut town = Town::default();

        // Act
        strike(&mut town, &metal(distance), AHEAD, Blow { pellets, ..BLOW }, &mut || 0.5);

        // Assert
        near(town.calls("SN.hit")[0][2].as_f64().expect("громкость"), loudness, 0.01, "громкость");
    }
}

#[test]
fn strike_far_stone_enlarges_particles_up_to_five_times() {
    for (distance, zoom) in [(0.0, 1.0), (9.0, 2.0), (36.0, 5.0), (300.0, 5.0)] {
        // Arrange
        let mut town = Town::default();

        // Act
        strike(&mut town, &Hit { surface: Some(Surface::Stone), ..metal(distance) }, AHEAD, BLOW, &mut || 0.5);

        // Assert
        near(town.calls("DB.emit")[0][9].as_f64().expect("размер") / 0.028, zoom, 1e-9, "размер частиц");
    }
}

#[test]
fn shot_thing_is_pushed_by_its_mass() {
    for (inverse_mass, push) in [(1.0, 5.0), (0.25, 5.0), (0.1, 2.0)] {
        // Arrange
        let town = Town { things: vec![LooseThing { inverse_mass, ..thing(0.0, -5.0, 0.4) }], ..Town::default() };

        // Act
        let rig = Rig::shot(WeaponName::Pistol, town, 0.0);

        // Assert
        let velocity = rig.town.pushes[0].velocity;
        near(velocity.z, -push, 0.01, "вперёд");
        near(velocity.y, push / 4.0, 0.01, "вверх");
    }
}

fn at(distance: f64) -> Town {
    Town { men: vec![man(distance)], ..Town::default() }
}

fn is_down(Man { since, .. }: &Man) -> bool {
    since.is_some()
}

#[test]
fn shot_shotgun_kills_near_and_scares_far() {
    for (distance, is_killed) in [(5.0, true), (20.0, true), (21.0, false), (24.0, false), (49.0, false)] {
        // Arrange
        // Act
        let rig = Rig::shot(WeaponName::Shotgun, at(distance), 0.0);

        // Assert
        assert_eq!(is_down(&rig.town.men[0]), is_killed, "{distance} м");
        assert_eq!(rig.town.witnessed, [(1, usize::from(!is_killed))]);
        assert_eq!(rig.town.panics > 0, !is_killed);
    }
}

#[test]
fn shot_all_pellets_into_person_knocks_down_once() {
    // Arrange
    // Act
    let rig = Rig::shot(WeaponName::Shotgun, at(5.0), 0.0);

    // Assert
    assert_eq!(rig.town.calls("SN.ouch").len(), 1);
    assert_eq!(rig.town.thuds().iter().filter(|thud| **thud == "box").count(), 1);
}

#[test]
fn shot_tough_man_takes_damage_and_stands() {
    for (name, distance, damage) in [
        (WeaponName::Rifle, 5.0, 18.0),
        (WeaponName::Pistol, 5.0, 22.0),
        (WeaponName::Pistol, 60.0, 8.0),
        (WeaponName::Shotgun, 5.0, 126.0),
        (WeaponName::Shotgun, 15.0, 65.0),
    ] {
        // Arrange
        // Act
        let rig = Rig::shot(name, Town { health: Some(1000.0), ..at(distance) }, 0.0);

        // Assert
        assert_eq!((&rig.town.damage[..], is_down(&rig.town.men[0])), (&[damage][..], false));
        assert_eq!(rig.town.witnessed, [(1, 1)]);
    }
}

#[test]
fn shot_tough_man_out_of_health_falls() {
    // Arrange
    // Act
    let rig = Rig::shot(WeaponName::Rifle, Town { health: Some(1.0), ..at(5.0) }, 0.0);

    // Assert
    assert_eq!((is_down(&rig.town.men[0]), rig.town.witnessed), (true, vec![(1, 0)]));
}

#[test]
fn shot_other_player_bleeds_but_stands_and_police_does_not_care() {
    // Arrange
    let kind = TargetKind::Player { is_metal: false };
    let guest = Target { id: PersonId(7), kind, x: 0.0, z: -6.0, bottom: 0.0, height: 1.84, is_down: false, is_grazed: false };

    // Act
    let mut rig = Rig::shot(WeaponName::Shotgun, Town { guest: Some(guest), ..Town::default() }, 0.0);

    // Assert
    let reports = rig.gun.take_reports();
    assert!(reports[0].hits.iter().all(|hit| hit.target.is_some_and(|target| target.id == PersonId(7))));
    assert!(rig.town.witnessed.is_empty() && !rig.town.calls("DB.emit").is_empty());
}

#[test]
fn shot_person_near_wall_stains_wall_facing_shooter() {
    // Arrange
    let town = Town { men: vec![man(5.0)], ..with_roof(|_, y| wall(y, 7.0)) };

    // Act
    let mut rig = Rig::shot(WeaponName::Pistol, town, 0.0);

    // Assert
    let walls = rig.town.pools.walls(rig.town.time);
    assert_eq!(walls.len(), 7);
    for [[_, _, z, _], [_, _, nx, nz]] in walls {
        near(z, -6.96, 0.06, "место");
        near(nx, 0.0, 0.01, "нормаль x");
        near(nz, 1.0, 0.01, "нормаль z");
    }
    rig.town.pools.step(rig.town.time + 120.0);
    assert!(rig.town.pools.walls(rig.town.time).is_empty());
}

#[test]
fn shot_person_far_from_wall_or_down_leaves_wall_clean() {
    // Arrange
    let far = Town { men: vec![man(5.0)], ..with_roof(|_, y| wall(y, 12.0)) };
    let low = Town { men: vec![man(5.0)], ..with_roof(|_, y| wall(y, 7.0)) };

    // Act
    let rigs = [Rig::shot(WeaponName::Pistol, far, 0.0), Rig::shot(WeaponName::Pistol, low, atan2(0.3 - 1.72, 7.0))];

    // Assert
    for rig in rigs {
        assert!(is_down(&rig.town.men[0]) && rig.town.pools.walls(rig.town.time).is_empty());
    }
}

fn spots(list: &[Instance]) -> Value {
    let round = |value: f64| f64::from(value as f32) + 0.0;
    let spot = |[[x, y, z, size], [seed, packed, nx, nz]]: &Instance| {
        json!({ "at": [round(*x), round(*y), round(*z)], "size": round(*size), "seed": round(*seed), "packed": round(*packed),
            "normal": [round(*nx), round(*nz)] })
    };
    list.iter().map(spot).collect()
}

#[test]
fn pools_several_spots_over_time_look_as_before() {
    // Arrange
    let (mut pools, mut random, mut time) = (Pools::default(), SeededRandom::new(1), 100.0);
    for i in 0..4 {
        let step = f64::from(i);
        let normal = (i % 2 == 1).then_some(Vec2::new(0.6, 0.8));
        let spill = Spill { x: step, y: 0.0, z: step * 2.0, size: 0.3 + step * 0.1, grow: 1.0 + step, normal, delay: step * 0.5 };
        pools.add(spill, time, &mut random);
    }

    // Act
    let seen: Value = (0..6)
        .map(|_| {
            time += 0.7;
            pools.step(time);
            json!({ "floor": spots(&pools.floor(time)), "walls": spots(&pools.walls(time)) })
        })
        .collect();

    // Assert
    matches_golden("world/pools-growth", &seen);
}

#[test]
fn pools_more_than_limit_keep_newest() {
    // Arrange
    let mut pools = Pools::default();

    // Act
    for i in 0..245 {
        pools.add(Spill { x: f64::from(i), y: 0.2, z: -3.0, size: 1.0, grow: 5.0, normal: None, delay: 0.0 }, 100.0, &mut || 0.5);
    }

    // Assert
    let floor = pools.floor(101.0);
    assert_eq!((floor.len(), floor[0][0][0], floor[239][0][0]), (240, 5.0, 244.0));
}

fn kill(name: &str, is_head: bool, distance: f64) -> Kill {
    Kill { name: name.to_owned(), is_officer: false, is_head, distance }
}

#[test]
fn reward_of_head_from_afar_pays_more() {
    // Arrange
    let officer = Kill { is_officer: true, ..Kill::default() };

    // Act
    let rewards = [kill("Аня", false, 0.0), kill("Аня", true, 120.4), officer].map(|kill| reward_of(&kill));

    // Assert
    assert_eq!(rewards.each_ref().map(|reward| reward.points), [100, 150, 50]);
    assert_eq!([&rewards[0].details[..], &rewards[1].details], ["", "В голову · 120 м"]);
}

#[test]
fn is_head_only_top_of_body() {
    // Arrange
    let target =
        Target { id: PersonId(1), kind: TargetKind::Crowd, x: 0.0, z: 0.0, bottom: 5.0, height: 1.8, is_down: false, is_grazed: false };
    let hit = |height| Hit { point: Vec3::new(0.0, height, 0.0), target: Some(target), ..metal(1.0) };

    // Act
    let heads = [is_head(&hit(6.7)), is_head(&hit(6.2)), is_head(&metal(1.0))];

    // Assert
    assert_eq!(heads, [true, false, false]);
}

#[test]
fn kill_mark_row_sums_points_and_pause_starts_anew() {
    // Arrange
    let mut mark = KillMark::default();

    // Act
    mark.show(&kill("Аня", false, 0.0), 1000.0);
    mark.show(&kill("Боря", true, 0.0), 1500.0);
    let row = mark.clone();
    mark.show(&kill("Вася", false, 0.0), 6500.0);

    // Assert
    assert_eq!((&row.skulls[..], row.points, &row.name[..]), (&[false, true][..], 225, "Боря"));
    assert_eq!((row.is_shown(4000.0), row.is_shown(4101.0)), (true, false));
    assert_eq!((mark.skulls.len(), mark.points), (1, 100));
}

#[test]
fn wall_normal_diagonal_wall_looks_out() {
    // Arrange
    let town = with_roof(|x, y| if x + y > 10.0 { 20.0 } else { -1.0 });

    // Act
    let normal = wall_normal(&town, Vec3::new(4.95, 1.0, -4.95)).expect("стена рядом");

    // Assert
    assert_eq!(round(atan2(normal.y, normal.x) * 180.0 / PI), 135.0);
}
