mod bags;
mod bots;
mod garage;
mod names;
mod plane;
mod ring;
mod scooters;
mod stock;
#[cfg(test)]
mod tests;
mod tour;

pub use crate::battle::tour::Tour;
use std::collections::BTreeMap;

use crate::arenas::Arena;
use crate::battle::bags::Bags;
use crate::battle::bots::{Act, Bots, View};
use crate::battle::garage::Garage;
use crate::battle::names::NAMES;
use crate::battle::plane::{Route, passenger};
use crate::battle::ring::{Ring, circle_at};
use crate::battle::scooters::Scooters;
use crate::protocol::{
    Bags as BagList, Board, Cars, Circle, City, ClientMessage, Crates as CrateList, Daytime, Died, Fired, Heal, Healed,
    Left, Lift, Lifted, Mode, Motion, Mount, Pack, Park, Parked, Person, Phase, Placed, PlayerId, Rammed, Roped, Round,
    Scene, Scooter, Scooters as ScooterList, ServerMessage, Shot, Struck, Weapon, Weather, Welcome, Zone,
};
use crate::random::Dice;
use crate::scenario::{Letter, Mail, Scenario, To};
use crate::world::{Limits, World};

/// В бою видно всех.
const ACROSS: f32 = 5000.0;
const GATHERING: f64 = 300_000.0;
const NEWCOMER: f64 = 30_000.0;
const LONGEST_GATHERING: f64 = 420_000.0;
const HURRY: f64 = 3000.0;
const FAREWELL: f64 = 30_000.0;
/// Сколько ждать того, у кого оборвалась связь.
const RETURN: f64 = 30_000.0;
const CAMP: f32 = 25.0;
/// Сколько после прилёта круг щадит тех, кто ещё в самолёте или впервые в воздухе.
const PLANE_MERCY: f64 = 15_000.0;
const GLIDE_MERCY: f64 = 120_000.0;
const BITE: f64 = 1000.0;
const PAST: f64 = 1000.0;
const HEALING: u8 = 50;
const HEALING_REST: f64 = 2500.0;

const DAYTIMES: [Daytime; 5] = [
    Daytime::Day,
    Daytime::Dusk,
    Daytime::Autumn,
    Daytime::White,
    Daytime::Dawn,
];
/// Чем чаще погода в списке, тем чаще она бывает.
const WEATHERS: [Weather; 7] = [
    Weather::Clear,
    Weather::Clear,
    Weather::Clear,
    Weather::Cloud,
    Weather::Cloud,
    Weather::Cloud,
    Weather::Rain,
];

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// Во сколько раз быстрее идут сбор и стадии круга.
    pub pace: f64,
    /// Во сколько раз быстрее летит самолёт.
    pub haste: f64,
    pub fighters: usize,
    /// Без этого боты стоят на месте: так проверяют правила боя.
    pub bots_think: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            pace: 1.0,
            haste: 1.0,
            fighters: 20,
            bots_think: true,
        }
    }
}

struct Fighter {
    bot: bool,
    ready: bool,
    out: bool,
    /// Уже стоял на земле после прыжка с самолёта.
    landed: bool,
    /// Какое место занял и кто убил: известно, когда бой для него кончился.
    place: u8,
    killer: PlayerId,
    kills: u8,
    weapon: Weapon,
    pack: Pack,
    /// Сколько аптечек мог найти: столько раз сервер и разрешит лечиться.
    supplies: u16,
    healed: u16,
    rested: f64,
}

impl Fighter {
    fn new(bot: bool) -> Self {
        Self {
            bot,
            ready: false,
            out: false,
            landed: false,
            place: 0,
            killer: 0,
            kills: 0,
            weapon: Weapon::Empty,
            pack: Pack::default(),
            supplies: 0,
            healed: 0,
            rested: 0.0,
        }
    }
}

