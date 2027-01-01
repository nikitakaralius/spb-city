mod bot;
mod brain;
mod cover;
mod crates;
mod driver;
mod field;
mod flow;
mod goals;
mod ground;
mod gun;
mod landing;
mod marksmanship;
mod paths;
pub mod point;
mod rides;
mod scene;
mod senses;
mod streets;
#[cfg(test)]
mod tests;
mod walk;
mod wheel;

use std::f32::consts::PI;

use crate::arenas::Arena;
use crate::battle::bots::bot::Bot;
use crate::battle::bots::brain::{Brain, can_hear};
use crate::battle::bots::crates::Crates;
use crate::battle::bots::field::Field;
use crate::battle::bots::flow::Flow;
use crate::battle::bots::ground::Ground;
use crate::battle::bots::landing::{Search, fall, glide, jump_moment};
use crate::battle::bots::marksmanship::{aim_rays, chest_of, hit_chance};
use crate::battle::bots::paths::Paths;
use crate::battle::bots::point::Point;
use crate::battle::bots::scene::{Other, Scene};
use crate::battle::bots::senses::{Fighter, can_hit, is_in_sight};
use crate::battle::bots::streets::Streets;
use crate::battle::bots::walk::Walk;
use crate::battle::bots::wheel::Leg;
use crate::battle::plane::passenger;
use crate::protocol::{
    Barrel, Caliber, Circle, Flight, Lift, Mode, Motion, Pack, Park, Parked, PlayerId, Rammed, Shot, Stance, Stock,
    Weapon, Zone,
};
use crate::random::Dice;

const THINK_EVERY: (f32, f32) = (170.0, 290.0);
/// За один шаг боя решает не больше трёх ботов, а двигается каждый третий: так работа размазана ровно.
const THINKERS: usize = 3;
const TURNS: usize = 3;
/// Сколько клеток за шаг просматривает поиск дороги и волна к новому кругу.
const NODES: usize = 700;
const WAVE: usize = 1200;
const LONGEST_STEP: f32 = 0.3;
const AIMED: f32 = 0.14;
const FRESH: f64 = 700.0;
const FACING: f64 = 900.0;
const NOISE_LASTS: f64 = 4000.0;
const QUIET_REACH: f32 = 25.0;
/// Кто дольше не отзывался, того боты не видят, а место остальных угадывают не дальше чем на столько секунд.
const SILENT: f64 = 1500.0;
const GUESS: f32 = 0.35;
/// С какой высоты над крышами ещё считать землёй мост.
const LOWEST: f32 = 1.1;

/// Что бот делает в бою. По тем же правилам, что и люди.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Travel(PlayerId, Motion),
    Shoot(PlayerId, Shot),
    Lift(PlayerId, Lift),
    Board(PlayerId, u8),
    Park(PlayerId, Park),
}

/// Бой, каким его видят боты.
pub struct View<'a> {
    pub now: f64,
    /// Когда летит самолёт и где он.
    pub flight: Flight,
    pub zone: Zone,
    pub circle: Circle,
    pub cars: &'a [Parked],
    pub people: Vec<(PlayerId, &'a Motion)>,
}

/// Место боя: от начала до конца не меняется.
struct Place {
    ground: Ground,
    streets: Streets,
}

/// Все боты одного боя.
pub struct Bots {
    place: Place,
    paths: Paths,
    flow: Flow,
    crates: Crates,
    dice: Dice,
    herd: Vec<Bot>,
    /// Откуда стреляли и до какого времени это помнят.
    noises: Vec<(Point, f64)>,
    turn: usize,
    last: f64,
}

