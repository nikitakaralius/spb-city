//! Вопросы к видеокарте: сколько заняла отправка и видно ли то, что в ней нарисовано. Ответ приходит через несколько кадров.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use wgpu::*;

/// Ответ об одной отправке. None: об этом не спрашивали.
#[derive(Clone, Copy, Debug, Default)]
pub struct Answer {
    pub turn: u32,
    pub milliseconds: Option<f64>,
    pub is_seen: Option<bool>,
}

/// Ответы в буфере начинаются с такого шага.
const STEP: u64 = QUERY_RESOLVE_BUFFER_ALIGNMENT;
/// Начало и конец.
const PAIR: u64 = 16;
/// О стольких отправках часы помнят разом. Больше видеокарта впрок не берёт.
const CLOCKS: usize = 32;

/// Пара отметок часов одной отправки.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Clock {
    #[default]
    Free,
    /// отправка ещё идёт
    Running(u32),
    /// закончилась: отметки можно читать
    Ended(u32),
}

type Clocks = Arc<Mutex<[Clock; CLOCKS]>>;

/// Часы и счётчик точек видеокарты.
pub struct Questions {
    times: Option<QuerySet>,
    clocks: Clocks,
    read_times: Option<Buffer>,
    seen: QuerySet,
    read_seen: Buffer,
    answers: Arc<Mutex<Vec<Answer>>>,
    /// наносекунд в одном шаге часов видеокарты
    period: f64,
}

