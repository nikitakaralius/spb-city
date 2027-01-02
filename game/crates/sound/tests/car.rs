//! Машина игрока и аварии: что просит сыграть и с какой громкостью.
#![cfg(not(target_arch = "wasm32"))]

mod stand;

use std::collections::BTreeSet;

use serde_json::Value;
use shared::random::SeededRandom;
use sound::car::{CarSound, CrashSound, Earshot, HeardDrive, Rolling};
use sound::graph::Gain;
use sound::graph::journal::{Circle, Kind};
use sound::graph::{FilterKind, Press};
use stand::{Played, Shelves, Stand, assert_golden, golden};

const LOOPS: [(&str, f64); 5] = [("horn", 0.19), ("slide", 0.5258), ("handbrakeSlide", 3.77583), ("burnout", 5.07583), ("road", 7.22583)];
const ROLLING: Rolling = Rolling { speed: 0.0, slide: 0.0, spin: 0.0, braking: false, wet: 0.0 };
const QUIET: HeardDrive = HeardDrive { rolling: ROLLING, rpm: 900.0, load: 0.0, honk: false, inside: false };
const DRIFT: Rolling = Rolling { speed: 20.0, slide: 0.8, ..ROLLING };

const fn rolling(rolling: Rolling) -> HeardDrive {
    HeardDrive { rolling, ..QUIET }
}

struct Drive {
    stand: Stand,
    car: CarSound,
    random: SeededRandom,
}

impl Drive {
    fn new(shelves: Shelves) -> Self {
        let stand = Stand::new(shelves);
        let car = CarSound::new(&stand.context, stand.context.destination(), &stand.files);
        Self { stand, car, random: SeededRandom::new(1) }
    }

    fn ready() -> Self {
        Self::new(Shelves::default())
    }

    /// Мотор заведён десять секунд назад.
    fn warm() -> Self {
        let mut drive = Self::ready();
        drive.start();
        drive.stand.go_to(10.0);
        drive
    }

    fn start(&mut self) {
        self.car.start(&mut self.random);
    }

    fn motor(&self) -> usize {
        self.stand.last(|kind| *kind == Kind::Motor)
    }

    fn rpm_and_load(&self) -> (f64, f64) {
        let journal = self.stand.journal();
        let params = &journal.nodes[&self.motor()].params;
        (params[0].goal(), params[1].goal())
    }

    fn clips(&self, name: &str) -> Vec<Played> {
        self.stand.played().into_iter().filter(|clip| clip.name.starts_with(name)).collect()
    }

    fn loop_of(&self, name: &str) -> Played {
        let at = LOOPS.iter().find(|one| one.0 == name).unwrap().1;
        self.clips("car-loops").into_iter().find(|clip| clip.offset() == at).unwrap()
    }

    fn loudness(&self, node: usize, output: usize) -> f64 {
        self.stand.read(|journal| journal.loudness(node, output))
    }

    fn tone(&self, node: usize) -> f64 {
        self.stand.read(|journal| journal.tone(node, 0))
    }

    fn noise(&self, name: &str, heard: HeardDrive) -> f64 {
        self.car.update(&heard);
        self.loudness(self.loop_of(name).node, 0)
    }
}

#[test]
fn new_car_all_files_present_asks_for_them_once() {
    // Act
    let drive = Drive::ready();

    // Assert
    let mut asked = drive.stand.asked.borrow().clone();
    asked.sort();
    let wanted = [
        "car-engine.json",
        "car-engine.m4a",
        "car-gear-1.m4a",
        "car-gear-2.m4a",
        "car-gear-3.m4a",
        "car-gear-4.m4a",
        "car-handbrake.m4a",
        "car-loops.json",
        "car-loops.m4a",
        "car-start.m4a",
    ];
    assert_eq!(asked, wanted);
}

#[test]
fn start_not_everything_loaded_stays_silent() {
    for shelves in [Shelves { is_late: true, ..Shelves::default() }, Shelves { missing: vec!["car-loops.json"], ..Shelves::default() }] {
        // Arrange
        let mut drive = Drive::new(shelves);

        // Act
        drive.start();

        // Assert
        assert!(!drive.car.is_running());
        assert!(drive.stand.played().is_empty());
    }
}

