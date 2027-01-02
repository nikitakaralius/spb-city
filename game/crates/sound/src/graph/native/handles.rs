//! Ручки игры: контекст, узлы и параметры. Все дешёвые, копируются и шлют команды в звуковой поток.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use cpal::traits::StreamTrait;
use shared::random::Random;

use super::super::journal::{Journal, Kind, NodeStory, ParamStory};
use super::super::{FilterKind, MotorCycles, Press, Wave};
use super::analyser::{Listener, Tape};
use super::biquad::Biquad;
use super::compressor::Squeeze;
use super::convolver::Room;
use super::engine::{self, Command, Engine, OUTLET, Slot, Target};
use super::motor::{self, MotorVoice};
use super::oscillator::Tone;
use super::simple::{Outlet, Shaper, Side, Volume};
use super::source::{Circle, Player, Start};
use super::waves::WaveTable;
use super::{BLOCK, Event, Process, speakers};

fn lock<Value>(mutex: &Mutex<Value>) -> MutexGuard<'_, Value> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Запись в памяти, уже в частоте звука.
#[derive(Clone, Debug)]
pub struct Buffer {
    name: Arc<str>,
    channels: Arc<[Arc<[f32]>]>,
    rate: f64,
}

impl Buffer {
    pub fn new(name: &str, channels: Vec<Vec<f32>>, rate: f64) -> Self {
        Self { name: name.into(), channels: channels.into_iter().map(Arc::from).collect(), rate }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> f64 {
        self.frames() as f64 / self.rate
    }

    pub fn frames(&self) -> usize {
        self.channels[0].len()
    }

    pub const fn rate(&self) -> f64 {
        self.rate
    }

    pub fn channels(&self) -> usize {
        self.channels.len()
    }

    pub fn channel(&self, index: usize) -> Cow<'_, [f32]> {
        Cow::Borrowed(&self.channels[index])
    }

    pub(crate) fn samples(&self, channel: usize) -> &[f32] {
        &self.channels[channel]
    }
}

struct Live {
    commands: Sender<Command>,
    garbage: Mutex<Receiver<(usize, Box<Slot>)>>,
}

enum Line {
    Live(Live),
    Journal(Mutex<Journal>),
}

struct Ids {
    next: usize,
    free: Vec<usize>,
}

struct Shared {
    line: Line,
    ids: Mutex<Ids>,
    frames: Arc<AtomicU64>,
    rate: f64,
    is_running: AtomicBool,
    waves: Mutex<HashMap<Wave, Arc<WaveTable>>>,
    stream: Mutex<Option<cpal::Stream>>,
}

impl Shared {
    fn new(line: Line, frames: Arc<AtomicU64>, rate: f64) -> Self {
        Self {
            line,
            ids: Mutex::new(Ids { next: 0, free: Vec::new() }),
            frames,
            rate,
            is_running: AtomicBool::new(true),
            waves: Mutex::default(),
            stream: Mutex::new(None),
        }
    }

    fn now(&self) -> f64 {
        match &self.line {
            Line::Live(_) => self.frames.load(Relaxed) as f64 / self.rate,
            Line::Journal(journal) => lock(journal).now,
        }
    }

    fn send(&self, command: Command) {
        match &self.line {
            // поток уже закрыт: играть всё равно некому
            Line::Live(live) => drop(live.commands.send(command)),
            Line::Journal(journal) => write(&mut lock(journal), &command),
        }
    }

    fn sweep(&self) {
        if let Line::Live(live) = &self.line {
            let gone: Vec<_> = lock(&live.garbage).try_iter().collect();
            lock(&self.ids).free.extend(gone.iter().map(|(index, _)| *index));
        }
    }
}

fn write(journal: &mut Journal, command: &Command) {
    let now = journal.now;
    let mut change = |index: &usize, act: &dyn Fn(&mut NodeStory)| {
        if let Some(node) = journal.nodes.get_mut(index) {
            act(node);
        }
    };
    match command {
        Command::Connect((from, output), target) => change(from, &|node| {
            if !node.links.contains(&(*output, *target)) {
                node.links.push((*output, *target));
            }
        }),
        Command::Disconnect(index, None) => change(index, &|node| node.links.clear()),
        Command::Disconnect(index, Some(target)) => change(index, &|node| node.links.retain(|link| link.1 != Target::Input(*target))),
        Command::Plan(index, param, event) => change(index, &|node| match *event {
            // присвоение значения сразу: в записи это не план, а новое начало
            Event::Set { value, at } if at == f64::NEG_INFINITY => node.params[*param] = ParamStory { value, plans: Vec::new() },
            event => node.params[*param].plans.push(event),
        }),
        Command::Cancel(index, param, from) => change(index, &|node| node.params[*param].plans.retain(|event| event.at() < *from)),
        Command::Start(index, start) => change(index, &|node| node.started = Some(*start)),
        Command::Stop(index, at) => change(index, &|node| node.stopped = Some(at.max(now))),
        Command::Add(..) | Command::Release(_) => {}
    }
}

