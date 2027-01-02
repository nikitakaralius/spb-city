use std::collections::VecDeque;

const MEMORY: usize = 10;

#[derive(Clone, Copy, Debug)]
struct Sample {
    trip: f64,
    shift: f64,
}

/// Часы сервера: верят тому ответу из последних, который вернулся быстрее всех. Всё время в миллисекундах.
#[derive(Clone, Debug, Default)]
pub struct Clock {
    samples: VecDeque<Sample>,
    shift: f64,
}

impl Clock {
    /// Время сервера, когда на своих часах `local`.
    pub fn now(&self, local: f64) -> f64 {
        local + self.shift
    }

    pub fn start(&mut self, time: f64, local: f64) {
        self.samples.clear();
        self.shift = time - local;
    }

    /// Ответ на запрос, отправленный в `stamp`, пришёл в `received`.
    pub fn learn(&mut self, stamp: f64, time: f64, received: f64) {
        let trip = received - stamp;
        self.samples.push_back(Sample { trip, shift: time + trip / 2.0 - received });
        if self.samples.len() > MEMORY {
            self.samples.pop_front();
        }
        let first = self.samples[0];
        self.shift = self.samples.iter().fold(first, |best, sample| if sample.trip < best.trip { *sample } else { best }).shift;
    }

    /// Самый быстрый путь до сервера и обратно.
    pub fn trip(&self) -> Option<f64> {
        self.samples.iter().map(|sample| sample.trip).reduce(f64::min)
    }
}