#[test]
fn start_loaded_runs_motor_loops_and_ignition_once() {
    // Arrange
    let mut drive = Drive::ready();

    // Act
    drive.start();
    drive.start();

    // Assert
    let loops = drive.clips("car-loops");
    assert!(drive.car.is_running() && loops.iter().all(Played::is_looped));
    assert_eq!(loops.iter().map(Played::offset).collect::<Vec<_>>(), LOOPS.map(|one| one.1));
    assert_eq!(drive.clips("car-start").len(), 1);
    assert_eq!(drive.stand.read(|journal| journal.nodes.values().filter(|node| node.kind == Kind::Motor).count()), 1);
}

#[test]
fn start_loops_repeat_only_their_part_of_recording() {
    // Arrange
    let mut drive = Drive::ready();

    // Act
    drive.start();

    // Assert
    let Kind::Source { circle, .. } = drive.loop_of("burnout").story.kind else { panic!("не запись") };
    assert_eq!(circle, Some(Circle { from: 5.07583, to: 5.07583 + 1.95 }));
}

#[test]
fn start_ignition_motor_fades_in_after_starter() {
    // Arrange
    let mut drive = Drive::ready();
    drive.stand.go_to(5.0);

    // Act
    drive.start();

    // Assert
    let journal = drive.stand.journal();
    let path = journal.path(drive.motor(), 0);
    let fading = path.iter().find(|node| node.kind == Kind::Gain && node.params[0].plans.len() == 2).unwrap();
    assert_eq!(fading.params[0].plans.iter().map(sound::graph::journal::Event::at).collect::<Vec<_>>(), [5.0, 5.4]);
    assert_eq!(fading.params[0].goal(), 1.0);
}

#[test]
fn update_after_start_motor_revs_by_its_age() {
    for (age, rpm) in [(0.0, 1000.0), (0.45, 2150.0), (0.75, 3500.0), (2.4, 1300.0), (2.7, 1100.0), (3.5, 900.0)] {
        // Arrange
        let mut drive = Drive::ready();
        drive.start();
        drive.stand.go_to(age);

        // Act
        drive.car.update(&QUIET);

        // Assert
        assert!((drive.rpm_and_load().0 - rpm).abs() < 1e-6, "{age}: {}", drive.rpm_and_load().0);
    }
}

#[test]
fn update_gas_during_ignition_takes_higher_rpm() {
    // Arrange
    let mut drive = Drive::ready();
    drive.start();
    drive.stand.go_to(0.75);

    // Act
    drive.car.update(&HeardDrive { rpm: 5000.0, ..QUIET });

    // Assert
    assert_eq!(drive.rpm_and_load().0, 5000.0);
}

#[test]
fn update_not_running_changes_nothing() {
    // Arrange
    let drive = Drive::ready();

    // Act
    drive.car.update(&HeardDrive { honk: true, ..QUIET });

    // Assert
    assert!(drive.stand.read(|journal| journal.nodes.values().flat_map(|node| &node.params).all(|param| param.plans.is_empty())));
}

#[test]
fn update_load_is_passed_to_motor_within_limits() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let seen = [-1.0, 0.4, 3.0].map(|load| {
        drive.car.update(&HeardDrive { load, ..QUIET });
        drive.rpm_and_load().1
    });

    // Assert
    assert_eq!(seen, [0.0, 0.4, 1.0]);
}

#[test]
fn shift_up_and_down_releases_throttle_for_a_moment() {
    for (is_up, pause) in [(true, 0.2), (false, 0.1)] {
        // Arrange
        let mut drive = Drive::warm();
        drive.car.shift(is_up, &mut drive.random);

        // Act
        let loads = [pause - 0.01, pause + 0.01].map(|time| {
            drive.stand.go_to(10.0 + time);
            drive.car.update(&HeardDrive { load: 1.0, ..QUIET });
            drive.rpm_and_load().1
        });

        // Assert
        assert_eq!(loads, [0.0, 1.0]);
    }
}

