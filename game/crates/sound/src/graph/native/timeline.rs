//! Расписание параметра, как у `AudioParam`.

use super::{BLOCK, Lane, Moment};

/// Что и когда сделать с параметром, время в секундах звука.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Set { value: f64, at: f64 },
    Glide { target: f64, at: f64, constant: f64 },
    Linear { value: f64, at: f64 },
    Exponential { value: f64, at: f64 },
}

impl Event {
    pub const fn at(&self) -> f64 {
        match *self {
            Self::Set { at, .. } | Self::Glide { at, .. } | Self::Linear { at, .. } | Self::Exponential { at, .. } => at,
        }
    }

    const fn with_at(mut self, moment: f64) -> Self {
        match &mut self {
            Self::Set { at, .. } | Self::Glide { at, .. } | Self::Linear { at, .. } | Self::Exponential { at, .. } => *at = moment,
        }
        self
    }
}

/// Через столько постоянных времени цель считается достигнутой.
const REACHED_AFTER: f64 = 10.0;
const REACHED: f32 = 4.539_993e-5;

/// Приближение к цели по экспоненте.
#[derive(Clone, Copy)]
struct Glide {
    target: f32,
    at: f64,
    constant: f64,
    is_fresh: bool,
    is_first: bool,
}

impl Glide {
    /// Шаг от прошлого значения. Новое приближение начинает с последнего посчитанного, как в Chrome.
    fn step(&mut self, from: f32, time: f64, rate: f64, part: f32) -> f32 {
        let away = time - self.at;
        let late = (time * rate).round() - self.at * rate;
        // время чуть позже отсчёта из-за округления: самый первый приказ от этого сразу делает шаг
        let is_aligned = late >= 0.0 || !self.is_first;
        if std::mem::take(&mut self.is_fresh) && is_aligned && late < 1.0 {
            let left = if self.constant > 0.0 { (-away.max(0.0) / self.constant).exp() } else { 0.0 };
            return (f64::from(self.target) + f64::from(from - self.target) * left) as f32;
        }
        from + (self.target - from) * part
    }

    fn is_over(&self, value: f32, time: f64) -> bool {
        let gap = (self.target - value).abs();
        time > self.at + REACHED_AFTER * self.constant || gap <= REACHED * value.abs() || (self.target == 0.0 && value.abs() < REACHED)
    }
}

pub(crate) struct Timeline {
    /// Последнее посчитанное значение.
    value: f32,
    glide: Option<Glide>,
    /// Последнее выполненное событие: от него идёт плавный подъём к следующему.
    last: (f64, f64),
    queue: Vec<Event>,
    /// Хоть один приказ уже был.
    is_used: bool,
}

impl Timeline {
    pub const fn new(value: f64) -> Self {
        Self { value: value as f32, glide: None, last: (0.0, value), queue: Vec::new(), is_used: false }
    }

    /// Прошедшее время считается настоящим.
    pub fn plan(&mut self, event: Event, now: f64) {
        let event = event.with_at(event.at().max(now));
        let place = self.queue.iter().position(|next| next.at() > event.at()).unwrap_or(self.queue.len());
        self.queue.insert(place, event);
    }

    /// Значение с учётом приказов, которые ещё не выполнены, но уже наступили.
    pub fn planned(&self, now: f64) -> f32 {
        let set = self.queue.iter().rev().find_map(|event| match *event {
            Event::Set { value, at } if at <= now => Some(value as f32),
            _ => None,
        });
        set.unwrap_or(self.value)
    }

    pub fn cancel(&mut self, from: f64) {
        self.queue.retain(|event| event.at() < from);
    }

    fn run(&mut self, event: Event) {
        match event {
            Event::Set { value, .. } | Event::Linear { value, .. } | Event::Exponential { value, .. } => {
                self.value = value as f32;
                self.glide = None;
            }
            Event::Glide { target, at, constant } => {
                self.glide = Some(Glide { target: target as f32, at, constant, is_fresh: true, is_first: !self.is_used })
            }
        }
        self.is_used = true;
        self.last = (event.at(), f64::from(self.value));
    }

    /// Значения на блок вперёд. `is_slow` значит, что параметр меняется раз в блок.
    pub fn fill(&mut self, moment: Moment, lane: &mut Lane, is_slow: bool) {
        lane.steady = is_slow || (self.queue.is_empty() && self.glide.is_none());
        if self.queue.is_empty() && self.glide.is_none() {
            lane.values = [self.value; BLOCK];
        } else if is_slow {
            let mut value = [0.0];
            self.trace(moment, BLOCK as f64, &mut value);
            lane.values = [value[0]; BLOCK];
        } else {
            self.trace(moment, 1.0, &mut lane.values);
        }
    }

    /// Считает значения через каждые `pace` отсчётов.
    fn trace(&mut self, moment: Moment, pace: f64, values: &mut [f32]) {
        let time_of = |index: usize| (moment.frame as f64 + index as f64 * pace) / moment.rate;
        let mut index = 0;
        while index < values.len() {
            let time = time_of(index);
            while let Some(&event) = self.queue.first() {
                if event.at() > time + 1e-9 {
                    break;
                }
                self.queue.remove(0);
                // приказ ровно на этот отсчёт: прежнее приближение успевает сделать ещё шаг
                if event.at() * moment.rate >= moment.frame as f64 + index as f64 * pace {
                    self.follow(&mut [0.0], time, moment.rate, pace);
                }
                self.run(event);
            }
            let next = self.queue.first().copied();
            let end = next.map_or(values.len(), |event| {
                let places = ((event.at() * moment.rate - moment.frame as f64 - 1e-6) / pace).ceil();
                (places.max(0.0) as usize).clamp(index + 1, values.len())
            });
            let part = &mut values[index..end];
            match next {
                Some(Event::Linear { value, at }) => {
                    self.ramp(part, |share, from| from + (value - from) * share, at, time, moment.rate / pace)
                }
                Some(Event::Exponential { value, at }) => {
                    self.ramp(
                        part,
                        |share, from| if from * value > 0.0 { from * (value / from).powf(share) } else { from },
                        at,
                        time,
                        moment.rate / pace,
                    );
                }
                _ => self.follow(part, time, moment.rate, pace),
            }
            index = end;
        }
    }

    fn ramp(&mut self, lane: &mut [f32], shape: impl Fn(f64, f64) -> f64, at: f64, time: f64, rate: f64) {
        let (since, from) = self.last;
        for (index, value) in lane.iter_mut().enumerate() {
            let now = time + index as f64 / rate;
            *value = shape(((now - since) / (at - since)).clamp(0.0, 1.0), from) as f32;
            self.value = *value;
        }
    }

    fn follow(&mut self, lane: &mut [f32], time: f64, rate: f64, pace: f64) {
        let Some(mut glide) = self.glide else {
            lane.fill(self.value);
            return;
        };
        let part = if glide.constant > 0.0 { (1.0 - (-pace / (rate * glide.constant)).exp()) as f32 } else { 1.0 };
        self.value = glide.step(self.value, time, rate, part);
        if glide.is_over(self.value, time) {
            self.value = glide.target;
            self.glide = None;
            lane.fill(self.value);
            return;
        }
        lane[0] = self.value;
        for value in &mut lane[1..] {
            self.value += (glide.target - self.value) * part;
            *value = self.value;
        }
        self.glide = Some(glide);
    }
}
