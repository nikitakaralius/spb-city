//! Запись команд вместо звука: что игра попросила сыграть, куда и с какими настройками.
//! Нужна проверкам, своим и соседним.

use std::collections::BTreeMap;

pub use super::native::journal_types::{Circle, Event, Start, Target};
use super::{FilterKind, Press, Wave};

/// Что это за узел.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Speakers,
    Gain,
    Filter(FilterKind),
    Panner,
    Compressor(Press),
    Shaper,
    Convolver,
    Analyser,
    Oscillator(Wave),
    Source { buffer: String, circle: Option<Circle> },
    Motor,
}

/// Параметр: с чего начал и что с ним делали.
#[derive(Clone, Debug, PartialEq)]
pub struct ParamStory {
    pub value: f64,
    pub plans: Vec<Event>,
}

impl ParamStory {
    /// К чему параметр в итоге идёт.
    pub fn goal(&self) -> f64 {
        self.plans.last().map_or(self.value, |event| match *event {
            Event::Set { value, .. } | Event::Linear { value, .. } | Event::Exponential { value, .. } => value,
            Event::Glide { target, .. } => target,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeStory {
    pub kind: Kind,
    pub params: Vec<ParamStory>,
    /// Выход и куда он ведёт.
    pub links: Vec<(usize, Target)>,
    pub started: Option<Start>,
    pub stopped: Option<f64>,
}

/// Всё, что случилось со звуком с начала записи.
#[derive(Clone, Debug, Default)]
pub struct Journal {
    pub(crate) now: f64,
    pub nodes: BTreeMap<usize, NodeStory>,
}

impl Journal {
    /// Узлы от этого до колонок, без него самого.
    pub fn path(&self, node: usize, output: usize) -> Vec<&NodeStory> {
        let mut steps = Vec::new();
        let (mut at, mut output) = (node, output);
        while let Some(next) = self.nodes[&at].links.iter().find_map(|&(from, target)| match target {
            Target::Input(next) if from == output => Some(next),
            _ => None,
        }) {
            steps.push(&self.nodes[&next]);
            (at, output) = (next, 0);
        }
        steps
    }

    /// Итоговая громкость на пути до колонок.
    pub fn loudness(&self, node: usize, output: usize) -> f64 {
        self.path(node, output).iter().filter(|step| step.kind == Kind::Gain).fold(1.0, |level, step| level * step.params[0].goal())
    }

    /// Самый глухой срез на пути до колонок.
    pub fn tone(&self, node: usize, output: usize) -> f64 {
        self.path(node, output)
            .iter()
            .filter(|step| step.kind == Kind::Filter(FilterKind::Lowpass))
            .fold(f64::INFINITY, |tone, step| tone.min(step.params[0].goal()))
    }

    /// Запущенные записи в том порядке, в каком их создали: номер узла и имя записи.
    pub fn played(&self) -> Vec<(usize, &str)> {
        self.nodes
            .iter()
            .filter_map(|(&id, node)| match &node.kind {
                Kind::Source { buffer, .. } if node.started.is_some() => Some((id, buffer.as_str())),
                _ => None,
            })
            .collect()
    }
}
