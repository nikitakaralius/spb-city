//! Фигуры других игроков с оружием в руках.

use std::collections::HashMap;
use std::f64::consts::PI;

use shared::math::Vec3;
use shared::motion::{DECK, Fall, FallShape, PlayerMode, heading_of};
use shared::people::{Pose, mix_pose, ride_pose};
use world::people::body::outfit::Fingers;
use world::people::looks::{PLAYER_LOOKS, PersonLook};
use world::people::stage::{Placement, Stage};

use super::Movement;
use super::body::{Body, Held, Lowness, Stand, body_pose, death_pose};
use super::guns::{Guns, barrel_of};
use super::peers::Peer;
use super::pilot::Pilot;
use super::protocol::Stance;
use super::troupe::{Actor, Troupe};
use crate::people::Target;
use crate::weapon::names::WeaponName;

/// Игрок, каким его видно со стороны: чужой или свой.
#[derive(Clone, Copy, Debug)]
pub struct Figure<'a> {
    pub id: u32,
    pub place: Movement,
    /// Секунд после смерти, 0 у живого.
    pub dead: f64,
    pub kick: f64,
    /// Лежит на воздухе: от 0 под куполом до 1 в падении.
    pub prone: f64,
    pub sink: f64,
    pub crouched: f64,
    pub sliding: f64,
    pub lowered: f64,
    pub body: Option<&'a Body>,
}

impl<'a> From<&'a Peer> for Figure<'a> {
    fn from(Peer { id, place, walking, .. }: &'a Peer) -> Self {
        Self {
            id: (*id).into(),
            place: *place,
            dead: walking.dead,
            kick: walking.kick,
            prone: walking.prone,
            sink: walking.sink,
            crouched: walking.crouched,
            sliding: walking.sliding,
            lowered: walking.lowered,
            body: walking.body.as_ref(),
        }
    }
}

impl Figure<'_> {
    /// Сам игрок для камеры за спиной. Пусто, пока сервер не дал ему номер.
    pub fn of_pilot(pilot: &Pilot) -> Option<Self> {
        let &Pilot { id, place, prone, sink, .. } = pilot;
        let id = id?.into();
        Some(Self { id, place, dead: 0.0, kick: 0.0, prone, sink, crouched: 0.0, sliding: 0.0, lowered: 0.0, body: None })
    }

    fn is_gliding(&self) -> bool {
        self.place.mode.is_in_air() && self.dead == 0.0
    }

    fn weapon(&self) -> Option<WeaponName> {
        self.place.weapon.name().filter(|_| self.dead == 0.0 && !self.place.mode.is_in_air())
    }

    fn is_riding(&self) -> bool {
        self.place.stance == Stance::Ride && self.dead == 0.0
    }

    /// Поза и то, как в руках лежит оружие.
    fn describe(&self) -> (Pose, Option<Held>) {
        let still = Body::new(0.0);
        let body = self.body.unwrap_or(&still);
        let pitch = self.place.pitch * DEGREES;
        if self.dead > 0.0 {
            return (death_pose(self.dead, self.id, body.falls), None);
        }
        if self.is_gliding() {
            let Movement { vx, vy, .. } = self.place;
            let yaw = self.heading();
            let falling = fall_pose(Fall { vx, vy, yaw, sink: self.sink });
            return (Pose { head: Some([-pitch * 0.5, 0.0, 0.0]), ..mix_pose(&GLIDE, &falling, self.prone) }, None);
        }
        let riding = self.is_riding();
        if riding && self.weapon().is_none() {
            return (ride_pose(pitch), None);
        }
        let low = Lowness { crouched: self.crouched, sliding: self.sliding, riding };
        body_pose(body, Stand { weapon: self.place.weapon.name(), pitch, kick: self.kick, low })
    }

    fn heading(&self) -> f64 {
        let Movement { mode, vx, vy, yaw, .. } = self.place;
        heading_of(PlayerMode::from(mode), [vx, vy], yaw)
    }

    /// В полёте и на самокате без оружия смотрит туда, куда движется. На самокате стоит выше земли.
    pub(super) fn actor(&self) -> Actor {
        let &Self { id, place, dead, lowered, .. } = self;
        let Movement { x, y, height, yaw, pitch, .. } = place;
        let turn = self.body.map_or(0.0, |body| body.turn);
        let plain = Actor { id, x, y, height, yaw, turn, pitch, dead, lowered };
        if self.is_gliding() {
            Actor { yaw: self.heading(), turn: 0.0, ..plain }
        } else if !self.is_riding() {
            plain
        } else if self.weapon().is_some() {
            Actor { height: height + DECK, ..plain }
        } else {
            Actor { height: height + DECK, yaw: self.heading(), turn: 0.0, ..plain }
        }
    }
}

const DEGREES: f64 = 180.0 / PI;
const SIDE_ROLL: f64 = 38.0;
/// Сколько игроков видно разом.
pub const SLOTS: usize = 16;
const FAR: f64 = 600.0;

