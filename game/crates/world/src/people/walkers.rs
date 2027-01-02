mod car_detour;
mod make_way;
mod spawn;
mod step;

pub use make_way::{MakeWay, make_way_for_player};

use shared::js::{cos, int32, min, sin};
use shared::math::length2;
use shared::random::Random;

use super::crowd::person::{People, PersonId};
use super::crowd::reactions::{Reactions, Viewer};
use super::sidewalks::Sidewalks;
use super::street::{SpawnPlaces, StreetWorld};

/// Больше пешеходов на улицах не бывает.
pub const MAX_WALKERS: f64 = 110.0;

/// Сколько людей выводить на улицы.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkerDemand {
    /// Доля от погоды и времени суток.
    pub sky: f64,
    /// Ползунок «толпа» в настройках.
    pub crowd: f64,
    /// Доля от мощности устройства.
    pub device: f64,
    /// 0,7 в экономном уровне, иначе 1.
    pub economy: f64,
    /// Доля от слабого или экономного режима.
    pub lean: f64,
}

impl WalkerDemand {
    pub const FULL: Self = Self { sky: 1.0, crowd: 1.0, device: 1.0, economy: 1.0, lean: 1.0 };

    fn count(&self, total: f64) -> usize {
        let most = MAX_WALKERS * self.crowd.max(1.0);
        int32(min(most, total * self.sky * self.crowd * self.device) * self.economy * self.lean).max(0) as usize
    }
}

/// Кадр глазами пешеходов.
pub struct StreetMoment<'a> {
    pub world: &'a dyn StreetWorld,
    pub viewer: Viewer,
    /// Игрок идёт пешком.
    pub is_on_foot: bool,
    /// Высота, на которой игрок стоит.
    pub player_height: f64,
    pub now: f64,
    pub dt: f64,
    pub demand: WalkerDemand,
    /// Столы, лавки и сидящие: x, y, радиус.
    pub obstacles: &'a [[f64; 3]],
    /// Часы для лимита времени на появление, мс.
    pub clock: &'a dyn Fn() -> f64,
}

impl StreetMoment<'_> {
    fn distance(&self, x: f64, y: f64) -> f64 {
        length2(x - self.viewer.x, y - self.viewer.y)
    }

    fn is_out_of_view(&self, x: f64, y: f64, distance: f64) -> bool {
        (x - self.viewer.x) * sin(self.viewer.yaw) + (y - self.viewer.y) * cos(self.viewer.yaw) < distance * 0.4
    }

    fn is_ahead(&self, x: f64, y: f64, distance: f64) -> bool {
        (x - self.viewer.x) * sin(self.viewer.yaw) + (y - self.viewer.y) * cos(self.viewer.yaw) > distance * 0.66
    }

    /// Между игроком и точкой нет домов.
    fn is_in_sight(&self, x: f64, y: f64) -> bool {
        let (dx, dy) = (x - self.viewer.x, y - self.viewer.y);
        let steps = (length2(dx, dy) / 3.0).ceil();
        (1..steps as i32).all(|i| {
            let i = f64::from(i);
            !self.world.is_inside_building(self.viewer.x + (dx * i) / steps, self.viewer.y + (dy * i) / steps)
        })
    }

    fn make_way(&self, is_walking: bool, dt: f64) -> MakeWay {
        MakeWay {
            player: [self.viewer.x, self.viewer.y],
            player_height: self.player_height,
            is_on_foot: self.is_on_foot,
            is_walking,
            dt,
            previous: None,
        }
    }
}

/// Сколько пешеходов на виду и впереди: там их держим больше.
#[derive(Clone, Copy, Debug, Default)]
struct InSight {
    near: usize,
    ahead: usize,
}

/// Пешеходы на тротуарах вокруг игрока.
#[derive(Clone, Debug, Default)]
pub struct Walkers {
    list: Vec<PersonId>,
    pub sidewalks: Sidewalks,
    last_player: Option<[f64; 2]>,
    /// Улицы заполнены: новые появляются не на глазах.
    is_warm: bool,
    /// Сколько секунд не искать места рядом.
    cooldown: f64,
    wanted: usize,
    /// Какая треть далёких пешеходов ходит в этот кадр.
    far_turn: i32,
}

impl Walkers {
    pub fn list(&self) -> &[PersonId] {
        &self.list
    }

    /// Сколько пешеходов сейчас хочется иметь.
    pub fn wanted(&self) -> usize {
        self.wanted
    }

    /// Убирает всех: игрок перенёсся, наводнение.
    pub fn clear(&mut self, people: &mut People) {
        self.keep(people, 0);
    }