impl View<'_> {
    fn scene(&self, herd: &[Bot], noises: &[(Point, f64)]) -> Scene<'_> {
        let bots = herd.iter().filter(|bot| bot.mode != Mode::Plane).map(|bot| {
            let (vx, vy) = bot.velocity();
            Fighter {
                id: bot.id,
                human: false,
                mode: bot.mode,
                stance: bot.stance,
                place: bot.place,
                height: bot.height,
                vx,
                vy,
            }
        });
        let is_here = |(_, motion): &&(PlayerId, &Motion)| {
            self.now - motion.at <= SILENT && (motion.mode.is_in_air() || matches!(motion.mode, Mode::Walk | Mode::Car))
        };
        let people = self.people.iter().filter(is_here).map(|&(id, motion)| {
            let ahead = (((self.now - motion.at) / 1000.0) as f32).clamp(0.0, GUESS);
            Fighter {
                id,
                human: true,
                mode: motion.mode,
                stance: motion.stance,
                place: Point::new(motion.x + motion.vx * ahead, motion.y + motion.vy * ahead),
                height: motion.height,
                vx: motion.vx,
                vy: motion.vy,
            }
        });
        Scene {
            now: self.now,
            fighters: bots.chain(people).collect(),
            others: herd.iter().map(Other::from).collect(),
            noises: noises.iter().map(|&(place, _)| place).collect(),
            zone: self.zone.clone(),
            circle: self.circle.clone(),
            cars: self.cars,
        }
    }
}

impl Bots {
    pub fn new(arena: &Arena, stocks: &[Stock], ids: impl Iterator<Item = PlayerId>, now: f64, seed: u64) -> Self {
        Self::on(Field::read(arena.field), stocks, ids, now, seed)
    }

    fn on(field: Field, stocks: &[Stock], ids: impl Iterator<Item = PlayerId>, now: f64, seed: u64) -> Self {
        let mut dice = Dice::new(seed);
        let ground = Ground::new(field);
        Self {
            paths: Paths::new(&ground),
            flow: Flow::new(&ground),
            crates: Crates::new(&ground.field, stocks),
            herd: ids.map(|id| Bot::new(id, &mut dice)).collect(),
            place: Place {
                streets: Streets::new(&ground.field.streets),
                ground,
            },
            dice,
            noises: Vec::new(),
            turn: 0,
            last: now,
        }
    }

    fn find(&mut self, id: PlayerId) -> Option<&mut Bot> {
        self.herd.iter_mut().find(|bot| bot.id == id)
    }

    /// Бот ранен. Погибший больше ничего не делает.
    pub fn wound(&mut self, id: PlayerId, left: u8) {
        if let Some(bot) = self.find(id) {
            bot.health = left;
        }
    }

    pub fn drop(&mut self, id: PlayerId) {
        self.paths.forget(id);
        self.herd.retain(|bot| bot.id != id);
    }

    /// В машину бота въехали.
    pub fn shove(&mut self, ram: &Rammed) {
        if let Some(ride) = self.find(ram.target).and_then(|bot| bot.ride.as_mut()) {
            ride.vx += ram.x;
            ride.vy += ram.y;
            ride.spin += ram.spin;
        }
    }

    /// Кто-то взял вещи из ящика. Возвращает, что теперь несёт бот, если это был он.
    pub fn lifted(&mut self, by: PlayerId, number: u16, got: &Pack, left: Weapon, now: f64) -> Option<Pack> {
        self.crates.take(number, got, left);
        let rest = f64::from(self.dice.between(200.0, 900.0));
        let bot = self.herd.iter_mut().find(|bot| bot.id == by)?;
        bot.collect(got, now);
        bot.asked = None;
        if let Some(number) = bot.wanted_crate() {
            self.paths.forget(by);
            bot.avoided.push(number);
            (bot.goal, bot.waits, bot.stuck) = (None, now + rest, 0.0);
            bot.path.clear();
        }
        Some(bot.pack())
    }

    /// Прозвучал выстрел. С глушителем его слышат только те, кто рядом, и тот, в кого попали.
    pub fn hear(&mut self, view: &View, shooter: PlayerId, noise: Point, shot: &Shot) {
        if !shot.quiet {
            self.noises.push((noise, view.now + NOISE_LASTS));
        }
        let scene = view.scene(&self.herd, &self.noises);
        let mut brain = Brain {
            ground: &self.place.ground,
            streets: &self.place.streets,
            flow: &self.flow,
            crates: &self.crates,
            scene: &scene,
            paths: &mut self.paths,
            dice: &mut self.dice,
            acts: &mut Vec::new(),
        };
        for bot in &mut self.herd {
            let is_hit = shot.rays.iter().any(|ray| ray.target == bot.id);
            let reaches = is_hit || !shot.quiet || bot.place.away(noise) < QUIET_REACH;
            if reaches && can_hear(bot, shooter, is_hit) {
                brain.hear(bot, noise, is_hit);
            }
        }
    }

