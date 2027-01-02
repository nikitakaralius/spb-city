use crate::battle::bots::Act;
use crate::battle::bots::bot::{Bot, Goal, Kind};
use crate::battle::bots::driver::Obstacle;
use crate::battle::bots::ground::Ground;
use crate::battle::bots::point::Point;
use crate::battle::bots::scene::Scene;
use crate::battle::bots::senses::{Fighter, is_in_view};
use crate::battle::bots::streets::Streets;
use crate::battle::bots::wheel::{Leg, Ride, Traffic, Wheel};
use crate::protocol::{Mode, Park, Parked, PlayerId};
use crate::wire::Angle;

const RUN: f32 = 5.0;
const DRIVE: f32 = 11.0;
const DETOUR: f32 = 1.35;
/// Секунд на посадку, разгон и парковку.
const FUSS: f32 = 5.0;
const LONGEST_ROUTE: f32 = 1200.0;
const FARTHEST_CAR: f32 = 100.0;
/// Ближе shortest метров и ради меньшего выигрыша в секундах за руль не садится. На охоту за человеком садится охотнее.
const TRIP: Terms = Terms {
    shortest: 70.0,
    worth: 3.0,
};
const HUNT: Terms = Terms {
    shortest: 45.0,
    worth: -4.0,
};
/// Машина под боком, чтобы давить прямо из перестрелки: как близко она и как далеко от неё враг.
const RAID_CAR: f32 = 22.0;
const RAID_ENEMY: (f32, f32) = (14.0, 55.0);
/// Дальше от улицы цель на машине не достать.
const ROADSIDE: f32 = 55.0;
/// Машину под рукой у человека не уводит.
const HUMAN_ROOM: f32 = 12.0;
/// Ближе к машине пешком не подойти.
const DOOR: f32 = 3.4;
const PATIENCE: f64 = 2000.0;
const REST: f64 = 9000.0;
const ASIDE: [f32; 4] = [1.9, -1.9, 2.8, -2.8];
const LOOK: f32 = 45.0;
const CAR_SIZE: f32 = 1.2;
const WALKER_SIZE: f32 = 0.5;
/// Смелее этого людей на дороге не объезжает.
const RECKLESS: f32 = 0.5;
/// Таран: кто на него решится, на каком расстоянии, сколько миллисекунд гонится и отдыхает.
const RAM_BOLDNESS: f32 = 0.2;
const RAM_REACH: (f32, f32) = (6.0, 70.0);
const RAM_LASTS: f64 = 9000.0;
const RAM_RESTS: f64 = 2000.0;

struct Terms {
    shortest: f32,
    worth: f32,
}

/// Боты и общие машины: стоит ли ехать, посадка с разрешения боя, поездка и высадка.
pub struct Rides<'a> {
    pub ground: &'a Ground,
    pub streets: &'a Streets,
    pub scene: &'a Scene<'a>,
}

/// Сколько секунд сбережёт машина, если по улицам от неё до цели столько метров.
fn gain(bot: &Bot, car: Point, goal: Point, metres: f32) -> f32 {
    (bot.place.away(goal) - bot.place.away(car)) * DETOUR / RUN - FUSS - metres / DRIVE
}

fn park(bot: &Bot, place: Point, height: f32, yaw: Angle) -> Act {
    Act::Park(
        bot.id,
        Park {
            x: place.x,
            y: place.y,
            height,
            yaw,
        },
    )
}

/// Человек, которого бот давит, пока до него прямая дорога.
fn prey_of<'s>(bot: &Bot, ride: &mut Ride, ground: &Ground, scene: &'s Scene) -> Option<&'s Fighter> {
    let prey = scene.find(ride.prey?).filter(|prey| {
        prey.mode == Mode::Walk
            && scene.now < ride.charges
            && ride.tries < 2
            && bot.place.away(prey.place) < RAM_REACH.1 * 1.2
            && ground.is_clear(bot.place, prey.place)
    });
    if prey.is_none() {
        (ride.prey, ride.rests) = (None, scene.now + RAM_RESTS);
        (ride.tries, ride.jam) = (0, None);
    }
    prey
}

