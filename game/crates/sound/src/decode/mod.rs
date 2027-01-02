//! Записи m4a в отсчёты нужной частоты. Только для программы: в браузере это умеет он сам.

mod mp4;
mod resample;

use rusty_aac::AacDecoder;

/// Запись в своей частоте: каналы и частота.
pub struct Recording {
    pub channels: Vec<Vec<f32>>,
    pub rate: f64,
}

/// Распаковывает m4a с одной дорожкой AAC.
pub fn decode(file: &[u8]) -> Result<Recording, String> {
    let track = mp4::read(file).ok_or("это не m4a со звуком AAC")?;
    let mut decoder = AacDecoder::with_config_bytes(track.config).map_err(|error| error.to_string())?;
    let mut recording = Recording { channels: Vec::new(), rate: 0.0 };
    for packet in &track.packets {
        let heard = decoder.decode(packet, None).map_err(|error| error.to_string())?;
        let count = usize::from(heard.channels).max(1);
        recording.rate = f64::from(heard.sample_rate);
        recording.channels.resize_with(count.max(recording.channels.len()), Vec::new);
        for frame in heard.samples.chunks_exact(count) {
            for (channel, sample) in recording.channels.iter_mut().zip(frame) {
                channel.push(*sample);
            }
        }
    }
    if recording.channels.is_empty() {
        return Err("в записи нет звука".into());
    }
    for channel in &mut recording.channels {
        channel.drain(..track.skip.min(channel.len()));
        channel.truncate(track.length.unwrap_or(usize::MAX));
    }
    Ok(recording)
}

/// Распаковывает и приводит к частоте звука.
pub fn decode_at(file: &[u8], rate: f64) -> Result<Vec<Vec<f32>>, String> {
    let recording = decode(file)?;
    Ok(recording.channels.iter().map(|channel| resample::resample(channel, recording.rate, rate)).collect())
}
