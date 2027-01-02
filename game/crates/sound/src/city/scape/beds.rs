use shared::random::Random;

use super::mood::Bed;
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, Gain, Node, Source};

const EDGE: f64 = 0.1;
const TURN: f64 = 1.4;
const UNHEARD: f64 = 0.004;
const REST: f64 = 8.0;

/// Файл и громкость в игре; в файлах записи все одинаково громкие.
const fn recording(bed: Bed) -> (&'static str, f64) {
    match bed {
        Bed::Avenue => ("city/avenue", 0.38),
        Bed::People => ("city/people", 0.42),
        Bed::Yard => ("city/yard", 0.3),
        Bed::Quay => ("city/quay", 0.9),
        Bed::Park => ("city/park", 0.36),
        Bed::Night => ("city/night", 0.24),
        Bed::Rain => ("city/rain", 0.34),
        Bed::Wind => ("city/wind", 0.5),
    }
}

#[derive(Default)]
struct BedVoice {
    clip: Option<Pending<Buffer>>,
    playing: Option<(Source, Gain)>,
    quiet_since: f64,
}

/// Фоновые записи по кругу. Каждая грузится, когда впервые понадобилась, и отдыхает, когда её не слышно.
/// Длина у всех разная, и вместе они не повторяются.
#[derive(Default)]
pub(super) struct Beds([BedVoice; 8]);

impl Beds {
    pub fn update(&mut self, context: &Context, output: &Node, files: &Files, levels: &[(Bed, f64); 8], random: &mut dyn Random) {
        let now = context.now();
        for (voice, &(bed, wanted)) in self.0.iter_mut().zip(levels) {
            let (file, level) = recording(bed);
            let is_heard = wanted > UNHEARD;
            if is_heard {
                voice.quiet_since = now;
                let clip = voice.clip.get_or_insert_with(|| files.clip(file)).get();
                if let (Some(clip), None) = (clip, &voice.playing) {
                    let gain = context.gain(0.0);
                    gain.connect(output);
                    let source = context.looped(clip, EDGE, clip.duration() - EDGE);
                    source.connect(&gain);
                    source.start(0.0, EDGE + random.unit() * (clip.duration() - 2.0 * EDGE));
                    voice.playing = Some((source, gain));
                }
            }
            let Some((source, gain)) = &voice.playing else { continue };
            gain.gain.glide(if is_heard { level * wanted } else { 0.0 }, now, TURN);
            if now - voice.quiet_since > REST {
                source.stop(0.0);
                gain.disconnect();
                voice.playing = None;
            }
        }
    }
}
