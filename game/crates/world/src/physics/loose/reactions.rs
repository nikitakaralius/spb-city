//! Что случается при ударах: звук, снежная пыль, рассыпанный ком, сигнализация у машины.

use shared::js;
use shared::math::Vec3;

use super::alarms::CarAlarms;
use super::kinds::{Thing, body_type};
use super::stock::{BodyNote, PropStock, SpotState};
use super::street::{PlayerBody, Street, StreetEvent, StreetFrame, StreetSound};
use super::survey::{WaterState, survey};
use super::wall_grids::WallGrids;
use crate::physics::rigid::{Environment, Impact, Knock, Now, PhysicsWorld, RigidBody};
use render::particles::Puff;

const SNOW: [f64; 3] = [0.86, 0.89, 0.95];
/// Сила течения, с которой оно тянет предметы.
const FLOW: f64 = 0.55;

/// Звуки ударов: чем дальше, тем тише, и не чаще раза в 30 мс.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Loudness {
    last: f64,
}

impl Loudness {
    pub fn play(&mut self, sound: StreetSound, speed: f64, [x, z]: [f64; 2], now: f64, player: &PlayerBody, events: &mut Vec<StreetEvent>) {
        let (dx, dy) = (x - player.x, -z - player.y);
        let distance_sq = dx * dx + dy * dy;
        if distance_sq <= 2500.0 && now - self.last >= 0.03 {
            self.last = now;
            events.push(StreetEvent::Sound { sound, volume: js::min(1.0, speed / 9.0) / (1.0 + distance_sq / 90.0), at: [x, -z] });
        }
    }
}

/// Рассыпавшееся тело ждёт конца шага.
#[derive(Clone, Copy, Debug)]
struct Burst {
    body: usize,
    at: Vec3,
    normal: Vec3,
}

/// Город и слух для мира тел.
struct Reactions<'a> {
    street: &'a dyn Street,
    water: WaterState,
    player: PlayerBody,
    friction: f64,
    grids: &'a mut WallGrids,
    notes: &'a mut [BodyNote],
    loudness: &'a mut Loudness,
    alarms: &'a mut CarAlarms,
    bursts: Vec<Burst>,
    events: &'a mut Vec<StreetEvent>,
}

impl Environment for Reactions<'_> {
    fn friction_scale(&self) -> f64 {
        self.friction
    }

    fn survey(&mut self, body: &mut RigidBody) -> bool {
        survey(body, self.grids, self.street, self.water)
    }

    fn water_height(&self, x: f64, z: f64) -> f64 {
        self.water.level + self.street.wave(x, -z)
    }

    fn flow(&self, x: f64, z: f64) -> [f64; 2] {
        let [east, north] = self.street.flow(x, -z);
        [east * FLOW, -north * FLOW]
    }

    fn is_water(&self, x: f64, z: f64) -> bool {
        self.water.level > -0.2 || self.street.is_water(x, -z)
    }

    fn splash(&mut self, now: Now, _index: usize, body: &mut RigidBody, surface: f64, speed: f64) {
        let Vec3 { x, z, .. } = body.place;
        let strength = js::min(1.0, 0.15 + speed * 0.12) * js::min(1.0, 0.3 + body.kind.bounding_radius);
        self.events.push(StreetEvent::Splash { place: Vec3::new(x, surface, z), strength });
        if speed > 1.0 {
            self.loudness.play(StreetSound::Splash, speed, [x, z], now.time, &self.player, self.events);
        }
    }

    fn hit(&mut self, now: Now, body: &mut RigidBody, impact: Impact) {
        let Impact { body: index, other, at, normal, speed } = impact;
        let (mass, knock) = (body.kind.mass, body.kind.knock);
        if other.is_none() && speed > 3.0 && mass > 0.3 && at.y < 1.6 {
            self.alarms.disturb(at.x, at.z, now.vehicles, self.events);
        }
        if speed > 3.4 && !body.is_shattered && std::sync::Arc::ptr_eq(&body.kind, &body_type(Thing::Clod)) {
            body.is_shattered = true;
            self.bursts.push(Burst { body: index, at, normal });
        }
        if knock == Some(Knock::Snow) && mass > 1.0 && speed > 1.2 {
            self.events.push(StreetEvent::Puff(Puff {
                count: js::min(14.0, (3.0 + speed * 3.0).trunc()) as usize,
                place: at,
                velocity: Vec3::new(normal.x, 1.0, normal.z),
                spread: 1.3,
                size: 0.05,
                life: 0.6,
                gravity: 7.0,
                color: SNOW,
                alpha: 1.0,
            }));
        }
        let note = &mut self.notes[index];
        if body.age > 0.15 && speed > 1.0 && note.last_hit < now.time - 0.09 {
            note.last_hit = now.time;
            if let Some(knock) = knock {
                let place = [body.place.x, body.place.z];
                self.loudness.play(StreetSound::Knock(knock), speed, place, now.time, &self.player, self.events);
            }
            if speed > 4.0 && knock == Some(Knock::Metal) {
                self.events.push(StreetEvent::Puff(Puff {
                    count: 4,
                    place: at,
                    velocity: Vec3::new(normal.x * 1.5, 1.2, normal.z * 1.5),
                    spread: 1.4,
                    size: 0.018,
                    life: 0.28,
                    gravity: 9.0,
                    color: [2.6, 1.5, 0.5],
                    alpha: 1.0,
                }));
            }
        }
    }

    fn touch(&mut self, now: Now, index: usize, body: &mut RigidBody, speed: f64) {
        self.events.push(StreetEvent::Drag(js::min(0.5, body.kind.mass * 0.012)));
        let note = &mut self.notes[index];
        if note.last_touch != 0.0 && now.time - note.last_touch <= 0.35 {
            return;
        }
        note.last_touch = now.time;
        if let Some(knock) = body.kind.knock {
            let place = [body.place.x, body.place.z];
            self.loudness.play(StreetSound::Knock(knock), speed * 0.8, place, now.time, &self.player, self.events);
        }
        if body.kind.is_ball && body.kind.mass < 1.0 && speed > 2.0 {
            body.apply_impulse(Vec3::new(0.0, 0.35 * js::min(1.0, speed / 8.0), 0.0), Vec3::ZERO);
        }
    }
}

