use std::sync::Arc;

use super::source::{Schedule, Start};
use super::waves::WaveTable;
use super::{BLOCK, Block, Lane, Moment, Process};

pub(crate) struct Tone {
    table: Arc<WaveTable>,
    schedule: Schedule,
    phase: f64,
}

impl Tone {
    pub const fn new(table: Arc<WaveTable>) -> Self {
        Self { table, schedule: Schedule::new(), phase: 0.0 }
    }
}

impl Process for Tone {
    fn start(&mut self, start: Start, _: f32) {
        self.schedule.start(start.at);
    }

    fn stop(&mut self, at: f64) {
        self.schedule.stop(at);
    }

    fn process(&mut self, _: &Block, lanes: &[Lane], outputs: &mut [Block], moment: Moment) -> bool {
        let output = &mut outputs[0];
        let Some(part) = self.schedule.part(moment) else {
            output.hush(1);
            return self.schedule.is_alive();
        };
        output.channels = 1;
        output.silent = false;
        output.data[0] = [0.0; BLOCK];
        let limit = moment.rate / 2.0;
        let scale = self.table.size() / moment.rate;
        let pitch = &lanes[0];
        let mut frequency = 0.0;
        let mut choice = (0, 0, 0.0);
        for at in part.from..part.to {
            if at == part.from || !pitch.steady {
                frequency = f64::from(pitch.values[at]).clamp(-limit, limit);
                choice = self.table.choose(frequency);
            }
            output.data[0][at] = self.table.at(choice, self.phase);
            self.phase = (self.phase + frequency * scale).rem_euclid(self.table.size());
            if self.phase >= self.table.size() {
                self.phase = 0.0;
            }
        }
        if part.to < BLOCK {
            self.schedule.finish();
        }
        true
    }
}
