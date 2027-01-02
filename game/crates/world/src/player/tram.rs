use shared::js::{atan2, cos, max, min, sin};
use shared::math::clamp;
use shared::motion::PlayerMode;

use super::{EYES, Moment, Player, PlayerEvent};
use crate::physics::ground::{GROUND_HEIGHT, TRAM_DOORS};
use crate::traffic::trams::{StreetTram, TramSection};

/// Место у заднего стекла первой секции.
const FIRST_SEAT: [f64; 2] = [0.0, 4.7];
const SALON: [f64; 2] = [-5.6, 5.15];
const AISLE: f64 = 0.38;
/// За этой линией уже улица.
const DOORSTEP: f64 = 1.2;
const EYES_IN_SALON: f64 = 2.12;

/// Поездка в трамвае: номер, место в салоне и что трамвай делал в прошлом кадре.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TramRide {
    tram: Option<u32>,
    /// Поперёк салона и вдоль него.
    seat: [f64; 2],
    yaw: Option<f64>,
    section: Option<(f64, f64, f64)>,
    height: f64,
    has_open_doors: bool,
}

/// Что игрок в салоне видит в этом кадре: для салона, огней и тряски.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Salon {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub height: f64,
}

impl TramRide {
    pub fn tram(&self) -> Option<u32> {
        self.tram
    }

    /// Салон вокруг игрока, пока он едет.
    pub fn salon(&self) -> Option<Salon> {
        let (x, y, yaw) = self.section?;
        self.tram.map(|_| Salon { x, y, yaw, height: self.height })
    }

    fn watch(&mut self, tram: &StreetTram) {
        let section = tram.place.map(|place| place.sections[0]);
        self.section = section.map(|TramSection { x, y, yaw }| (x, y, yaw));
        self.height = tram.height.unwrap_or(0.05);
        self.has_open_doors = tram.door_openness > 0.7;
    }

    /// Сажает в трамвай. `seat` пустой: в первую секцию, лицом вперёд.
    pub(super) fn board(&mut self, player: &mut Player, moment: &mut Moment<'_>, tram: &StreetTram, seat: Option<[f64; 2]>) {
        self.watch(tram);
        self.tram = Some(tram.id);
        self.seat = seat.unwrap_or(FIRST_SEAT);
        self.yaw = self.section.map(|(.., yaw)| yaw);
        player.mode = PlayerMode::Tram;
        player.rise = 0.0;
        player.yaw = self.yaw.unwrap_or(player.yaw);
        player.pitch = 0.0;
        moment.events.extend([PlayerEvent::KeysReleased, PlayerEvent::TramBoarded(tram.id)]);
    }

    /// Забывает трамвай, из которого игрок вышел иначе: полетел или перенёсся.
    fn forget(&mut self, moment: &mut Moment<'_>) {
        if let Some(tram) = self.tram.take() {
            moment.events.push(PlayerEvent::TramLeft(tram));
        }
    }

    /// Высаживает на свободное место рядом.
    pub(super) fn leave(&mut self, player: &mut Player, moment: &mut Moment<'_>, is_last_stop: bool) {
        self.forget(moment);
        let ground = moment.around.ground;
        let (x, y, yaw) = self.section.unwrap_or((player.x, player.y, player.yaw));
        let (sin, cos) = (sin(yaw), cos(yaw));
        let level = self.height + 2.0;
        let beside = |aside: f64| {
            [self.seat[1], 0.0, -4.0].map(|along| [x + cos * aside + sin * along, y - sin * aside + cos * along])
        };
        let is_free = |&[x, y]: &[f64; 2]| !ground.is_inside_building(x, y) && ground.height(x, y, level).is_some();
        let [x, y] = [2.6, -2.6, 4.0, -4.0].into_iter().flat_map(beside).find(is_free).unwrap_or([x, y]);
        let pushed = ground.push_out_of_walls(x, y, 0.4, player.ground, f64::NEG_INFINITY);
        player.mode = PlayerMode::Walk;
        (player.x, player.y) = (pushed.x, pushed.y);
        player.ground = ground.height(player.x, player.y, level).unwrap_or(GROUND_HEIGHT);
        player.eye_height = player.ground + EYES;
        player.rise = 0.0;
        if is_last_stop {
            moment.say("Конечная");
        }
    }

    /// Кадр в салоне. `true`: шагнул в открытую дверь.
    pub(super) fn walk(&mut self, player: &Player, moment: &Moment<'_>) -> bool {
        let (dt, input) = (moment.dt, moment.input);
        let look = player.yaw - self.yaw.unwrap_or(player.yaw);
        let step = if input.is_fast { 3.0 } else { 1.5 } * dt;
        let (sin, cos) = (sin(look), cos(look));
        let [aside, along] = self.seat;
        let along = clamp(along + (cos * input.forward - sin * input.side) * step, SALON[0], SALON[1]);
        let is_at_door = self.has_open_doors && TRAM_DOORS.iter().any(|door| (along - door).abs() < 0.5);
        let most = if is_at_door { 1.4 } else { max(AISLE, aside - dt * 2.0) };
        let aside = clamp(aside + (sin * input.forward + cos * input.side) * step, -AISLE, most);
        let is_out = aside > DOORSTEP;
        self.seat = [if is_out { AISLE } else { aside }, along];
        is_out
    }

    /// Везёт игрока вместе с трамваем. Зовётся после того, как трамваи сдвинулись. `time`: часы игры, секунды.
    pub(super) fn ride(&mut self, player: &mut Player, moment: &mut Moment<'_>, time: f64) {
        if player.mode != PlayerMode::Tram {
            self.forget(moment);
            return;
        }
        let Some(tram) = moment.around.trams.iter().find(|tram| Some(tram.id) == self.tram) else {
            self.leave(player, moment, true);
            return;
        };
        self.watch(tram);
        let Some((x, y, yaw)) = self.section else { return };
        player.yaw = match self.yaw {
            Some(before) => player.yaw + atan2(sin(yaw - before), cos(yaw - before)),
            None => yaw,
        };
        self.yaw = Some(yaw);
        let shake = min(1.0, tram.speed / 8.0);
        let (sin_yaw, cos_yaw, [aside, along]) = (sin(yaw), cos(yaw), self.seat);
        player.x = x + sin_yaw * along + cos_yaw * aside;
        player.y = y + cos_yaw * along - sin_yaw * aside;
        player.ground = self.height;
        player.eye_height = self.height + EYES_IN_SALON + (sin(time * 7.3) * 0.006 + sin(time * 2.1) * 0.008) * shake;
        player.camera_height = player.eye_height;
    }
}
