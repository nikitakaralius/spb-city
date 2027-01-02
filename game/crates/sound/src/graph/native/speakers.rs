//! Колонки: берут у движка готовые блоки.

use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

use super::BLOCK;
use super::engine::Engine;

pub(crate) struct Outlet {
    device: cpal::Device,
    config: StreamConfig,
    format: SampleFormat,
}

impl Outlet {
    pub fn find() -> Result<Self, String> {
        let device = cpal::default_host().default_output_device().ok_or("Нет устройства для звука")?;
        let config = device.default_output_config().map_err(|error| error.to_string())?;
        Ok(Self { format: config.sample_format(), config: config.into(), device })
    }

    pub fn rate(&self) -> f64 {
        f64::from(self.config.sample_rate)
    }

    pub fn open(&self, engine: Arc<Mutex<Engine>>) -> Result<Stream, String> {
        match self.format {
            SampleFormat::F32 => self.play::<f32>(engine),
            SampleFormat::I16 => self.play::<i16>(engine),
            SampleFormat::I32 => self.play::<i32>(engine),
            SampleFormat::U16 => self.play::<u16>(engine),
            other => Err(format!("Колонки просят незнакомый вид отсчётов: {other}")),
        }
    }

    fn play<Sample: SizedSample + FromSample<f32>>(&self, engine: Arc<Mutex<Engine>>) -> Result<Stream, String> {
        let channels = usize::from(self.config.channels).max(1);
        let (mut ready, mut used) = ([[0f32; BLOCK]; 2], BLOCK);
        let fill = move |data: &mut [Sample], _: &cpal::OutputCallbackInfo| {
            let Ok(mut engine) = engine.lock() else { return };
            for frame in data.chunks_mut(channels) {
                if used == BLOCK {
                    let block = engine.render();
                    ready = [block.data[0], block.data[block.channels - 1]];
                    used = 0;
                }
                let sides = [ready[0][used], ready[1][used]];
                used += 1;
                if let [only] = frame {
                    *only = Sample::from_sample(0.5 * (sides[0] + sides[1]));
                } else {
                    for (to, from) in frame.iter_mut().zip(sides) {
                        *to = Sample::from_sample(from);
                    }
                }
            }
        };
        let complain = |error: cpal::Error| {
            if !matches!(error.kind(), ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied) {
                eprintln!("Звук: {error}");
            }
        };
        let stream = self.device.build_output_stream(self.config, fill, complain, None).map_err(|error| error.to_string())?;
        stream.play().map_err(|error| error.to_string())?;
        Ok(stream)
    }
}
