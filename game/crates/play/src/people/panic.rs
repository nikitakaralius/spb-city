use shared::js::{cos, or, sin};
use shared::math::length2;
use world::people::clips::Clip;
use world::people::crowd::person::{Act, PersonId};

use super::targets::Man;
use super::{Street, TownPeople};

/// Прохожий убегает от выстрелов: какой у него был шаг и до какого времени он боится.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fright {
    speed: f64,
    walk: Option<Clip>,
    until: f64,
}

const PANIC_RADIUS: f64 = 30.0;
const PANIC_TIME: f64 = 12.0;
const RUN_SPEED: f64 = 4.2;
const STROLL_FAR: f64 = 25.0;

impl Fright {
    pub(super) fn walk(&self) -> Option<Clip> {
        self.walk
    }
}

impl TownPeople {
    pub(super) fn calm(&mut self, street: &mut Street<'_>, id: PersonId) {
        let Some(before) = self.running.shift_remove(&id) else { return };
        let Some(man) = street.people.get_mut(id) else { return };
        man.walk_speed = before.speed;
        if let (Some(look), Some(walk)) = (&mut man.look, before.walk) {
            look.walk_clip = walk;
        }
    }

    fn run(&mut self, street: &mut Street<'_>, id: PersonId, from: [f64; 3]) {
        let is_fallen = self.fallen.contains_key(&Man::Walker(id));
        let Some(man) = street.people.get_mut(id) else { return };
        if man.is_sitting || (man.route.is_none() && man.stroll.target.is_none()) || man.following.is_some() || is_fallen {
            return;
        }
        let own_walk = self.dodging.get(&id).and_then(|dodge| dodge.walk()).or(man.look.map(|look| look.walk_clip));
        let fright = self.running.entry(id).or_insert(Fright { speed: man.walk_speed, walk: own_walk, until: 0.0 });
        fright.until = street.now + PANIC_TIME * (0.7 + street.random.unit() * 0.6);
        let away = [man.x - from[0], man.y + from[2]];
        if man.stroll.target.is_some() {
            let far = STROLL_FAR / or(length2(away[0], away[1]), 1.0);
            man.stroll.target = Some([man.x + away[0] * far, man.y + away[1] * far]);
            man.stroll.blocked_time = 0.0;
        } else if sin(man.heading()) * away[0] + cos(man.heading()) * away[1] < 0.0
            && let Some(route) = &mut man.route
        {
            route.direction *= -1.0;
        }
        man.act = Some(Act::new(Clip::Fear, street.now + 0.3 + street.random.unit() * 0.6));
        man.wait_time = 0.0;
        if let Some(look) = man.look.as_mut().filter(|look| !look.kind.is_busy()) {
            look.walk_clip = Clip::Run;
        }
        man.walk_speed = RUN_SPEED * (0.8 + street.random.unit() * 0.4);
    }

    /// Люди вокруг этого места сцены разбегаются.
    pub fn panic(&mut self, street: &mut Street<'_>, point: [f64; 3]) {
        for &id in street.crowd {
            let is_near = |x: f64, y: f64| length2(x - point[0], y + point[2]) < PANIC_RADIUS;
            if street.people.get(id).is_some_and(|man| man.is_placed() && is_near(man.x, man.y)) {
                self.run(street, id, point);
            }
        }
    }

    pub(super) fn step_panic(&mut self, street: &mut Street<'_>) {
        let now = street.now;
        let is_over = |fright: &Fright| now >= fright.until || fright.until - now > PANIC_TIME * 2.0;
        let calmed: Vec<PersonId> = self.running.iter().filter(|(_, fright)| is_over(fright)).map(|(&id, _)| id).collect();
        for id in calmed {
            self.calm(street, id);
        }
    }
}