/// Звук целиком: создаёт узлы и знает своё время.
#[derive(Clone)]
pub struct Context {
    shared: Arc<Shared>,
    outlet: Node,
}

/// Считает звук в память, без колонок.
pub struct Studio {
    engine: Engine,
}

impl Studio {
    /// Левый и правый канал следующих отсчётов; длина округляется вверх до 128.
    pub fn render(&mut self, frames: usize) -> [Vec<f32>; 2] {
        let mut sides = [Vec::with_capacity(frames + BLOCK), Vec::with_capacity(frames + BLOCK)];
        while sides[0].len() < frames {
            let block = self.engine.render();
            sides[0].extend_from_slice(&block.data[0]);
            sides[1].extend_from_slice(&block.data[block.channels - 1]);
        }
        sides
    }

    /// Сколько узлов сейчас держит движок: проверить, что отзвучавшие убраны.
    pub fn node_count(&self) -> usize {
        self.engine.node_count()
    }
}

impl Context {
    fn live(rate: f64) -> (Self, Engine) {
        let (commands, inbox) = channel();
        let (trash, garbage) = channel();
        let frames = Arc::new(AtomicU64::new(0));
        let engine = Engine::new(inbox, trash, frames.clone(), rate);
        (Self::with(Line::Live(Live { commands, garbage: Mutex::new(garbage) }), frames, rate), engine)
    }

    fn with(line: Line, frames: Arc<AtomicU64>, rate: f64) -> Self {
        let shared = Arc::new(Shared::new(line, frames, rate));
        let outlet = create(&shared, Kind::Speakers, Box::new(Outlet), &[], 1);
        Self { shared, outlet }
    }

    /// Звук в колонки по умолчанию; за сменой колонок следит система.
    pub fn speakers() -> Result<Self, String> {
        let outlet = speakers::Outlet::find()?;
        let (context, engine) = Self::live(outlet.rate());
        let stream = outlet.open(Arc::new(Mutex::new(engine)))?;
        *lock(&context.shared.stream) = Some(stream);
        Ok(context)
    }

    /// Звук в память: для проверок и записи.
    pub fn offline(rate: f64) -> (Self, Studio) {
        let (context, engine) = Self::live(rate);
        (context, Studio { engine })
    }

    /// Звука нет, но каждая просьба записывается.
    pub fn journal(rate: f64) -> Self {
        Self::with(Line::Journal(Mutex::default()), Arc::default(), rate)
    }

    /// Читает запись просьб; у настоящего звука её нет.
    pub fn read_journal<Answer>(&self, read: impl FnOnce(&Journal) -> Answer) -> Option<Answer> {
        match &self.shared.line {
            Line::Journal(journal) => Some(read(&lock(journal))),
            Line::Live(_) => None,
        }
    }

    /// Переводит часы записи просьб.
    pub fn set_journal_time(&self, now: f64) {
        if let Line::Journal(journal) = &self.shared.line {
            lock(journal).now = now;
        }
    }

    /// Секунды звука с начала.
    pub fn now(&self) -> f64 {
        self.shared.now()
    }

    /// Отсчётов в секунду.
    pub fn rate(&self) -> f64 {
        self.shared.rate
    }

    pub fn is_running(&self) -> bool {
        self.shared.is_running.load(Relaxed)
    }

    pub fn resume(&self) {
        if let Some(stream) = &*lock(&self.shared.stream)
            && let Err(error) = stream.play()
        {
            eprintln!("Звук: {error}");
            return;
        }
        self.shared.is_running.store(true, Relaxed);
    }

    pub fn suspend(&self) {
        if let Some(stream) = &*lock(&self.shared.stream)
            && let Err(error) = stream.pause()
        {
            eprintln!("Звук: {error}");
            return;
        }
        self.shared.is_running.store(false, Relaxed);
    }

    /// Вход колонок.
    pub const fn destination(&self) -> &Node {
        &self.outlet
    }

    fn node(&self, kind: Kind, process: impl Process + 'static, params: &[f64]) -> Node {
        create(&self.shared, kind, Box::new(process), params, 1)
    }

