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

const TIMES: u64 = 16;
/// Ответы в буфере начинаются с такого шага.
const STEP: u64 = QUERY_RESOLVE_BUFFER_ALIGNMENT;

/// Часы и счётчик точек видеокарты.
pub struct Questions {
    times: Option<QuerySet>,
    seen: QuerySet,
    gathered: Buffer,
    answers: Arc<Mutex<Vec<Answer>>>,
    /// наносекунд в одном шаге часов видеокарты
    period: f64,
}

impl Questions {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let set = |ty, count| device.create_query_set(&QuerySetDescriptor { label: None, ty, count });
        let usage = BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC;
        Self {
            times: device.features().contains(Features::TIMESTAMP_QUERY).then(|| set(QueryType::Timestamp, 2)),
            seen: set(QueryType::Occlusion, 1),
            gathered: device.create_buffer(&BufferDescriptor {
                label: Some("questions"),
                size: STEP * 2,
                usage,
                mapped_at_creation: false,
            }),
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

    /// Часы прохода: первый отмечает начало отправки, последний конец.
    pub fn clock(&self, is_first: bool, is_last: bool) -> Option<RenderPassTimestampWrites<'_>> {
        let query_set = self.times.as_ref().filter(|_| is_first || is_last)?;
        Some(RenderPassTimestampWrites {
            query_set,
            beginning_of_pass_write_index: is_first.then_some(0),
            end_of_pass_write_index: is_last.then_some(1),
        })
    }

    /// Переписывает ответы туда, откуда их прочтёт игра.
    pub fn gather(&self, device: &Device, encoder: &mut CommandEncoder, is_timed: bool, is_probed: bool) -> Buffer {
        if let Some(times) = self.times.as_ref().filter(|_| is_timed) {
            encoder.resolve_query_set(times, 0..2, &self.gathered, 0);
        }
        if is_probed {
            encoder.resolve_query_set(&self.seen, 0..1, &self.gathered, STEP);
        }
        let usage = BufferUsages::MAP_READ | BufferUsages::COPY_DST;
        let copy = device.create_buffer(&BufferDescriptor { label: Some("answers"), size: TIMES + 8, usage, mapped_at_creation: false });
        encoder.copy_buffer_to_buffer(&self.gathered, 0, &copy, 0, TIMES);
        encoder.copy_buffer_to_buffer(&self.gathered, STEP, &copy, TIMES, 8);
        copy
    }

    /// После отправки: ждёт ответов.
    pub fn wait(&self, copy: Buffer, turn: u32, is_timed: bool, is_probed: bool) {
        let (answers, period) = (Arc::clone(&self.answers), self.period);
        let is_timed = is_timed && self.times.is_some();
        let source = copy.clone();
        copy.slice(..).map_async(MapMode::Read, move |result| {
            if result.is_err() {
                return;
            }
            let Ok(view) = source.slice(..).get_mapped_range() else { return };
            let (numbers, _) = view.as_chunks::<8>();
            let [start, end, seen] = [0, 1, 2].map(|at| u64::from_le_bytes(numbers[at]));
            drop(view);
            source.destroy();
            let answer = Answer {
                turn,
                milliseconds: is_timed.then(|| end.saturating_sub(start) as f64 * period / 1e6),
                is_seen: is_probed.then_some(seen > 0),
            };
            if let Ok(mut answers) = answers.lock() {
                answers.push(answer);
            }
        });
    }

    pub fn take(&self) -> Vec<Answer> {
        self.answers.lock().map(|mut answers| std::mem::take(&mut *answers)).unwrap_or_default()
    }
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
            if let Some(time) = self.times.get_mut(&answer.turn) {
                *time = Some(answer.milliseconds.unwrap_or(0.));
            }
            if let Some(seen) = self.seen.get_mut(&answer.turn) {
                *seen = answer.is_seen;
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
