//! Проигрывание записи и общее для всех источников расписание «когда начать и когда кончить».

use super::handles::Buffer;
use super::{BLOCK, Block, Lane, Moment, Process};

/// Откуда и сколько играть, секунды.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub at: f64,
    pub offset: f64,
    pub duration: Option<f64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Waiting,
    Playing,
    Over,
}

pub(crate) struct Schedule {
    start: Option<f64>,
    stop: f64,
    stage: Stage,
}

/// Часть блока, в которой источник звучит. `late` это доля отсчёта между назначенным началом и первым отсчётом.
pub(crate) struct Part {
    pub from: usize,
    pub to: usize,
    pub late: Option<f64>,
}

impl Schedule {
    pub const fn new() -> Self {
        Self { start: None, stop: f64::INFINITY, stage: Stage::Waiting }
    }

    pub const fn start(&mut self, at: f64) {
        if self.start.is_none() {
            self.start = Some(at);
        }
    }

    pub const fn stop(&mut self, at: f64) {
        self.stop = at;
    }

    pub const fn finish(&mut self) {
        self.stage = Stage::Over;
    }

    pub fn is_alive(&self) -> bool {
        self.start.is_some() && self.stage != Stage::Over
    }

    pub fn part(&mut self, moment: Moment) -> Option<Part> {
        let start = self.start?;
        if self.stage == Stage::Over {
            return None;
        }
        let frame_of = |time: f64| (time * moment.rate - 1e-6).ceil().max(0.0);
        let begin = moment.frame as f64;
        let to = (frame_of(self.stop) - begin).min(BLOCK as f64);
        if to <= 0.0 {
            self.stage = Stage::Over;
            return None;
        }
        let (mut from, mut late) = (0.0, None);
        if self.stage == Stage::Waiting {
            let first = frame_of(start).max(begin);
            if first >= begin + BLOCK as f64 {
                return None;
            }
            from = first - begin;
            // опоздавший источник начинает ровно с блока, а не с доли отсчёта
            late = Some(if start * moment.rate < begin { 0.0 } else { (first - start * moment.rate).clamp(0.0, 1.0) });
            self.stage = Stage::Playing;
        }
        Some(Part { from: from as usize, to: (to.max(from)) as usize, late })
    }
}

/// Кусок записи, который крутится по кругу, секунды.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub from: f64,
    pub to: f64,
}

pub(crate) struct Player {
    buffer: Buffer,
    circle: Option<Circle>,
    schedule: Schedule,
    offset: f64,
    /// С какого отсчёта записи начать.
    first: f64,
    duration: Option<f64>,
    place: f64,
}

impl Player {
    pub const fn new(buffer: Buffer, circle: Option<Circle>) -> Self {
        Self { buffer, circle, schedule: Schedule::new(), offset: 0.0, first: 0.0, duration: None, place: 0.0 }
    }
}

impl Process for Player {
    fn is_slow(&self) -> bool {
        true
    }

    fn start(&mut self, start: Start, speed: f32) {
        self.schedule.start(start.at);
        let offset = start.offset.clamp(0.0, self.buffer.duration());
        self.offset = offset;
        // на своей скорости запись играет отсчёт в отсчёт, без сглаживания
        self.first = offset * self.buffer.rate();
        if speed == 1.0 {
            self.first = self.first.round();
        }
        self.duration = start.duration;
    }

    fn stop(&mut self, at: f64) {
        self.schedule.stop(at);
    }

    fn process(&mut self, _: &Block, lanes: &[Lane], outputs: &mut [Block], moment: Moment) -> bool {
        let output = &mut outputs[0];
        let channels = self.buffer.channels().min(2);
        let length = self.buffer.frames();
        let rate = self.buffer.rate();
        let Some(part) = self.schedule.part(moment) else {
            output.hush(channels);
            return self.schedule.is_alive();
        };
        let speed = (f64::from(lanes[0].values[0]) * rate / moment.rate).max(0.0);
        let (mut low, mut high) = (0.0, length as f64);
        if let Some(duration) = self.duration {
            high = high.min(((self.offset + duration) * rate).round());
        }
        if let Some(Circle { from, to }) = self.circle
            && from >= 0.0
            && to > from
        {
            low = from * rate;
            high = high.min(to * rate);
        }
        let is_looped = self.circle.is_some() && high > low;
        if let Some(late) = part.late {
            self.place = self.first + late * speed;
            if is_looped && self.place >= high {
                self.place = low;
            }
        }
        output.silent = true;
        output.hush(channels);
        output.data = [[0.0; BLOCK]; 2];
        output.silent = false;
        for at in part.from..part.to {
            if self.place >= high {
                if !is_looped {
                    self.schedule.finish();
                    break;
                }
                self.place = low + (self.place - high) % (high - low);
            }
            let index = self.place as usize;
            let share = self.place - index as f64;
            let next = match index + 1 {
                next if is_looped && next as f64 >= high => (self.place + 1.0 - (high - low)).max(0.0) as usize,
                next if next < length => next,
                _ => index,
            };
            for (channel, data) in output.data.iter_mut().enumerate().take(channels) {
                let samples = self.buffer.samples(channel);
                data[at] = if share == 0.0 {
                    samples[index]
                } else {
                    ((1.0 - share) * f64::from(samples[index]) + share * f64::from(samples[next])) as f32
                };
            }
            self.place += speed;
        }
        if part.to < BLOCK {
            self.schedule.finish();
        }
        true
    }
}
