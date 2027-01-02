use shared::js;
use shared::random::Random;
use sound::graph::{Buffer, Context, FilterKind, Press, Source, Wave};

use super::{Dice, RATE, STEP, Sides};

fn noise(context: &Context, dice: &mut Dice, channels: usize, seconds: f64, decay: f64) -> Buffer {
    let length = (seconds * RATE) as usize;
    let loudness = |i: usize| if decay > 0.0 { js::exp((-(i as f64) / length as f64) * decay) } else { 0.5 };
    context
        .buffer("noise", (0..channels).map(|_| (0..length).map(|i| ((dice.unit() * 2.0 - 1.0) * loudness(i)) as f32).collect()).collect())
}

fn press(context: &Context, settings: Press) {
    let (press, tone, gain) = (context.compressor(settings), context.oscillator(Wave::Sine, 440.0), context.gain(0.0));
    tone.connect(&gain);
    gain.connect(&press);
    press.connect(context.destination());
    tone.start(0.0);
    for (i, level) in [0.01, 0.1, 0.5, 1.0, 3.0, 0.05].into_iter().enumerate() {
        gain.gain.set_at(level, i as f64 * 0.5);
    }
}

fn filters(context: &Context, dice: &mut Dice) {
    let input = context.looped(&noise(context, dice, 1, 1.0, 0.0), 0.0, 1.0);
    for (i, (kind, frequency, q, boost)) in [
        (FilterKind::Lowpass, 900.0, 1.0, 0.0),
        (FilterKind::Lowpass, 2300.0, 0.0, 0.0),
        (FilterKind::Lowpass, 1900.0, 0.5, 0.0),
        (FilterKind::Highpass, 1800.0, 0.3, 0.0),
        (FilterKind::Bandpass, 340.0, 0.6, 0.0),
        (FilterKind::Highshelf, 250.0, 1.0, 5.0),
    ]
    .into_iter()
    .enumerate()
    {
        let at = i as f64;
        let filter = context.filter(kind, frequency);
        filter.q.set(q);
        filter.gain.set(boost);
        filter.frequency.glide(frequency * 2.0, at * 0.6 + 0.3, 0.05);
        let gain = context.gain(0.0);
        gain.gain.set_at(1.0, at * 0.6);
        gain.gain.set_at(0.0, (at + 1.0) * 0.6);
        input.connect(&filter);
        filter.connect(&gain);
        gain.connect(context.destination());
    }
    input.start(0.0, 0.0);
}

fn waves(context: &Context) {
    for (i, wave) in [Wave::Sine, Wave::Triangle, Wave::Sawtooth, Wave::Square].into_iter().enumerate() {
        let at = i as f64;
        let (tone, gain) = (context.oscillator(wave, 440.0), context.gain(0.5));
        tone.frequency.set_at(70.0, at);
        tone.frequency.exponential_to(3000.0, at + 0.5);
        tone.frequency.set_at(330.0, at + 0.6);
        let (wobble, depth) = (context.oscillator(Wave::Sine, 6.0), context.gain(120.0));
        wobble.connect(&depth);
        depth.modulate(&tone.frequency);
        tone.connect(&gain);
        gain.connect(context.destination());
        tone.start(at);
        wobble.start(at + 0.6);
        tone.stop(at + 0.95);
    }
}

fn room(context: &Context, dice: &mut Dice) {
    let room = context.convolver(&noise(context, dice, 2, 1.3, 5.0));
    let click = context.source(&noise(context, dice, 1, 0.05, 0.0));
    let shaper = context.shaper((0..4097).map(|i| js::tanh((f64::from(i) / 2048.0 - 1.0) * 3.0) as f32).collect());
    click.connect(&room);
    room.connect(&shaper);
    shaper.connect(context.destination());
    click.start(0.1, 0.0);
    for (at, channels, seconds, from, to) in [(2.0, 1, 0.5, -0.6, 0.8), (3.0, 2, 0.8, 0.4, -0.7)] {
        let side = context.panner(from);
        side.pan.glide(to, at + 0.2, 0.1);
        let source = context.source(&noise(context, dice, channels, seconds, 0.0));
        source.connect(&side);
        side.connect(context.destination());
        source.start(at, 0.0);
    }
}

