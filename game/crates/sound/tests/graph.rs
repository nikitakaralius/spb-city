//! Граф считает звук в память: узлы, расписание и уборка.
#![cfg(not(target_arch = "wasm32"))]

use sound::graph::{Context, FilterKind};

const RATE: f64 = 48000.0;

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |peak, value| peak.max(value.abs()))
}

fn steady(context: &Context, frames: usize) -> sound::graph::Source {
    let source = context.source(&context.buffer("ones", vec![vec![1.0; frames]]));
    source.start(0.0, 0.0);
    source
}

#[test]
fn render_nothing_connected_is_silent() {
    // Arrange
    let (_context, mut studio) = Context::offline(RATE);

    // Act
    let [left, right] = studio.render(1000);

    // Assert
    assert_eq!((left.len(), peak(&left), peak(&right)), (1024, 0.0, 0.0));
}

#[test]
fn glide_to_target_follows_exponent() {
    // Arrange
    let (context, mut studio) = Context::offline(RATE);
    let gain = context.gain(0.0);
    steady(&context, 48000).connect(&gain);
    gain.connect(context.destination());

    // Act
    gain.gain.glide(0.5, 0.01, 0.02);
    let [left, _] = studio.render(9600);

    // Assert
    assert_eq!(left[479], 0.0);
    for frame in [480usize, 1440, 4800] {
        let wanted = 0.5 * (1.0 - (-(frame as f64 / RATE - 0.01) / 0.02).exp());
        assert!((f64::from(left[frame]) - wanted).abs() < 1e-6, "{frame}: {} {wanted}", left[frame]);
    }
}

#[test]
fn ramps_between_points_reach_them_on_time() {
    // Arrange
    let (context, mut studio) = Context::offline(RATE);
    let gain = context.gain(1.0);
    steady(&context, 48000).connect(&gain);
    gain.connect(context.destination());

    // Act
    gain.gain.set_at(0.0001, 0.0);
    gain.gain.linear_to(1.0, 0.01);
    gain.gain.exponential_to(0.01, 0.03);
    let [left, _] = studio.render(4800);

    // Assert
    let near = |frame: usize, wanted: f32| assert!((left[frame] - wanted).abs() < 1e-3, "{frame}: {} {wanted}", left[frame]);
    near(240, 0.5);
    near(480, 1.0);
    near(960, 0.1);
    near(1440, 0.01);
    near(4000, 0.01);
}

#[test]
fn cancel_scheduled_keeps_current_course() {
    // Arrange
    let (context, mut studio) = Context::offline(RATE);
    let gain = context.gain(1.0);
    steady(&context, 48000).connect(&gain);
    gain.connect(context.destination());
    gain.gain.glide(0.4, 0.0, 0.001);
    gain.gain.glide(1.0, 0.1, 0.001);
    studio.render(2400);

    // Act
    gain.gain.cancel(context.now());
    let [left, _] = studio.render(9600);

    // Assert
    assert!(left.iter().all(|value| (value - 0.4).abs() < 1e-5));
}

#[test]
fn played_once_chain_is_cleared_away() {
    // Arrange
    let (context, mut studio) = Context::offline(RATE);
    let bus = context.gain(1.0);
    bus.connect(context.destination());
    studio.render(128);
    for _ in 0..50 {
        let filter = context.filter(FilterKind::Lowpass, 900.0);
        let panner = context.panner(0.3);
        steady(&context, 500).connect(&filter);
        filter.connect(&panner);
        panner.connect(&bus);
    }

    // Act
    let sounding = peak(&studio.render(256)[0]);
    studio.render(48000);

    // Assert
    assert!(sounding > 1.0);
    assert_eq!(studio.node_count(), 2);
}