#[test]
fn shift_many_times_never_repeats_previous_click() {
    // Arrange
    let mut drive = Drive::warm();

    // Act
    for _ in 0..40 {
        drive.car.shift(true, &mut drive.random);
    }

    // Assert
    let names: Vec<String> = drive.clips("car-gear").into_iter().map(|clip| clip.name).collect();
    assert_eq!((names.len(), names.iter().collect::<BTreeSet<_>>().len()), (40, 4));
    assert!(names.windows(2).all(|pair| pair[0] != pair[1]));
}

#[test]
fn handbrake_loaded_plays_click_with_slightly_random_speed() {
    // Arrange
    let mut drive = Drive::warm();

    // Act
    for _ in 0..20 {
        drive.car.handbrake(&mut drive.random);
    }

    // Assert
    let rates: Vec<f64> = drive.clips("car-handbrake").iter().map(Played::rate).collect();
    assert!(rates.len() == 20 && rates.iter().all(|rate| (0.96..=1.04).contains(rate)));
    assert!(rates.iter().map(|rate| rate.to_bits()).collect::<BTreeSet<_>>().len() > 10);
}

#[test]
fn handbrake_not_loaded_is_silent() {
    // Arrange
    let mut drive = Drive::new(Shelves { is_late: true, ..Shelves::default() });

    // Act
    drive.car.handbrake(&mut drive.random);

    // Assert
    assert!(drive.stand.played().is_empty());
}

#[test]
fn update_inside_mutes_street_and_raises_intake() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let [street, cabin] = [false, true].map(|inside| {
        drive.car.update(&HeardDrive { inside, load: 1.0, ..QUIET });
        [drive.loudness(drive.motor(), 0), drive.loudness(drive.motor(), 1), drive.tone(drive.motor())]
    });

    // Assert
    assert!(cabin[0] < street[0] && cabin[1] > street[1] && cabin[2] < street[2], "{street:?} {cabin:?}");
}

#[test]
fn start_exhaust_has_brighter_bark_than_intake() {
    // Arrange
    let mut drive = Drive::ready();
    drive.start();

    // Act
    let journal = drive.stand.journal();
    let barks = [0, 1].map(|output| {
        let path = journal.path(drive.motor(), output);
        let barks = path.iter().filter(|node| node.kind == Kind::Filter(FilterKind::Highshelf));
        barks.map(|node| (node.params[0].value, node.params[2].value)).collect::<Vec<_>>()
    });

    // Assert
    assert_eq!(barks, [vec![(250.0, 5.0)], vec![]]);
}

#[test]
fn update_more_load_opens_engine_tone() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let [coasting, pulling] = [0.0, 1.0].map(|load| {
        drive.car.update(&HeardDrive { load, ..QUIET });
        drive.tone(drive.motor())
    });

    // Assert
    assert!((coasting - 2100.0).abs() < 1e-6 && (pulling - 3450.0).abs() < 1e-6, "{coasting} {pulling}");
}

#[test]
fn update_calm_ride_has_no_tyre_noise() {
    // Arrange
    let drive = Drive::warm();
    let calm = rolling(Rolling { speed: 15.0, slide: 0.2, spin: 0.2, ..ROLLING });

    // Act
    let levels = ["slide", "handbrakeSlide", "burnout", "horn"].map(|name| drive.noise(name, calm));

    // Assert
    assert_eq!(levels, [0.0; 4]);
}

#[test]
fn update_drift_screams_louder_when_braking() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let [free, braking] = [false, true].map(|braking| drive.noise("slide", rolling(Rolling { braking, ..DRIFT })));

    // Assert
    assert!(free > 0.3 && braking > free);
}

#[test]
fn update_slide_on_spot_is_silent() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let level = drive.noise("slide", rolling(Rolling { slide: 1.0, braking: true, ..ROLLING }));

    // Assert
    assert_eq!(level, 0.0);
}

