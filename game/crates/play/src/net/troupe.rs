//! Фигуры тех, кого ведёт другая игра. Место на площадке закреплено за каждым, пока его видно.

use std::collections::HashSet;

use indexmap::IndexMap;
use shared::js::{cos, sin};
use shared::math::Vec3;
use shared::motion::body_height;
use shared::people::{Aim, Gait, Pose, aim_pose, walk_pose};
use world::people::stage::{Stage, Standing};

use super::gait::Walking;
use crate::people::{Cylinder, FALL_TIME, Guest, Target, Who, fall_amount, lying_pose};
use crate::police::squad::ABOVE_HAND;

/// Как стоит человек.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Actor {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    /// Куда смотрит: туда летят его пули.
    pub yaw: f64,
    /// Насколько тело повёрнуто от взгляда вправо.
    pub turn: f64,
    /// Взгляд вверх, в радианах.
    pub pitch: f64,
    /// Секунд после смерти, 0 у живого.
    pub dead: f64,
    /// На сколько метров тело ниже обычного.
    pub lowered: f64,
}

impl Actor {
    fn standing(&self) -> Standing {
        let &Self { x, y, height, yaw, turn, .. } = self;
        Standing { x, y, height, yaw: yaw + turn }
    }
}

const BODY_RADIUS: f64 = 0.3;

#[derive(Clone, Debug)]
pub struct Troupe {
    pub stage: Stage,
    owners: Vec<Option<u32>>,
    bleeding: HashSet<u32>,
    shown: IndexMap<u32, Actor>,
}

impl Troupe {
    /// На площадке уже стоят все фигуры.
    pub fn new(stage: Stage) -> Self {
        Self { owners: vec![None; stage.people().len()], stage, bleeding: HashSet::new(), shown: IndexMap::new() }
    }

    fn slot_of(&self, id: u32) -> Option<usize> {
        self.owners.iter().position(|&owner| owner == Some(id))
    }

    fn seat(&mut self, id: u32) {
        if self.slot_of(id).is_some() {
            return;
        }
        let wanted = id as usize % self.owners.len();
        let slot = if self.owners[wanted].is_none() { Some(wanted) } else { self.owners.iter().position(Option::is_none) };
        if let Some(slot) = slot {
            self.owners[slot] = Some(id);
        }
    }

    /// Пора ли лить кровь: упал только что.
    fn starts_bleeding(&mut self, &Actor { id, dead, .. }: &Actor) -> bool {
        if dead == 0.0 {
            self.bleeding.remove(&id);
        }
        dead > FALL_TIME && self.bleeding.insert(id) && dead < FALL_TIME * 3.0
    }

    /// Показывает всех, кого видно. `is_expected`: кто-то может появиться, площадку стоит позвать заранее.
    /// `dress` ставит позу и одевает, пустой номер: место свободно. Отдаёт тех, кто сейчас упал.
    pub fn show(
        &mut self,
        actors: &[Actor],
        is_expected: bool,
        player: [f64; 2],
        ground: impl Fn(f64, f64, f64) -> Option<f64>,
        mut dress: impl FnMut(&mut Stage, usize, Option<(usize, Standing)>),
    ) -> Vec<u32> {
        self.shown.clear();
        for slot in 0..self.owners.len() {
            if self.owners[slot].is_some_and(|id| actors.iter().all(|actor| actor.id != id)) {
                self.owners[slot] = None;
                self.stage.hide(slot);
                dress(&mut self.stage, slot, None);
            }
        }
        if actors.is_empty() && !is_expected {
            return Vec::new();
        }
        actors.iter().for_each(|actor| self.seat(actor.id));
        self.stage.call(player[0], player[1], ground);
        self.shown.extend(actors.iter().map(|actor| (actor.id, *actor)));
        let fallen = actors.iter().filter(|actor| self.starts_bleeding(actor)).map(|actor| actor.id).collect();
        for (slot, owner) in self.owners.iter().enumerate() {
            let number = owner.and_then(|id| actors.iter().position(|actor| actor.id == id));
            if number.is_none() {
                self.stage.hide(slot);
            }
            dress(&mut self.stage, slot, number.map(|number| (number, actors[number].standing())));
        }
        fallen
    }

    /// Переставляет одного из показанных, не трогая остальных.
    pub fn move_one(&mut self, actor: &Actor, pose: &Pose) {
        if let Some(slot) = self.slot_of(actor.id).filter(|_| self.shown.contains_key(&actor.id) && self.stage.is_ready()) {
            self.stage.show(slot, actor.standing(), pose);
        }
    }

    /// В кого можно попасть: живые, кого сейчас видно.
    pub fn targets(&self) -> Vec<Target> {
        let seen = self.owners.iter().filter_map(|owner| self.shown.get(&(*owner)?)).filter(|actor| actor.dead == 0.0);
        seen.map(|&Actor { id, x, y, height, lowered, .. }| Target {
            who: Who::Player(Guest { id, ..Guest::default() }),
            body: Cylinder { x, z: -y, bottom: height, height: body_height(lowered), radius: BODY_RADIUS },
            is_down: false,
            is_grazed: false,
        })
        .collect()
    }

    /// Конец ствола длиной `reach` в осях сцены. Пусто, если фигуры сейчас нет.
    pub fn muzzle(&self, id: u32, reach: f64) -> Option<Vec3> {
        let (slot, actor) = (self.slot_of(id)?, self.shown.get(&id)?);
        let [x, y, height] = self.stage.right_hand(slot);
        let flat = cos(actor.pitch);
        Some(Vec3::new(
            x + sin(actor.yaw) * flat * reach,
            height + ABOVE_HAND + sin(actor.pitch) * reach,
            -y - cos(actor.yaw) * flat * reach,
        ))
    }
}

/// Поза чужого полицейского.
pub fn officer_pose(walking: &Walking, is_armed: bool, pitch: f64) -> Pose {
    let &Walking { phase, pace, kick, dead, .. } = walking;
    if dead > 0.0 {
        return lying_pose(&walk_pose(Gait { phase: 0.0, pace: 0.0 }), -1.0, fall_amount(dead), false);
    }
    let gait = Gait { phase, pace };
    if is_armed { aim_pose(Aim { gait, pitch: pitch.to_degrees(), kick }) } else { walk_pose(gait) }
}