    /// Оставляет первых `count`.
    pub fn keep(&mut self, people: &mut People, count: usize) {
        for id in self.list.drain(count.min(self.list.len())..) {
            people.remove(id);
        }
    }

    fn retire(&mut self, people: &mut People, index: usize) {
        people.retire(self.list.remove(index));
    }

    fn notice_jump(&mut self, people: &mut People, places: &mut dyn SpawnPlaces, viewer: &Viewer) {
        if let Some([x, y]) = self.last_player
            && length2(viewer.x - x, viewer.y - y) > 30.0
        {
            self.clear(people);
            self.is_warm = false;
            self.cooldown = 0.0;
            places.reset();
        }
        self.last_player = Some([viewer.x, viewer.y]);
    }

    fn count_in_sight(&self, people: &mut People, moment: &StreetMoment<'_>, random: &mut dyn Random) -> InSight {
        let mut seen = InSight::default();
        for &id in &self.list {
            let Some(person) = people.get_mut(id).filter(|person| person.is_placed()) else { continue };
            let distance = moment.distance(person.x, person.y);
            if distance > spawn::NEAR_RADIUS {
                person.is_in_sight = false;
                continue;
            }
            person.sight_timer -= moment.dt;
            if person.sight_timer < 0.0 {
                person.sight_timer = 0.8 + random.unit() * 0.6;
                person.is_in_sight = moment.is_in_sight(person.x, person.y);
            }
            if person.is_in_sight {
                seen.near += 1;
                seen.ahead += usize::from(moment.is_ahead(person.x, person.y, distance));
            }
        }
        seen
    }

    /// Освобождает место: людей хватает, но не там, где игрок их видит.
    fn drop_far(&mut self, people: &mut People, moment: &StreetMoment<'_>) {
        let far = self.list.iter().position(|&id| {
            let Some(person) = people.get(id).filter(|person| person.following.is_none() && person.is_placed()) else { return false };
            let (x, y) = (person.x, person.y);
            let distance = moment.distance(x, y);
            distance > 115.0
                || (distance > 80.0 && moment.is_out_of_view(x, y, distance))
                || (distance > 25.0 && !person.is_in_sight && !moment.is_in_sight(x, y))
        });
        if let Some(index) = far {
            self.retire(people, index);
        }
    }

    fn drop_extra(&mut self, people: &mut People, moment: &StreetMoment<'_>) {
        let extra = self.list.iter().position(|&id| {
            people.get(id).is_some_and(|person| {
                let distance = moment.distance(person.x, person.y);
                distance > 150.0 || (distance > 25.0 && moment.is_out_of_view(person.x, person.y, distance))
            })
        });
        if let Some(index) = extra {
            self.retire(people, index);
        }
    }

    /// Добавляет и убирает пешеходов вокруг игрока, затем двигает всех.
    pub fn step(
        &mut self,
        people: &mut People,
        reactions: &mut Reactions,
        places: &mut dyn SpawnPlaces,
        moment: &StreetMoment<'_>,
        random: &mut dyn Random,
    ) {
        people.forget_gone();
        let (viewer, dt) = (&moment.viewer, moment.dt);
        reactions.track_player(viewer, dt, moment.is_on_foot);
        let is_ready = places.update(dt, self.sidewalks.yards(), [viewer.x, viewer.y]);
        self.notice_jump(people, places, viewer);
        self.wanted = if is_ready { moment.demand.count(places.total()) } else { self.list.len() };
        let is_low = viewer.eye_height < 25.0;
        let mut seen = if is_low { self.count_in_sight(people, moment, random) } else { InSight::default() };
        let wanted = self.wanted as f64;
        let wanted_ahead = if is_low { min(22.0, wanted * 0.2) } else { 0.0 };
        let wanted_near = if is_low { wanted * 0.45 } else { 0.0 };
        self.fill(people, places, moment, &mut seen, [wanted_ahead, wanted_near], random);
        if self.cooldown > 0.0 {
            self.cooldown -= dt;
        }
        let lacks_near = (seen.ahead as f64) < wanted_ahead - 1.0 || (seen.near as f64) < wanted_near - 2.0;
        if self.is_warm && self.cooldown <= 0.0 && lacks_near && self.list.len() + 1 >= self.wanted {
            self.drop_far(people, moment);
        }
        if self.list.len() as f64 > wanted * 0.7 {
            self.is_warm = true;
        }
        if self.list.is_empty() {
            self.is_warm = false;
        }
        if self.list.len() > self.wanted + 3 && random.unit() < dt * 4.0 {
            self.drop_extra(people, moment);
        }
        self.far_turn = (self.far_turn + 1) % 3;
        for index in (0..self.list.len()).rev() {
            self.step_one(people, reactions, index, moment, random);
        }
    }
}
