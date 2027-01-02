//! Фон, эхо, машины вокруг, ограничитель и громкость.
#![cfg(not(target_arch = "wasm32"))]

use std::cell::RefCell;
use std::rc::Rc;

use shared::random::SeededRandom;
use sound::city::scape::{Bed, Caller, Roll, SoundPlace, bed_levels};
use sound::city::space::{HALL, HEARING, OPEN, RAYS, Space, SpaceProbe};
use sound::city::{CarMotion, ImpulseShape, Volume, VolumeMemory, car_tone, limit, make_impulse, step_force};

const YARD: Space = Space { yard: 1.0, street: 0.0, open: 0.0, hall: 0.0 };
const STREET: Space = Space { yard: 0.0, street: 1.0, open: 0.0, hall: 0.0 };
const PLACE: SoundPlace =
    SoundPlace { water: 0.0, green: 0.0, road: 0.0, rain: 0.0, winter: false, night: false, height: 0.0, speed: 0.0, space: OPEN };

#[test]
fn bed_levels_every_place_is_led_by_its_own_recording() {
    for (place, expected) in [
        (SoundPlace { road: 1.0, space: STREET, ..PLACE }, Bed::Avenue),
        (SoundPlace { road: 0.4, space: YARD, ..PLACE }, Bed::Yard),
        (SoundPlace { water: 1.0, road: 0.3, ..PLACE }, Bed::Quay),
        (SoundPlace { green: 1.0, ..PLACE }, Bed::Park),
        (SoundPlace { road: 0.5, night: true, ..PLACE }, Bed::Night),
    ] {
        // Act
        let levels = bed_levels(&place);

        // Assert
        let loudest = levels.into_iter().fold(levels[0], |most, one| if one.1 > most.1 { one } else { most });
        assert_eq!(loudest.0, expected, "{levels:?}");
    }
}

#[test]
fn bed_levels_high_in_the_sky_only_wind_is_left() {
    // Act
    let levels = bed_levels(&SoundPlace { water: 1.0, road: 1.0, green: 1.0, height: 400.0, ..PLACE });

    // Assert
    assert!(levels.iter().all(|&(bed, level)| level == if bed == Bed::Wind { 1.0 } else { 0.0 }), "{levels:?}");
}

#[test]
fn bed_levels_metro_in_storm_nothing_from_the_street() {
    // Act
    let levels = bed_levels(&SoundPlace { rain: 1.0, height: f64::INFINITY, space: HALL, ..PLACE });

    // Assert
    assert!(levels.iter().all(|&(_, level)| level == 0.0), "{levels:?}");
}

#[test]
fn roll_no_place_for_gulls_never_calls_them() {
    // Arrange
    let gulls = [Caller { files: &["gull-1"], level: 1.0, every: (1.0, 2.0), distance: (1.0, 2.0), chance: |place| place.water }];
    let mut random = || 0.5;
    let mut roll = Roll::new(&gulls, &mut random);
    let mut cries_in =
        |water: f64| (0..100).map(|_| roll.step(0.1, &SoundPlace { water, height: 2.0, ..PLACE }, &mut random).len()).sum::<usize>();

    // Act
    let (inland, ashore) = (cries_in(0.0), cries_in(1.0));

    // Assert
    assert_eq!((inland, ashore), (0, 6));
}

fn look_around(is_wall: fn(f64, f64) -> bool) -> [f64; RAYS] {
    let mut probe = SpaceProbe::default();
    for _ in 0..3 {
        probe.look(0.0, 0.0, is_wall);
    }
    *probe.look(0.0, 0.0, is_wall)
}

#[test]
fn describe_every_place_sounds_like_itself() {
    type Case = (fn(f64, f64) -> bool, fn(&Space) -> f64);
    let cases: [Case; 3] = [
        (|x, y| x.abs().max(y.abs()) > 12.0, |space| space.yard),
        (|x, _| x.abs() > 15.0, |space| space.street),
        (|_, _| false, |space| space.open),
    ];
    for (is_wall, share) in cases {
        // Arrange
        let distances = look_around(is_wall);

        // Act
        let space = Space::describe(&distances, 0.0);

        // Assert
        assert!(share(&space) > 0.7, "{space:?}");
        assert!((space.yard + space.street + space.open - 1.0).abs() < 1e-6, "{space:?}");
    }
}

#[test]
fn describe_yard_from_high_above_sounds_open() {
    // Act
    let space = Space::describe(&[8.0; RAYS], 60.0);

    // Assert
    assert_eq!(space.open, 1.0);
}