/// Один бой от сбора до победы.
pub struct Battle {
    settings: Settings,
    tick: u16,
    dice: Dice,
    arena: &'static Arena,
    camp: Circle,
    scene: Scene,
    route: Route,
    ring: Ring,
    world: World,
    garage: Garage,
    scooters: Scooters,
    bags: Bags,
    fighters: BTreeMap<PlayerId, Fighter>,
    phase: Phase,
    /// Дольше этого сбор не продлевают.
    latest: f64,
    /// Когда кончится сбор, если не поторопят.
    deadline: f64,
    /// Когда вылет, если все готовы.
    hurry: Option<f64>,
    /// Начало перестрелки: известно с самого вылета.
    opened: f64,
    finished: f64,
    bite: f64,
    bots: Option<Bots>,
    /// Сколько бойцов вылетело. Ушедшие потом не вычитаются.
    total: usize,
    told: Option<Round>,
    mail: Mail,
}

impl Battle {
    pub fn new(seed: u64, arena: &'static Arena, now: f64, settings: Settings, limits: Limits, tick: u16) -> Self {
        let settings = Settings {
            fighters: settings.fighters.clamp(2, 100),
            ..settings
        };
        let mut dice = Dice::new(seed);
        let (x, y) = dice.pick(arena.spots);
        Self {
            tick,
            arena,
            camp: Circle { x, y, radius: CAMP },
            scene: Scene {
                daytime: dice.pick(&DAYTIMES),
                weather: dice.pick(&WEATHERS),
                flooded: false,
                raised: false,
            },
            route: Route::new(arena, settings.haste, &mut dice),
            ring: Ring::new(arena, settings.pace, &mut dice),
            world: World::mortal(Limits {
                players: settings.fighters,
                sight: ACROSS,
                ..limits
            }),
            garage: Garage::new(arena.cars),
            scooters: Scooters::new(arena.scooters, &mut dice),
            bags: Bags::new(stock::fill(arena, &mut dice)),
            fighters: BTreeMap::new(),
            phase: Phase::Gathering,
            latest: now + LONGEST_GATHERING / settings.pace,
            deadline: now + GATHERING / settings.pace,
            hurry: None,
            opened: 0.0,
            finished: 0.0,
            bite: 0.0,
            bots: None,
            total: 0,
            told: None,
            mail: Mail::default(),
            dice,
            settings,
        }
    }

    fn takeoff(&self) -> f64 {
        self.hurry.map_or(self.deadline, |hurry| hurry.min(self.deadline))
    }

    fn is_on(&self) -> bool {
        matches!(self.phase, Phase::Flight | Phase::Fight)
    }

    fn is_alive(&self, id: PlayerId) -> bool {
        self.fighters.get(&id).is_some_and(|fighter| !fighter.out)
    }

    fn alive(&self) -> Vec<PlayerId> {
        let alive = self.fighters.iter().filter(|(_, fighter)| !fighter.out);
        alive.map(|(&id, _)| id).collect()
    }

    fn waiting(&self) -> usize {
        self.fighters
            .values()
            .filter(|fighter| !fighter.bot && !fighter.ready)
            .count()
    }

    fn round(&self, now: f64) -> Round {
        let gathering = self.phase == Phase::Gathering;
        let since = if gathering {
            self.takeoff()
        } else {
            self.opened - self.route.lasts()
        };
        let flight = self.route.flight(since);
        let zone = match self.phase {
            Phase::Gathering | Phase::Flight => self.ring.calm(flight.until),
            Phase::Fight => self.ring.zone(self.opened, now),
            Phase::Over => self.ring.zone(self.opened, self.finished - FAREWELL),
        };
        Round {
            phase: self.phase,
            until: match self.phase {
                Phase::Gathering => self.takeoff(),
                Phase::Flight => self.opened,
                Phase::Fight => self.ring.closes(self.opened),
                Phase::Over => self.finished,
            },
            place: self.arena.name.into(),
            camp: self.camp.clone(),
            flight,
            zone,
            fighters: if gathering { self.fighters.len() } else { self.total } as u8,
            left: self.alive().len() as u8,
            waiting: if gathering { self.waiting() as u8 } else { 0 },
        }
    }

    fn tell_round(&mut self, now: f64) {
        let round = self.round(now);
        if self.told.as_ref() != Some(&round) {
            self.mail.send(To::All, ServerMessage::Round(round.clone()));
            self.told = Some(round);
        }
    }

    /// Все готовы: ждать больше некого. Кто-то передумал или вошёл: снова ждём до срока.
    fn hurry_up(&mut self, now: f64) {
        self.hurry = (self.waiting() == 0).then(|| self.hurry.unwrap_or(now + HURRY / self.settings.pace));
    }

