use std::collections::BTreeMap;

use crate::health::{Health, Rules};
use crate::protocol::{Dot, Mode, Motion, Neighbor, Officer, Person, PlayerId, Ram, Ray, Rope, Shot};
use crate::weapons::built;

const NAME_LENGTH: usize = 20;
const CITY_RADIUS: f32 = 100_000.0;
const TOP_SPEED: f32 = 1000.0;
const OLDEST: f64 = 1000.0;
const AWAY: f64 = 1500.0;
const HASTE: f64 = 300.0;
const REACH: f32 = 10.0;
const OFFICERS: usize = 16;
const STARS: u8 = 5;
const LYING: f64 = 10_000.0;
const BUMPERS: f32 = 30.0;
const HARDEST_RAM: f32 = 60.0;
/// Трос достаёт на 55 м, остальное добавляет запоздавшая весть о движении.
const LONGEST_ROPE: f32 = 75.0;
const BLAST: f32 = 10.0;
const BLAST_DAMAGE: f32 = 115.0;
const CHEST: f32 = 0.9;
/// На столько секунд стрелок видит чужой самолёт не там, где его знает сервер.
const JET_LAG: f32 = 0.35;
const STEEPEST: f32 = 1.4;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub players: usize,
    pub neighbors: usize,
    pub sight: f32,
}

struct Player {
    name: String,
    bot: bool,
    /// Выбыл из боя: сам видит всё, его не видит никто.
    out: bool,
    /// Где лежит погибший и до какого времени это видно.
    body: Option<(Motion, f64)>,
    motion: Option<Motion>,
    heard: f64,
    health: Health,
    ready: f64,
    cannon: u8,
    police: Police,
    stars: u8,
}

/// Полиция, которая гонится за игроком. Её ведёт игра этого игрока, она же считает здоровье полицейских.
#[derive(Default)]
struct Police {
    officers: Vec<Officer>,
    heard: f64,
}

#[derive(Debug, PartialEq)]
pub struct Hurt {
    pub owner: PlayerId,
    pub number: u8,
    pub damage: u8,
}

#[derive(Debug, Default, PartialEq)]
pub struct Harmed {
    pub players: Vec<Wound>,
    pub police: Vec<Hurt>,
}

#[derive(Debug, PartialEq)]
pub struct Wound {
    pub victim: PlayerId,
    pub left: u8,
}

impl Player {
    fn level(&self, now: f64) -> u8 {
        self.health.level(now).ceil() as u8
    }

    fn visible(&self) -> Option<&Motion> {
        self.motion
            .as_ref()
            .filter(|motion| !self.out && motion.mode != Mode::Plane)
    }

    fn body(&self, now: f64) -> Option<&Motion> {
        self.body
            .as_ref()
            .filter(|&&(_, until)| now < until)
            .map(|(motion, _)| motion)
    }

    fn vulnerable(&self, now: f64, rules: Rules) -> bool {
        let there =
            |motion: &Motion| motion.mode.is_in_air() || matches!(motion.mode, Mode::Walk | Mode::Car | Mode::Jet);
        self.visible().is_some_and(there)
            && (rules == Rules::Mortal || now - self.heard < AWAY)
            && self.health.alive(now)
            && !self.health.shielded(now)
    }
}

impl Police {
    fn target(&self, number: u8, mode: Mode, now: f64) -> Option<&Motion> {
        let there = |officer: &&Officer| officer.number == number && officer.health > 0;
        let officer = self.officers.iter().find(there)?;
        (now - self.heard < AWAY && officer.motion.mode == mode).then_some(&officer.motion)
    }
}

pub struct World {
    limits: Limits,
    rules: Rules,
    players: BTreeMap<PlayerId, Player>,
    last: PlayerId,
}

impl World {
    pub fn new(limits: Limits) -> Self {
        Self::with_rules(limits, Rules::Reviving)
    }

    /// Мир боя: здоровье само не растёт, жизнь одна.
    pub fn mortal(limits: Limits) -> Self {
        Self::with_rules(limits, Rules::Mortal)
    }

    fn with_rules(limits: Limits, rules: Rules) -> Self {
        Self {
            limits,
            rules,
            players: BTreeMap::new(),
            last: 0,
        }
    }

    pub fn count(&self) -> usize {
        self.players.len()
    }

    pub fn join(&mut self, name: &str) -> Option<Person> {
        self.add(name, false)
    }