#[test]
fn update_wet_road_quiets_tyres_and_raises_road() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let [dry, wet] = [0.0, 1.0].map(|wet| ["slide", "road"].map(|name| drive.noise(name, rolling(Rolling { wet, ..DRIFT }))));

    // Assert
    assert!((wet[0] / dry[0] - 0.35).abs() < 1e-9 && wet[1] > dry[1] * 1.3);
}

#[test]
fn update_wheelspin_at_start_sounds_until_car_gains_speed() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let [standing, fast] = [0.0, 10.0].map(|speed| drive.noise("burnout", rolling(Rolling { spin: 1.0, speed, ..ROLLING })));

    // Assert
    assert!(standing > 0.1 && fast == 0.0);
}

#[test]
fn update_faster_ride_raises_road_noise() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let levels = [0.0, 10.0, 20.0, 32.0, 60.0].map(|speed| drive.noise("road", rolling(Rolling { speed, ..ROLLING })));

    // Assert
    assert!(levels[0] == 0.0 && levels[..4].windows(2).all(|pair| pair[1] > pair[0]) && levels[4] == levels[3], "{levels:?}");
}

#[test]
fn update_honk_sounds_while_pressed() {
    // Arrange
    let drive = Drive::warm();

    // Act
    let [street, cabin, released] =
        [(true, false), (true, true), (false, false)].map(|(honk, inside)| drive.noise("horn", HeardDrive { honk, inside, ..QUIET }));

    // Assert
    assert!(street > cabin && cabin > 0.0 && released == 0.0);
}

#[test]
fn update_typical_states_mix_as_before() {
    // Arrange
    let drive = Drive::warm();
    let states = [
        QUIET,
        HeardDrive { rpm: 4000.0, load: 1.0, rolling: Rolling { speed: 3.0, spin: 0.7, slide: 0.5, ..ROLLING }, ..QUIET },
        HeardDrive { rpm: 3000.0, load: 0.3, rolling: Rolling { speed: 22.0, ..ROLLING }, inside: true, ..QUIET },
        HeardDrive { rpm: 5000.0, load: 0.8, rolling: Rolling { speed: 9.0, slide: 0.45, spin: 0.4, ..ROLLING }, ..QUIET },
        HeardDrive { rpm: 2500.0, rolling: Rolling { speed: 12.0, slide: 0.6, spin: 0.5, braking: true, wet: 0.6 }, ..QUIET },
        HeardDrive {
            rpm: 1500.0,
            rolling: Rolling { speed: 4.0, slide: 0.7, spin: 0.9, braking: true, ..ROLLING },
            inside: true,
            honk: true,
            ..QUIET
        },
    ];
    let wanted = golden("car/sound-mix");
    assert_eq!(wanted.as_array().unwrap().len(), states.len());
    for (state, wanted) in states.iter().zip(wanted.as_array().unwrap()) {
        // Act
        drive.car.update(state);

        // Assert
        let (motor, (rpm, load)) = (drive.motor(), drive.rpm_and_load());
        let engine = [rpm, load, drive.loudness(motor, 0), drive.loudness(motor, 1), drive.tone(motor)];
        let wanted_engine = [&wanted["motor"]["rpm"], &wanted["motor"]["load"], &wanted["exhaust"], &wanted["intake"], &wanted["tone"]];
        assert_golden(&engine, &wanted_engine, &wanted["name"].to_string());
        for ((name, _), wanted) in LOOPS.iter().zip(wanted["noises"].as_array().unwrap()) {
            let noise = drive.loop_of(name);
            assert_eq!(wanted[0], *name);
            assert_golden(
                &[drive.loudness(noise.node, 0), drive.tone(noise.node), noise.rate()],
                &[&wanted[1], &wanted[2], &wanted[3]],
                name,
            );
        }
    }
}

#[test]
fn mute_after_update_silences_everything() {
    // Arrange
    let drive = Drive::warm();
    drive.car.update(&HeardDrive { honk: true, ..QUIET });

    // Act
    drive.car.mute();

    // Assert
    assert_eq!([drive.loudness(drive.loop_of("horn").node, 0), drive.loudness(drive.motor(), 0)], [0.0; 2]);
    assert!(drive.car.is_running());
}