    fn launch(&mut self, at: f64) {
        self.call_bots();
        let flight = self.route.flight(at);
        for &id in self.fighters.keys() {
            self.world.put(id, passenger(&flight, at, at - PAST));
        }
        self.total = self.fighters.len();
        self.opened = flight.until;
        self.phase = Phase::Flight;
        if self.settings.bots_think {
            let ids = self
                .fighters
                .iter()
                .filter(|(_, fighter)| fighter.bot)
                .map(|(&id, _)| id);
            let seed = self.dice.seed();
            self.bots = Some(Bots::new(self.arena, &self.bags.crates(), ids, at, seed));
        }
    }

    fn call_bots(&mut self) {
        let mut names = NAMES.to_vec();
        self.dice.shuffle(&mut names);
        for name in names.iter().cycle() {
            if self.fighters.len() >= self.settings.fighters {
                return;
            }
            let Some(person) = self.world.join_bot(name) else {
                return;
            };
            self.fighters.insert(person.id, Fighter::new(true));
            self.mail.send(To::All, ServerMessage::Joined(person));
        }
    }

    /// Круг, каким его видят боты: до перестрелки он ещё не сжимается.
    fn view(&self, now: f64) -> View<'_> {
        let flight = self.route.flight(self.opened - self.route.lasts());
        let zone = if self.phase == Phase::Fight {
            self.ring.zone(self.opened, now)
        } else {
            let zone = self.ring.calm(flight.until);
            Zone {
                to: zone.from.clone(),
                ..zone
            }
        };
        let people = self.fighters.iter().filter(|(_, fighter)| !fighter.bot && !fighter.out);
        View {
            now,
            flight,
            circle: circle_at(&zone, now),
            zone,
            cars: self.garage.cars(),
            people: people
                .filter_map(|(&id, _)| Some((id, self.world.motion(id)?)))
                .collect(),
        }
    }

    fn move_bots(&mut self, now: f64) {
        let Some(mut bots) = self.bots.take() else { return };
        let acts = bots.step(&self.view(now));
        self.bots = Some(bots);
        for act in acts {
            self.act(act, now);
        }
    }

    /// Боты живут по тем же правилам, что и люди.
    fn act(&mut self, act: Act, now: f64) {
        match act {
            Act::Travel(id, motion) => self.travel(id, motion, now),
            Act::Shoot(id, shot) => self.shoot(id, shot, now),
            Act::Lift(id, lift) => self.lift(id, &lift, now),
            Act::Board(id, number) => self.board(id, number, now),
            Act::Park(id, place) => self.park(id, &place),
        }
    }

    /// Боты слышат выстрел и смотрят, кто стрелял.
    fn alarm_bots(&mut self, id: PlayerId, shot: &Shot, now: f64) {
        let Some(mut bots) = self.bots.take() else { return };
        if let Some(motion) = self.world.motion(id) {
            bots.hear(&self.view(now), id, motion.into(), shot);
        }
        self.bots = Some(bots);
    }

    fn mode(&self, id: PlayerId) -> Mode {
        self.world.motion(id).map_or(Mode::Plane, |motion| motion.mode)
    }

    fn is_aboard(&self, id: PlayerId) -> bool {
        self.mode(id) == Mode::Plane
    }

    fn travel(&mut self, id: PlayerId, motion: Motion, now: f64) {
        if self.is_on() && self.is_alive(id) && !self.can_turn(id, motion.mode) {
            return;
        }
        let (mode, weapon) = (motion.mode, motion.weapon);
        if !self.world.travel(id, motion, now) {
            return;
        }
        if self.is_on()
            && matches!(mode, Mode::Walk | Mode::Car)
            && let Some(fighter) = self.fighters.get_mut(&id)
        {
            fighter.landed = true;
        }
        if mode == Mode::Car
            && let Some(motion) = self.world.motion(id)
        {
            self.garage.drive(id, motion);
        }
        if mode == Mode::Walk
            && let Some(motion) = self.world.motion(id)
        {
            self.scooters.ride(id, motion);
        }
        if self.is_on()
            && weapon != Weapon::Empty
            && let Some(fighter) = self.fighters.get_mut(&id).filter(|fighter| !fighter.out)
        {
            fighter.weapon = weapon;
        }
    }

    /// Из самолёта выходят только в воздух и назад не возвращаются.
    /// Раскрыть параплан можно и пешком: так спускаются с крыш.
    /// Поэтому запоздалая весть со сбора не ставит бойца обратно на улицу.
    fn can_turn(&self, id: PlayerId, mode: Mode) -> bool {
        let known = self.mode(id);
        match mode {
            Mode::Plane => known == Mode::Plane,
            Mode::Glide | Mode::Fall => known != Mode::Car,
            Mode::Walk | Mode::Car => known != Mode::Plane || self.phase == Phase::Fight,
            _ => false,
        }
    }

    fn shoot(&mut self, id: PlayerId, shot: Shot, now: f64) {
        if !self.is_on() {
            return;
        }
        let Some(harmed) = self.world.shoot(id, &shot, now) else {
            return;
        };
        self.alarm_bots(id, &shot, now);
        let Shot {
            weapon,
            caliber,
            quiet,
            rays,
            ..
        } = shot;
        if let Some(fighter) = self.fighters.get_mut(&id) {
            fighter.weapon = weapon;
        }
        self.mail.send(
            To::Near(id),
            ServerMessage::Fired(Fired {
                id,
                weapon,
                caliber,
                quiet,
                rays,
            }),
        );
        for wound in harmed.players {
            self.strike(wound.victim, id, wound.left);
            if wound.left == 0 {
                self.fall(wound.victim, id, weapon, now);
            }
        }
    }

    fn strike(&mut self, victim: PlayerId, by: PlayerId, left: u8) {
        if let Some(bots) = &mut self.bots {
            bots.wound(victim, left);
        }
        self.mail
            .send(To::One(victim), ServerMessage::Struck(Struck { by, left }));
    }

    /// Упал или разбился: урон посчитал браузер.
    fn harm(&mut self, id: PlayerId, left: u8, now: f64) {
        if !self.is_on() || !self.is_alive(id) || self.is_aboard(id) {
            return;
        }
        self.world.harm(id, left, now);
        if self.world.level(id, now) == 0 {
            self.fall(id, 0, Weapon::Empty, now);
        }
    }

    /// Круг кусает всех, кто снаружи, начиная с самых слабых: если погибнут все сразу, победит самый крепкий.
    fn bite(&mut self, now: f64) {
        let zone = self.ring.zone(self.opened, now);
        let circle = circle_at(&zone, now);
        let mut outside = Vec::from_iter(self.alive().into_iter().filter(|&id| {
            let away = |motion: &Motion| (motion.x - circle.x).hypot(motion.y - circle.y) > circle.radius;
            !self.is_spared(id, now) && self.world.motion(id).is_none_or(away)
        }));
        outside.sort_by_key(|&id| (self.world.level(id, now), !self.fighters[&id].bot));
        for id in outside {
            if self.phase != Phase::Fight {
                return;
            }
            let left = self.world.level(id, now).saturating_sub(zone.harm);
            self.world.harm(id, left, now);
            self.strike(id, 0, left);
            if left == 0 {
                self.fall(id, 0, Weapon::Empty, now);
            }
        }
    }

    fn is_spared(&self, id: PlayerId, now: f64) -> bool {
        let mercy = match self.mode(id) {
            Mode::Plane => PLANE_MERCY,
            mode if mode.is_in_air() && !self.fighters.get(&id).is_some_and(|fighter| fighter.landed) => GLIDE_MERCY,
            _ => 0.0,
        };
        now - self.opened < mercy / self.settings.pace
    }

    /// Боец выбывает: место, оружие на земле, машина на дороге.
    fn fall(&mut self, id: PlayerId, by: PlayerId, weapon: Weapon, now: f64) {
        let place = self.alive().len() as u8;
        let Some(fighter) = self.fighters.get_mut(&id).filter(|fighter| !fighter.out) else {
            return;
        };
        fighter.out = true;
        (fighter.place, fighter.killer) = (place, by);
        if let Some(bots) = &mut self.bots {
            bots.drop(id);
        }
        let kills = fighter.kills;
        let mut pack = std::mem::take(&mut fighter.pack);
        if pack.weapons.is_empty() && fighter.weapon != Weapon::Empty {
            pack.weapons.push(fighter.weapon);
        }
        self.world.retire(id, now);
        if let Some(killer) = self.fighters.get_mut(&by) {
            killer.kills = killer.kills.saturating_add(1);
        }
        self.mail.send(To::All, ServerMessage::Died(Died { id, by, weapon }));
        self.mail
            .send(To::All, ServerMessage::Placed(Placed { id, place, kills }));
        if let Some(motion) = self.world.motion(id)
            && let Some(bag) = self.bags.drop(pack, motion)
        {
            self.mail
                .send(To::All, ServerMessage::Bags(BagList { bags: vec![bag] }));
        }
        if let Some(car) = self.garage.abandon(id) {
            self.show_car(To::All, car);
        }
        if let Some(scooter) = self.scooters.abandon(id) {
            self.show_scooter(To::All, scooter);
        }
        if let [winner] = self.alive()[..] {
            self.crown(winner, now);
        }
    }

    fn crown(&mut self, winner: PlayerId, now: f64) {
        if let Some(fighter) = self.fighters.get_mut(&winner) {
            fighter.place = 1;
            let kills = fighter.kills;
            let id = winner;
            self.mail
                .send(To::All, ServerMessage::Placed(Placed { id, place: 1, kills }));
        }
        self.finish(now);
    }

    /// Без победителя бой кончается, когда об этом попросил игрок: живые места не получают.
    fn finish(&mut self, now: f64) {
        self.phase = Phase::Over;
        self.finished = now + FAREWELL;
    }

    fn show_car(&mut self, to: To, car: Parked) {
        self.mail.send(to, ServerMessage::Cars(Cars { cars: vec![car] }));
    }

    fn show_scooter(&mut self, to: To, scooter: Scooter) {
        let scooters = vec![scooter];
        self.mail.send(to, ServerMessage::Scooters(ScooterList { scooters }));
    }

    /// Аптечек не больше, чем взято из ящиков и рюкзаков. На отказ отвечает прежним здоровьем.
    fn heal(&mut self, id: PlayerId, amount: u8, now: f64) {
        let Some(fighter) = self.fighters.get_mut(&id).filter(|fighter| !fighter.out) else {
            return;
        };
        if fighter.healed < fighter.supplies && now >= fighter.rested {
            fighter.healed += 1;
            fighter.rested = now + HEALING_REST;
            self.world.heal(id, amount.min(HEALING), now);
        }
        let left = self.world.level(id, now);
        self.mail.send(To::One(id), ServerMessage::Healed(Healed { left }));
    }

    /// Несёт боец всё сам, сервер только помнит: это выпадет, когда боец погибнет.
    fn carry(&mut self, id: PlayerId, pack: Pack) {
        if let Some(fighter) = self.fighters.get_mut(&id).filter(|fighter| !fighter.out) {
            fighter.pack = pack.sorted();
        }
    }

    /// Каждая вещь достаётся первому. Опоздавший узнаёт, что не получил ничего.
    /// Оставить взамен можно только то оружие, которое боец нёс.
    fn lift(&mut self, id: PlayerId, Lift { number, pack, left }: &Lift, now: f64) {
        let Some(place) = self.world.on_foot(id, now).filter(|_| self.is_on()) else {
            return;
        };
        let carries = |fighter: &Fighter| fighter.pack.weapons.contains(left);
        let left = if self.fighters.get(&id).is_some_and(carries) {
            *left
        } else {
            Weapon::Empty
        };
        let got = self.bags.lift(*number, pack, left, place);
        let left = if got.weapons.is_empty() { Weapon::Empty } else { left };
        if let Some(fighter) = self.fighters.get_mut(&id) {
            fighter.pack.weapons.retain(|&weapon| weapon != left);
            fighter.supplies += u16::from(got.kits);
        }
        let carried = self
            .bots
            .as_mut()
            .and_then(|bots| bots.lifted(id, *number, &got, left, now));
        if let Some(pack) = carried {
            self.carry(id, pack);
        }
        let to = if got.is_empty() { To::One(id) } else { To::All };
        self.mail.send(
            to,
            ServerMessage::Lifted(Lifted {
                number: *number,
                by: id,
                pack: got,
                left,
            }),
        );
    }

    /// Отказ узнаёт только просивший: кто за рулём на самом деле.
    fn board(&mut self, id: PlayerId, number: u8, now: f64) {
        let place = self.world.on_foot(id, now).filter(|_| self.is_on());
        if let Some(car) = place.and_then(|place| self.garage.board(id, number, place)) {
            self.show_car(To::All, car);
        } else if let Some(car) = self.garage.find(number).cloned() {
            self.show_car(To::One(id), car);
        }
    }

    fn park(&mut self, id: PlayerId, place: &Park) {
        if let Some(car) = self.garage.park(id, place) {
            self.show_car(To::All, car);
        }
    }

    /// Как с машиной: самокат достаётся первому, отказ узнаёт только просивший.
    fn mount(&mut self, id: PlayerId, number: u8, now: f64) {
        let place = self.world.on_foot(id, now).filter(|_| self.is_on());
        if let Some(scooter) = place.and_then(|place| self.scooters.mount(id, number, place)) {
            self.show_scooter(To::All, scooter);
        } else if let Some(scooter) = self.scooters.find(number) {
            self.show_scooter(To::One(id), scooter);
        }
    }

    fn dismount(&mut self, id: PlayerId, place: &Park) {
        if let Some(scooter) = self.scooters.dismount(id, place) {
            self.show_scooter(To::All, scooter);
        }
    }

    /// Что стоит на поле: машины, самокаты и ящики.
    fn show_field(&mut self, id: PlayerId) {
        let cars = self.garage.all();
        let scooters = self.scooters.all();
        let crates = self.bags.crates();
        self.mail.send(To::One(id), ServerMessage::Cars(Cars { cars }));
        self.mail
            .send(To::One(id), ServerMessage::Scooters(ScooterList { scooters }));
        self.mail.send(To::One(id), ServerMessage::Crates(CrateList { crates }));
    }

    fn welcome(&self, id: PlayerId, people: Vec<Person>, now: f64) -> Welcome {
        Welcome {
            id,
            time: now,
            tick: self.tick,
            back: false,
            people,
            city: vec![City {
                by: 0,
                scene: self.scene.clone(),
                salute: 0.0,
            }],
            crates: Vec::new(),
        }
    }
}