    pub fn join_bot(&mut self, name: &str) -> Option<Person> {
        self.add(name, true)
    }

    fn add(&mut self, name: &str, bot: bool) -> Option<Person> {
        if self.players.len() >= self.limits.players {
            return None;
        }
        let id = self.free_id()?;
        self.last = id;
        let name = tidy(name).unwrap_or_else(|| format!("Игрок {id}"));
        self.players.insert(
            id,
            Player {
                name: name.clone(),
                bot,
                out: false,
                body: None,
                motion: None,
                heard: 0.0,
                health: Health::new(self.rules),
                ready: 0.0,
                cannon: 0,
                police: Police::default(),
                stars: 0,
            },
        );
        Some(Person {
            id,
            name,
            bot,
            kills: 0,
        })
    }

    pub fn leave(&mut self, id: PlayerId) -> bool {
        self.players.remove(&id).is_some()
    }

    pub fn travel(&mut self, id: PlayerId, motion: Motion, now: f64) -> bool {
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        if !believable(&motion) || (motion.mode == Mode::Jet && self.rules == Rules::Mortal) {
            return false;
        }
        let at = motion.at.clamp(now - OLDEST, now);
        if player.motion.as_ref().is_some_and(|known| known.at > at) {
            return false;
        }
        player.motion = Some(Motion { at, ..motion });
        player.heard = now;
        true
    }

    /// Полиция игрока, какой её можно показать остальным, или None, если такой быть не может.
    pub fn police(&mut self, id: PlayerId, officers: Vec<Officer>, now: f64) -> Option<Vec<Officer>> {
        let player = self.players.get_mut(&id)?;
        if officers.len() > OFFICERS || !officers.iter().all(|officer| believable(&officer.motion)) {
            return None;
        }
        let officers = Vec::from_iter(officers.into_iter().map(|mut officer| {
            officer.motion.at = officer.motion.at.clamp(now - OLDEST, now);
            officer
        }));
        player.police = Police {
            officers: officers.clone(),
            heard: now,
        };
        Some(officers)
    }

    /// Стреляет ли этот полицейский туда, куда можно попасть.
    pub fn fires(&self, id: PlayerId, number: u8, ray: &Ray) -> bool {
        in_city(ray)
            && self
                .players
                .get(&id)
                .is_some_and(|player| player.police.officers.iter().any(|officer| officer.number == number))
    }

    /// Сколько звёзд розыска у игрока: на такого нападает и чужая полиция.
    pub fn wanted(&mut self, id: PlayerId, stars: u8) {
        if let Some(player) = self.players.get_mut(&id) {
            player.stars = stars.min(STARS);
        }
    }

    /// Могла ли одна машина толкнуть другую: обе едут рядом, и толчок не сильнее возможного.
    pub fn rams(&self, id: PlayerId, ram: &Ram, now: f64) -> bool {
        let possible = [ram.x, ram.y, ram.spin].iter().all(|push| push.abs() <= HARDEST_RAM);
        let cars = self.car(id, ram.car, now).zip(self.car(ram.target, ram.officer, now));
        possible
            && id != ram.target
            && cars.is_some_and(|(one, other)| (one.x - other.x).hypot(one.y - other.y) <= BUMPERS)
    }

    /// Машина игрока, если number 0, иначе полицейская из погони за ним.
    fn car(&self, id: PlayerId, number: u8, now: f64) -> Option<&Motion> {
        let player = self.players.get(&id)?;
        if number > 0 {
            return player.police.target(number, Mode::Car, now);
        }
        let motion = player.motion.as_ref()?;
        (now - player.heard < AWAY && motion.mode == Mode::Car).then_some(motion)
    }

    /// Дотягивается ли крюк живого пешего до этой точки. Отпустить трос можно всегда.
    pub fn ropes(&self, id: PlayerId, rope: &Rope, now: f64) -> bool {
        !rope.held
            || self.on_foot(id, now).is_some_and(|(x, y)| {
                rope.height.abs() <= CITY_RADIUS && (rope.x - x).hypot(rope.y - y) <= LONGEST_ROPE
            })
    }

    /// Где стоит игрок, если он жив и идёт пешком: только такой открывает ящики и поднимает вещи.
    pub fn on_foot(&self, id: PlayerId, now: f64) -> Option<(f32, f32)> {
        let player = self.players.get(&id)?;
        let motion = player.visible().filter(|motion| motion.mode == Mode::Walk)?;
        player.health.alive(now).then_some((motion.x, motion.y))
    }