#[test]
fn stop_running_fades_out_then_ends_motor() {
    // Arrange
    let mut drive = Drive::warm();
    drive.car.update(&HeardDrive { honk: true, ..QUIET });

    // Act
    drive.car.stop();

    // Assert
    let stopped = |node: usize| drive.stand.read(|journal| journal.nodes[&node].stopped);
    assert!(!drive.car.is_running());
    assert_eq!(drive.rpm_and_load(), (260.0, 0.0));
    assert_eq!([drive.loudness(drive.motor(), 0), drive.loudness(drive.loop_of("horn").node, 0)], [0.0; 2]);
    assert_eq!(stopped(drive.motor()), Some(10.9));
    assert!(drive.clips("car-loops").iter().all(|clip| stopped(clip.node) == Some(10.5)));
}

#[test]
fn stop_not_running_does_nothing() {
    // Arrange
    let mut drive = Drive::ready();

    // Act
    drive.car.stop();
    drive.car.stop();

    // Assert
    assert!(!drive.car.is_running());
}

#[test]
fn start_after_stop_runs_new_motor_with_ignition() {
    // Arrange
    let mut drive = Drive::warm();
    let first = drive.motor();
    drive.car.stop();

    // Act
    drive.start();
    drive.stand.go_to(10.75);
    drive.car.update(&QUIET);

    // Assert
    assert!(drive.motor() != first && drive.car.is_running());
    assert!((drive.rpm_and_load().0 - 3500.0).abs() < 1e-6);
}

struct Street {
    stand: Stand,
    crash: CrashSound,
    random: SeededRandom,
}

impl Street {
    fn new(shelves: Shelves) -> Self {
        let stand = Stand::new(shelves);
        let output: Gain = stand.context.gain(1.0);
        output.connect(stand.context.destination());
        Self { crash: CrashSound::new(&stand.context, &output, &stand.files), stand, random: SeededRandom::new(1) }
    }

    fn listen(&mut self, power: f64, ear: Earshot) -> Vec<Played> {
        let before = self.stand.played().len();
        self.crash.hit(power, ear, &mut self.random);
        self.stand.played().split_off(before)
    }

    fn loudness(&self, clip: &Played) -> f64 {
        self.stand.read(|journal| journal.loudness(clip.node, 0))
    }

    fn tone(&self, clip: &Played) -> f64 {
        self.stand.read(|journal| journal.tone(clip.node, 0))
    }
}

const NEAR: Earshot = Earshot { nearness: 1.0, side: 0.0 };

fn layers(clips: &[Played]) -> Vec<&str> {
    clips.iter().map(|clip| clip.name.trim_start_matches("crash-").split('-').next().unwrap()).collect()
}

#[test]
fn new_crash_all_files_present_starts_silent_skid() {
    // Act
    let street = Street::new(Shelves::default());

    // Assert
    let skid = &street.stand.played()[0];
    assert_eq!(street.stand.asked.borrow().len(), 14);
    assert_eq!(
        (skid.name.as_str(), skid.at(), skid.offset(), skid.is_looped(), street.loudness(skid)),
        ("car-loops", 0.0, 0.5258, true, 0.0)
    );
}

#[test]
fn hit_glass_is_missing_plays_the_rest() {
    // Arrange
    let mut street = Street::new(Shelves { missing: vec!["crash-glass-1", "crash-glass-2", "crash-glass-3"], ..Shelves::default() });

    // Act
    let clips = street.listen(1.0, NEAR);

    // Assert
    assert_eq!(layers(&clips), ["big", "mid", "big"]);
}

#[test]
fn hit_before_loaded_is_silent() {
    // Arrange
    let mut street = Street::new(Shelves { is_late: true, ..Shelves::default() });

    // Act
    let clips = street.listen(1.0, NEAR);

    // Assert
    assert!(clips.is_empty());
}