const fn limbs(leg: [f64; 2], knee: f64, arm: [f64; 3], elbow: f64) -> Pose {
    Pose {
        free: Some(true),
        left_leg: Some(leg),
        right_leg: Some(leg),
        left_knee: Some(knee),
        right_knee: Some(knee),
        left_arm: Some(arm),
        right_arm: Some(arm),
        left_elbow: Some(elbow),
        right_elbow: Some(elbow),
        ..Pose::EMPTY
    }
}

/// Сидит в подвеске параплана: ноги вперёд, руки наверху держат клеванты.
const GLIDE: Pose = Pose {
    dy: Some(0.02),
    tilt: Some(-14.0),
    roll: Some(0.0),
    torso: Some([10.0, 0.0, 0.0]),
    right_leg: Some([76.0, 6.0]),
    right_knee: Some(44.0),
    ..limbs([82.0, 6.0], 52.0, [152.0, 14.0, 0.0], 46.0)
};

/// Падает животом вниз, руки и ноги в стороны.
const FALL: Pose =
    Pose { dy: Some(0.5), tilt: Some(78.0), torso: Some([-8.0, 0.0, 0.0]), ..limbs([-12.0, 20.0], 40.0, [70.0, 75.0, 0.0], 60.0) };

/// Летит вперёд: вытянулся, руки отведены назад.
const REACH: Pose =
    Pose { dy: Some(0.5), tilt: Some(96.0), torso: Some([-4.0, 0.0, 0.0]), ..limbs([-4.0, 9.0], 12.0, [-22.0, 38.0, 0.0], 14.0) };

/// Пикирует головой вниз: руки прижаты, ноги вместе.
const DIVE: Pose =
    Pose { dy: Some(0.5), tilt: Some(152.0), torso: Some([-4.0, 0.0, 0.0]), ..limbs([-2.0, 3.0], 6.0, [-10.0, 10.0, 0.0], 6.0) };

/// Тормозит: сел на поток, ноги вперёд.
const FLARE: Pose = Pose { tilt: Some(46.0), left_leg: Some([30.0, 18.0]), right_leg: Some([30.0, 18.0]), ..FALL };

fn fall_pose(fall: Fall) -> Pose {
    let FallShape { reach, aside, dive } = fall.into();
    let along = mix_pose(&FALL, if reach < 0.0 { &FLARE } else { &REACH }, reach.abs());
    Pose { roll: Some(aside * SIDE_ROLL), ..mix_pose(&along, &DIVE, dive) }
}

#[derive(Clone, Debug)]
pub struct Figures {
    pub troupe: Troupe,
    guns: Vec<Guns>,
    weapons: HashMap<u32, Option<WeaponName>>,
}

impl Default for Figures {
    fn default() -> Self {
        Self::new(SLOTS)
    }
}

impl Figures {
    pub fn new(slots: usize) -> Self {
        let mut stage = Stage::new(FAR);
        let looks = PLAYER_LOOKS.iter().cycle().take(slots).enumerate();
        let guns = looks.map(|(number, look)| {
            let fist = Some(Fingers::Fist);
            stage
                .add_person(&PersonLook { number: number as f64, left_hand: fist, right_hand: fist, shoes: Some(0x15161a), ..*look }, true);
            Guns::new(&mut stage)
        });
        let guns = guns.collect();
        Self { troupe: Troupe::new(stage), guns, weapons: HashMap::new() }
    }

    /// Показывает игроков, которые сейчас не в машинах. Отдаёт тех, кто только что упал: пора лить кровь.
    pub fn show(
        &mut self,
        figures: &[Figure<'_>],
        is_expected: bool,
        player: [f64; 2],
        ground: impl Fn(f64, f64, f64) -> Option<f64>,
    ) -> Vec<u32> {
        let actors: Vec<Actor> = figures.iter().map(Figure::actor).collect();
        self.weapons = figures.iter().map(|figure| (figure.id, figure.place.weapon.name())).collect();
        let guns = &self.guns;
        self.troupe.show(&actors, is_expected, player, ground, |stage, slot, shown| {
            let held = shown.and_then(|(number, standing)| {
                let (pose, held) = figures[number].describe();
                stage.show(slot, standing, &pose);
                let Held { at, turn, lift } = held?;
                let heading = actors[number].yaw * DEGREES + turn;
                let place = Placement { place: stage.chest_point(slot, at), heading, pitch: -lift, roll: 0.0 };
                Some((figures[number].place.weapon.name()?, place))
            });
            guns[slot].hold(stage, held);
        })
    }

    /// Переставляет одного из показанных, не трогая остальных.
    pub fn move_one(&mut self, figure: &Figure<'_>) {
        self.troupe.move_one(&figure.actor(), &figure.describe().0);
    }

    pub fn targets(&self) -> Vec<Target> {
        self.troupe.targets()
    }

    pub fn muzzle(&self, id: u32) -> Option<Vec3> {
        self.troupe.muzzle(id, barrel_of(self.weapons.get(&id).copied().flatten()))
    }
}