    pub fn motion(&self, id: PlayerId) -> Option<&Motion> {
        self.players.get(&id)?.motion.as_ref()
    }

    /// Ставит игрока туда, куда решил сервер.
    pub fn put(&mut self, id: PlayerId, motion: Motion) {
        if let Some(player) = self.players.get_mut(&id) {
            player.motion = Some(motion);
        }
    }

    /// Выбывший остаётся зрителем. Если он шёл пешком, его тело какое-то время лежит.
    pub fn retire(&mut self, id: PlayerId, now: f64) {
        if let Some(player) = self.players.get_mut(&id) {
            player.out = true;
            let fallen = player.motion.clone().filter(|motion| motion.mode == Mode::Walk);
            player.body = fallen.map(|motion| (motion, now + LYING));
        }
    }

    pub fn level(&self, id: PlayerId, now: f64) -> u8 {
        self.players.get(&id).map_or(0, |player| player.level(now))
    }

    pub fn heal(&mut self, id: PlayerId, amount: u8, now: f64) {
        if let Some(player) = self.players.get_mut(&id) {
            player.health.raise(amount.into(), now);
        }
    }

    pub fn harm(&mut self, id: PlayerId, left: u8, now: f64) {
        if let Some(player) = self.players.get_mut(&id) {
            player.health.lower(left.into(), now);
        }
    }

    /// Раны от выстрела или None, если такого выстрела быть не могло.
    pub fn shoot(&mut self, id: PlayerId, shot: &Shot, now: f64) -> Option<Harmed> {
        let rules_of_life = self.rules;
        let shooter = self.players.get_mut(&id)?;
        let from = shooter.visible().filter(|motion| !motion.mode.is_in_air())?.clone();
        let jet = from.mode == Mode::Jet;
        // У пилота нет ручного оружия. Первый луч даёт центр взрыва,
        // остальные — кого клиент видит из этой точки без преград.
        let rules = if jet {
            if shot.weapon != crate::protocol::Weapon::Empty
                || (shot.quiet && shot.rays.len() != 1)
                || now - shooter.heard > 500.0
            {
                return None;
            }
            None
        } else {
            Some(built(shot.weapon, shot.caliber, shot.barrel)?)
        };
        let limit = rules.map_or(33, |r| r.rays);
        if !(1..=limit).contains(&shot.rays.len())
            || !shot.rays.iter().all(in_city)
            || !shooter.health.alive(now)
            || shooter.ready > now + if jet { 40.0 } else { HASTE }
        {
            return None;
        }
        let center = &shot.rays[0];
        if jet {
            let (dx, dy, dz) = (center.x - from.x, center.y - from.y, center.height - from.height);
            let range = dx.hypot(dy).hypot(dz);
            let ahead = (dx * from.yaw.0.sin() + dy * from.yaw.0.cos()) * from.pitch.0.cos() + dz * from.pitch.0.sin();
            if center.target != 0 || center.officer != 0 || range > 475.0 || ahead < range * 0.85 - 25.0 {
                return None;
            }
            if now > shooter.ready + 500.0 {
                shooter.cannon = 0;
            }
            shooter.cannon += 1;
            if shooter.cannon >= 24 {
                shooter.ready = now + 2400.0;
                shooter.cannon = 0;
            } else {
                shooter.ready = shooter.ready.max(now) + 80.0;
            }
        } else if let Some(rules) = rules {
            shooter.ready = shooter.ready.max(now) + rules.interval;
        }
        shooter.health.fight();

        let mut hits = BTreeMap::new();
        for ray in shot.rays.iter().filter(|ray| ray.target != id) {
            *hits.entry((ray.target, ray.officer)).or_insert(0_u8) += 1;
        }
        let damage = |motion: &Motion, count: u8| {
            let Some(rules) = rules else {
                return (BLAST_DAMAGE * (1.0 - blast_distance(motion, center) / BLAST)).max(0.0);
            };
            let distance = (motion.x - from.x).hypot(motion.y - from.y);
            if distance > rules.range + REACH {
                return 0.0;
            }
            rules.damage(distance, motion.mode == Mode::Car) * f32::from(count)
        };
        let mut harmed = Harmed::default();
        for ((target, number), count) in hits {
            let Some(player) = self.players.get_mut(&target) else {
                continue;
            };
            if number > 0 {
                let damage = player
                    .police
                    .target(number, Mode::Walk, now)
                    .map_or(0.0, |motion| damage(motion, count));
                if damage > 0.0 {
                    harmed.police.push(Hurt {
                        owner: target,
                        number,
                        damage: damage.ceil() as u8,
                    });
                }
                continue;
            }
            if !player.vulnerable(now, rules_of_life) {
                continue;
            }
            let damage = player.motion.as_ref().map_or(0.0, |motion| damage(motion, count));
            if damage > 0.0 {
                player.health.lower(player.health.level(now) - damage, now);
                harmed.players.push(Wound {
                    victim: target,
                    left: player.level(now),
                });
            }
        }
        Some(harmed)
    }

