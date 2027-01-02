use serde::Serialize;
use shared::js;
use shared::math::clamp;
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Leg {
    Street,
    Sky,
}

/// Камера замера: высота над землёй, углы в радианах.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub leg: Leg,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub pitch: f64,
}

/// Невский от Адмиралтейства к Фонтанке, по дороге.
const FROM: [f64; 2] = [-36., -266.];
const TO: [f64; 2] = [1498., -644.];

const STREET_SECONDS: f64 = 35.;
const STREET_SPEED: f64 = 14.;
const STREET_HEIGHT: f64 = 1.9;
const SWAY: f64 = 0.7;

const SKY_SECONDS: f64 = 25.;
const SKY_SPEED: f64 = 40.;
const SKY_HEIGHT: f64 = 70.;
const CLIMB_SECONDS: f64 = 4.;
const SKY_PITCH: f64 = -0.3;

pub const ROUTE_SECONDS: f64 = STREET_SECONDS + SKY_SECONDS;

/// Где камера через столько секунд от начала.
pub fn shot_at(seconds: f64) -> Shot {
    let (dx, dy) = (TO[0] - FROM[0], TO[1] - FROM[1]);
    let (length, ahead) = (js::hypot(&[dx, dy]), js::atan2(dx, dy));
    let along = |way: f64| (FROM[0] + dx / length * way, FROM[1] + dy / length * way);
    let time = clamp(seconds, 0., ROUTE_SECONDS);
    if time < STREET_SECONDS {
        let (x, y) = along(time * STREET_SPEED);
        let look = js::sin(time / STREET_SECONDS * PI * 4.) * SWAY;
        return Shot { leg: Leg::Street, x, y, height: STREET_HEIGHT, yaw: ahead + look, pitch: 0.05 };
    }
    let flown = time - STREET_SECONDS;
    let risen = clamp(flown / CLIMB_SECONDS, 0., 1.);
    let (x, y) = along(STREET_SECONDS * STREET_SPEED + flown * SKY_SPEED);
    Shot {
        leg: Leg::Sky,
        x,
        y,
        height: STREET_HEIGHT + (SKY_HEIGHT - STREET_HEIGHT) * risen,
        yaw: ahead + js::sin(flown / SKY_SECONDS * PI * 2.) * SWAY,
        pitch: SKY_PITCH * risen,
    }
}
