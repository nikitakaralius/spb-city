use shared::js::{exp, max};
use shared::math::{clamp, length3, lerp};
use shared::motion::PlayerMode;

use super::flight::{Flight, FlightControls, FlightStart};
use crate::physics::ground::SurfaceKind;
use crate::player::around::Around;
use crate::player::ride::{Chase, ChaseView, Place};
use crate::player::{Moment, Player};

const BEHIND: f64 = 9.5;
const ABOVE: f64 = 2.6;
const BEHIND_FALLING: f64 = 6.0;
const ABOVE_FALLING: f64 = 1.6;
const LEAN: f64 = 0.15;
const FLY_IN: f64 = 3.5;
const SETTLED: f64 = 0.01;
const FARTHEST_START: f64 = 150.0;

/// Ниже этой высоты купол в прыжке с крыши не раскрыть.
const LOWEST_JUMP: f64 = 5.0;
const ROOF_JUMP_OPENING: f64 = 0.4;
const ROOF_JUMP_SPEED: f64 = 7.0;
/// Кто ни разу не тронул парашют, тому он раскроется сам.
const SELF_OPENING: f64 = 70.0;

/// Полёт игрока и камера, которая плавно догоняет его после прыжка и посадки.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Glide {
    flight: Option<Flight>,
    /// Игрок сам складывал или раскрывал купол.
    is_handled: bool,
    chase: Chase,
    /// Где камера была в прошлом кадре и насколько она не долетела до нового места.
    last_camera: [f64; 3],
    offset: [f64; 3],
    is_moving: bool,
}

fn is_falling(player: &Player) -> bool {
    player.is_in_air && matches!(player.mode, PlayerMode::Roof | PlayerMode::Walk) && !player.is_swimming
}

impl Glide {
    /// Полёт, пока игрок под куполом или падает к нему.
    pub fn flight(&self) -> Option<&Flight> {
        self.flight.as_ref()
    }

    /// Падает ли игрок с такой высоты, что купол успеет раскрыться.
    pub fn can_open(player: &Player, around: &Around<'_>) -> bool {
        let feet = player.feet();
        is_falling(player) && feet - around.surface(player.x, player.y, feet).height >= LOWEST_JUMP
    }

    /// С чего начнётся полёт того, кто раскрывает параплан в падении.
    pub(crate) fn jump_start(player: &Player) -> FlightStart {
        FlightStart {
            speed: ROOF_JUMP_SPEED,
            sink: max(0.0, -player.rise),
            opening: ROOF_JUMP_OPENING,
            ..FlightStart::new(Place { x: player.x, y: player.y, height: player.feet() }, player.yaw)
        }
    }

    /// Начинает полёт. `ride_camera`: где стояла камера самолёта, из которого прыгнули.
    pub(crate) fn start(&mut self, player: &mut Player, start: FlightStart, ride_camera: Option<Place>) {
        let Place { x, y, height } = start.place;
        self.flight = Some(Flight::new(start));
        self.is_handled = false;
        player.stand_at(x, y, height);
        self.last_camera = match ride_camera {
            Some(camera) => [camera.x, camera.y, camera.height],
            None => [x, y, player.camera_height],
        };
        if ride_camera.is_none() {
            player.yaw = start.yaw;
        }
        self.chase = Chase::default();
        self.is_moving = true;
        player.mode = PlayerMode::Glide;
    }

    /// Складывает купол в полёте или раскрывает его снова.
    pub(crate) fn toggle(&mut self) {
        if let Some(flight) = &mut self.flight {
            self.is_handled = true;
            flight.is_open = !flight.is_open;
        }
    }

    pub(crate) fn stop(&mut self) {
        self.flight = None;
    }

    /// Кадр полёта. Отвечает, на что сел и с какой скоростью.
    pub(crate) fn step(&mut self, player: &mut Player, moment: &Moment<'_>) -> Option<(SurfaceKind, f64)> {
        let flight = self.flight.as_mut()?;
        flight.is_open |= !self.is_handled && flight.above < SELF_OPENING;
        let controls = FlightControls {
            turn: clamp(moment.input.side, -1.0, 1.0),
            pitch: clamp(moment.input.forward, -1.0, 1.0),
            look: player.yaw,
            gaze: player.pitch,
        };
        let flown = flight.step(moment.dt, moment.around, controls);
        player.yaw += flown.turned;
        player.stand_at(flight.place.x, flight.place.y, flight.place.height);
        let landed = (flown.landed?, flight.sink);
        player.was_jump_held = moment.input.is_up;
        self.flight = None;
        self.is_moving = true;
        Some(landed)
    }

    /// Ставит камеру за спину летящего, а после прыжка и посадки плавно ведёт её на новое место.
    /// `camera`: x и y на карте и высота. Отвечает, на сколько накренить взгляд.
    pub(crate) fn place_camera(&mut self, dt: f64, player: &Player, around: &Around<'_>, camera: &mut [f64; 3]) -> f64 {
        let mut roll = 0.0;
        if let Some(flight) = &self.flight {
            let view = ChaseView {
                yaw: player.yaw,
                pitch: player.pitch,
                distance: lerp(BEHIND_FALLING, BEHIND, flight.canopy),
                up: lerp(ABOVE_FALLING, ABOVE, flight.canopy),
            };
            let (place, _) = self.chase.step(dt, flight.place, view, |x, y, height| around.is_solid(x, y, height));
            *camera = [place.x, place.y, place.height];
            roll = -flight.bank * LEAN;
        }
        if self.is_moving {
            self.offset = [0, 1, 2].map(|axis| self.last_camera[axis] - camera[axis]);
            if self.offset_length() > FARTHEST_START {
                self.offset = [0.0; 3];
            }
            self.is_moving = false;
        }
        let share = if self.offset_length() < SETTLED { 0.0 } else { exp(-dt * FLY_IN) };
        self.offset = self.offset.map(|part| part * share);
        *camera = [0, 1, 2].map(|axis| camera[axis] + self.offset[axis]);
        self.last_camera = *camera;
        roll
    }

    fn offset_length(&self) -> f64 {
        let [x, y, height] = self.offset;
        length3(x, y, height)
    }
}