    pub fn witnesses(&self, id: PlayerId) -> Vec<PlayerId> {
        let Some(own) = self.players.get(&id).and_then(|player| player.motion.as_ref()) else {
            return Vec::new();
        };
        let near = |motion: &Motion| (motion.x - own.x).hypot(motion.y - own.y) <= self.limits.sight;
        self.players
            .iter()
            .filter(|&(&other, player)| other != id && player.motion.as_ref().is_some_and(near))
            .map(|(&other, _)| other)
            .collect()
    }

    pub fn people(&self) -> Vec<Person> {
        self.players
            .iter()
            .map(|(&id, player)| Person {
                id,
                name: player.name.clone(),
                bot: player.bot,
                kills: 0,
            })
            .collect()
    }

    pub fn neighbors(&self, id: PlayerId, now: f64) -> Vec<Neighbor> {
        let Some(own) = self.players.get(&id).and_then(|player| player.motion.as_ref()) else {
            return Vec::new();
        };
        let mut near: Vec<_> = self
            .players
            .iter()
            .filter_map(|(&other, player)| Some((other, player.visible().or_else(|| player.body(now))?)))
            .filter(|&(other, _)| other != id)
            .map(|(other, motion)| ((motion.x - own.x).hypot(motion.y - own.y), other, motion))
            .filter(|&(distance, ..)| distance <= self.limits.sight)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(self.limits.neighbors);
        near.into_iter()
            .map(|(_, id, motion)| self.neighbor(id, motion, now))
            .collect()
    }

    fn neighbor(&self, id: PlayerId, motion: &Motion, now: f64) -> Neighbor {
        let player = &self.players[&id];
        Neighbor {
            id,
            health: if player.out { 0 } else { player.level(now) },
            stars: player.stars,
            motion: motion.clone(),
        }
    }

    pub fn dots(&self) -> Vec<Dot> {
        self.shown()
            .map(|(id, motion)| Dot {
                id,
                mode: motion.mode,
                x: motion.x,
                y: motion.y,
            })
            .collect()
    }

    fn shown(&self) -> impl Iterator<Item = (PlayerId, &Motion)> {
        self.players
            .iter()
            .filter_map(|(&id, player)| Some((id, player.visible()?)))
    }

    fn free_id(&self) -> Option<PlayerId> {
        let after = (self.last..PlayerId::MAX).map(|id| id + 1);
        after.chain(1..=self.last).find(|id| !self.players.contains_key(id))
    }
}

/// Сколько метров от разрыва до цели. Самолёт за время связи пролетает десятки метров,
/// поэтому для него считается ближайшее место на коротком отрезке пути.
fn blast_distance(motion: &Motion, center: &Ray) -> f32 {
    let away = [
        center.x - motion.x,
        center.y - motion.y,
        center.height - motion.height - CHEST,
    ];
    let speed = motion.vx.hypot(motion.vy);
    let lag = if motion.mode == Mode::Jet { JET_LAG } else { 0.0 };
    let path = [
        motion.vx,
        motion.vy,
        speed * motion.pitch.0.clamp(-STEEPEST, STEEPEST).tan(),
    ];
    let length = path.iter().map(|part| part * part).sum::<f32>();
    let along = away.iter().zip(path).map(|(gap, part)| gap * part).sum::<f32>();
    let time = if length > 0.0 {
        (along / length).clamp(-lag, lag)
    } else {
        0.0
    };
    away.iter()
        .zip(path)
        .map(|(gap, part)| (gap - part * time).powi(2))
        .sum::<f32>()
        .sqrt()
}

