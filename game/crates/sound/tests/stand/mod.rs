//! Звук, который ничего не играет, а записывает просьбы, и полка, где записи лежат сразу.
#![allow(dead_code)]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::Value;
use sound::files::{Files, Pending, Shelf};
use sound::graph::journal::{Journal, Kind, NodeStory};
use sound::graph::{Buffer, Context};

pub const RATE: f64 = 8000.0;

pub fn client(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../client").join(path)
}

pub fn golden(name: &str) -> Value {
    let text = std::fs::read_to_string(client("tests/golden").join(format!("{name}.json"))).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Эталон округлён до шестого знака, бесконечность в нём записана словом.
pub fn assert_golden(actual: &[f64], golden: &[&Value], what: &str) {
    assert_eq!(actual.len(), golden.len(), "{what}");
    for (actual, golden) in actual.iter().zip(golden) {
        let golden = golden.as_f64().unwrap_or(f64::INFINITY);
        assert!(*actual == golden || (actual - golden).abs() <= 0.500_001e-6, "{what}: {actual} вместо {golden}");
    }
}

/// Каких записей нет и что внутри у остальных.
#[derive(Clone, Default)]
pub struct Shelves {
    pub missing: Vec<&'static str>,
    pub samples: Option<Vec<f32>>,
    /// Записи ещё в пути.
    pub is_late: bool,
}

struct ReadyShelf {
    shelves: Shelves,
    asked: Rc<RefCell<Vec<String>>>,
}

impl Shelf for ReadyShelf {
    fn clip(&self, name: &str) -> Pending<Buffer> {
        self.asked.borrow_mut().push(format!("{name}.m4a"));
        if self.shelves.is_late {
            return Pending::default();
        }
        let is_missing = self.shelves.missing.contains(&name);
        let samples = self.shelves.samples.clone().unwrap_or_else(|| vec![0.5; RATE as usize * 50]);
        Pending::ready((!is_missing).then(|| Buffer::new(name, vec![samples], RATE)))
    }

    fn text(&self, file: &str) -> Pending<String> {
        self.asked.borrow_mut().push(file.to_owned());
        if self.shelves.is_late {
            return Pending::default();
        }
        Pending::ready((!self.shelves.missing.contains(&file)).then(|| std::fs::read_to_string(client("sounds").join(file)).unwrap()))
    }
}

pub struct Stand {
    pub context: Context,
    pub files: Files,
    pub asked: Rc<RefCell<Vec<String>>>,
}

impl Stand {
    pub fn new(shelves: Shelves) -> Self {
        let context = Context::journal(RATE);
        let asked = Rc::default();
        Self { files: Rc::new(ReadyShelf { shelves, asked: Rc::clone(&asked) }), context, asked }
    }

    pub fn go_to(&self, now: f64) {
        self.context.set_journal_time(now);
    }

    pub fn read<Answer>(&self, read: impl FnOnce(&Journal) -> Answer) -> Answer {
        self.context.read_journal(read).unwrap()
    }

    pub fn journal(&self) -> Journal {
        self.read(Clone::clone)
    }

    /// Номер последнего узла этого вида.
    pub fn last(&self, is_it: impl Fn(&Kind) -> bool) -> usize {
        self.read(|journal| *journal.nodes.iter().rfind(|(_, node)| is_it(&node.kind)).unwrap().0)
    }

    /// Запущенные записи от первой к последней: узел, имя, с какого времени.
    pub fn played(&self) -> Vec<Played> {
        self.read(|journal| {
            let played = journal.played();
            played.iter().map(|&(node, name)| Played { node, name: name.to_owned(), story: journal.nodes[&node].clone() }).collect()
        })
    }
}

#[derive(Clone, Debug)]
pub struct Played {
    pub node: usize,
    pub name: String,
    pub story: NodeStory,
}

impl Played {
    pub fn at(&self) -> f64 {
        self.story.started.unwrap().at
    }

    pub fn offset(&self) -> f64 {
        self.story.started.unwrap().offset
    }

    pub fn rate(&self) -> f64 {
        self.story.params[0].goal()
    }

    pub const fn is_looped(&self) -> bool {
        matches!(self.story.kind, Kind::Source { circle: Some(_), .. })
    }
}