impl Scenario for Battle {
    /// Боты ходят чаще, чем уходят снимки: так ровнее их шаги и точнее стрельба.
    fn beats(&self) -> u32 {
        3
    }

    fn join(&mut self, name: &str, now: f64) -> Option<Welcome> {
        if self.phase != Phase::Gathering {
            return None;
        }
        let people = self.world.people();
        let person = self.world.join(name)?;
        let id = person.id;
        self.fighters.insert(id, Fighter::new(false));
        let extended = (now + NEWCOMER / self.settings.pace).min(self.latest);
        self.deadline = self.deadline.max(extended);
        self.hurry_up(now);
        self.mail.send(To::Others(id), ServerMessage::Joined(person));
        self.tell_round(now);
        self.show_field(id);
        Some(self.welcome(id, people, now))
    }

    fn leave(&mut self, id: PlayerId, now: f64) {
        if self.is_on() {
            self.fall(id, 0, Weapon::Empty, now);
        }
        if self.fighters.remove(&id).is_none() {
            return;
        }
        self.world.leave(id);
        self.mail.send(To::All, ServerMessage::Left(Left { id }));
        if self.phase == Phase::Gathering {
            self.hurry_up(now);
        }
        self.tell_round(now);
    }

    fn patience(&self) -> f64 {
        RETURN / self.settings.pace
    }

