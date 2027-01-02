use shared::js::min;
use world::people::crowd::person::PersonId;
use world::people::stage::{Stage, StagePersonId};

use super::bodies::Fallen;
use super::hits::{Cylinder, hit_capsule, hit_cylinder};
use super::man::is_child;
use super::{Street, TownPeople};
use crate::shots;

/// Житель города: прохожий из толпы или полицейский с площадки.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Man {
    Walker(PersonId),
    Cop(StagePersonId),
}

/// Тот, в кого можно попасть.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Man(Man),
    Player(Guest),
}

/// Другой игрок.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Guest {
    pub id: u32,
    /// Номер полицейского этого игрока, 0: сам игрок.
    pub officer: u8,
    /// Самолёт: от пуль летят искры, а не кровь.
    pub is_metal: bool,
    /// Сидит: попадают в шар, а не в стоящее тело.
    pub is_seated: bool,
}

/// Человек на пути пули.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target {
    pub who: Who,
    pub body: Cylinder,
    /// Уже упал.
    pub is_down: bool,
    /// Пережил эту пулю.
    pub is_grazed: bool,
}

const WALKER: u64 = 1 << 62;
const COP: u64 = 2 << 62;
const METAL: u64 = 1 << 40;
const SEATED: u64 = 1 << 41;

impl From<Who> for shots::PersonId {
    fn from(who: Who) -> Self {
        Self(match who {
            Who::Man(Man::Walker(id)) => WALKER | id.to_number(),
            Who::Man(Man::Cop(id)) => COP | id.to_number(),
            Who::Player(Guest { id, officer, is_metal, is_seated }) => {
                let flags = if is_metal { METAL } else { 0 } | if is_seated { SEATED } else { 0 };
                flags | u64::from(officer) << 32 | u64::from(id)
            }
        })
    }
}

impl From<shots::PersonId> for Who {
    fn from(shots::PersonId(number): shots::PersonId) -> Self {
        let rest = number & (WALKER - 1);
        match number >> 62 {
            1 => Self::Man(Man::Walker(PersonId::from_number(rest))),
            2 => Self::Man(Man::Cop(StagePersonId::from_number(rest))),
            _ => Self::Player(Guest {
                id: rest as u32,
                officer: (rest >> 32) as u8,
                is_metal: rest & METAL != 0,
                is_seated: rest & SEATED != 0,
            }),
        }
    }
}

impl From<&Target> for shots::Target {
    fn from(&Target { who, body, is_down, is_grazed }: &Target) -> Self {
        let kind = match who {
            Who::Man(Man::Walker(_)) => shots::TargetKind::Crowd,
            Who::Man(Man::Cop(_)) => shots::TargetKind::Scene,
            Who::Player(Guest { is_metal, .. }) => shots::TargetKind::Player { is_metal },
        };
        let Cylinder { x, z, bottom, height, .. } = body;
        Self { id: who.into(), kind, x, z, bottom, height, is_down, is_grazed }
    }
}

impl From<&shots::Target> for Target {
    fn from(&shots::Target { id, x, z, bottom, height, is_down, is_grazed, .. }: &shots::Target) -> Self {
        Self { who: id.into(), body: Cylinder { x, z, bottom, height, radius: BODY_RADIUS }, is_down, is_grazed }
    }
}

const BODY_RADIUS: f64 = 0.27;
const STAGE_FAR: f64 = 200.0;

fn standing(man: Man, body: Cylinder) -> Target {
    Target { who: Who::Man(man), body, is_down: false, is_grazed: false }
}

impl TownPeople {
    fn walkers(&self, street: &Street<'_>) -> Vec<Target> {
        let in_crowd = street.crowd.iter().filter(|&&id| !self.fallen.contains_key(&Man::Walker(id)));
        in_crowd
            .filter_map(|&id| {
                let man = street.people.get(id).filter(|man| man.is_placed() && !man.is_hidden && !is_child(man))?;
                let height_scale = man.look.map_or(man.height_scale, |look| look.height_scale);
                let height = height_scale * if man.is_sitting { 1.3 } else { 1.8 };
                Some(standing(Man::Walker(id), Cylinder { x: man.x, z: -man.y, bottom: man.z + 0.17, height, radius: BODY_RADIUS }))
            })
            .collect()
    }

    fn cops(&self, street: &Street<'_>) -> Vec<Target> {
        let stage: &Stage = street.stage;
        if !stage.is_ready() {
            return Vec::new();
        }
        let men = stage.people().iter().enumerate();
        men.filter_map(|(slot, man)| {
            let id = Man::Cop(stage.person_id(slot));
            let figure = &man.figure;
            let is_lying = man.pose.tilt.unwrap_or(0.0).abs() >= 45.0;
            if figure.height_scale < 0.8 || is_lying || self.fallen.contains_key(&id) {
                return None;
            }
            let [x, y] = stage.world(figure.x, figure.z);
            let base = stage.base();
            let under_stage = street.world.ground(x, y, Some(base)).unwrap_or(base) - base;
            let bottom = street.world.ground(x, y, Some(0.0)).unwrap_or(0.0) - under_stage + figure.y;
            let height = 1.84 * figure.height_scale + min(0.0, man.pose.dy.unwrap_or(0.0));
            Some(standing(id, Cylinder { x, z: -y, bottom, height, radius: BODY_RADIUS }))
        })
        .collect()
    }

    /// Все, кто рядом с этим местом сцены стоит на ногах.
    pub fn nearby(&self, street: &Street<'_>, at: [f64; 3]) -> Vec<Target> {
        let mut targets = self.walkers(street);
        let [x, y] = street.stage.place();
        if shared::js::hypot(&[x - at[0], y + at[2]]) < STAGE_FAR {
            targets.extend(self.cops(street));
        }
        targets
    }

    /// Стоящий полицейский с площадки.
    pub(super) fn find_cop(&self, street: &Street<'_>, slot: usize) -> Option<Target> {
        let id = Who::Man(Man::Cop(street.stage.person_id(slot)));
        self.cops(street).into_iter().find(|target| target.who == id)
    }

    /// Первый на луче не дальше `limit` и расстояние до него: прохожие, полицейские, другие игроки и упавшие.
    pub fn trace(&self, street: &Street<'_>, from: [f64; 3], dir: [f64; 3], limit: f64) -> Option<(Target, f64)> {
        let mut best: Option<(Target, f64)> = None;
        let mut consider = |distance: Option<f64>, target: Target| {
            if let Some(distance) = distance.filter(|&distance| distance < best.map_or(limit, |(_, nearest)| nearest)) {
                best = Some((target, distance));
            }
        };
        for target in self.nearby(street, from).iter().chain(street.guests) {
            let Cylinder { x, z, bottom, radius, .. } = target.body;
            let distance = if matches!(target.who, Who::Player(Guest { is_seated: true, .. })) {
                let center = [x, bottom + radius, z];
                hit_capsule(from, dir, center, center, radius)
            } else {
                hit_cylinder(from, dir, target.body)
            };
            consider(distance, *target);
        }
        for (&man, state) in self.fallen.iter().filter(|(_, state)| !state.is_buried) {
            let [foot, head] = Fallen::line(state, street.people);
            let target = Target { who: Who::Man(man), body: state.body, is_down: true, is_grazed: false };
            consider(hit_capsule(from, dir, foot, head, BODY_RADIUS), target);
        }
        best
    }
}
