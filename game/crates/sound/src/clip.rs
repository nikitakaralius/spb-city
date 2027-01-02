//! Сыграть запись один раз или пустить по кругу.

use shared::random::Random;

use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, FilterKind, Node, Param, Source};

/// Как сыграть запись.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub level: f64,
    pub rate: f64,
    /// Сторона: -1 слева, 1 справа.
    pub pan: f64,
    /// Верхняя частота, которая долетает; 0 значит все.
    pub air: f64,
    /// Через сколько секунд.
    pub delay: f64,
}

impl Default for Play {
    fn default() -> Self {
        Self { level: 1.0, rate: 1.0, pan: 0.0, air: 0.0, delay: 0.0 }
    }
}

pub fn play_clip(context: &Context, clip: &Buffer, output: &Node, play: Play) -> Source {
    let source = context.source(clip);
    let gain = context.gain(play.level);
    let panner = context.panner(play.pan);
    source.rate.set(play.rate);
    if play.air != 0.0 {
        let filter = context.filter(FilterKind::Lowpass, play.air);
        source.connect(&filter);
        filter.connect(&gain);
    } else {
        source.connect(&gain);
    }
    gain.connect(&panner);
    panner.connect(output);
    source.start(context.now() + play.delay, 0.0);
    source
}

/// Запись, замкнутая в кольцо. Сначала её не слышно.
#[derive(Clone)]
pub struct LoopedClip {
    pub source: Source,
    pub gain: Param,
    pub rate: Param,
}

/// Края у файла повторены, поэтому стыка нет.
const EDGE: f64 = 0.1;

pub fn loop_clip(context: &Context, clip: &Buffer, output: &Node, random: &mut dyn Random) -> LoopedClip {
    let source = context.looped(clip, EDGE, clip.duration() - EDGE);
    let gain = context.gain(0.0);
    source.connect(&gain);
    gain.connect(output);
    source.start(0.0, EDGE + random.unit() * (clip.duration() - 2.0 * EDGE));
    LoopedClip { rate: source.rate.clone(), gain: gain.gain.clone(), source }
}

/// Похожие записи: берёт случайную, но не ту же самую два раза подряд.
pub struct Takes {
    clips: Vec<Pending<Buffer>>,
    last: Option<usize>,
}

impl Takes {
    /// Файлы `<имя>-1`, `<имя>-2` и дальше.
    pub fn load(files: &Files, name: &str, count: usize) -> Self {
        Self { clips: (1..=count).map(|number| files.clip(&format!("{name}-{number}"))).collect(), last: None }
    }

    pub fn pick(&mut self, random: &mut dyn Random) -> Option<Buffer> {
        let loaded = self.clips.iter().filter(|clip| clip.get().is_some()).count();
        let fresh: Vec<usize> =
            (0..self.clips.len()).filter(|&index| self.clips[index].get().is_some() && (loaded == 1 || self.last != Some(index))).collect();
        self.last = fresh.get((random.unit() * fresh.len() as f64) as usize).copied();
        self.clips[self.last?].get().cloned()
    }

    /// Все записи загружены или не нашлись.
    pub fn is_settled(&self) -> bool {
        self.clips.iter().all(Pending::is_settled)
    }

    pub(crate) fn loaded(&self) -> Vec<&Buffer> {
        self.clips.iter().filter_map(Pending::get).collect()
    }
}
