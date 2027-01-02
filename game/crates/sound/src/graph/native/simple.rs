//! Узлы без памяти: громкость, сторона, кривая.

use std::f32::consts::FRAC_PI_2;

use super::{BLOCK, Block, Lane, Moment, Process};

pub(crate) struct Volume;

impl Process for Volume {
    fn process(&mut self, input: &Block, lanes: &[Lane], outputs: &mut [Block], _: Moment) -> bool {
        let (output, gain) = (&mut outputs[0], &lanes[0]);
        if input.silent || (gain.steady && gain.values[0] == 0.0) {
            output.hush(input.channels);
            return false;
        }
        output.channels = input.channels;
        output.silent = false;
        for channel in 0..input.channels {
            for (at, value) in output.data[channel].iter_mut().enumerate() {
                *value = input.data[channel][at] * gain.values[at];
            }
        }
        false
    }
}

pub(crate) struct Side;

impl Process for Side {
    fn process(&mut self, input: &Block, lanes: &[Lane], outputs: &mut [Block], _: Moment) -> bool {
        let output = &mut outputs[0];
        if input.silent {
            output.hush(2);
            return false;
        }
        output.channels = 2;
        output.silent = false;
        let pans = &lanes[0];
        let mut gains = (0.0, 0.0);
        for at in 0..BLOCK {
            let pan = pans.values[at].clamp(-1.0, 1.0);
            if at == 0 || !pans.steady {
                let share = if input.channels == 1 {
                    (pan + 1.0) / 2.0
                } else if pan <= 0.0 {
                    pan + 1.0
                } else {
                    pan
                };
                let (right, left) = (share * FRAC_PI_2).sin_cos();
                gains = (left, right);
            }
            let (left, right) = gains;
            let first = input.data[0][at];
            let [to_left, to_right] = if input.channels == 1 {
                [first * left, first * right]
            } else {
                let second = input.data[1][at];
                if pan <= 0.0 { [first + second * left, second * right] } else { [first * left, second + first * right] }
            };
            output.data[0][at] = to_left;
            output.data[1][at] = to_right;
        }
        false
    }
}

pub(crate) struct Shaper {
    pub curve: Vec<f32>,
}

impl Shaper {
    fn bend(&self, value: f32) -> f32 {
        let last = self.curve.len() - 1;
        let place = 0.5 * (value + 1.0) * last as f32;
        if place <= 0.0 {
            return self.curve[0];
        }
        if place >= last as f32 {
            return self.curve[last];
        }
        let index = place as usize;
        let part = place - index as f32;
        (1.0 - part) * self.curve[index] + part * self.curve[index + 1]
    }
}

impl Process for Shaper {
    fn process(&mut self, input: &Block, _: &[Lane], outputs: &mut [Block], _: Moment) -> bool {
        let output = &mut outputs[0];
        if input.silent && self.bend(0.0) == 0.0 {
            output.hush(input.channels);
            return false;
        }
        output.channels = input.channels;
        output.silent = false;
        for channel in 0..input.channels {
            for (at, value) in output.data[channel].iter_mut().enumerate() {
                *value = self.bend(input.data[channel][at]);
            }
        }
        false
    }
}

/// Колонки: просто собирает вход.
pub(crate) struct Outlet;

impl Process for Outlet {
    fn process(&mut self, input: &Block, _: &[Lane], outputs: &mut [Block], _: Moment) -> bool {
        let output = &mut outputs[0];
        output.hush(1);
        output.add(input);
        false
    }
}