    /// Рассказывает всё, что игрок мог пропустить. Вещи, машину и место он помнит сам.
    fn resume(&mut self, id: PlayerId, now: f64) -> Option<Welcome> {
        let fighter = self.fighters.get(&id)?;
        let (out, by) = (fighter.out, fighter.killer);
        let mut people = self.world.people();
        for person in &mut people {
            person.kills = self.fighters.get(&person.id).map_or(0, |fighter| fighter.kills);
        }
        self.mail.send(To::One(id), ServerMessage::Round(self.round(now)));
        self.show_field(id);
        let bags = self.bags.dropped();
        self.mail.send(To::One(id), ServerMessage::Bags(BagList { bags }));
        let left = self.world.level(id, now);
        let health = if out {
            ServerMessage::Struck(Struck { by, left: 0 })
        } else {
            ServerMessage::Healed(Healed { left })
        };
        self.mail.send(To::One(id), health);
        for (&other, fighter) in self.fighters.iter().filter(|(_, fighter)| fighter.place > 0) {
            let placed = Placed {
                id: other,
                place: fighter.place,
                kills: fighter.kills,
            };
            self.mail.send(To::One(id), ServerMessage::Placed(placed));
        }
        Some(Welcome {
            back: true,
            ..self.welcome(id, people, now)
        })
    }

