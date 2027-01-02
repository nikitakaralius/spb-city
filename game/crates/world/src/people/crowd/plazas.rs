use shared::js::{atan2, cos, max, min, round, sign, sin};
use shared::math::{length2, lerp, wrap_angle};
use shared::random::Random;

use super::companions::{follow_leader, make_companions};
use super::pedestrians::PedestrianKind;
use super::person::{Act, People, Person, PersonId};
use super::reactions::{Reactions, Viewer};
use crate::people::clips::Clip;

/// Полный оборот с точностью старой игры.
#[allow(clippy::approx_constant)]
const FULL_TURN: f64 = 6.28;

/// Что нужно гуляющим на один шаг.
pub struct PlazaStep<'a> {
    pub viewer: Viewer,
    pub now: f64,
    pub dt: f64,
    /// Доля людей на улицах от обычной.
    pub density: f64,
    pub is_walkable: &'a dyn Fn(f64, f64) -> bool,
    /// Прохожий уступает дорогу игроку.
    pub make_way: &'a mut dyn FnMut(&mut Person, f64),
}

/// Площадь: углы, число людей и сами гуляющие.
#[derive(Clone, Debug)]
struct Plaza {
    corners: [f64; 4],
    capacity: f64,
    residents: Vec<PersonId>,
    /// Площадь уже заполнена: новые появляются не на глазах.
    is_warm: bool,
}

/// Гуляющие по площадям: Дворцовая и ещё две.
#[derive(Clone, Debug)]
pub struct Plazas {
    plazas: [Plaza; 3],
}

impl Default for Plazas {
    fn default() -> Self {
        let plaza = |corners, capacity| Plaza { corners, capacity, residents: Vec::new(), is_warm: false };
        Self {
            plazas: [
                plaza([-75.0, -100.0, 125.0, 80.0], 40.0),
                plaza([490.0, -520.0, 560.0, -478.0], 9.0),
                plaza([-478.0, 488.0, -418.0, 560.0], 12.0),
            ],
        }
    }
}

impl Plaza {
    fn pick_spot(&self, viewer: &Viewer, is_walkable: &dyn Fn(f64, f64) -> bool, random: &mut dyn Random) -> Option<[f64; 2]> {
        let [left, bottom, right, top] = self.corners;
        let is_near_player = random.unit() < 0.6;
        for _ in 0..9 {
            let mut x = lerp(left, right, random.unit());
            let mut y = lerp(bottom, top, random.unit());
            if is_near_player {
                let distance = 8.0 + random.unit() * 42.0;
                let angle = (random.unit() - 0.5) * 1.5;
                let heading = viewer.yaw + angle;
                if distance < 27.0 && angle.abs() < 0.24 {
                    continue;
                }
                x = viewer.x + sin(heading) * distance;
                y = viewer.y + cos(heading) * distance;
                if x < left || x > right || y < bottom || y > top {
                    continue;
                }
            }
            if is_walkable(x, y) {
                return Some([x, y]);
            }
        }
        None
    }

    /// Место не годится: слишком близко или прямо на глазах.
    fn is_too_visible(&self, [x, y]: [f64; 2], viewer: &Viewer) -> bool {
        let (dx, dy) = (x - viewer.x, y - viewer.y);
        let distance = length2(dx, dy);
        if self.is_warm {
            let is_behind = dx * sin(viewer.yaw) + dy * cos(viewer.yaw) < 0.0;
            return distance < if is_behind { 14.0 } else { 75.0 };
        }
        distance < 4.0 || (distance < 27.0 && wrap_angle(atan2(dx, dy) - viewer.yaw).abs() < 0.24)
    }

    fn add_resident(&mut self, people: &mut People, [x, y]: [f64; 2], random: &mut dyn Random) {
        let seed = random.unit();
        let height_scale = 0.92 + random.unit() * 0.14;
        let yaw = random.unit() * FULL_TURN;
        let walk_speed = 0.8 + random.unit() * 0.5;
        let kind = (random.unit() < 0.3).then_some(PedestrianKind::Tourist);
        let id = people.add(Person { walk_speed, kind, ..Person::new(seed, height_scale).at(x, y, 0.0, yaw) });
        self.residents.push(id);
        self.residents.extend(make_companions(people, id, random));
    }

    /// Приводит новых людей, чаще туда, где игрок их увидит, но не прямо перед ним.
    fn fill(&mut self, people: &mut People, step: &PlazaStep<'_>, random: &mut dyn Random) {
        let wanted = round(self.capacity * min(2.0, step.density));
        for _ in 0..if self.is_warm { 1 } else { 2 } {
            if self.residents.len() as f64 >= wanted {
                break;
            }
            let spot = self.pick_spot(&step.viewer, step.is_walkable, random);
            if let Some(spot) = spot.filter(|&spot| !self.is_too_visible(spot, &step.viewer)) {
                self.add_resident(people, spot, random);
            }
        }
        if self.residents.len() as f64 >= wanted {
            self.is_warm = true;
        }
        if self.residents.len() as f64 > wanted + 4.0 {
            people.retire(self.residents.remove(0));
        }
    }

