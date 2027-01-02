use indexmap::IndexMap;
use shared::js;

use super::score::{Tune, next_bar};
use crate::files::{Files, Pending};
use crate::graph::{Buffer, Context, Gain, Node, Source};

/// За сколько секунд ставить следующий кусок.
const AHEAD: f64 = 0.4;
const LEAST: f64 = 0.03;
const CUT: f64 = 0.12;

struct Playing {
    tune: Tune,
    gain: Gain,
    sources: Vec<Source>,
    piece: Option<&'static str>,
    /// Когда вступил первый кусок и когда вступит следующий.
    started_at: Option<f64>,
    next_at: f64,
}

fn following(pieces: &[&'static str], piece: Option<&str>) -> &'static str {
    let index = pieces.iter().position(|one| Some(*one) == piece).map_or(0, |index| index + 1);
    pieces[index % pieces.len()]
}

fn start(context: &Context, output: &Node, clip: &Buffer, at: f64) -> Source {
    let source = context.source(clip);
    source.connect(output);
    source.start(at, 0.0);
    source
}

fn create_gain(context: &Context, output: &Node, level: f64) -> Gain {
    let gain = context.gain(level);
    gain.connect(output);
    gain
}

/// Играет куски встык по часам звука. Держит в памяти только те записи, что нужны сейчас и скоро.
#[derive(Default)]
pub struct Player {
    clips: IndexMap<&'static str, Pending<Buffer>>,
    playing: Option<Playing>,
}

/// Куда играть музыку и откуда брать записи.
pub struct MusicOut<'city> {
    pub context: &'city Context,
    pub output: &'city Node,
    pub files: &'city Files,
}

impl Player {
    fn keep(&mut self, files: &Files, names: &[&'static str]) {
        self.clips.retain(|name, _| names.contains(name));
        for &name in names {
            self.clips.entry(name).or_insert_with(|| files.clip(&format!("music/{name}")));
        }
    }

    fn clip(&self, name: &str) -> Option<&Buffer> {
        self.clips.get(name)?.get()
    }

    fn leave(&self, playing: Playing, context: &Context, output: &Node, is_done: bool) {
        let Playing { tune, gain, mut sources, piece, started_at, next_at } = playing;
        let now = context.now();
        let strike = tune
            .ending
            .filter(|_| is_done)
            .and_then(|ending| Some((self.clip(ending.piece)?, next_bar(started_at?, now + LEAST, ending.bar))));
        let (at, time) = strike.map_or((now, tune.fade / 3.0), |(_, at)| (at, CUT));
        if strike.is_none()
            && !tune.once
            && piece.is_some()
            && next_at > now
            && next_at < at + tune.fade
            && let Some(next) = self.clip(following(tune.pieces, piece))
        {
            sources.push(start(context, &gain, next, next_at));
        }
        gain.gain.glide(0.0, at, time);
        for source in &sources {
            source.stop(at + time * 6.0);
        }
        if let Some((last, at)) = strike {
            start(context, &create_gain(context, output, tune.level), last, at);
        }
    }

    fn go_on(&mut self, context: &Context) {
        let Some(playing) = &self.playing else { return };
        let Playing { tune, piece, next_at, .. } = *playing;
        if next_at - context.now() > AHEAD || (tune.once && piece.is_some()) {
            return;
        }
        let name = following(tune.pieces, piece);
        let Some(clip) = self.clip(name) else { return };
        let at = js::max(next_at, context.now() + LEAST);
        let source = start(context, &playing.gain, clip, at);
        let Some(playing) = &mut self.playing else { return };
        if at > next_at || playing.started_at.is_none() {
            playing.started_at = Some(at);
        }
        if playing.sources.len() > 1 {
            playing.sources.drain(..playing.sources.len() - 1);
        }
        playing.sources.push(source);
        playing.piece = Some(name);
        playing.next_at = at + tune.step;
    }

    /// Каждый кадр. `is_done` просит закончить последним ударом, а не затихнуть.
    pub fn step(&mut self, out: &MusicOut, tune: Option<Tune>, ahead: &[&'static str], is_done: bool) {
        let &MusicOut { context, output, files } = out;
        if self.playing.as_ref().is_some_and(|playing| Some(playing.tune.name) != tune.map(|tune| tune.name))
            && let Some(playing) = self.playing.take()
        {
            self.leave(playing, context, output, is_done);
        }
        let names: Vec<&'static str> = tune.iter().flat_map(|tune| tune.pieces).chain(ahead).copied().collect();
        self.keep(files, &names);
        let Some(tune) = tune else { return };
        let playing = self.playing.get_or_insert_with(|| Playing {
            tune,
            gain: create_gain(context, output, tune.level),
            sources: Vec::new(),
            piece: None,
            started_at: None,
            next_at: context.now(),
        });
        playing.tune = tune;
        self.go_on(context);
    }
}
