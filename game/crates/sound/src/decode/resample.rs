//! Смена частоты записи тем же фильтром, что в Chrome: синк из 32 отсчётов под окном Блэкмана.

use std::f64::consts::PI;

const TAPS: usize = 32;
const PHASES: usize = 32;
/// Запас под срез, чтобы верх не заворачивался вниз.
const ROLLOFF: f64 = 0.9;

fn kernels(ratio: f64) -> Vec<[f32; TAPS]> {
    let scale = if ratio > 1.0 { 1.0 / ratio } else { 1.0 } * ROLLOFF;
    (0..=PHASES)
        .map(|phase| {
            let shift = phase as f64 / PHASES as f64;
            std::array::from_fn(|tap| {
                let away = PI * (tap as f64 - TAPS as f64 / 2.0 - shift);
                let x = (tap as f64 - shift) / TAPS as f64;
                let window = 0.42 - 0.5 * (2.0 * PI * x).cos() + 0.08 * (4.0 * PI * x).cos();
                (window * if away == 0.0 { scale } else { (scale * away).sin() / away }) as f32
            })
        })
        .collect()
}

pub(super) fn resample(samples: &[f32], from: f64, to: f64) -> Vec<f32> {
    if (from - to).abs() < 1e-9 {
        return samples.to_vec();
    }
    let ratio = from / to;
    let kernels = kernels(ratio);
    let length = (samples.len() as f64 / ratio) as usize;
    let half = TAPS / 2;
    (0..length)
        .map(|index| {
            let place = index as f64 * ratio;
            let whole = place as usize;
            let phase = (place - whole as f64) * PHASES as f64;
            let (near, part) = (phase as usize, (phase - phase.floor()) as f32);
            let (mut first, mut second) = (0f32, 0f32);
            for tap in 0..TAPS {
                let sample = (whole + tap).checked_sub(half).and_then(|at| samples.get(at)).copied().unwrap_or(0.0);
                first += sample * kernels[near][tap];
                second += sample * kernels[near + 1][tap];
            }
            first + part * (second - first)
        })
        .collect()
}