    /// Один шаг боя. Возвращает всё, что боты за него сделали.
    pub fn step(&mut self, view: &View) -> Vec<Act> {
        let now = view.now;
        let dt = ((now - self.last) / 1000.0) as f32;
        self.last = now;
        self.turn += 1;
        self.noises.retain(|&(_, until)| until > now);

        let mut acts = Vec::new();
        let scene = view.scene(&self.herd, &self.noises);
        let taken = Vec::from_iter(self.herd.iter().filter_map(|bot| bot.spot));
        let mut body = Bodies {
            place: &self.place,
            crates: &self.crates,
            view,
            scene: &scene,
            taken,
            dt,
        };
        let mut brain = Brain {
            ground: &self.place.ground,
            streets: &self.place.streets,
            flow: &self.flow,
            crates: &self.crates,
            scene: &scene,
            paths: &mut self.paths,
            dice: &mut self.dice,
            acts: &mut acts,
        };
        let mut thinkers = 0;
        for (index, bot) in self.herd.iter_mut().enumerate() {
            bot.owed = (bot.owed + dt).min(LONGEST_STEP);
            brain.settle(bot);
            if matches!(bot.mode, Mode::Walk | Mode::Car) && now >= bot.thinks && thinkers < THINKERS {
                thinkers += 1;
                bot.thinks = now + f64::from(brain.dice.between(THINK_EVERY.0, THINK_EVERY.1));
                brain.think(bot);
            }
            if (self.turn + index).is_multiple_of(TURNS) {
                body.dt = std::mem::take(&mut bot.owed);
                body.stride(bot, &mut brain);
                brain.acts.push(Act::Travel(bot.id, bot.motion(now)));
            }
            if let Some(shot) = body.shoot(bot, brain.dice) {
                brain.acts.push(Act::Shoot(bot.id, shot));
            }
        }
        self.flow.aim(&self.place.ground, &view.zone.to);
        self.flow.step(&self.place.ground, WAVE);
        self.paths.step(&self.place.ground, NODES);
        acts
    }
}

/// Тела ботов: полёт, ходьба, езда и стрельба за один шаг.
struct Bodies<'a> {
    place: &'a Place,
    crates: &'a Crates,
    view: &'a View<'a>,
    scene: &'a Scene<'a>,
    /// Где собрались приземлиться остальные.
    taken: Vec<Point>,
    dt: f32,
}

