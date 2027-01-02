//! Перенос в другое место: ждёт, пока оно построится.

use shared::js::max;
use shared::motion::PlayerMode;

use super::boat::BoatSpot;
use super::{Moment, PlayerEvent};

const SAY_AFTER: f64 = 0.35;
const SAY_AGAIN: f64 = 1.5;
/// Плитки так и не построились: переносим как есть, секунды.
const TILES_PATIENCE: f64 = 7.0;

/// Что сделать, когда место готово.
#[derive(Clone, Debug, PartialEq)]
pub enum Arrival {
    /// Поставить на ноги лицом по курсу в градусах.
    Walk {
        at: [f64; 2],
        yaw_degrees: f64,
    },
    /// Точка большой карты: взгляд остаётся, а кто летел, летит дальше.
    Map {
        at: [f64; 2],
        keeps_flying: bool,
    },
    Boat(BoatSpot),
    /// На колоннаду Исаакия лицом по курсу в градусах.
    Colonnade {
        yaw_degrees: f64,
    },
    Station {
        name: String,
        at: [f64; 2],
    },
    /// Точно в эту точку к сценке, углы в градусах. `roof`: высота крыши, если сценка наверху.
    Scene {
        at: [f64; 2],
        yaw_degrees: f64,
        pitch_degrees: f64,
        roof: Option<f64>,
    },
    /// Перед дом лицом к точке фасада, наклон взгляда в радианах. Пусто: по расстоянию.
    Building {
        at: [f64; 2],
        facade: [f64; 2],
        pitch: Option<f64>,
    },
}

impl Arrival {
    pub fn at(&self) -> [f64; 2] {
        match self {
            Self::Walk { at, .. }
            | Self::Map { at, .. }
            | Self::Station { at, .. }
            | Self::Scene { at, .. }
            | Self::Building { at, .. } => *at,
            Self::Boat(spot) => spot.at,
            Self::Colonnade { .. } => super::COLONNADE_CENTER,
        }
    }
}

/// Насколько построено место, куда переносят.
pub trait JumpReadiness {
    fn is_mobile(&self) -> bool {
        false
    }

    /// Простая картинка: меньше плиток вокруг.
    fn is_plain(&self) -> bool {
        false
    }

    /// Город ещё за заставкой.
    fn is_behind_veil(&self) -> bool {
        false
    }

    /// Стены домов рисуются полной картинкой.
    fn has_full_walls(&self) -> bool {
        true
    }

    /// Построены ли дальние плитки в первом радиусе и ближние во втором.
    fn has_tiles(&self, at: [f64; 2], radii: [f64; 2]) -> bool;

    /// Построены ли памятники: в первом радиусе целиком, во втором начерно.
    fn has_sights(&mut self, _at: [f64; 2], _radii: [f64; 2]) -> bool {
        true
    }

    fn has_rough_sights(&self, _at: [f64; 2], _radius: f64) -> bool {
        true
    }
}

/// Перенос, который ждёт готовности места.
#[derive(Clone, Debug, PartialEq)]
pub struct PendingJump {
    pub arrival: Arrival,
    /// Хватит и малого круга плиток.
    pub is_quick: bool,
    /// Режим, который попросили, пока ждали.
    pub mode_after: Option<PlayerMode>,
    wait: f64,
    next_say: f64,
    started_at: Option<f64>,
}

impl PendingJump {
    pub(super) fn new(arrival: Arrival) -> Self {
        Self { arrival, is_quick: false, mode_after: None, wait: 0.0, next_say: 0.0, started_at: None }
    }

    /// Радиус дальних и ближних плиток, которые подгрузить заранее. `range`: настройка дальности, обычно 1.
    pub fn stream_radii(range: f64) -> [f64; 2] {
        [max(1200.0, 2200.0 * range), 720.0]
    }

    fn radii(&self, place: &dyn JumpReadiness, elapsed: f64) -> [f64; 2] {
        let (is_mobile, is_behind_veil) = (place.is_mobile(), place.is_behind_veil());
        if !is_behind_veil && elapsed > if is_mobile { 2000.0 } else { 1500.0 } {
            if is_mobile { [260.0, 130.0] } else { [450.0, 220.0] }
        } else if self.is_quick {
            [520.0, 250.0]
        } else {
            [1100.0, if place.is_plain() || is_behind_veil { 400.0 } else { 600.0 }]
        }
    }

    fn is_ready(&self, place: &mut dyn JumpReadiness, elapsed: f64) -> bool {
        let (at, is_mobile) = (self.arrival.at(), place.is_mobile());
        let has_sights = place.has_sights(at, if is_mobile { [130.0, 0.0] } else { [170.0, 420.0] })
            || elapsed > if is_mobile { 2000.0 } else { 4000.0 }
            || !is_mobile && elapsed > 1600.0 && place.has_rough_sights(at, 170.0);
        let has_walls =
            place.has_full_walls() || place.is_plain() || place.is_behind_veil() || elapsed > if is_mobile { 1500.0 } else { 900.0 };
        has_sights && (self.wait >= TILES_PATIENCE || has_walls && place.has_tiles(at, self.radii(place, elapsed)))
    }

    /// Ждёт место. `now`: часы, мс. `true`: можно переносить.
    pub(super) fn step(&mut self, moment: &mut Moment<'_>, now: f64, place: &mut dyn JumpReadiness) -> bool {
        self.wait += moment.dt;
        let elapsed = now - *self.started_at.get_or_insert(now);
        if self.is_ready(place, elapsed) {
            if self.next_say > 0.0 {
                moment.events.push(PlayerEvent::ToastHidden);
            }
            return true;
        }
        if self.wait > SAY_AFTER && self.wait >= self.next_say {
            self.next_say = self.wait + SAY_AGAIN;
            moment.say("Строю это место");
        }
        false
    }
}