fn rounds(context: &Context, dice: &mut Dice) {
    let tape: Source = context.looped(&noise(context, dice, 1, 1.0, 0.0), 0.1, 0.71);
    tape.rate.glide(1.37, 1.0, 0.2);
    tape.rate.glide(0.55, 2.0, 0.2);
    let gain = context.gain(0.0);
    gain.gain.glide(0.8, 0.0, 0.3);
    tape.connect(&gain);
    gain.connect(context.destination());
    tape.start(0.0, 0.33);
    tape.stop(3.5);
    let once = context.source(&noise(context, dice, 2, 0.6, 0.0));
    once.rate.set(0.93);
    once.connect(context.destination());
    once.start_for(3.60001, 0.05, 0.3);
}

/// Один и тот же приказ каждый шаг, как делает игра каждый кадр.
fn orders(name: &str) -> Sides {
    let (context, mut studio) = Context::offline(RATE);
    let tape = context.looped(&noise(&context, &mut Dice::new(1), 1, 1.0, 0.0), 0.0, 1.0);
    let (tone, filter, gain, side) =
        (context.oscillator(Wave::Sine, 440.0), context.filter(FilterKind::Lowpass, 350.0), context.gain(1.0), context.panner(0.0));
    tape.connect(&filter);
    filter.connect(&gain);
    gain.connect(&side);
    side.connect(context.destination());
    tone.connect(&gain);
    tape.start(0.0, 0.0);
    tone.start(0.0);
    let (param, low, high, time) = match name {
        "ordersRate" => (&tape.rate, 0.7, 1.4, 0.12),
        "ordersTone" => (&tone.frequency, 120.0, 700.0, 0.08),
        "ordersFilter" => (&filter.frequency, 300.0, 4000.0, 0.2),
        "ordersGain" => (&gain.gain, 0.0, 0.6, 0.06),
        _ => (&side.pan, -0.5, 0.8, 0.1),
    };
    let mut sides: Sides = [Vec::new(), Vec::new()];
    for step in 0..90 {
        param.glide(if step < 45 { high } else { low }, context.now(), time);
        for (side, fresh) in sides.iter_mut().zip(studio.render(STEP)) {
            side.extend(fresh);
        }
    }
    sides
}

/// Звук начинается не сразу: компрессор ждёт в тишине.
fn waiting(steps: usize) -> Sides {
    let (context, mut studio) = Context::offline(RATE);
    let press = context.compressor(Press { threshold: -16.0, ratio: 5.0, ..Press::default() });
    let bus = context.gain(0.8);
    bus.connect(&press);
    press.connect(context.destination());
    let silence = studio.render(steps * STEP);
    let tone = context.oscillator(Wave::Sine, 440.0);
    tone.connect(&bus);
    tone.start(0.0);
    let sound = studio.render((40 - steps) * STEP);
    [[&silence[0][..], &sound[0]].concat(), [&silence[1][..], &sound[1]].concat()]
}

pub const NAMES: [&str; 15] = [
    "waiting1",
    "waiting2",
    "waiting4",
    "waiting10",
    "ordersRate",
    "ordersTone",
    "ordersFilter",
    "ordersGain",
    "ordersSide",
    "pressCity",
    "pressCrash",
    "filters",
    "waves",
    "room",
    "loop",
];

pub fn render(name: &str) -> Sides {
    if let Some(steps) = name.strip_prefix("waiting") {
        return waiting(steps.parse().unwrap());
    }
    if name.starts_with("orders") {
        return orders(name);
    }
    let (context, mut studio) = Context::offline(RATE);
    let mut dice = Dice::new(1);
    match name {
        "pressCity" => press(&context, Press { threshold: -16.0, ratio: 5.0, ..Press::default() }),
        "pressCrash" => press(&context, Press { threshold: -9.0, knee: 4.0, ratio: 12.0, attack: 0.001, release: 0.12 }),
        "filters" => filters(&context, &mut dice),
        "waves" => waves(&context),
        "room" => room(&context, &mut dice),
        _ => rounds(&context, &mut dice),
    }
    studio.render(if name.starts_with("press") || name == "filters" { 180 } else { 200 } * STEP)
}