#[test]
fn look_no_walls_hears_to_the_limit() {
    // Act
    let distances = look_around(|_, _| false);

    // Assert
    assert_eq!(distances, [HEARING; RAYS]);
}

#[test]
fn make_impulse_with_delay_starts_later_and_fades() {
    // Arrange
    let shape = ImpulseShape { seconds: 1.0, decay: 0.8, delay: 0.1, bright: 0.6, dark: 0.1, echoes: &[] };

    // Act
    let [left, _] = make_impulse(&shape, 8000.0, &mut SeededRandom::new(1));

    // Assert
    let energy = |from: f64, to: f64| left[(from * 8000.0) as usize..(to * 8000.0) as usize].iter().map(|value| value * value).sum::<f32>();
    assert_eq!(energy(0.0, 0.1), 0.0);
    assert!(energy(0.15, 0.35) > 20.0 * energy(0.65, 0.85));
}

#[test]
fn car_tone_car_drives_away_gets_quieter_and_duller() {
    // Act
    let [near, far] = [4.0, 60.0].map(|distance| car_tone(CarMotion { distance, speed: 12.0, ..CarMotion::default() }));

    // Assert
    assert!(near.roll > 8.0 * far.roll && near.air > 2.0 * far.air);
}

#[test]
fn car_tone_car_passes_by_is_higher_coming_than_leaving() {
    // Act
    let [coming, leaving] =
        [14.0, -14.0].map(|approach| car_tone(CarMotion { distance: 10.0, speed: 14.0, approach, ..CarMotion::default() }));

    // Assert
    assert!(coming.roll_rate > 1.05 * leaving.roll_rate);
}

#[test]
fn car_tone_car_waits_at_lights_only_motor_is_heard() {
    // Act
    let tone = car_tone(CarMotion { distance: 5.0, ..CarMotion::default() });

    // Assert
    assert_eq!(tone.roll, 0.0);
    assert!(tone.motor > 0.1);
}

#[test]
fn step_force_runner_and_stroller_runner_steps_harder() {
    // Act
    let forces = [0.28, 0.8].map(step_force);

    // Assert
    assert_eq!(forces, [1.0, 0.5]);
}

#[test]
fn limit_quiet_and_loud_keeps_quiet_and_never_reaches_one() {
    // Act
    let [quiet, edge, volley, below] = [0.3, 0.7, 2.0, -2.0].map(limit);

    // Assert
    assert_eq!([quiet, edge], [0.3, 0.7]);
    assert!(volley > 0.95 && volley < 1.0 && below == -volley);
}

#[derive(Clone, Default)]
struct Memory(Rc<RefCell<Option<String>>>);

impl VolumeMemory for Memory {
    fn read(&self) -> Option<String> {
        self.0.borrow().clone()
    }

    fn write(&mut self, level: &str) {
        *self.0.borrow_mut() = Some(level.to_owned());
    }
}

#[test]
fn new_volume_saved_level_plays_at_it_or_at_full() {
    for (saved, expected) in [(None, 1.0), (Some("0.4"), 0.4), (Some("0"), 1.0), (Some("7"), 1.0), (Some("мусор"), 1.0)] {
        // Act
        let volume = Volume::new(Memory(Rc::new(RefCell::new(saved.map(str::to_owned)))));

        // Assert
        assert_eq!((volume.is_on(), volume.level()), (true, expected), "{saved:?}");
    }
}

#[test]
fn set_out_of_range_stays_within_it() {
    // Arrange
    let mut volume = Volume::new(Memory::default());

    // Act
    volume.set(1.1);

    // Assert
    assert_eq!((volume.level(), volume.gain()), (1.0, 1.0));
}

#[test]
fn toggle_after_dragging_to_zero_returns_kept_level() {
    // Arrange
    let memory = Memory::default();
    let mut volume = Volume::new(memory.clone());
    volume.set(0.6);
    volume.keep();
    for level in [0.3, 0.05, 0.0] {
        volume.set(level);
    }
    volume.keep();
    let silent = (volume.is_on(), volume.gain());

    // Act
    volume.toggle();

    // Assert
    assert_eq!(silent, (false, 0.0));
    assert_eq!((volume.is_on(), volume.level(), memory.read().as_deref()), (true, 0.6, Some("0.6")));
}

#[test]
fn set_while_muted_turns_sound_on() {
    // Arrange
    let mut volume = Volume::new(Memory::default());
    volume.toggle();

    // Act
    volume.set(0.2);

    // Assert
    assert_eq!((volume.is_on(), volume.level()), (true, 0.2));
}