#[test]
fn hit_every_power_plays_its_layers() {
    let cases: [(f64, &[&str]); 3] = [(0.35, &["big", "mid"]), (0.45, &["big", "mid", "big"]), (0.46, &["big", "mid", "big", "glass"])];
    for (power, expected) in cases {
        // Arrange
        let mut street = Street::new(Shelves::default());

        // Act
        let clips = street.listen(power, NEAR);

        // Assert
        assert_eq!(layers(&clips), expected);
    }
}

#[test]
fn hit_stronger_is_louder() {
    // Arrange
    let mut street = Street::new(Shelves::default());

    // Act
    let [weak, strong] = [0.1, 1.0].map(|power| street.listen(power, NEAR).iter().map(|clip| street.loudness(clip)).sum::<f64>());

    // Assert
    assert!(strong > weak * 4.0);
}

#[test]
fn hit_farther_is_quieter_and_duller() {
    // Arrange
    let mut street = Street::new(Shelves::default());
    let near = street.listen(1.0, NEAR);

    // Act
    let far = street.listen(1.0, Earshot { nearness: 0.2, ..NEAR });

    // Assert
    assert!(street.loudness(&far[1]) < street.loudness(&near[0]) * 0.2);
    assert_eq!(street.tone(&far[1]), 900.0 + 17000.0 * 0.2 * 0.2);
}

#[test]
fn hit_from_side_shifts_sound_to_that_side_through_limiter() {
    // Arrange
    let mut street = Street::new(Shelves::default());

    // Act
    let clips = street.listen(0.5, Earshot { side: -1.0, ..NEAR });

    // Assert
    let journal = street.stand.journal();
    let limiter = Kind::Compressor(Press { threshold: -9.0, knee: 4.0, ratio: 12.0, attack: 0.001, release: 0.12 });
    for clip in clips {
        let path = journal.path(clip.node, 0);
        assert_eq!(path.iter().find(|node| node.kind == Kind::Panner).unwrap().params[0].value, -0.7);
        assert_eq!(path[path.len() - 3].kind, limiter);
    }
}

#[test]
fn hit_many_times_never_repeats_previous_crunch() {
    // Arrange
    let mut street = Street::new(Shelves::default());

    // Act
    let crunches: Vec<String> = (0..40).map(|_| street.listen(0.1, NEAR)[1].name.clone()).collect();

    // Assert
    assert_eq!(crunches.iter().collect::<BTreeSet<_>>().len(), 5);
    assert!(crunches.windows(2).all(|pair| pair[0] != pair[1]));
}

#[test]
fn hit_glass_falls_slightly_later() {
    // Arrange
    let mut street = Street::new(Shelves::default());
    street.stand.go_to(5.0);

    // Act
    let clips = street.listen(1.0, NEAR);

    // Assert
    assert_eq!(clips[0].at(), 5.0);
    assert!((5.03..=5.09).contains(&clips[3].at()));
}

#[test]
fn hit_different_powers_layers_as_before() {
    // Arrange
    let mut street = Street::new(Shelves::default());
    let hits =
        [(0.04, NEAR), (0.3, Earshot { nearness: 0.5, side: 1.0 }), (0.4, NEAR), (0.7, Earshot { nearness: 0.8, ..NEAR }), (1.0, NEAR)];
    let wanted = golden("car/crash-sound");
    for ((power, ear), wanted) in hits.into_iter().zip(wanted.as_array().unwrap()) {
        // Act
        let clips = street.listen(power, ear);

        // Assert
        let wanted = wanted.as_array().unwrap();
        assert_eq!(clips.len(), wanted.len());
        for (clip, wanted) in clips.iter().zip(wanted) {
            let wanted: Vec<&Value> = wanted.as_array().unwrap().iter().collect();
            assert_eq!(*wanted[0], format!("{}.m4a", clip.name));
            assert_golden(&[street.loudness(clip), street.tone(clip), clip.rate(), clip.at()], &wanted[1..], &clip.name);
        }
    }
}

#[test]
fn skid_level_changes_skid_loudness() {
    // Arrange
    let mut street = Street::new(Shelves::default());

    // Act
    street.crash.skid(0.3);

    // Assert
    assert!((street.loudness(&street.stand.played()[0]) - 0.3).abs() < 1e-9);
}