impl Rides<'_> {
    fn free_car(&self, number: Option<u8>) -> Option<&Parked> {
        self.scene.parked().find(|car| Some(car.number) == number)
    }

    fn is_by_road(&self, place: Point) -> bool {
        self.streets.nearest(place, 2).is_some_and(|spot| spot.away < ROADSIDE)
    }

    fn is_claimed(&self, bot: &Bot, number: u8) -> bool {
        self.scene.others_than(bot.id).any(|other| other.car == Some(number))
    }

    /// Машина, на которой до цели быстрее.
    pub fn choose(&self, bot: &Bot, goal: &Goal) -> Option<u8> {
        let Terms { shortest, worth } = if goal.kind == Kind::Hunt { HUNT } else { TRIP };
        if self.scene.now < bot.walks || bot.place.away(goal.place) < shortest || !self.is_by_road(goal.place) {
            return None;
        }
        let near_human = |place: Point| {
            let mut people = self.scene.fighters.iter().filter(|fighter| fighter.human);
            people.any(|fighter| fighter.place.away(place) < HUMAN_ROOM)
        };
        let suits = |car: &&Parked| {
            let place = Point::from(*car);
            let ahead = place.away(goal.place);
            bot.place.away(place) < FARTHEST_CAR
                && ahead > shortest
                && gain(bot, place, goal.place, ahead) > worth
                && !self.is_claimed(bot, car.number)
                && !near_human(place)
        };
        let nearby = Vec::from_iter(self.scene.parked().filter(suits));
        if nearby.is_empty() {
            return None;
        }
        let route = self.streets.lead(goal.place, LONGEST_ROUTE)?;
        let saved = nearby.into_iter().filter_map(|car| {
            let start = self.streets.nearest(car.into(), 2)?;
            let metres = self.streets.distance(&route, &start)?;
            Some((gain(bot, car.into(), goal.place, metres), car.number))
        });
        let best = saved.max_by(|one, two| one.0.total_cmp(&two.0));
        best.filter(|&(saved, _)| saved > worth).map(|(_, number)| number)
    }

    /// Машина рядом, на которой можно сразу поехать на человека.
    pub fn choose_for_raid(&self, bot: &Bot, enemy: &Fighter) -> Option<(u8, Point)> {
        let is_willing = self.scene.now >= bot.walks && bot.character.boldness >= RAM_BOLDNESS;
        if !is_willing || !enemy.human || enemy.mode != Mode::Walk {
            return None;
        }
        let suits = |&(number, place): &(u8, Point)| {
            (RAID_ENEMY.0..RAID_ENEMY.1).contains(&place.away(enemy.place))
                && bot.place.away(place) < RAID_CAR
                && !self.is_claimed(bot, number)
                && self.ground.is_clear(place, enemy.place)
        };
        let mut cars = self.scene.parked().map(|car| (car.number, Point::from(car)));
        cars.find(suits)
    }

    /// Где стоит машина, к которой идёт бот.
    pub fn place_of(&self, bot: &Bot) -> Option<Point> {
        self.free_car(bot.car).map(Point::from)
    }

    /// Идёт к машине и просит её, как только дошёл. False: машина не досталась.
    pub fn approach(&self, bot: &mut Bot, acts: &mut Vec<Act>) -> bool {
        let now = self.scene.now;
        let is_late = bot.boards.is_some_and(|asked| now - asked > PATIENCE);
        let Some(car) = self.free_car(bot.car).filter(|_| !is_late) else {
            self.refuse(bot);
            return false;
        };
        if bot.boards.is_none() && bot.place.away(car.into()) < DOOR {
            bot.boards = Some(now);
            acts.push(Act::Board(bot.id, car.number));
        }
        if bot.boards.is_some() {
            bot.path.clear();
            bot.stuck = 0.0;
        }
        true
    }

    /// К машине не попасть: какое-то время ходит пешком.
    pub fn refuse(&self, bot: &mut Bot) {
        (bot.car, bot.boards, bot.walks) = (None, None, self.scene.now + REST);
    }

    /// Сверяет бота с тем, кто водитель на самом деле.
    pub fn settle(&self, bot: &mut Bot, acts: &mut Vec<Act>) {
        let car = self.scene.cars.iter().find(|car| car.driver == bot.id);
        match (car, bot.mode) {
            (Some(car), Mode::Car) => bot.car = Some(car.number),
            (Some(car), Mode::Walk) if bot.car == Some(car.number) => {
                bot.mode = Mode::Car;
                (bot.place, bot.height, bot.yaw, bot.pitch) = (car.into(), car.height, car.yaw.0, 0.0);
                (bot.boards, bot.footing, bot.ride) = (None, None, Some(Ride::default()));
                bot.path.clear();
            }
            (Some(car), _) => acts.push(park(bot, car.into(), car.height, car.yaw)),
            (None, Mode::Car) => (bot.mode, bot.car, bot.ride) = (Mode::Walk, None, None),
            (None, _) => {}
        }
    }

    pub fn is_charging(bot: &Bot) -> bool {
        bot.ride.as_ref().is_some_and(|ride| ride.prey.is_some())
    }

    pub fn halt(bot: &mut Bot) {
        if let Some(ride) = &mut bot.ride {
            ride.halts = true;
        }
    }

    /// Едет давить. False: не решился, далеко или мешает забор, дом, вода.
    pub fn charge(&self, bot: &mut Bot) -> bool {
        let now = self.scene.now;
        let is_free = |ride: &Ride| !ride.halts && now >= ride.rests;
        if bot.gun.is_none() || bot.character.boldness < RAM_BOLDNESS || !bot.ride.as_ref().is_some_and(is_free) {
            return false;
        }
        let suits = |fighter: &&Fighter| {
            let away = bot.place.away(fighter.place);
            fighter.human
                && fighter.mode == Mode::Walk
                && (RAM_REACH.0..RAM_REACH.1).contains(&away)
                && (fighter.height - bot.height).abs() < 1.5
                && is_in_view(bot, fighter.place)
                && self.ground.is_clear(bot.place, fighter.place)
        };
        let prey: Option<PlayerId> = self.scene.fighters.iter().find(suits).map(|fighter| fighter.id);
        if let Some(ride) = bot.ride.as_mut().filter(|_| prey.is_some()) {
            (ride.prey, ride.charges) = (prey, now + RAM_LASTS);
            (ride.stuck, ride.tries, ride.jam) = (0.0, 0, None);
        }
        prey.is_some()
    }

    fn traffic(&self, bot: &Bot) -> Traffic<'_> {
        let is_near = |place: Point| (place.x - bot.place.x).abs() < LOOK && (place.y - bot.place.y).abs() < LOOK;
        // В гараже одна актуальная поза на машину, даже когда в салоне несколько игроков.
        let cars = Vec::from_iter(
            self.scene
                .cars
                .iter()
                .filter(|car| car.driver != bot.id && is_near((*car).into())),
        );
        let is_spared =
            |fighter: &&Fighter| fighter.mode == Mode::Walk && !(fighter.human && bot.character.boldness > RECKLESS);
        let walkers = self
            .scene
            .fighters
            .iter()
            .filter(|fighter| fighter.id != bot.id && is_near(fighter.place))
            .filter(is_spared)
            .map(|fighter| Obstacle {
                place: fighter.place,
                size: WALKER_SIZE,
            });
        let solid = cars.iter().map(|&car| Obstacle {
            place: car.into(),
            size: CAR_SIZE,
        });
        Traffic {
            obstacles: solid.chain(walkers).collect(),
            cars,
        }
    }

    pub fn step(&self, bot: &mut Bot, dt: f32) -> Leg {
        let mut ride = bot.ride.take().unwrap_or_default();
        let prey = prey_of(bot, &mut ride, self.ground, self.scene);
        let wheel = Wheel {
            ground: self.ground,
            streets: self.streets,
        };
        let leg = wheel.step(bot, &mut ride, dt, &self.traffic(bot), prey);
        bot.ride = Some(ride);
        leg
    }

    /// Место рядом с дверью, откуда можно уйти пешком, и его высота.
    fn doorstep(&self, bot: &Bot) -> Option<(Point, f32)> {
        let beside = ASIDE.map(|aside| bot.place.moved(bot.yaw + std::f32::consts::FRAC_PI_2, aside));
        let place = beside
            .into_iter()
            .find(|&place| self.ground.is_connected(place))
            .or_else(|| {
                let cell = self.ground.open_cell_near(bot.place)?;
                Some(self.ground.field.middle_of(cell))
            })?;
        Some((place, self.ground.height_at(place, bot.height)?))
    }

    /// Выходит рядом с машиной. False: выйти некуда.
    pub fn leave(&self, bot: &mut Bot, acts: &mut Vec<Act>) -> bool {
        let Some((place, height)) = self.doorstep(bot) else {
            bot.ride = Some(Ride::default());
            return false;
        };
        acts.push(park(bot, bot.place, bot.height, Angle(bot.yaw)));
        (bot.place, bot.height, bot.mode, bot.ride) = (place, height, Mode::Walk, None);
        self.refuse(bot);
        true
    }
}
