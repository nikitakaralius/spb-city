//! Вопросы к видеокарте: сколько заняла отправка и видно ли то, что в ней нарисовано. Ответ приходит через несколько кадров.

use std::sync::{Arc, Mutex};
use wgpu::*;

/// Номер отправки, её миллисекунды и видимость. Минус один: об этом не спрашивали.
pub type Answer = [f64; 3];

const TIMES: u64 = 16;
/// Ответы в буфере начинаются с такого шага.
const STEP: u64 = QUERY_RESOLVE_BUFFER_ALIGNMENT;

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

    /// Переписывает ответы туда, откуда их прочтёт страница.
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
            let [start, end, seen] = [0, 8, 16].map(|at| u64::from_le_bytes(view[at..at + 8].try_into().unwrap()));
            drop(view);
            source.destroy();
            let time = if is_timed { end.saturating_sub(start) as f64 * period / 1e6 } else { -1. };
            let seen = if is_probed { f64::from(u8::from(seen > 0)) } else { -1. };
            answers.lock().unwrap().push([turn.into(), time, seen]);
        });
    }

    pub fn take(&self) -> Vec<Answer> {
        std::mem::take(&mut self.answers.lock().unwrap())
    }
}