impl PropStock {
    /// Шаг физики в 1/60 секунды со всем, что от него случилось на улице.
    pub fn step_physics(&mut self, frame: &StreetFrame, loudness: &mut Loudness, alarms: &mut CarAlarms, events: &mut Vec<StreetEvent>) {
        let Self { physics, grids, notes, .. } = self;
        let mut reactions = Reactions {
            street: frame.street,
            water: frame.water_state(),
            player: frame.player,
            friction: if frame.is_winter() { 0.55 } else { 1.0 } * (1.0 - 0.3 * frame.wetness),
            grids,
            notes,
            loudness: &mut *loudness,
            alarms,
            bursts: Vec::new(),
            events: &mut *events,
        };
        PhysicsWorld::step(physics, if frame.is_rich { 120 } else { 60 }, &mut reactions);
        for burst in reactions.bursts {
            if self.physics.bodies[burst.body].is_present {
                self.burst_snow(burst, events);
                loudness.play(StreetSound::Knock(Knock::Snow), 7.0, [burst.at.x, burst.at.z], self.physics.time(), &frame.player, events);
            }
        }
    }

    /// Ком рассыпается, и место его больше не ждёт.
    fn burst_snow(&mut self, Burst { body, at, normal }: Burst, events: &mut Vec<StreetEvent>) {
        let (group, index) = self.notes[body].unit;
        let spot = self.groups[group][index].spot;
        let velocity = self.physics.bodies[body].velocity;
        self.release((group, index));
        if let Some((tile, spot)) = spot
            && let Some(spots) = self.tile_spots.get_mut(&tile)
        {
            spots[spot] = SpotState::Gone;
        }
        let chunks = Puff {
            count: 20,
            place: at,
            velocity: Vec3::new(normal.x * 1.8 + velocity.x * 0.06, normal.y * 1.8 + 0.8, normal.z * 1.8 + velocity.z * 0.06),
            spread: 1.7,
            size: 0.045,
            life: 0.65,
            gravity: 6.0,
            color: SNOW,
            alpha: 1.0,
        };
        let dust = Puff {
            count: 7,
            velocity: Vec3::new(normal.x * 0.6, 0.2, normal.z * 0.6),
            spread: 0.7,
            size: 0.24,
            life: 0.8,
            gravity: 0.6,
            alpha: 0.35,
            ..chunks
        };
        events.extend([StreetEvent::Puff(chunks), StreetEvent::Puff(dust)]);
    }
}