    pub fn buffer(&self, name: &str, channels: Vec<Vec<f32>>) -> Buffer {
        Buffer::new(name, channels, self.rate())
    }

    pub fn gain(&self, value: f64) -> Gain {
        let node = self.node(Kind::Gain, Volume, &[value]);
        Gain { gain: node.param(0), node }
    }

    pub fn filter(&self, kind: FilterKind, frequency: f64) -> Filter {
        let node = self.node(Kind::Filter(kind), Biquad::new(kind), &[frequency, 1.0, 0.0]);
        Filter { frequency: node.param(0), q: node.param(1), gain: node.param(2), node }
    }

    pub fn panner(&self, pan: f64) -> Panner {
        let node = self.node(Kind::Panner, Side, &[pan]);
        Panner { pan: node.param(0), node }
    }

    pub fn compressor(&self, press: Press) -> Compressor {
        let Press { threshold, knee, ratio, attack, release } = press;
        Compressor { node: self.node(Kind::Compressor(press), Squeeze::new(), &[threshold, knee, ratio, attack, release]) }
    }

    /// Меняет каждый отсчёт по кривой: первая точка для -1, последняя для 1.
    pub fn shaper(&self, curve: Vec<f32>) -> Node {
        self.node(Kind::Shaper, Shaper { curve }, &[])
    }

    /// Отзвук места.
    pub fn convolver(&self, answer: &Buffer) -> Node {
        self.node(Kind::Convolver, Room::new(&answer.channels, self.rate()), &[])
    }

    /// Запоминает последние `length` отсчётов.
    pub fn analyser(&self, length: usize) -> Analyser {
        let tape = Tape::new(length);
        Analyser { node: self.node(Kind::Analyser, Listener(tape.clone()), &[]), tape }
    }

    pub fn oscillator(&self, wave: Wave, frequency: f64) -> Oscillator {
        let table = lock(&self.shared.waves).entry(wave).or_insert_with(|| Arc::new(WaveTable::new(wave, self.rate()))).clone();
        let node = self.node(Kind::Oscillator(wave), Tone::new(table), &[frequency]);
        Oscillator { frequency: node.param(0), node }
    }

    /// Запись на один раз.
    pub fn source(&self, buffer: &Buffer) -> Source {
        self.play(buffer, None)
    }

    /// Запись по кругу, от и до в секундах.
    pub fn looped(&self, buffer: &Buffer, from: f64, to: f64) -> Source {
        self.play(buffer, Some(Circle { from, to }))
    }

    fn play(&self, buffer: &Buffer, circle: Option<Circle>) -> Source {
        let kind = Kind::Source { buffer: buffer.name().to_owned(), circle };
        let node = self.node(kind, Player::new(buffer.clone(), circle), &[1.0]);
        Source { rate: node.param(0), node }
    }

    /// Мотор машины: выход 0 это выхлоп, выход 1 впуск.
    pub fn motor(&self, recording: &Buffer, cycles: &MotorCycles, random: impl Random + Send + 'static) -> Motor {
        let voice = MotorVoice::new(recording.channels[0].clone(), cycles, self.rate(), Box::new(random));
        let node = create(&self.shared, Kind::Motor, Box::new(motor::Engine::new(voice)), &[900.0, 0.0], 2);
        Motor { rpm: node.param(0), load: node.param(1), node }
    }
}

fn create(shared: &Arc<Shared>, kind: Kind, process: Box<dyn Process>, params: &[f64], outputs: usize) -> Node {
    shared.sweep();
    let index = {
        let mut ids = lock(&shared.ids);
        ids.free.pop().unwrap_or_else(|| {
            ids.next += 1;
            ids.next - 1
        })
    };
    if let Line::Journal(journal) = &shared.line {
        let params = params.iter().map(|&value| ParamStory { value, plans: Vec::new() }).collect();
        lock(journal).nodes.insert(index, NodeStory { kind, params, links: Vec::new(), started: None, stopped: None });
    }
    shared.send(Command::Add(index, engine::Slot::new(process, params, outputs)));
    Node(Arc::new(Held { shared: Arc::clone(shared), index }))
}

struct Held {
    shared: Arc<Shared>,
    index: usize,
}

impl Drop for Held {
    fn drop(&mut self) {
        if self.index != OUTLET {
            self.shared.send(Command::Release(self.index));
        }
    }
}

/// Узел графа. Пока ручка жива или узел звучит, он остаётся на месте.
#[derive(Clone)]
pub struct Node(Arc<Held>);