impl Questions {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let set = |ty, count| device.create_query_set(&QuerySetDescriptor { label: None, ty, count });
        let usage = BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC;
        let read = |size| device.create_buffer(&BufferDescriptor { label: Some("questions"), size, usage, mapped_at_creation: false });
        let has_clock = device.features().contains(Features::TIMESTAMP_QUERY);
        Self {
            times: has_clock.then(|| set(QueryType::Timestamp, CLOCKS as u32 * 2)),
            clocks: Arc::default(),
            read_times: has_clock.then(|| read(STEP * CLOCKS as u64)),
            seen: set(QueryType::Occlusion, 1),
            read_seen: read(STEP),
            answers: Arc::default(),
            period: queue.get_timestamp_period().into(),
        }
    }

    pub fn has_clock(&self) -> bool {
        self.times.is_some()
    }

    pub fn seen(&self) -> &QuerySet {
        &self.seen
    }

    /// Занимает пару отметок под отправку. None: все ещё идут, время этой останется неизвестным.
    pub fn start_clock(&self, turn: u32) -> Option<usize> {
        self.times.as_ref()?;
        let mut clocks = self.clocks.lock().ok()?;
        let free = clocks.iter().position(|clock| *clock == Clock::Free)?;
        clocks[free] = Clock::Running(turn);
        Some(free)
    }

    /// Часы прохода: первый отмечает начало отправки, последний конец.
    pub fn marks(&self, clock: usize, is_first: bool, is_last: bool) -> Option<RenderPassTimestampWrites<'_>> {
        let query_set = self.times.as_ref().filter(|_| is_first || is_last)?;
        let start = clock as u32 * 2;
        Some(RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: is_first.then_some(start),
            end_of_pass_write_index: is_last.then_some(start + 1),
        })
    }

    /// Отправка ушла. Отметки читают только после её конца: Metal не ждёт их и отдал бы прошлые.
    pub fn clock_sent(&self, queue: &Queue, clock: usize) {
        let clocks = Arc::clone(&self.clocks);
        queue.on_submitted_work_done(move || {
            if let Ok(mut clocks) = clocks.lock()
                && let Clock::Running(turn) = clocks[clock]
            {
                clocks[clock] = Clock::Ended(turn);
            }
        });
    }

    /// В отправке не было проходов или не нашлось свободных часов: её время считается нулём, чтобы вопрос не ждал вечно.
    pub fn leave_untimed(&self, turn: u32) {
        if let Ok(mut answers) = self.answers.lock() {
            answers.push(Answer { turn, milliseconds: Some(0.), is_seen: None });
        }
    }

    /// Просит отметки всех законченных отправок.
    pub fn read_clocks(&self, device: &Device, queue: &Queue) {
        let Some((times, gathered)) = self.times.as_ref().zip(self.read_times.as_ref()) else { return };
        let ended: Vec<(usize, u32)> = {
            let Ok(mut clocks) = self.clocks.lock() else { return };
            let ended = |(at, clock): (usize, &mut Clock)| match std::mem::take(clock) {
                Clock::Ended(turn) => Some((at, turn)),
                other => {
                    *clock = other;
                    None
                }
            };
            clocks.iter_mut().enumerate().filter_map(ended).collect()
        };
        if ended.is_empty() {
            return;
        }
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        let copy = answer_buffer(device, PAIR * ended.len() as u64);
        for (to, &(at, _)) in ended.iter().enumerate() {
            let (first, from) = (at as u32 * 2, STEP * at as u64);
            encoder.resolve_query_set(times, first..first + 2, gathered, from);
            encoder.copy_buffer_to_buffer(gathered, from, &copy, PAIR * to as u64, PAIR);
        }
        queue.submit([encoder.finish()]);
        let period = self.period;
        self.listen(copy, move |numbers| {
            let spent = |pair: &[u64; 2]| pair[1].saturating_sub(pair[0]) as f64 * period / 1e6;
            let answer = |(&(_, turn), pair)| Answer { turn, milliseconds: Some(spent(pair)), is_seen: None };
            ended.iter().zip(numbers.as_chunks::<2>().0).map(answer).collect()
        });
    }

    /// Переписывает ответ о видимости туда, откуда его прочтёт игра.
    pub fn gather_seen(&self, device: &Device, encoder: &mut CommandEncoder) -> Buffer {
        encoder.resolve_query_set(&self.seen, 0..1, &self.read_seen, 0);
        let copy = answer_buffer(device, 8);
        encoder.copy_buffer_to_buffer(&self.read_seen, 0, &copy, 0, 8);
        copy
    }

    /// После отправки: ждёт ответа о видимости.
    pub fn wait_seen(&self, copy: Buffer, turn: u32) {
        self.listen(copy, move |numbers| vec![Answer { turn, milliseconds: None, is_seen: Some(numbers[0] > 0) }]);
    }

    fn listen(&self, copy: Buffer, read: impl FnOnce(&[u64]) -> Vec<Answer> + Send + 'static) {
        let answers = Arc::clone(&self.answers);
        let source = copy.clone();
        copy.slice(..).map_async(MapMode::Read, move |result| {
            if result.is_err() {
                return;
            }
            let Ok(view) = source.slice(..).get_mapped_range() else { return };
            let numbers: Vec<u64> = view.as_chunks::<8>().0.iter().map(|bytes| u64::from_le_bytes(*bytes)).collect();
            drop(view);
            source.destroy();
            if let Ok(mut answers) = answers.lock() {
                answers.extend(read(&numbers));
            }
        });
    }

    pub fn take(&self) -> Vec<Answer> {
        self.answers.lock().map(|mut answers| std::mem::take(&mut *answers)).unwrap_or_default()
    }
}

fn answer_buffer(device: &Device, size: u64) -> Buffer {
    let usage = BufferUsages::MAP_READ | BufferUsages::COPY_DST;
    device.create_buffer(&BufferDescriptor { label: Some("answers"), size, usage, mapped_at_creation: false })
}

/// Сколько отправок ждём ответа: потерянный ответ держать игру не должен.
const KEPT: u32 = 240;

#[derive(Debug)]
enum Asked {
    Time { from: u32, to: Cell<Option<u32>>, answer: Cell<Option<f64>> },
    Seen { turn: u32, answer: Cell<Option<bool>> },
}

/// Вопрос игры видеокарте: сколько заняли кадры или видно ли нарисованное.
#[derive(Clone, Debug)]
pub struct Question(Rc<Asked>);

/// Раздаёт ответы видеокарты вопросам игры.
#[derive(Default)]
pub struct Answers {
    times: BTreeMap<u32, Option<f64>>,
    seen: BTreeMap<u32, Option<bool>>,
    open: Option<Question>,
    ended_in: Option<u32>,
}

impl Answers {
    pub fn begin_time(&mut self, turn: u32) -> Question {
        let question = Question(Rc::new(Asked::Time { from: turn, to: Cell::new(None), answer: Cell::new(None) }));
        self.open = Some(question.clone());
        question
    }

