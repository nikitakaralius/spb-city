//! Звуковой поток: держит узлы, принимает команды и считает блок за блоком.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender};

use super::source::Start;
use super::timeline::{Event, Timeline};
use super::{BLOCK, Block, Lane, Moment, Process};

/// Откуда идёт звук: узел и номер его выхода.
type Wire = (usize, usize);

pub(crate) struct Slot {
    process: Box<dyn Process>,
    params: Vec<(Timeline, Vec<Wire>)>,
    lanes: Vec<Lane>,
    inputs: Vec<Wire>,
    outputs: Vec<Block>,
    /// Игра ещё держит узел в руках.
    is_held: bool,
    is_sounding: bool,
}

impl Slot {
    pub fn new(process: Box<dyn Process>, params: &[f64], outputs: usize) -> Box<Self> {
        Box::new(Self {
            process,
            params: params.iter().map(|&value| (Timeline::new(value), Vec::new())).collect(),
            lanes: params.iter().map(|_| Lane { values: [0.0; BLOCK], steady: true }).collect(),
            inputs: Vec::new(),
            outputs: (0..outputs).map(|_| Block::new()).collect(),
            is_held: true,
            is_sounding: false,
        })
    }
}

/// Куда вести провод: во вход узла или в его параметр.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Input(usize),
    Param(usize, usize),
}

pub(crate) enum Command {
    Add(usize, Box<Slot>),
    Connect(Wire, Target),
    Disconnect(usize, Option<usize>),
    Plan(usize, usize, Event),
    Cancel(usize, usize, f64),
    Start(usize, Start),
    Stop(usize, f64),
    Release(usize),
}

pub(crate) struct Engine {
    slots: Vec<Option<Box<Slot>>>,
    /// Узлы в том порядке, в каком их считать: сначала источники.
    order: Vec<usize>,
    is_tangled: bool,
    commands: Receiver<Command>,
    /// Убранные узлы освобождает игра, а не звуковой поток.
    garbage: Sender<(usize, Box<Slot>)>,
    frames: Arc<AtomicU64>,
    rate: f64,
    input: Block,
}

pub(crate) const OUTLET: usize = 0;

impl Engine {
    pub fn new(commands: Receiver<Command>, garbage: Sender<(usize, Box<Slot>)>, frames: Arc<AtomicU64>, rate: f64) -> Self {
        Self { slots: Vec::new(), order: Vec::new(), is_tangled: false, commands, garbage, frames, rate, input: Block::new() }
    }

    fn slot(&mut self, index: usize) -> Option<&mut Slot> {
        self.slots.get_mut(index)?.as_deref_mut()
    }

    fn obey(&mut self, command: Command, now: f64) {
        match command {
            Command::Add(index, slot) => {
                if self.slots.len() <= index {
                    self.slots.resize_with(index + 1, || None);
                }
                self.slots[index] = Some(slot);
                self.is_tangled = true;
            }
            Command::Connect(from, target) => {
                let wires = match target {
                    Target::Input(index) => self.slot(index).map(|slot| &mut slot.inputs),
                    Target::Param(index, param) => self.slot(index).map(|slot| &mut slot.params[param].1),
                };
                if let Some(wires) = wires
                    && !wires.contains(&from)
                {
                    wires.push(from);
                }
                self.is_tangled = true;
            }
            Command::Disconnect(index, target) => {
                for (place, slot) in self.slots.iter_mut().enumerate() {
                    if let Some(slot) = slot
                        && target.is_none_or(|target| target == place)
                    {
                        slot.inputs.retain(|wire| wire.0 != index);
                        if target.is_none() {
                            slot.params.iter_mut().for_each(|(_, wires)| wires.retain(|wire| wire.0 != index));
                        }
                    }
                }
                self.is_tangled = true;
            }
            Command::Plan(index, param, event) => {
                if let Some(slot) = self.slot(index) {
                    slot.params[param].0.plan(event, now);
                }
            }
            Command::Cancel(index, param, from) => {
                if let Some(slot) = self.slot(index) {
                    slot.params[param].0.cancel(from);
                }
            }
            Command::Start(index, start) => {
                if let Some(slot) = self.slot(index) {
                    let speed = slot.params.first().map_or(1.0, |(rate, _)| rate.planned(now));
                    slot.process.start(start, speed);
                    slot.is_sounding = true;
                }
            }
            Command::Stop(index, at) => {
                if let Some(slot) = self.slot(index) {
                    slot.process.stop(at);
                }
            }
            Command::Release(index) => {
                if let Some(slot) = self.slot(index) {
                    slot.is_held = false;
                }
            }
        }
    }

