#![cfg(not(target_arch = "wasm32"))]

mod stand;

use std::collections::BTreeSet;

use shared::random::SeededRandom;
use sound::graph::Gain;
use sound::graph::journal::Kind;
use sound::gun::{GunOuts, GunPlay, GunSound, GunStep, gun_table};
use stand::{Played, Shelves, Stand, assert_golden, client, golden};

const STEPS: [GunStep; 12] = [
    GunStep::Shot,
    GunStep::Quiet,
    GunStep::MagazineOut,
    GunStep::MagazineIn,
    GunStep::Bolt,
    GunStep::Raise,
    GunStep::Casing,
    GunStep::Shell,
    GunStep::Pump,
    GunStep::Dry,
    GunStep::Pickup,
    GunStep::Kill,
];
const PLAIN: GunPlay = GunPlay { loudness: 1.0, pan: 0.0, tone: 0.0, delay: 0.0 };

struct Range {
    stand: Stand,
    gun: GunSound,
    shots: Gain,
    hands: Gain,
    random: SeededRandom,
}

impl Range {
    fn new(shelves: Shelves) -> Self {
        let stand = Stand::new(shelves);
        let [shots, hands, signs] = [(); 3].map(|()| stand.context.gain(1.0));
        let outs = GunOuts { shots: (*shots).clone(), hands: (*hands).clone(), signs: (*signs).clone() };
        Self { gun: GunSound::new(&stand.context, outs, &stand.files), stand, shots, hands, random: SeededRandom::new(1) }
    }

    fn ready() -> Self {
        Self::new(Shelves::default())
    }

    fn play(&mut self, step: GunStep, weapon: &str, play: GunPlay) {
        self.gun.play(step, Some(weapon).filter(|weapon| !weapon.is_empty()), play, &mut self.random);
    }

    fn play_many(&mut self, times: usize, step: GunStep, weapon: &str) -> Vec<Played> {
        let before = self.stand.played().len();
        for _ in 0..times {
            self.play(step, weapon, PLAIN);
        }
        self.stand.played().split_off(before)
    }

    /// Громкость самой записи: первый усилитель на её пути.
    fn level(&self, clip: &Played) -> f64 {
        let journal = self.stand.journal();
        journal.path(clip.node, 0).iter().find(|node| node.kind == Kind::Gain).unwrap().params[0].value
    }

    fn pan(&self, clip: &Played) -> Option<f64> {
        let journal = self.stand.journal();
        journal.path(clip.node, 0).iter().find(|node| node.kind == Kind::Panner).map(|node| node.params[0].value)
    }

    fn goes_to(&self, clip: &Played, output: &Gain) -> bool {
        let journal = self.stand.journal();
        let wanted: *const _ = &raw const journal.nodes[&output.index()];
        journal.path(clip.node, 0).iter().any(|node| std::ptr::eq(*node, wanted))
    }
}

#[test]
fn new_gun_asks_for_every_existing_file_once() {
    // Act
    let range = Range::ready();

    // Assert
    let asked = range.stand.asked.borrow();
    assert_eq!(asked.iter().collect::<BTreeSet<_>>().len(), asked.len());
    assert!(!asked.is_empty() && asked.iter().all(|file| client("sounds").join(file).exists()), "{asked:?}");
}

#[test]
fn play_every_game_event_uses_same_files_level_and_rate() {
    // Arrange
    let mut range = Range::ready();
    for wanted in golden("weapon/gun-sound-table").as_array().unwrap() {
        let step = *STEPS.iter().find(|step| wanted["step"] == step.name()).unwrap();
        let weapon = wanted["weapon"].as_str().unwrap_or_default();

        // Act
        let files: BTreeSet<String> = range.play_many(60, step, weapon).into_iter().map(|clip| clip.name).collect();
        range.gun.play(step, Some(weapon).filter(|weapon| !weapon.is_empty()), PLAIN, &mut || 0.5);

        // Assert
        let middle = range.stand.played().pop().unwrap();
        assert_eq!(serde_json::to_value(files).unwrap(), wanted["files"], "{weapon} {step:?}");
        assert_golden(&[range.level(&middle), middle.rate()], &[&wanted["level"], &wanted["rate"]], step.name());
    }
}

