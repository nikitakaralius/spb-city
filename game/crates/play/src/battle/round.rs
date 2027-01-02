use indexmap::IndexMap;
use shared::js::{atan2, clamp, hypot};
use shared::math::lerp;

use crate::net::protocol::{Circle, Flight, Phase, PlayerId, Round, ServerMessage};

/// Самолёт, каким его видно сейчас.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanePlace {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
}

/// Место в бою и сколько победил.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub place: u8,
    pub kills: u8,
}

/// Где самолёт на своей прямой. До вылета и после прилёта стоит на её концах.
pub fn plane_at(flight: &Flight, now: f64) -> PlanePlace {
    let [x, y, height, vx, vy] = [flight.x, flight.y, flight.height, flight.vx, flight.vy].map(f64::from);
    let seconds = (clamp(now, flight.since, flight.until) - flight.since) / 1000.0;
    PlanePlace { x: x + vx * seconds, y: y + vy * seconds, height, yaw: atan2(vx, vy) }
}

/// Круг в числах игры.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ring {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
}

impl Ring {
    /// Сколько метров от его середины.
    pub fn away(&self, [x, y]: [f64; 2]) -> f64 {
        hypot(&[x - self.x, y - self.y])
    }

    pub const fn center(&self) -> [f64; 2] {
        [self.x, self.y]
    }
}

impl From<&Circle> for Ring {
    fn from(circle: &Circle) -> Self {
        Self { x: circle.x.into(), y: circle.y.into(), radius: circle.radius.into() }
    }
}

/// Что известно о бое: этап, самолёт, круг и чем бой кончился для игрока. Время в миллисекундах часов сервера.
#[derive(Clone, Debug, Default)]
pub struct BattleRound {
    own: PlayerId,
    data: Option<Round>,
    places: IndexMap<PlayerId, Outcome>,
}

impl BattleRound {
    /// `None`, пока сервер ничего не рассказал.
    pub fn phase(&self) -> Option<Phase> {
        self.data.as_ref().map(|data| data.phase)
    }

    /// Последнее, что сервер рассказал о бое.
    pub const fn data(&self) -> Option<&Round> {
        self.data.as_ref()
    }

    pub const fn own(&self) -> PlayerId {
        self.own
    }

    /// Чем бой кончился для игрока. `None`: он ещё в бою.
    pub fn result(&self) -> Option<Outcome> {
        self.places.get(&self.own).copied()
    }

    pub fn winner(&self) -> Option<PlayerId> {
        self.places.iter().find(|(_, outcome)| outcome.place == 1).map(|(&id, _)| id)
    }

    pub fn is_out(&self, id: PlayerId) -> bool {
        self.places.contains_key(&id)
    }

    /// Круг, каким он виден сейчас.
    pub fn circle(&self, now: f64) -> Option<Ring> {
        let zone = &self.data.as_ref()?.zone;
        let share = if zone.until > zone.since {
            clamp((now - zone.since) / (zone.until - zone.since), 0.0, 1.0)
        } else {
            f64::from(u8::from(now >= zone.since))
        };
        let (from, to) = (Ring::from(&zone.from), Ring::from(&zone.to));
        Some(Ring { x: lerp(from.x, to.x, share), y: lerp(from.y, to.y, share), radius: lerp(from.radius, to.radius, share) })
    }

    pub fn is_outside(&self, place: [f64; 2], now: f64) -> bool {
        self.phase() == Some(Phase::Fight) && self.circle(now).is_some_and(|circle| circle.away(place) > circle.radius)
    }

    /// Где сейчас самолёт, если он летит.
    pub fn plane(&self, now: f64) -> Option<PlanePlace> {
        self.data.as_ref().filter(|data| data.phase == Phase::Flight).map(|data| plane_at(&data.flight, now))
    }

    pub fn receive(&mut self, message: &ServerMessage) {
        match message {
            ServerMessage::Welcome(welcome) => {
                self.own = welcome.id;
                if !welcome.back {
                    self.data = None;
                    self.places.clear();
                }
            }
            ServerMessage::Round(round) => self.data = Some(round.clone()),
            ServerMessage::Placed(placed) => {
                self.places.insert(placed.id, Outcome { place: placed.place, kills: placed.kills });
            }
            _ => {}
        }
    }
}