fn in_city(ray: &Ray) -> bool {
    [ray.x, ray.y, ray.height]
        .iter()
        .all(|place| place.abs() <= CITY_RADIUS)
}

fn believable(motion: &Motion) -> bool {
    let Motion {
        at,
        x,
        y,
        height,
        vx,
        vy,
        spin,
        ..
    } = motion;
    at.is_finite()
        && [x, y, height].iter().all(|place| place.abs() <= CITY_RADIUS)
        && [vx, vy, spin].iter().all(|speed| speed.abs() <= TOP_SPEED)
}

fn tidy(name: &str) -> Option<String> {
    let hidden = |letter: char| {
        letter.is_control()
            || matches!(letter, '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    let visible: String = name
        .chars()
        .filter(|&letter| letter.is_whitespace() || !hidden(letter))
        .collect();
    let words = Vec::from_iter(visible.split_whitespace()).join(" ");
    let short: String = words.chars().take(NAME_LENGTH).collect();
    let short = short.trim_end();
    (!short.is_empty()).then(|| short.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{Barrel, Caliber, Mode, Ray, Stance, Weapon};
    use crate::wire::Angle;

    const LIMITS: Limits = Limits {
        players: 4,
        neighbors: 2,
        sight: 100.0,
    };

    fn motion(x: f32, y: f32, at: f64) -> Motion {
        let still = Angle(0.0);
        Motion {
            at,
            mode: Mode::Walk,
            stance: Stance::Stand,
            weapon: Weapon::Empty,
            x,
            y,
            height: 0.0,
            yaw: still,
            pitch: still,
            vx: 0.0,
            vy: 0.0,
            spin: 0.0,
        }
    }

    fn world_at(places: &[f32]) -> World {
        let mut world = World::new(LIMITS);
        for &x in places {
            let id = world.join("").unwrap().id;
            assert!(world.travel(id, motion(x, 0.0, 0.0), 0.0));
        }
        world
    }

    #[test]
    fn rope_reaches_only_near_points_from_living_walkers_but_can_always_be_dropped() {
        // Arrange
        let mut world = world_at(&[0.0]);
        let rope = |held, x| Rope {
            held,
            x,
            y: 0.0,
            height: 20.0,
        };

        // Act
        let (near, far, broken) = (
            world.ropes(1, &rope(true, 50.0), 0.0),
            world.ropes(1, &rope(true, 500.0), 0.0),
            world.ropes(1, &rope(true, f32::NAN), 0.0),
        );
        world.harm(1, 0, 0.0);

        // Assert
        assert_eq!((near, far, broken), (true, false, false));
        assert!(!world.ropes(1, &rope(true, 50.0), 0.0));
        assert!(world.ropes(1, &rope(false, 0.0), 0.0));
    }

    #[test]
    fn jet_blast_falls_off_once_and_cannot_be_spammed() {
        let mut world = world_at(&[0.0, 0.0, 5.0, 12.0]);
        let shell = shot(Weapon::Empty, &[0, 2, 3, 3, 4]);
        assert!(world.shoot(1, &shell, 0.0).is_none());
        world.travel(
            1,
            Motion {
                mode: Mode::Jet,
                ..motion(0.0, -20.0, 0.0)
            },
            0.0,
        );
        let hit = world.shoot(1, &shell, 0.0).unwrap();
        assert_eq!(hit.players.len(), 2);
        assert_eq!(world.level(2, 0.0), 0);
        assert_eq!(world.level(3, 0.0), 43);
        assert_eq!(world.level(4, 0.0), 100);
        assert!(world.shoot(1, &shell, 1.0).is_none());
        let mut battle = World::mortal(LIMITS);
        let id = battle.join("").unwrap().id;
        assert!(!battle.travel(
            id,
            Motion {
                mode: Mode::Jet,
                ..motion(0.0, 0.0, 0.0)
            },
            0.0
        ));
    }

    #[test]
    fn jet_blast_reaches_a_plane_shown_slightly_behind_but_not_a_walker() {
        let mut world = world_at(&[0.0, 30.0, 30.0]);
        let fly = |x: f32, vx: f32| Motion {
            mode: Mode::Jet,
            vx,
            yaw: Angle(std::f32::consts::FRAC_PI_2),
            ..motion(x, 0.0, 0.0)
        };
        world.travel(1, fly(-100.0, 100.0), 0.0);
        world.travel(2, fly(30.0, 140.0), 0.0);
        let hit = world.shoot(1, &shot(Weapon::Empty, &[0, 2, 3]), 0.0).unwrap();
        assert_eq!(Vec::from_iter(hit.players.iter().map(|wound| wound.victim)), [2]);
    }

    #[test]
    fn jet_cannon_cools_after_a_full_burst() {
        let mut world = world_at(&[0.0]);
        let shell = shot(Weapon::Empty, &[0]);
        let mut fire = |now: f64| {
            world.travel(
                1,
                Motion {
                    mode: Mode::Jet,
                    ..motion(0.0, -20.0, now)
                },
                now,
            );
            world.shoot(1, &shell, now).is_some()
        };
        for i in 0..24 {
            assert!(fire(f64::from(i) * 80.0));
        }
        assert!(!fire(1920.0));
        assert!(!fire(4100.0));
        assert!(fire(4240.0));
    }

    fn ids(neighbors: &[Neighbor]) -> Vec<PlayerId> {
        neighbors.iter().map(|neighbor| neighbor.id).collect()
    }

    #[test]
    fn neighbor_is_seen_in_the_stance_it_told() {
        let mut world = world_at(&[0.0, 5.0]);
        let sliding = Motion {
            stance: Stance::Slide,
            ..motion(5.0, 0.0, 1.0)
        };
        assert!(world.travel(2, sliding, 1.0));
        assert_eq!(world.neighbors(1, 1.0)[0].motion.stance, Stance::Slide);
    }

    #[test]
    fn neighbors_are_nearest_first_without_self_and_far() {
        let world = world_at(&[0.0, 90.0, 10.0, 101.0]);
        assert_eq!(ids(&world.neighbors(1, 0.0)), [3, 2]);
        assert_eq!(ids(&world.neighbors(4, 0.0)), [2, 3]);
    }

    #[test]
    fn neighbors_are_cut_to_the_limit() {
        let world = world_at(&[0.0, 30.0, 20.0, 10.0]);
        assert_eq!(ids(&world.neighbors(1, 0.0)), [4, 3]);
    }

    #[test]
    fn player_without_place_is_invisible_and_sees_nobody() {
        let mut world = world_at(&[0.0]);
        let id = world.join("Новый").unwrap().id;
        assert!(world.neighbors(id, 0.0).is_empty() && world.neighbors(1, 0.0).is_empty());
        assert_eq!(world.dots().len(), 1);
        assert_eq!(world.people().len(), 2);
    }

    #[test]
    fn full_world_refuses_until_someone_leaves() {
        let mut world = world_at(&[0.0; 4]);
        assert!(world.join("Пятый").is_none());
        assert!(world.leave(2));
        assert!(!world.leave(2));
        assert_eq!(world.join("Пятый").unwrap().id, 5);
    }

    #[test]
    fn ids_go_round_and_skip_the_busy_ones() {
        let mut world = world_at(&[0.0, 0.0]);
        world.last = PlayerId::MAX;
        assert_eq!(world.join("").unwrap().id, 3);
    }

    #[test]
    fn impossible_motion_is_ignored() {
        let mut world = world_at(&[5.0]);
        for wrong in [
            motion(f32::NAN, 0.0, 1.0),
            motion(1e9, 0.0, 1.0),
            motion(0.0, 0.0, f64::NAN),
        ] {
            assert!(!world.travel(1, wrong, 1.0));
        }
        assert!(!world.travel(77, motion(0.0, 0.0, 1.0), 1.0));
        assert_eq!(world.dots()[0].x, 5.0);
    }

    #[test]
    fn moment_of_motion_stays_near_the_server_clock_and_never_goes_back() {
        let mut world = world_at(&[0.0]);
        let mut moment = |at, now| {
            let taken = world.travel(1, motion(0.0, 0.0, at), now);
            (taken, world.players[&1].motion.as_ref().unwrap().at)
        };
        assert_eq!(moment(9000.0, 5000.0), (true, 5000.0));
        assert_eq!(moment(4500.0, 5050.0), (false, 5000.0));
        assert_eq!(moment(0.0, 8000.0), (true, 7000.0));
    }

    #[test]
    fn names_are_tidied() {
        let mut world = World::new(LIMITS);
        assert_eq!(world.join("  Вася \n  Пупкин\u{202e}\0 ").unwrap().name, "Вася Пупкин");
        assert_eq!(world.join(&"щ".repeat(90)).unwrap().name, "щ".repeat(20));
        assert_eq!(world.join(" \u{202e} ").unwrap().name, "Игрок 3");
    }

    fn shot(weapon: Weapon, targets: &[PlayerId]) -> Shot {
        let ray = |&target| Ray {
            x: 0.0,
            y: 0.0,
            height: 1.0,
            target,
            officer: 0,
        };
        Shot {
            weapon,
            caliber: Caliber::Own,
            barrel: Barrel::Usual,
            quiet: false,
            rays: targets.iter().map(ray).collect(),
        }
    }

    fn left(world: &mut World, shot: &Shot, now: f64) -> Option<Vec<u8>> {
        Some(
            world
                .shoot(1, shot, now)?
                .players
                .iter()
                .map(|wound| wound.left)
                .collect(),
        )
    }

    #[test]
    fn pellets_add_up_and_kill_nearby() {
        let mut world = world_at(&[0.0, 5.0, 15.0]);
        let wounds = world
            .shoot(1, &shot(Weapon::Shotgun, &[2, 2, 2, 3, 3, 0, 1]), 0.0)
            .unwrap()
            .players;
        assert_eq!(wounds, [Wound { victim: 2, left: 58 }, Wound { victim: 3, left: 86 }]);
        assert_eq!(left(&mut world, &shot(Weapon::Shotgun, &[2; 9]), 900.0), Some(vec![0]));
        assert_eq!(world.neighbors(1, 900.0)[0].health, 0);
    }

    fn officer(number: u8, health: u8, x: f32) -> Officer {
        Officer {
            number,
            health,
            motion: motion(x, 0.0, 0.0),
        }
    }

    fn police_shot(number: u8) -> Shot {
        let mut shot = shot(Weapon::Rifle, &[2]);
        shot.rays[0].officer = number;
        shot
    }

    #[test]
    fn shot_at_police_is_told_to_their_owner_and_spares_him() {
        let mut world = world_at(&[0.0, 5.0]);
        world
            .police(2, vec![officer(1, 100, 10.0), officer(2, 0, 10.0)], 0.0)
            .unwrap();
        let hurt = |number| Hurt {
            owner: 2,
            number,
            damage: 18,
        };
        for (at, number, expected) in [
            (0.0, 1, vec![hurt(1)]),
            (100.0, 2, vec![]),
            (200.0, 7, vec![]),
            (9000.0, 1, vec![]),
        ] {
            let harmed = world.shoot(1, &police_shot(number), at).unwrap();
            assert_eq!((harmed.police, harmed.players), (expected, vec![]));
        }
    }

    #[test]
    fn impossible_police_is_ignored() {
        let mut world = world_at(&[0.0]);
        assert_eq!(world.police(1, vec![officer(1, 100, f32::NAN)], 0.0), None);
        assert_eq!(world.police(1, vec![officer(1, 100, 0.0); 17], 0.0), None);
        assert_eq!(world.police(9, vec![], 0.0), None);
        world.police(1, vec![officer(3, 100, 0.0)], 0.0).unwrap();
        let ray = &shot(Weapon::Pistol, &[0]).rays[0];
        assert!(world.fires(1, 3, ray) && !world.fires(1, 4, ray) && !world.fires(9, 3, ray));
    }

    #[test]
    fn only_cars_side_by_side_ram_each_other() {
        // Arrange
        let mut world = world_at(&[0.0, 10.0, 90.0, 5.0]);
        let car = |x| Motion {
            mode: Mode::Car,
            ..motion(x, 0.0, 0.0)
        };
        for (id, x) in [(1, 0.0), (2, 10.0), (3, 90.0)] {
            assert!(world.travel(id, car(x), 0.0));
        }
        let patrol = Officer {
            motion: car(5.0),
            ..officer(21, 100, 0.0)
        };
        world.police(2, vec![patrol, officer(1, 100, 5.0)], 0.0).unwrap();
        let ram = |target, officer, x| Ram {
            car: 0,
            target,
            officer,
            x,
            y: 0.0,
            spin: 0.0,
        };

        // Act
        let possible = |ram| world.rams(1, &ram, 0.0);

        // Assert
        assert!(possible(ram(2, 0, 8.0)) && possible(ram(2, 21, 8.0)));
        for wrong in [
            ram(1, 0, 8.0),
            ram(3, 0, 8.0),
            ram(4, 0, 8.0),
            ram(9, 0, 8.0),
            ram(2, 1, 8.0),
            ram(2, 22, 8.0),
            ram(2, 0, 90.0),
            ram(2, 0, f32::NAN),
        ] {
            assert!(!possible(wrong));
        }
        assert!(!world.rams(1, &ram(2, 0, 8.0), 5000.0));
    }

    #[test]
    fn dead_neither_shoots_nor_suffers() {
        let mut world = world_at(&[0.0, 5.0]);
        world.harm(2, 0, 0.0);
        assert_eq!(left(&mut world, &shot(Weapon::Pistol, &[2]), 0.0), Some(vec![]));
        assert_eq!(world.shoot(2, &shot(Weapon::Pistol, &[1]), 0.0), None);
    }

    #[test]
    fn silent_far_and_sailing_are_not_wounded() {
        let mut world = world_at(&[0.0, 5.0, 70.0]);
        assert_eq!(left(&mut world, &shot(Weapon::Shotgun, &[3]), 0.0), Some(vec![]));
        assert_eq!(left(&mut world, &shot(Weapon::Pistol, &[2]), 2000.0), Some(vec![]));
        let boat = Motion {
            mode: Mode::Boat,
            ..motion(5.0, 0.0, 3000.0)
        };
        assert!(world.travel(2, boat, 3000.0));
        assert_eq!(left(&mut world, &shot(Weapon::Pistol, &[2]), 3000.0), Some(vec![]));
    }

    #[test]
    fn impossible_shots_are_ignored() {
        let mut world = world_at(&[0.0, 5.0]);
        for wrong in [
            shot(Weapon::Empty, &[2]),
            shot(Weapon::Rifle, &[]),
            shot(Weapon::Rifle, &[2, 2]),
            shot(Weapon::Shotgun, &[2; 10]),
        ] {
            assert_eq!(left(&mut world, &wrong, 0.0), None);
        }
    }

    #[test]
    fn nobody_shoots_faster_than_the_weapon() {
        let mut world = world_at(&[0.0, 5.0]);
        let accepted = (0..1000)
            .filter(|&at| world.shoot(1, &shot(Weapon::Rifle, &[0]), f64::from(at)).is_some())
            .count();
        assert!((12..=17).contains(&accepted), "{accepted}");
    }

    #[test]
    fn passenger_and_retired_see_but_are_not_seen_and_not_wounded() {
        // Arrange
        let mut world = World::mortal(LIMITS);
        for x in [0.0, 5.0, 10.0, 15.0] {
            let id = world.join("").unwrap().id;
            world.travel(id, motion(x, 0.0, 0.0), 0.0);
        }
        let plane = Motion {
            mode: Mode::Plane,
            ..motion(5.0, 0.0, 0.0)
        };

        // Act
        world.travel(2, plane, 0.0);
        world.retire(3, 0.0);

        // Assert
        assert_eq!(world.neighbors(1, 0.0)[0].health, 0);
        assert_eq!(ids(&world.neighbors(1, 0.0)), [3, 4]);
        assert_eq!(ids(&world.neighbors(1, 11_000.0)), [4]);
        assert_eq!(ids(&world.neighbors(2, 11_000.0)), [1, 4]);
        assert_eq!(world.dots().len(), 2);
        assert_eq!(world.witnesses(1), [2, 3, 4]);
        assert_eq!(
            left(&mut world, &shot(Weapon::Shotgun, &[2, 3, 4]), 0.0),
            Some(vec![93])
        );
        assert_eq!(world.shoot(2, &shot(Weapon::Pistol, &[1]), 0.0), None);
        assert_eq!(world.shoot(3, &shot(Weapon::Pistol, &[1]), 0.0), None);
    }

    #[test]
    fn glider_is_wounded_but_does_not_shoot() {
        // Arrange
        let mut world = world_at(&[0.0, 5.0]);
        let glide = Motion {
            mode: Mode::Glide,
            ..motion(5.0, 0.0, 0.0)
        };

        // Act
        world.travel(2, glide, 0.0);

        // Assert
        assert_eq!(left(&mut world, &shot(Weapon::Pistol, &[2]), 0.0), Some(vec![78]));
        assert_eq!(world.shoot(2, &shot(Weapon::Pistol, &[1]), 0.0), None);
    }
}
