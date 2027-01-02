use shared::random::Random;

use super::impulse::{Echo, ImpulseShape, make_impulse};
use super::space::Space;
use crate::graph::{Context, Gain, Node};

struct Place {
    level: f64,
    shape: ImpulseShape<'static>,
    share: fn(&Space) -> f64,
}

const fn echo(at: f64, level: f64, pan: f64) -> Echo {
    Echo { at, level, pan }
}

/// Двор-колодец гудит плотно, улица отвечает от фасадов напротив, с открытого места доходит только далёкий раскат.
const PLACES: [Place; 4] = [
    Place {
        level: 1.2,
        shape: ImpulseShape {
            seconds: 1.2,
            decay: 1.15,
            delay: 0.012,
            bright: 0.75,
            dark: 0.12,
            echoes: &[echo(0.021, 1.6, -0.7), echo(0.034, 1.4, 0.8), echo(0.055, 1.0, -0.3), echo(0.081, 0.8, 0.5)],
        },
        share: |space| space.yard,
    },
    Place {
        level: 0.95,
        shape: ImpulseShape {
            seconds: 1.5,
            decay: 1.4,
            delay: 0.045,
            bright: 0.4,
            dark: 0.05,
            echoes: &[echo(0.062, 1.8, -0.9), echo(0.088, 1.6, 0.9), echo(0.17, 1.0, -0.6), echo(0.235, 0.8, 0.7), echo(0.34, 0.5, 0.0)],
        },
        share: |space| space.street,
    },
    Place {
        level: 0.42,
        shape: ImpulseShape {
            seconds: 2.3,
            decay: 2.2,
            delay: 0.26,
            bright: 0.1,
            dark: 0.02,
            echoes: &[echo(0.42, 0.9, 0.6), echo(0.66, 0.7, -0.7), echo(1.05, 0.5, 0.3)],
        },
        share: |space| space.open,
    },
    Place {
        level: 1.1,
        shape: ImpulseShape {
            seconds: 2.1,
            decay: 2.0,
            delay: 0.02,
            bright: 0.45,
            dark: 0.1,
            echoes: &[echo(0.03, 1.0, -0.5), echo(0.05, 1.0, 0.5), echo(0.12, 0.7, 0.0)],
        },
        share: |space| space.hall,
    },
];
const TURN: f64 = 0.35;
const UNHEARD: f64 = 0.01;
const FADED: f64 = 2.0;

struct Room {
    place: &'static Place,
    send: Gain,
    is_on: bool,
    used_at: f64,
}

/// Эхо места: звук входит в `input`. Незвучащие места отключены и не считаются.
pub(super) struct Echoes {
    context: Context,
    pub input: Gain,
    rooms: Vec<Room>,
}

impl Echoes {
    pub fn new(context: &Context, output: &Node, random: &mut dyn Random) -> Self {
        let input = context.gain(1.0);
        let rooms = PLACES
            .iter()
            .map(|place| {
                let answer = context.buffer("echo", make_impulse(&place.shape, context.rate(), random).into());
                let send = context.gain(0.0);
                let room = context.convolver(&answer);
                send.connect(&room);
                room.connect(output);
                Room { place, send, is_on: false, used_at: 0.0 }
            })
            .collect();
        Self { context: context.clone(), input, rooms }
    }

    /// Переводит эхо с улицы во двор и обратно.
    pub fn place(&mut self, space: &Space) {
        let now = self.context.now();
        for room in &mut self.rooms {
            let share = (room.place.share)(space);
            let is_heard = share > UNHEARD;
            if is_heard {
                room.used_at = now;
                if !room.is_on {
                    self.input.connect(&room.send);
                }
            }
            if room.is_on && now - room.used_at > FADED {
                self.input.disconnect_from(&room.send);
            }
            room.is_on = now - room.used_at <= FADED && (is_heard || room.is_on);
            room.send.gain.glide(if is_heard { room.place.level * share } else { 0.0 }, now, TURN);
        }
    }
}
