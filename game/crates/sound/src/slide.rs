use shared::random::Random;

use crate::city::CitySound;
use crate::files::Pending;
use crate::graph::{Buffer, Param};

const CLIPS: [&str; 2] = ["slide-1", "slide-2"];
const LEVEL: f64 = 0.5;
const CUT: f64 = 0.05;

/// Шарканье подката: записи грузятся, когда игра включила звук.
#[derive(Default)]
pub struct SlideSound {
    clips: Option<[Pending<Buffer>; 2]>,
}

/// Звучащий подкат: его можно оборвать раньше времени.
pub struct Sliding(Option<Param>);

impl SlideSound {
    pub fn prepare(&mut self, city: &CitySound) {
        if let (None, Some(files)) = (&self.clips, city.files()) {
            self.clips = Some(CLIPS.map(|name| files.clip(name)));
        }
    }

    pub fn play(&self, city: &CitySound, loudness: f64, pan: f64, random: &mut dyn Random) -> Sliding {
        let loaded: Vec<&Buffer> = self.clips.iter().flatten().filter_map(Pending::get).collect();
        let (false, true, Some(context), Some(output)) = (loaded.is_empty(), city.is_heard(), city.context(), city.world()) else {
            return Sliding(None);
        };
        let source = context.source(loaded[(random.unit() * loaded.len() as f64) as usize]);
        let gain = context.gain(LEVEL * loudness);
        source.rate.set(0.94 + random.unit() * 0.12);
        let panner = context.panner(pan);
        source.connect(&gain);
        gain.connect(&panner);
        panner.connect(output);
        source.start(0.0, 0.0);
        Sliding(Some(gain.gain.clone()))
    }
}

impl Sliding {
    pub fn cut(&self, city: &CitySound) {
        if let (Some(gain), Some(context)) = (&self.0, city.context()) {
            gain.glide(0.0, context.now(), CUT);
        }
    }
}