#[test]
fn play_sound_goes_to_its_output_at_once() {
    // Arrange
    let mut range = Range::ready();

    // Act
    let [shot, bolt] = [GunStep::Shot, GunStep::Bolt].map(|step| range.play_many(1, step, "rifle").remove(0));

    // Assert
    assert_eq!((shot.at(), range.level(&shot), range.pan(&shot)), (0.0, 0.85, None));
    assert_eq!([range.goes_to(&shot, &range.shots), range.goes_to(&shot, &range.hands)], [true, false]);
    assert_eq!([range.goes_to(&bolt, &range.shots), range.goes_to(&bolt, &range.hands)], [false, true]);
}

#[test]
fn play_from_side_goes_through_panner_and_gets_quieter() {
    for pan in [-0.6, 0.8] {
        // Arrange
        let mut range = Range::ready();

        // Act
        range.play(GunStep::Shot, "pistol", GunPlay { loudness: 0.5, pan, ..PLAIN });

        // Assert
        let clip = range.stand.played().remove(0);
        assert_eq!((range.pan(&clip), range.level(&clip), range.goes_to(&clip, &range.shots)), (Some(pan), 0.45, true));
    }
}

#[test]
fn play_repeatedly_varies_pitch_within_three_percent() {
    // Arrange
    let mut range = Range::ready();

    // Act
    let rates: Vec<f64> = range.play_many(300, GunStep::Shot, "pistol").iter().map(Played::rate).collect();

    // Assert
    let (low, high) = rates.iter().fold((f64::INFINITY, 0.0f64), |(low, high), &rate| (low.min(rate), high.max(rate)));
    assert!((0.97..0.975).contains(&low) && high > 1.025 && high <= 1.03, "{low} {high}");
}

#[test]
fn play_several_takes_never_repeats_same_one_in_a_row() {
    // Arrange
    let mut range = Range::ready();

    // Act
    let names: Vec<String> = range.play_many(200, GunStep::Shot, "shotgun").into_iter().map(|clip| clip.name).collect();

    // Assert
    assert!(names.windows(2).all(|pair| pair[0] != pair[1]));
    assert_eq!(names.iter().collect::<BTreeSet<_>>().len(), 3);
}

#[test]
fn play_single_take_repeats_it() {
    // Arrange
    let mut range = Range::ready();

    // Act
    let clips = range.play_many(2, GunStep::Pump, "shotgun");

    // Assert
    assert_eq!(clips.iter().map(|clip| clip.name.as_str()).collect::<Vec<_>>(), ["shotgun-pump", "shotgun-pump"]);
}

#[test]
fn play_leading_silence_starts_just_before_first_loud_sample() {
    let quiet_start = {
        let mut samples = vec![0.0; 40];
        samples[8] = 0.02;
        samples[9] = -0.019;
        samples.extend([-0.5, 0.5]);
        samples
    };
    for (samples, offset) in [(quiet_start, 0.004), (vec![1.0, 1.0], 0.0), (vec![0.0, 0.0], 0.0)] {
        // Arrange
        let mut range = Range::new(Shelves { samples: Some(samples), ..Shelves::default() });

        // Act
        let clips = range.play_many(1, GunStep::Dry, "");

        // Assert
        assert!((clips[0].offset() - offset).abs() < 1e-9, "{}", clips[0].offset());
    }
}

#[test]
fn play_before_loaded_is_silent() {
    // Arrange
    let mut range = Range::new(Shelves { is_late: true, ..Shelves::default() });

    // Act
    let clips = range.play_many(1, GunStep::Shot, "pistol");

    // Assert
    assert!(clips.is_empty() && !range.gun.is_ready());
}

#[test]
fn play_missing_file_keeps_other_sounds() {
    // Arrange
    let mut range = Range::new(Shelves { missing: vec!["shotgun-pump"], ..Shelves::default() });

    // Act
    let (pump, shot) = (range.play_many(1, GunStep::Pump, "shotgun"), range.play_many(1, GunStep::Shot, "rifle"));

    // Assert
    assert!(pump.is_empty());
    assert!(shot[0].name.starts_with("rifle-shot"));
}

#[test]
fn gun_table_reload_of_any_weapon_is_not_slowed_down_to_dull_thud() {
    // Act
    let table = gun_table();

    // Assert
    let reloads = table.iter().filter(|(name, _)| ["-magazineOut", "-magazineIn", "-bolt"].iter().any(|end| name.ends_with(end)));
    assert!(reloads.clone().count() > 5);
    assert!(reloads.clone().all(|(_, clip)| clip.rate >= 0.88));
}
