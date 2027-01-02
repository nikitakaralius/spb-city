use shared::js;
use shared::random::Random;

use crate::clip::{Play, Takes, play_clip};
use crate::files::Files;
use crate::graph::{Context, Node};

/// По чему ступает нога.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    #[default]
    Stone,
    Grass,
    Snow,
    Roof,
}

/// Поверхность, набор записей, сколько их и громкость.
const SETS: [(Surface, &str, usize, f64); 4] = [
    (Surface::Stone, "step-stone", 6, 0.3),
    (Surface::Grass, "step-grass", 5, 0.5),
    (Surface::Snow, "step-snow", 6, 0.34),
    (Surface::Roof, "step-roof", 6, 0.3),
];
const RUN: f64 = 0.3;
const STROLL: f64 = 0.75;

/// Как сильно ступает нога: чем короче пауза между шагами, тем твёрже.
pub fn step_force(pause: f64) -> f64 {
    0.5 + 0.5 * js::clamp((STROLL - pause) / (STROLL - RUN), 0.0, 1.0)
}

struct Set {
    clips: Takes,
    level: f64,
    last: Option<usize>,
}

/// Шаги игрока записями: каждый раз другая, со своей высотой, ноги чуть слева и справа.
pub(super) struct Steps {
    sets: [Set; 4],
    side: f64,
    stepped_at: f64,
}

impl Steps {
    pub fn new(files: &Files) -> Self {
        let sets = SETS.map(|(_, name, count, level)| Set { clips: Takes::load(files, &format!("city/{name}"), count), level, last: None });
        Self { sets, side: 1.0, stepped_at: 0.0 }
    }

    /// Пока записи не загрузились, молчит.
    pub fn step(&mut self, context: &Context, output: &Node, surface: Surface, random: &mut dyn Random) {
        let Some(place) = SETS.iter().position(|set| set.0 == surface) else { return };
        let set = &mut self.sets[place];
        if !set.clips.is_settled() {
            return;
        }
        let loaded = set.clips.loaded();
        if loaded.is_empty() {
            return;
        }
        let mut index = (random.unit() * (loaded.len() - 1) as f64) as usize;
        if index >= set.last.unwrap_or(loaded.len()) {
            index += 1;
        }
        let clip = loaded[index].clone();
        set.last = Some(index);
        self.side = -self.side;
        let now = context.now();
        let force = step_force(now - self.stepped_at);
        self.stepped_at = now;
        let level = set.level * force * (0.85 + random.unit() * 0.3);
        let rate = 0.93 + random.unit() * 0.14;
        play_clip(context, &clip, output, Play { level, rate, pan: self.side * 0.12, ..Play::default() });
    }
}