impl Bodies<'_> {
    fn stride(&mut self, bot: &mut Bot, brain: &mut Brain) {
        match bot.mode {
            Mode::Plane => self.fly_plane(bot, brain.dice),
            Mode::Fall | Mode::Glide => self.descend(bot, brain.dice),
            Mode::Car => {
                let leg = brain.drive(bot, self.dt);
                if leg != Leg::Driving {
                    brain.alight(bot, leg);
                }
            }
            _ => self.walk(bot),
        }
    }

    fn landing(&mut self, circle: &Circle, flight: Option<&Flight>, dice: &mut Dice) -> Option<Point> {
        let search = Search {
            ground: &self.place.ground,
            circle,
            taken: &self.taken,
            flight,
        };
        let crates = self.crates.full().filter(|one| one.has_gun()).map(|one| one.place);
        let spot = search
            .by_crate(crates.collect(), dice)
            .or_else(|| search.anywhere(dice))?;
        self.taken.push(spot);
        Some(spot)
    }

    fn fly_plane(&mut self, bot: &mut Bot, dice: &mut Dice) {
        let (now, flight) = (self.view.now, &self.view.flight);
        let seat = passenger(flight, now, now);
        (bot.place, bot.height, bot.yaw) = ((&seat).into(), seat.height, seat.yaw.0);
        if bot.spot.is_none() {
            let circle = &self.view.zone.from;
            bot.spot = self
                .landing(circle, Some(flight), dice)
                .or_else(|| self.landing(circle, None, dice));
        }
        if let Some(spot) = bot.spot {
            let jumps = *bot.jumps.get_or_insert_with(|| jump_moment(flight, spot, dice));
            if now >= jumps || now >= flight.until {
                bot.mode = Mode::Fall;
            }
        } else if now >= flight.until {
            bot.mode = Mode::Fall;
        }
    }

    fn descend(&mut self, bot: &mut Bot, dice: &mut Dice) {
        let floor = self.place.ground.floor(bot.place, LOWEST).unwrap_or(0.0);
        let spot = bot.spot.unwrap_or_else(|| {
            let around = Circle {
                x: bot.place.x,
                y: bot.place.y,
                radius: (bot.height - floor).max(40.0),
            };
            self.landing(&around, None, dice).unwrap_or(bot.place)
        });
        bot.spot = Some(spot);
        if bot.mode == Mode::Fall {
            if fall(bot, spot, floor, self.dt) {
                bot.mode = Mode::Glide;
            }
        } else if glide(bot, spot, floor, self.dt) {
            (bot.mode, bot.drop, bot.spot, bot.look) = (Mode::Walk, None, None, bot.yaw);
        }
    }

    fn walk(&self, bot: &mut Bot) {
        let walk = Walk {
            ground: &self.place.ground,
            scene: self.scene,
        };
        let way = match bot.footing {
            Some(footing) => {
                let way = walk.step_to(bot, footing, bot.pace, self.dt);
                if way.is_none() {
                    bot.footing = None;
                }
                way
            }
            None => walk.follow(bot, bot.pace, self.dt),
        };
        walk.keep_apart(bot, self.dt);
        bot.off = self.face(bot, way);
        bot.moving = way.map_or(0.0, |_| bot.pace);
    }

    /// Куда смотреть: на цель, на шум, по ходу или по сторонам. Возвращает, на сколько радиан смотрит мимо цели.
    fn face(&self, bot: &mut Bot, way: Option<f32>) -> f32 {
        let now = self.view.now;
        let target = bot.target.and_then(|id| self.scene.find(id));
        if let Some(target) = target.filter(|_| bot.gun.is_some() && now - bot.seen < FACING) {
            let chest = chest_of(target.height, target.mode, target.stance);
            let rise = chest - chest_of(bot.height, bot.mode, bot.stance);
            bot.pitch = rise.atan2(bot.place.away(target.place));
            return bot.turn_to(bot.place.heading_to(target.place), self.dt);
        }
        bot.pitch *= 0.8;
        let is_running = bot.pace > 5.0 && way.is_some();
        match (bot.alert.filter(|&(_, until)| now < until && !is_running), way) {
            (Some((noise, _)), _) => bot.turn_to(bot.place.heading_to(noise), self.dt),
            (None, Some(way)) => bot.turn_to(way, self.dt),
            (None, None) => bot.turn(bot.look, 1.5 * self.dt),
        };
        PI
    }

    fn shoot(&self, bot: &mut Bot, dice: &mut Dice) -> Option<Shot> {
        let now = self.view.now;
        let target = self.scene.find(bot.target?)?;
        let is_aiming = bot.mode == Mode::Walk
            && bot.stance == Stance::Stand
            && now >= bot.ready
            && now - bot.seen <= FRESH
            && bot.off <= AIMED;
        let ground = &self.place.ground;
        if !is_aiming || !bot.gun.as_ref()?.is_ready(now) || !is_in_sight(ground, bot, target) {
            return None;
        }
        if bot.gun.as_ref()?.starts_burst() && !can_hit(ground, bot, target) {
            bot.gun.as_mut()?.wait(now + f64::from(dice.between(250.0, 500.0)));
            return None;
        }
        bot.gun.as_mut()?.pull(now, dice);
        let gun = bot.gun.as_ref()?;
        let hit = hit_chance(bot, gun, target, now - bot.ready);
        Some(Shot {
            weapon: gun.weapon,
            caliber: Caliber::Own,
            barrel: Barrel::Usual,
            quiet: false,
            rays: aim_rays(bot, gun, target, hit, dice),
        })
    }
}
