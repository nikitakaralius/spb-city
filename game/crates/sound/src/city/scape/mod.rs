//! Звучание места: фоновые записи и одиночные голоса вокруг игрока.

mod beds;
mod callers;
mod mood;

use std::collections::HashMap;

use shared::random::Random;

use self::beds::Beds;
pub use self::callers::{CALLERS, Caller, Roll};
pub use self::mood::{Bed, SoundPlace, bed_levels};
use super::mixer::Buses;
use crate::clip::{Play, play_clip};
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context};

const FULL: f64 = 12.0;

pub(super) struct Scape {
    beds: Beds,
    roll: Roll<'static>,
    /// Кто подал голос, но запись ещё грузится.
    waiting: Vec<(&'static Caller, Pending<Buffer>)>,
    /// Голоса, которые уже звучали: во второй раз ждать не надо.
    known: HashMap<&'static str, Pending<Buffer>>,
}

impl Scape {
    pub fn new(random: &mut dyn Random) -> Self {
        Self { beds: Beds::default(), roll: Roll::new(&CALLERS, random), waiting: Vec::new(), known: HashMap::new() }
    }

    pub fn update(&mut self, context: &Context, buses: &Buses, files: &Files, place: &SoundPlace, dt: f64, random: &mut dyn Random) {
        self.beds.update(context, &buses.city, files, &bed_levels(place), random);
        for caller in self.roll.step(dt, place, random) {
            let file = caller.files[(random.unit() * caller.files.len() as f64) as usize];
            let clip = self.known.entry(file).or_insert_with(|| files.clip(&format!("city/{file}")));
            self.waiting.push((caller, clip.clone()));
        }
        self.waiting.retain(|(caller, clip)| {
            if let Some(clip) = clip.get() {
                call(context, buses, caller, clip, random);
            }
            !clip.is_settled()
        });
    }
}

fn call(context: &Context, buses: &Buses, caller: &Caller, clip: &Buffer, random: &mut dyn Random) {
    let away = random.between(caller.distance.0, caller.distance.1);
    let rate = 0.94 + random.unit() * 0.12;
    let pan = random.unit() * 1.7 - 0.85;
    play_clip(
        context,
        clip,
        &buses.world,
        Play { level: caller.level / (1.0 + away / FULL), rate, pan, air: 16000.0 / (1.0 + away / 45.0), delay: 0.0 },
    );
}
