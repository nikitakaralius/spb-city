//! Сирена полиции и трамвайный звонок.

use shared::js;

use super::Stage;
use crate::clip::Play;
use crate::graph::{Context, FilterKind, Node, Param, Wave};

/// Ручки сирены: громкость, срез, сторона и скорость завывания.
pub(super) struct Siren {
    level: Param,
    frequency: Param,
    pan: Param,
    wobble: Param,
}

impl Siren {
    fn new(context: &Context, output: &Node) -> Self {
        let saw = context.oscillator(Wave::Sawtooth, 900.0);
        let square = context.oscillator(Wave::Square, 905.0);
        let wobble = context.oscillator(Wave::Triangle, 0.42);
        let depth = context.gain(430.0);
        let filter = context.filter(FilterKind::Lowpass, 2200.0);
        let gain = context.gain(0.0);
        let panner = context.panner(0.0);
        filter.q.set(0.6);
        wobble.connect(&depth);
        depth.modulate(&saw.frequency);
        depth.modulate(&square.frequency);
        saw.connect(&filter);
        square.connect(&filter);
        filter.connect(&gain);
        gain.connect(&panner);
        panner.connect(output);
        for oscillator in [&saw, &square, &wobble] {
            oscillator.start(0.0);
        }
        Self { level: gain.gain.clone(), frequency: filter.frequency.clone(), pan: panner.pan.clone(), wobble: wobble.frequency.clone() }
    }
}

impl Stage {
    pub(super) fn siren(&mut self, distance: f64, pan: f64, is_on: bool) {
        let now = self.context.now();
        if distance > 600.0 || !is_on {
            if let Some(siren) = &self.siren {
                siren.level.glide(0.0, now, 0.4);
            }
            return;
        }
        let siren = self.siren.get_or_insert_with(|| Siren::new(&self.context, &self.mixer.buses.world));
        siren.level.cancel(now);
        siren.level.glide((0.1 / (1.0 + (distance * distance) / 3600.0)) * js::max(0.0, 1.0 - distance / 420.0), now, 0.2);
        siren.level.glide(0.0, now + 1.0, 0.3);
        siren.frequency.glide(500.0 + 2600.0 / (1.0 + distance / 60.0), now, 0.2);
        siren.pan.glide(pan, now, 0.15);
        siren.wobble.glide(if (now / 6.0).floor() % 3.0 == 2.0 { 3.2 } else { 0.42 }, now, 0.05);
    }

    pub(super) fn ring_tram(&self, distance: f64, pan: f64) {
        if let Some(bell) = self.tram_bell.get() {
            self.play(bell, Play { level: 0.4 / (1.0 + (distance * distance) / 500.0), pan, ..Play::default() });
        }
    }
}
