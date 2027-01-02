//! Карта путей к цели для пеших.

mod flood;
mod footing;
mod grid;

use shared::js::hypot;
use shared::random::Random;

use super::wanted::LastSeen;
use super::world::PoliceWorld;
use flood::Flood;
use footing::{Footing, is_way_clear};
use grid::CELL;

pub use footing::is_standable;

const FRESH: f64 = 0.7;
const MOVED: f64 = 3.0;
const LOOK_AHEAD: usize = 5;
const SAMPLES: usize = 40;

/// Считается по частям, старая карта служит, пока не готова новая.
#[derive(Clone, Debug)]
pub struct Field {
    footing: Footing,
    ready: Option<Flood>,
    draft: Option<Flood>,
    age: f64,
}

impl Default for Field {
    fn default() -> Self {
        Self { footing: Footing::default(), ready: None, draft: None, age: f64::INFINITY }
    }
}

impl Field {
    pub fn step(&mut self, world: &dyn PoliceWorld, goal: LastSeen, dt: f64) {
        self.age += dt;
        let is_old = |ready: &Flood| hypot(&[goal.x - ready.goal.x, goal.y - ready.goal.y]) > MOVED;
        if self.draft.is_none() && self.ready.as_ref().is_none_or(is_old) && self.age > FRESH {
            self.draft = Some(Flood::new(goal));
        }
        if self.draft.as_mut().is_some_and(|draft| draft.spread(world, &mut self.footing)) {
            (self.ready, self.age) = (self.draft.take(), 0.0);
        }
    }

    pub fn reset(&mut self) {
        (self.ready, self.draft, self.age) = (None, None, f64::INFINITY);
    }

    pub fn is_ready(&self) -> bool {
        self.ready.is_some()
    }

    /// Сколько метров идти до цели.
    pub fn distance(&self, x: f64, y: f64) -> f64 {
        let length = |ready: &Flood| Some(f64::from(ready.far[ready.cell_at(x, y)?]) * CELL);
        self.ready.as_ref().and_then(length).unwrap_or(f64::INFINITY)
    }

    /// Самое дальнее место на пути к цели, до которого можно дойти по прямой.
    pub fn toward(&self, world: &dyn PoliceWorld, x: f64, y: f64) -> Option<[f64; 2]> {
        let ready = self.ready.as_ref()?;
        let mut cell = ready.cell_at(x, y)?;
        let mut target = None;
        for _ in 0..LOOK_AHEAD {
            let next = ready.downhill(cell);
            let place = ready.place_of(next);
            if next == cell || (target.is_some() && !is_way_clear(world, [x, y], place, ready.goal.height)) {
                break;
            }
            (target, cell) = (Some(place), next);
        }
        target
    }

    /// Случайное место, от которого до цели идти от `near` до `far` метров.
    pub fn sample(&self, near: f64, far: f64, random: &mut dyn Random) -> Option<[f64; 2]> {
        let ready = self.ready.as_ref()?;
        (0..SAMPLES).find_map(|_| {
            let cell = ready.queue[(random.unit() * ready.queue.len() as f64) as usize];
            let length = f64::from(ready.far[cell]) * CELL;
            (length >= near && length <= far).then(|| ready.place_of(cell))
        })
    }
}