impl Node {
    fn param(&self, index: usize) -> Param {
        Param { node: self.clone(), index }
    }

    fn send(&self, command: Command) {
        self.0.shared.send(command);
    }

    /// Номер узла в записи просьб.
    pub fn index(&self) -> usize {
        self.0.index
    }

    pub fn connect(&self, target: &Self) {
        self.connect_output(0, target);
    }

    pub fn connect_output(&self, output: usize, target: &Self) {
        self.send(Command::Connect((self.index(), output), Target::Input(target.index())));
    }

    /// Звук качает параметр.
    pub fn modulate(&self, param: &Param) {
        self.send(Command::Connect((self.index(), 0), Target::Param(param.node.index(), param.index)));
    }

    /// Отключает от всего.
    pub fn disconnect(&self) {
        self.send(Command::Disconnect(self.index(), None));
    }

    pub fn disconnect_from(&self, target: &Self) {
        self.send(Command::Disconnect(self.index(), Some(target.index())));
    }
}

/// Параметр узла с расписанием. Нечисла он пропускает мимо: прежнее значение остаётся.
#[derive(Clone)]
pub struct Param {
    node: Node,
    index: usize,
}

impl Param {
    fn plan(&self, event: Event, numbers: [f64; 3]) {
        if numbers.iter().all(|number| number.is_finite()) {
            self.node.send(Command::Plan(self.node.index(), self.index, event));
        }
    }

    /// Ставит значение сразу.
    pub fn set(&self, value: f64) {
        self.plan(Event::Set { value, at: f64::NEG_INFINITY }, [value, 0.0, 0.0]);
    }

    pub fn set_at(&self, value: f64, at: f64) {
        self.plan(Event::Set { value, at }, [value, at, 0.0]);
    }

    /// С момента `at` приближается к цели; за `constant` секунд проходит две трети пути.
    pub fn glide(&self, target: f64, at: f64, constant: f64) {
        self.plan(Event::Glide { target, at, constant }, [target, at, constant]);
    }

    pub fn linear_to(&self, value: f64, at: f64) {
        self.plan(Event::Linear { value, at }, [value, at, 0.0]);
    }

    pub fn exponential_to(&self, value: f64, at: f64) {
        self.plan(Event::Exponential { value, at }, [value, at, 0.0]);
    }

    /// Забывает всё, что назначено на это время и позже.
    pub fn cancel(&self, from: f64) {
        self.node.send(Command::Cancel(self.node.index(), self.index, from));
    }
}

macro_rules! nodes {
    ($($(#[$note:meta])* $name:ident { $($param:ident),* })*) => {$(
        $(#[$note])*
        #[derive(Clone)]
        pub struct $name {
            node: Node,
            $(pub $param: Param,)*
        }

        impl Deref for $name {
            type Target = Node;

            fn deref(&self) -> &Node {
                &self.node
            }
        }
    )*};
}

nodes! {
    Gain { gain }
    Filter { frequency, q, gain }
    Panner { pan }
    Compressor {}
    Oscillator { frequency }
    /// Запись; `rate` это скорость, 1 как записано.
    Source { rate }
    Motor { rpm, load }
}

impl Source {
    /// Запись с этого места, обе величины в секундах. Время ноль или прошедшее значит «сразу».
    pub fn start(&self, at: f64, offset: f64) {
        self.node.send(Command::Start(self.node.index(), Start { at, offset, duration: None }));
    }

    pub fn start_for(&self, at: f64, offset: f64, duration: f64) {
        self.node.send(Command::Start(self.node.index(), Start { at, offset, duration: Some(duration) }));
    }

    pub fn stop(&self, at: f64) {
        self.node.send(Command::Stop(self.node.index(), at));
    }
}

impl Oscillator {
    pub fn start(&self, at: f64) {
        self.node.send(Command::Start(self.node.index(), Start { at, offset: 0.0, duration: None }));
    }

    pub fn stop(&self, at: f64) {
        self.node.send(Command::Stop(self.node.index(), at));
    }
}

impl Motor {
    pub fn stop(&self, at: f64) {
        self.node.send(Command::Stop(self.node.index(), at));
    }
}

#[derive(Clone)]
pub struct Analyser {
    node: Node,
    tape: Arc<Tape>,
}

impl Deref for Analyser {
    type Target = Node;

    fn deref(&self) -> &Node {
        &self.node
    }
}

impl Analyser {
    /// Последние отсчёты, обе стороны вместе.
    pub fn samples(&self) -> Vec<f32> {
        self.tape.read()
    }
}
