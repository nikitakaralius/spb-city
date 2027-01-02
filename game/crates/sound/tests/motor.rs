//! Мотор из записи: сам звук, отсчёт за отсчётом.
#![cfg(not(target_arch = "wasm32"))]

mod stand;

use std::f64::consts::TAU;
use std::sync::Arc;

use shared::js;
use shared::random::{Random, SeededRandom};
use sound::graph::{MotorCycles, MotorVoice};
use stand::{RATE, assert_golden, client, golden};

const BLOCK: usize = 128;

/// Каждому набору своя часть записи: 30 циклов на 1200 об/мин и столько же на 3600 об/мин.
fn cycles() -> MotorCycles {
    let runs = |bank: u32| {
        let from = f64::from(bank) * 5.0 + 0.5;
        [(from, 0.1), (from + 3.2, 0.1 / 3.0)].map(|(start, period)| (0..31).map(|i| start + f64::from(i) * period).collect()).to_vec()
    };
    MotorCycles { exhaust_load: runs(0), exhaust_coast: runs(1), intake_load: runs(2), intake_coast: runs(3) }
}

fn recording(sound_of: impl Fn(usize, f64) -> f64) -> Arc<[f32]> {
    (0..RATE as usize * 21).map(|i| sound_of((i / RATE as usize / 5).min(3), i as f64 / RATE) as f32).collect()
}

fn motor(samples: Arc<[f32]>, seed: u32) -> MotorVoice {
    MotorVoice::new(samples, &cycles(), RATE, Box::new(SeededRandom::new(seed)))
}

fn level_motor(levels: [f64; 4], seed: u32) -> MotorVoice {
    motor(recording(|bank, _| levels[bank]), seed)
}

/// Выхлоп и впуск.
fn render(motor: &mut MotorVoice, rpm: f64, load: f64, blocks: usize) -> [Vec<f32>; 2] {
    let mut sides = [vec![0.0; BLOCK * blocks], vec![0.0; BLOCK * blocks]];
    let [exhaust, intake] = &mut sides;
    for (exhaust, intake) in exhaust.chunks_mut(BLOCK).zip(intake.chunks_mut(BLOCK)) {
        motor.render(rpm, load, exhaust, intake);
    }
    sides
}

fn loudest(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
}

fn power(samples: &[f32]) -> f32 {
    (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).sqrt()
}

#[test]
fn render_full_load_or_coasting_takes_only_its_recording() {
    for (load, bank, output) in [(1.0, 0, 0), (0.0, 1, 0), (1.0, 2, 1), (0.0, 3, 1)] {
        // Arrange
        let only = |own: f64, others: f64| std::array::from_fn(|index| if index == bank { own } else { others });
        let (mut own, mut others) = (level_motor(only(1.0, 0.0), 1), level_motor(only(0.0, 1.0), 1));

        // Act
        let [present, absent] = [&mut own, &mut others].map(|motor| loudest(&render(motor, 1213.0, load, 60)[output]));

        // Assert
        assert!(present > 0.1 && absent < 1e-9, "{bank}: {present} {absent}");
    }
}

#[test]
fn render_half_load_mixes_both_recordings() {
    // Arrange
    let mut motor = level_motor([1.0, 0.0, 0.0, 1.0], 1);

    // Act
    let sides = render(&mut motor, 1213.0, 0.5, 60);

    // Assert
    assert!(sides.iter().all(|side| loudest(side) > 0.1));
}

#[test]
fn render_controls_out_of_range_are_limited() {
    for (given, limit) in [((1213.0, 3.0), (1213.0, 1.0)), ((1213.0, -2.0), (1213.0, 0.0)), ((0.0, 1.0), (200.0, 1.0))] {
        // Act
        let [extreme, limited] = [given, limit].map(|(rpm, load)| render(&mut level_motor([1.0, 0.5, 1.0, 0.5], 5), rpm, load, 60));

        // Assert
        assert_eq!(extreme, limited);
    }
}

#[test]
fn render_higher_rpm_is_louder() {
    // Arrange
    let mut motor = level_motor([1.0; 4], 1);
    render(&mut motor, 1213.0, 1.0, 60);

    // Act
    let [slow, fast] = [1213.0, 6791.0].map(|rpm| power(&render(&mut motor, rpm, 1.0, 60)[0]));

    // Assert
    assert!(fast > slow * 1.2 && fast < slow * 2.5, "{slow} {fast}");
}

#[test]
fn render_above_redline_is_not_louder_than_at_redline() {
    // Act
    let [redline, beyond] = [6803.0, 9001.0].map(|rpm| loudest(&render(&mut level_motor([1.0; 4], 1), rpm, 1.0, 200)[0]));

    // Assert
    assert!(beyond < redline * 1.15, "{redline} {beyond}");
}

#[test]
fn render_constant_recording_has_no_gaps_between_pieces() {
    // Arrange
    let mut motor = level_motor([1.0; 4], 1);
    render(&mut motor, 1213.0, 1.0, 40);

    // Act
    let [exhaust, _] = render(&mut motor, 1213.0, 1.0, 200);

    // Assert
    let quietest = exhaust.iter().copied().fold(f32::INFINITY, f32::min);
    assert!(quietest > loudest(&exhaust) * 0.25);
}

#[test]
fn render_any_rpm_beats_once_per_two_turns() {
    for rpm in [1213.0, 2411.0, 3607.0] {
        // Arrange
        let beat = recording(|bank, time| {
            let at = time - bank as f64 * 5.0 - 0.5;
            js::sin(TAU * if at < 3.1 { at / 0.1 } else { (at - 3.2) * 30.0 })
        });
        let mut motor = motor(beat, 1);
        render(&mut motor, rpm, 1.0, 20);

        // Act
        let [exhaust, _] = render(&mut motor, rpm, 1.0, (RATE * 4.0) as usize / BLOCK);

        // Assert
        let beats = exhaust.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count() as f64 / 4.0;
        assert!((beats - rpm / 120.0).abs() <= 0.5, "{rpm}: {beats}");
    }
}

#[test]
fn render_real_cycles_and_noise_sounds_as_before() {
    // Arrange
    let mut noise = SeededRandom::new(9);
    let samples = (0..RATE as usize * 47).map(|_| (noise.unit() * 2.0 - 1.0) as f32).collect();
    let cycles: MotorCycles = serde_json::from_str(&std::fs::read_to_string(client("sounds/car-engine.json")).unwrap()).unwrap();
    let mut motor = MotorVoice::new(samples, &cycles, RATE, Box::new(SeededRandom::new(1)));
    let wanted = golden("car/engine-sound");
    for ((rpm, load), wanted) in
        [(907.0, 0.0), (2609.0, 1.0), (5209.0, 0.4), (6803.0, 1.0), (1511.0, 0.0)].into_iter().zip(wanted.as_array().unwrap())
    {
        // Act
        let sides = render(&mut motor, rpm, load, 50);

        // Assert
        for (side, wanted) in sides.iter().zip(wanted.as_array().unwrap()) {
            let thin: Vec<f64> = side.iter().step_by(37).map(|&sample| f64::from(sample)).collect();
            assert_golden(&thin, &wanted.as_array().unwrap().iter().collect::<Vec<_>>(), &format!("{rpm} об/мин"));
        }
    }
}