    /// Раскладывает узлы так, чтобы каждый считался после тех, кого слушает.
    fn untangle(&mut self) {
        fn visit(index: usize, slots: &[Option<Box<Slot>>], seen: &mut [bool], order: &mut Vec<usize>) {
            if std::mem::replace(&mut seen[index], true) {
                return;
            }
            let Some(slot) = &slots[index] else { return };
            for &(from, _) in slot.params.iter().flat_map(|(_, wires)| wires).chain(&slot.inputs) {
                visit(from, slots, seen, order);
            }
            order.push(index);
        }
        let mut seen = vec![false; self.slots.len()];
        self.order.clear();
        for index in 0..self.slots.len() {
            visit(index, &self.slots, &mut seen, &mut self.order);
        }
        self.is_tangled = false;
    }

    fn remove(&mut self, index: usize) {
        for slot in self.slots.iter_mut().flatten() {
            slot.inputs.retain(|wire| wire.0 != index);
            slot.params.iter_mut().for_each(|(_, wires)| wires.retain(|wire| wire.0 != index));
        }
        if let Some(slot) = self.slots[index].take() {
            // игра уже закрылась: узел просто пропадёт здесь
            let _ = self.garbage.send((index, slot));
        }
        self.is_tangled = true;
    }

    fn compute(&mut self, index: usize, moment: Moment) {
        let Some(mut slot) = self.slots[index].take() else { return };
        let input = &mut self.input;
        input.hush(1);
        for &(from, output) in &slot.inputs {
            if let Some(source) = &self.slots[from] {
                input.add(&source.outputs[output]);
            }
        }
        for ((timeline, wires), lane) in slot.params.iter_mut().zip(&mut slot.lanes) {
            timeline.fill(moment, lane, slot.process.is_slow());
            for &(from, output) in &*wires {
                if let Some(source) = &self.slots[from]
                    && !source.outputs[output].silent
                {
                    lane.steady = false;
                    for (at, value) in lane.values.iter_mut().enumerate() {
                        *value += source.outputs[output].mono(at);
                    }
                }
            }
        }
        slot.is_sounding = slot.process.process(input, &slot.lanes, &mut slot.outputs, moment);
        self.slots[index] = Some(slot);
    }

    /// Следующие 128 отсчётов для колонок.
    pub fn render(&mut self) -> &Block {
        let frame = self.frames.load(Relaxed);
        let moment = Moment { frame, rate: self.rate };
        while let Ok(command) = self.commands.try_recv() {
            self.obey(command, moment.seconds());
        }
        if self.is_tangled {
            self.untangle();
        }
        for place in 0..self.order.len() {
            self.compute(self.order[place], moment);
        }
        for place in 0..self.order.len() {
            let index = self.order[place];
            let is_done = self.slots[index].as_ref().is_some_and(|slot| !slot.is_held && !slot.is_sounding && slot.inputs.is_empty());
            if is_done && index != OUTLET {
                self.remove(index);
            }
        }
        self.frames.store(frame + BLOCK as u64, Relaxed);
        match self.slots.first() {
            Some(Some(outlet)) => &outlet.outputs[0],
            _ => &self.input,
        }
    }

    pub fn node_count(&self) -> usize {
        self.slots.iter().flatten().count()
    }
}
