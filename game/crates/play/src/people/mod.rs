//! Люди под огнём: в кого попадает луч, как падают, истекают кровью, разбегаются и отпрыгивают от машины.

mod blood;
mod bodies;
mod dodge;
mod group;
mod hits;
mod man;
mod panic;
mod targets;

use indexmap::IndexMap;
use render::particles::Puff;
use shared::random::Random;
use world::people::clips::Clip;
use world::people::crowd::person::{People, PersonId};
use world::people::stage::Stage;

use crate::shots::{Spill, Terrain};

pub use bodies::{FALL_TIME, Fallen, fall_amount, lying_pose};
pub use dodge::{DangerousCar, Dodge};
pub use group::break_group;
pub use hits::{Cylinder, hit_capsule, hit_cylinder};
pub use panic::Fright;
pub use targets::{Guest, Man, Target, Who};

/// Чем город отвечает людям под огнём. Зовётся в том порядке, в каком всё происходит.
pub trait PeopleWorld: Terrain {
    fn is_inside_building(&self, x: f64, y: f64) -> bool;

    /// Пятно крови.
    fn spill(&mut self, spill: Spill, random: &mut dyn Random);

    fn emit(&mut self, puff: &Puff, random: &mut dyn Random);

    /// Человек вскрикнул. `voice`: чей голос, от 0 до 1.
    fn cry_out(&mut self, voice: f64);
}

/// Улица в этом кадре.
pub struct Street<'a> {
    pub world: &'a mut dyn PeopleWorld,
    pub people: &'a mut People,
    /// Все, кого сейчас рисуют: прохожие, сидящие, пассажиры.
    pub crowd: &'a [PersonId],
    /// Полицейские этого игрока.
    pub stage: &'a mut Stage,
    /// Другие игроки и их полицейские.
    pub guests: &'a [Target],
    /// Место и взгляд игрока.
    pub viewer: [f64; 3],
    /// Машина, если игрок за рулём.
    pub car: Option<DangerousCar>,
    /// Секунды игры.
    pub now: f64,
    pub random: &'a mut dyn Random,
}

/// Улица глазами пули: кто где стоит.
pub struct Seen<'a> {
    pub ground: &'a dyn Terrain,
    pub people: &'a People,
    pub crowd: &'a [PersonId],
    pub stage: &'a Stage,
    pub guests: &'a [Target],
}

impl Street<'_> {
    pub fn seen(&self) -> Seen<'_> {
        Seen { ground: &*self.world, people: self.people, crowd: self.crowd, stage: self.stage, guests: self.guests }
    }
}

/// Второе попадание так скоро после первого: тот же выстрел дробью, крови не прибавляет.
const VOLLEY: f64 = 0.05;

/// Кто упал, кто бежит и кто отпрыгивает.
#[derive(Clone, Debug, Default)]
pub struct TownPeople {
    fallen: IndexMap<Man, Fallen>,
    running: IndexMap<PersonId, Fright>,
    dodging: IndexMap<PersonId, Dodge>,
    dodged_at: f64,
}

impl TownPeople {
    pub fn fallen(&self, man: Man) -> Option<&Fallen> {
        self.fallen.get(&man)
    }

    pub fn fallen_count(&self) -> usize {
        self.fallen.len()
    }

    /// Упал ли полицейский на этом месте площадки.
    pub fn is_cop_down(&self, stage: &Stage, slot: usize) -> bool {
        self.fallen.contains_key(&Man::Cop(stage.person_id(slot)))
    }

    /// Упавшего полицейского уже убрали с улицы.
    pub fn is_cop_buried(&self, stage: &Stage, slot: usize) -> bool {
        self.fallen.get(&Man::Cop(stage.person_id(slot))).is_some_and(|state| state.is_buried)
    }

    /// Пуля попала в человека: стоящий падает, лежащего толкает.
    pub fn hit(&mut self, street: &mut Street<'_>, target: &Target, dir: [f64; 3], force: f64) {
        let Who::Man(man) = target.who else {
            blood::splatter(street, target.body, dir, 3);
            return;
        };
        if target.is_grazed {
            blood::splatter(street, target.body, dir, 3);
        } else if let Some(state) = self.fallen.get_mut(&man) {
            Self::shove(street, state, dir, force);
            if street.now - state.since > VOLLEY {
                blood::splatter(street, target.body, dir, 3);
            }
        } else if !target.is_down {
            self.knock_down(street, man, target, dir, force);
        }
    }

    /// Походка человека, пока его не напугали.
    fn own_gait(&self, street: &Street<'_>, man: Man) -> Option<Clip> {
        let Man::Walker(id) = man else { return None };
        let before_panic = self.running.get(&id).and_then(Fright::walk);
        before_panic.or_else(|| street.people.get(id)?.look.map(|look| look.walk_clip))
    }

    fn knock_down(&mut self, street: &mut Street<'_>, man: Man, target: &Target, dir: [f64; 3], force: f64) {
        let gait = self.own_gait(street, man);
        let mut state = Self::lay(street, man, target, dir, gait);
        if let Man::Walker(id) = man {
            self.stop_dodge(street, id);
            self.calm(street, id);
            break_group(street.people, id, street.crowd);
            if let Some(man) = street.people.get_mut(id) {
                man.act = Some(bodies::SCARED_FOREVER);
            }
        }
        Self::shove(street, &mut state, dir, force);
        self.fallen.insert(man, state);
        let voice = match man {
            Man::Walker(id) => street.people.get(id).map(|man| man.seed),
            Man::Cop(_) => None,
        };
        street.world.cry_out(voice.unwrap_or_else(|| street.random.unit()));
        blood::splatter(street, target.body, dir, 16);
        self.panic(street, [target.body.x, 0.0, target.body.z]);
    }

    /// Роняет полицейского, в которого попал кто-то другой.
    pub fn fell_cop(&mut self, street: &mut Street<'_>, slot: usize, dir: [f64; 3], force: f64) {
        if let Some(target) = self.find_cop(street, slot) {
            self.knock_down(street, Man::Cop(street.stage.person_id(slot)), &target, dir, force);
        }
    }

    pub fn step(&mut self, street: &mut Street<'_>) {
        self.step_dodge(street);
        self.step_bodies(street);
        self.step_panic(street);
    }
}