    pub fn end_time(&mut self, turn: u32) {
        self.ended_in = None;
        if let Some(Asked::Time { to, .. }) = self.open.take().as_ref().map(|question| &*question.0) {
            to.set(Some(turn));
            self.ended_in = Some(turn);
        }
    }

    pub fn ask_visible(&mut self, turn: u32) -> Question {
        self.seen.insert(turn, None);
        Question(Rc::new(Asked::Seen { turn, answer: Cell::new(None) }))
    }

    /// Мерить ли отправку, которая сейчас уйдёт.
    pub fn is_timed(&mut self, turn: u32) -> bool {
        let is_needed = self.open.is_some() || self.ended_in == Some(turn);
        if is_needed {
            self.times.insert(turn, None);
        }
        is_needed
    }

    pub fn receive(&mut self, answers: Vec<Answer>, turn: u32) {
        for answer in answers {
            if let (Some(time), Some(milliseconds)) = (self.times.get_mut(&answer.turn), answer.milliseconds) {
                *time = Some(milliseconds);
            }
            if let (Some(seen), Some(is_seen)) = (self.seen.get_mut(&answer.turn), answer.is_seen) {
                *seen = Some(is_seen);
            }
        }
        let oldest = turn.saturating_sub(KEPT);
        self.times.retain(|&at, _| at >= oldest);
        self.seen.retain(|&at, _| at >= oldest);
    }

    /// Миллисекунды; None: ответа ещё нет.
    pub fn time(&self, question: &Question, turn: u32) -> Option<f64> {
        let Asked::Time { from, to, answer } = &*question.0 else { return None };
        if answer.get().is_none() {
            let to = to.get().filter(|&to| to < turn)?;
            let mut sum = 0.;
            for at in *from..=to {
                match self.times.get(&at) {
                    Some(None) => return None,
                    Some(Some(time)) => sum += time,
                    None => {}
                }
            }
            answer.set(Some(sum));
        }
        answer.get()
    }

    /// Видно ли; None: ответа ещё нет.
    pub fn is_seen(&self, question: &Question, turn: u32) -> Option<bool> {
        let Asked::Seen { turn: asked_in, answer } = &*question.0 else { return None };
        if answer.get().is_none() && *asked_in < turn {
            let is_lost = *asked_in < turn.saturating_sub(KEPT);
            answer.set(self.seen.get(asked_in).copied().flatten().or(is_lost.then_some(true)));
        }
        answer.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_over_two_turns_sums_them() {
        // Arrange
        let mut answers = Answers::default();
        let question = answers.begin_time(5);
        answers.is_timed(5);
        answers.end_time(6);
        answers.is_timed(6);
        answers.receive([(5, 1.5), (6, 2.)].map(|(turn, time)| Answer { turn, milliseconds: Some(time), is_seen: None }).to_vec(), 7);

        // Act
        let time = answers.time(&question, 7);

        // Assert
        assert_eq!(time, Some(3.5));
    }

    #[test]
    fn is_seen_not_arrived_yet_is_none() {
        // Arrange
        let mut answers = Answers::default();
        let question = answers.ask_visible(5);

        // Act
        let before = answers.is_seen(&question, 6);
        answers.receive(vec![Answer { turn: 5, milliseconds: None, is_seen: Some(false) }], 6);
        let after = answers.is_seen(&question, 6);

        // Assert
        assert_eq!([before, after], [None, Some(false)]);
    }

    #[test]
    fn is_timed_after_end_stops_next_turn() {
        // Arrange
        let mut answers = Answers::default();
        answers.begin_time(5);
        answers.end_time(5);

        // Act
        let timed = [answers.is_timed(5), answers.is_timed(6)];

        // Assert
        assert_eq!(timed, [true, false]);
    }

    #[test]
    fn is_seen_answer_lost_for_long_is_true() {
        // Arrange
        let mut answers = Answers::default();
        let question = answers.ask_visible(5);
        answers.receive(Vec::new(), 300);

        // Act
        let is_seen = answers.is_seen(&question, 300);

        // Assert
        assert_eq!(is_seen, Some(true));
    }
}