    fn receive(&mut self, id: PlayerId, message: ClientMessage, now: f64) {
        match message {
            ClientMessage::Move(motion) => self.travel(id, motion, now),
            ClientMessage::Shoot(shot) => self.shoot(id, shot, now),
            ClientMessage::Harm(harm) => self.harm(id, harm.left, now),
            ClientMessage::Ram(ram) => {
                if self.is_on() && self.world.rams(id, &ram, now) {
                    let rammed = Rammed::from(id, ram);
                    if let Some(bots) = &mut self.bots {
                        bots.shove(&rammed);
                    }
                    self.mail.send(To::One(rammed.target), ServerMessage::Rammed(rammed));
                }
            }
            ClientMessage::Rope(rope) if self.is_on() => {
                if self.world.ropes(id, &rope, now) {
                    self.mail.send(To::Near(id), ServerMessage::Roped(Roped { id, rope }));
                }
            }
            ClientMessage::Ready(ready) if self.phase == Phase::Gathering => {
                if let Some(fighter) = self.fighters.get_mut(&id) {
                    fighter.ready = ready.ready;
                }
                self.hurry_up(now);
            }
            ClientMessage::Board(Board { number }) => self.board(id, number, now),
            ClientMessage::Park(place) => self.park(id, &place),
            ClientMessage::Mount(Mount { number }) => self.mount(id, number, now),
            ClientMessage::Dismount(place) => self.dismount(id, &place),
            ClientMessage::Heal(Heal { amount }) if self.is_on() => self.heal(id, amount, now),
            ClientMessage::Lift(lift) => self.lift(id, &lift, now),
            ClientMessage::Pack(pack) => self.carry(id, pack),
            ClientMessage::Finish(_) if self.is_on() => self.finish(now),
            _ => {}
        }
        self.tell_round(now);
    }

