//! Звук оружия: выстрелы, перезарядка, гильзы и знак убийства.

mod table;
mod whizz;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use shared::random::Random;

pub use self::table::{GunClip, GunStep, GunTable, gun_table};
pub use self::whizz::closeness_of;
use crate::city::CitySound;
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, FilterKind, Node};

/// Громкость, с которой запись перестаёт быть тишиной.
const SILENCE: f32 = 0.02;
const PITCH_SPREAD: f64 = 0.03;

/// Насколько выстрел приглушает город: с глушителем вдвое меньше.
const fn duck_of(step: GunStep) -> Option<f64> {
    match step {
        GunStep::Shot => Some(1.0),
        GunStep::Quiet => Some(0.5),
        _ => None,
    }
}

/// Как слышно это действие.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GunPlay {
    pub loudness: f64,
    pub pan: f64,
    /// Верхняя частота; 0 значит все.
    pub tone: f64,
    /// Через сколько секунд.
    pub delay: f64,
}

impl Default for GunPlay {
    fn default() -> Self {
        Self { loudness: 1.0, pan: 0.0, tone: 0.0, delay: 0.0 }
    }
}

/// Куда идут выстрелы, куда перезарядка и гильзы, а куда знак убийства: мимо компрессора стрельбы, иначе очередь его заглушит.
#[derive(Clone)]
pub struct GunOuts {
    pub shots: Node,
    pub hands: Node,
    pub signs: Node,
}

/// Секунда, с которой в записи начинается звук.
fn sound_start(buffer: &Buffer) -> f64 {
    let first = buffer.channel(0).iter().position(|value| value.abs() > SILENCE);
    first.map_or(0.0, |first| shared::js::max(0.0, first as f64 / buffer.rate() - 0.001))
}

pub struct GunSound {
    context: Context,
    outs: GunOuts,
    table: GunTable,
    clips: BTreeMap<String, Pending<Buffer>>,
    starts: HashMap<String, f64>,
    last: HashMap<String, String>,
}

impl GunSound {
    pub fn new(context: &Context, outs: GunOuts, files: &Files) -> Self {
        let table = gun_table();
        let names: BTreeSet<&String> = table.values().flat_map(|clip| &clip.files).collect();
        let clips = names.into_iter().map(|file| (file.clone(), files.clip(file))).collect();
        Self { context: context.clone(), outs, table, clips, starts: HashMap::new(), last: HashMap::new() }
    }

    pub fn is_ready(&self) -> bool {
        self.clips.values().all(Pending::is_settled)
    }

    pub fn play(&mut self, step: GunStep, weapon: Option<&str>, play: GunPlay, random: &mut dyn Random) {
        let own = weapon.map(|weapon| format!("{weapon}-{}", step.name())).filter(|name| self.table.contains_key(name));
        let name = own.unwrap_or_else(|| step.name().to_owned());
        let Some(GunClip { files, level, rate }) = self.table.get(&name) else { return };
        let previous = self.last.get(&name);
        let fresh: Vec<&String> = files.iter().filter(|file| files.len() == 1 || Some(*file) != previous).collect();
        let file = fresh[(random.unit() * fresh.len() as f64) as usize].clone();
        self.last.insert(name, file.clone());
        let Some(buffer) = self.clips.get(&file).and_then(Pending::get) else { return };
        let offset = *self.starts.entry(file).or_insert_with(|| sound_start(buffer));
        let spread = if step == GunStep::Kill { 0.0 } else { PITCH_SPREAD };
        let output = match step {
            GunStep::Shot | GunStep::Quiet => &self.outs.shots,
            GunStep::Kill => &self.outs.signs,
            _ => &self.outs.hands,
        };

        let context = &self.context;
        let source = context.source(buffer);
        let gain = context.gain(level * play.loudness);
        source.rate.set(rate * (1.0 + (random.unit() * 2.0 - 1.0) * spread));
        if play.tone != 0.0 {
            let filter = context.filter(FilterKind::Lowpass, play.tone);
            filter.q.set(0.0);
            source.connect(&filter);
            filter.connect(&gain);
        } else {
            source.connect(&gain);
        }
        if play.pan != 0.0 {
            let panner = context.panner(play.pan);
            gain.connect(&panner);
            panner.connect(output);
        } else {
            gain.connect(output);
        }
        source.start(if play.delay != 0.0 { context.now() + play.delay } else { 0.0 }, offset);
    }
}

/// Звук оружия через звук города: заводится, когда игра включила свой, и молчит, когда тот выключен.
#[derive(Default)]
pub struct GunVoice {
    sound: Option<GunSound>,
}

impl GunVoice {
    pub fn prepare(&mut self, city: &CitySound) {
        if let (None, Some(context), Some(buses), Some(files)) = (&self.sound, city.context(), city.buses(), city.files()) {
            let outs = GunOuts { shots: (*buses.shots).clone(), hands: (*buses.hands).clone(), signs: (*buses.signs).clone() };
            self.sound = Some(GunSound::new(context, outs, files));
        }
    }

    pub fn play(&mut self, city: &CitySound, step: GunStep, weapon: Option<&str>, play: GunPlay, random: &mut dyn Random) {
        self.prepare(city);
        let Some(sound) = self.sound.as_mut().filter(|_| city.is_heard()) else { return };
        sound.play(step, weapon, play, random);
        if let Some(duck) = duck_of(step) {
            city.duck(play.loudness * duck);
        }
    }
}
