//! Таблицы колебаний без лишних частот: чем выше тон, тем меньше в таблице призвуков, как в Chrome.

use std::f64::consts::PI;

use realfft::RealFftPlanner;
use realfft::num_complex::Complex32;

use super::super::Wave;

/// Ступени таблиц, сотые доли полутона.
const STEP: f64 = 400.0;

pub(crate) struct WaveTable {
    size: usize,
    lowest: f64,
    tables: Vec<Vec<f32>>,
}

/// Доля синуса с номером `n`.
fn overtone(wave: Wave, n: usize) -> f64 {
    let pi_n = PI * n as f64;
    let is_odd = n % 2 == 1;
    match wave {
        Wave::Sine => f64::from(u8::from(n == 1)),
        Wave::Square => {
            if is_odd {
                4.0 / pi_n
            } else {
                0.0
            }
        }
        Wave::Sawtooth => {
            if is_odd {
                2.0 / pi_n
            } else {
                -2.0 / pi_n
            }
        }
        Wave::Triangle if is_odd => {
            let sign = if n % 4 == 1 { 1.0 } else { -1.0 };
            sign * 8.0 / (pi_n * pi_n)
        }
        Wave::Triangle => 0.0,
    }
}

impl WaveTable {
    pub fn new(wave: Wave, rate: f64) -> Self {
        let size: usize = if rate <= 24000.0 {
            2048
        } else if rate <= 88200.0 {
            4096
        } else {
            16384
        };
        let most = size / 2;
        let steps = (0.5 + 3.0 * (size as f64).log2()) as usize;
        let back = RealFftPlanner::<f32>::new().plan_fft_inverse(size);
        let mut scale = None;
        let tables = (0..steps)
            .map(|step| {
                let kept = (most as f64 * 2f64.powf(-(step as f64) * STEP / 1200.0)) as usize;
                let mut bins = vec![Complex32::default(); most + 1];
                for (n, bin) in bins.iter_mut().enumerate().take(most).skip(1).take(kept) {
                    bin.im = (-0.5 * overtone(wave, n)) as f32;
                }
                let mut table = vec![0.0; size];
                // размеры заданы тем же планом и всегда подходят
                let _ = back.process(&mut bins, &mut table);
                let scale = *scale.get_or_insert_with(|| {
                    let peak = table.iter().fold(0f32, |peak, value| peak.max(value.abs()));
                    if peak > 0.0 { 1.0 / peak } else { 1.0 }
                });
                for value in &mut table {
                    *value *= scale;
                }
                table
            })
            .collect();
        Self { size, lowest: rate / 2.0 / most as f64, tables }
    }

    pub const fn size(&self) -> f64 {
        self.size as f64
    }

    /// Какие две таблицы смешать для такого тона и в какой доле.
    pub fn choose(&self, frequency: f64) -> (usize, usize, f32) {
        let ratio = if frequency == 0.0 { 0.5 } else { frequency.abs() / self.lowest };
        let last = self.tables.len() - 1;
        let place = (1.0 + ratio.log2() * 1200.0 / STEP).clamp(0.0, last as f64);
        let index = place as usize;
        (index, (index + 1).min(last), (place - index as f64) as f32)
    }

    pub fn at(&self, (rich, poor, part): (usize, usize, f32), phase: f64) -> f32 {
        let index = phase as usize;
        let share = (phase - index as f64) as f32;
        let next = (index + 1) & (self.size - 1);
        let read = |table: &[f32]| (1.0 - share) * table[index] + share * table[next];
        (1.0 - part) * read(&self.tables[rich]) + part * read(&self.tables[poor])
    }
}