    fn step(&mut self, now: f64) {
        if self.phase == Phase::Gathering && !self.fighters.is_empty() && now >= self.takeoff() {
            self.launch(self.takeoff());
        }
        if self.phase == Phase::Flight && now >= self.opened {
            self.phase = Phase::Fight;
            self.bite = self.opened + BITE;
        }
        while self.phase == Phase::Fight && now >= self.bite {
            self.bite(self.bite);
            self.bite += BITE;
        }
        if self.is_on() {
            self.move_bots(now);
        }
        self.tell_round(now);
    }

    fn mail(&mut self) -> Vec<Letter> {
        self.mail.take()
    }

    fn pass_wheel(&mut self, owner: PlayerId, next: PlayerId) -> bool {
        let Some(car) = self.garage.transfer(owner, next) else {
            return false;
        };
        self.show_car(To::All, car);
        true
    }

    fn driver_allowed(&self, id: PlayerId) -> bool {
        self.is_on() && self.is_alive(id) && self.garage.driven_by(id).is_some()
    }

    fn rider_allowed(&self, id: PlayerId, now: f64) -> bool {
        self.is_on()
            && self.is_alive(id)
            && self.garage.driven_by(id).is_none()
            && self.world.on_foot(id, now).is_some()
            && self.scooters.all().iter().all(|s| s.place.driver != id)
    }

    fn place_rider(&mut self, id: PlayerId, position: crate::protocol::Motion, now: f64) {
        self.world.travel(id, position, now);
    }

    fn world(&self) -> &World {
        &self.world
    }
}