    fn choose_target(&self, person: &mut Person, step: &PlazaStep<'_>, random: &mut dyn Random) {
        let Some(spot) = self.pick_spot(&step.viewer, step.is_walkable, random) else { return };
        person.stroll.target = Some(spot);
        person.stroll.blocked_time = 0.0;
        if random.unit() < 0.35 && person.act.is_none() {
            let [left, bottom, right, top] = self.corners;
            let (center_x, center_y) = ((left + right) / 2.0, (bottom + top) / 2.0);
            let clip = if random.unit() < 0.5 { Clip::Photo } else { Clip::LookUp };
            let ends_at = step.now + 3.0 + random.unit() * 6.0;
            person.act = Some(Act { clip, ends_at, yaw: Some(atan2(center_x - person.x, center_y - person.y)) });
        }
    }

    fn move_residents(&mut self, people: &mut People, reactions: &Reactions, step: &mut PlazaStep<'_>, random: &mut dyn Random) {
        for i in (0..self.residents.len()).rev() {
            let id = self.residents[i];
            let leader = people.get(id).and_then(|person| person.following).map(|following| following.leader);
            if let Some(leader) = leader {
                if people.is_present(leader) {
                    follow_leader(people, id, step.dt, step.is_walkable);
                    react(people, reactions, id, step, random);
                } else {
                    people.retire(id);
                    self.residents.remove(i);
                }
                continue;
            }
            react(people, reactions, id, step, random);
            let Some(person) = people.get_mut(id) else { continue };
            let target = person
                .stroll
                .target
                .filter(|target| length2(target[0] - person.x, target[1] - person.y) >= 1.5 && person.stroll.blocked_time <= 1.2);
            match target {
                Some(target) => walk_to(person, target, step),
                None => self.choose_target(person, step, random),
            }
        }
    }
}

fn react(people: &mut People, reactions: &Reactions, id: PersonId, step: &mut PlazaStep<'_>, random: &mut dyn Random) {
    reactions.update_person(people, id, &step.viewer, step.now, step.dt, random);
    if let Some(person) = people.get_mut(id) {
        (step.make_way)(person, step.dt);
    }
}

fn walk_to(person: &mut Person, target: [f64; 2], step: &PlazaStep<'_>) {
    let (dt, viewer) = (step.dt, &step.viewer);
    let mut heading = atan2(target[0] - person.x, target[1] - person.y);
    let yaw = person.heading();
    if let Some(act) = person.act {
        if let Some(goal) = act.yaw {
            person.yaw = Some(yaw + wrap_angle(goal - yaw) * min(1.0, dt * 4.0));
        }
    } else {
        let (dx, dy) = (person.x - viewer.x, person.y - viewer.y);
        let distance = length2(dx, dy);
        if distance < 2.2 && distance > 0.01 && viewer.eye_height < 6.0 {
            let side = sign(sin(atan2(dx, dy) - heading));
            heading += 0.9 * if side == 0.0 { 1.0 } else { side };
        }
        let yaw = yaw + wrap_angle(heading - yaw) * min(1.0, dt * 2.5);
        person.yaw = Some(yaw);
        let next = [person.x + sin(yaw) * person.walk_speed * dt, person.y + cos(yaw) * person.walk_speed * dt];
        let blocked_time = &mut person.stroll.blocked_time;
        if (step.is_walkable)(next[0], next[1]) {
            *blocked_time = max(0.0, *blocked_time - dt * 0.5);
            [person.x, person.y] = next;
        } else {
            *blocked_time += dt;
            person.yaw = Some(yaw + dt * 1.6);
        }
    }
    let [shove_x, shove_y] = person.shove.step;
    if person.shove.speed[0] != 0.0 && (step.is_walkable)(person.x + shove_x, person.y + shove_y) {
        person.x += shove_x;
        person.y += shove_y;
    }
}

impl Plazas {
    /// Шаг всех площадей. Отдаёт тех, кого надо рисовать.
    pub fn step(&mut self, people: &mut People, reactions: &Reactions, mut step: PlazaStep<'_>, random: &mut dyn Random) -> Vec<PersonId> {
        let mut visible = Vec::new();
        for plaza in &mut self.plazas {
            let [left, bottom, right, top] = plaza.corners;
            let radius = length2(right - left, top - bottom) / 2.0;
            let distance = length2(step.viewer.x - (left + right) / 2.0, step.viewer.y - (bottom + top) / 2.0);
            if distance > radius + 110.0 || step.viewer.eye_height > 90.0 {
                for id in plaza.residents.drain(..) {
                    people.remove(id);
                }
                continue;
            }
            plaza.fill(people, &step, random);
            plaza.move_residents(people, reactions, &mut step, random);
            visible.extend(&plaza.residents);
        }
        visible
    }
}
