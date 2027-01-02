use crate::battle::bots::bot::Bot;
use crate::battle::bots::driver::{Body, Obstacle, Order, dodge, drive, follow, keep_on_road, speeds};
use crate::battle::bots::ground::Ground;
use crate::battle::bots::point::Point;
use crate::battle::bots::senses::Fighter;
use crate::battle::bots::streets::{Route, Streets};
use crate::protocol::{Parked, PlayerId};

mod contact;
#[cfg(test)]
mod tests;

const LANE: f32 = 1.7;
/// Скорость самого робкого и сколько к ней добавляет смелость.
const SPEED: (f32, f32) = (13.0, 8.0);
const BRAKES: f32 = 6.0;
const SPARE: f32 = 5.0;
const CLOSE: f32 = 12.0;
const AHEAD: f32 = 38.0;
const WEAVE: f32 = 4.0;
const LONGEST: f32 = 1800.0;
const LONGEST_STEP: f32 = 0.06;
const STEP_UP: f32 = 1.0;
const STANDING: f32 = 1.5;
const STUCK: f32 = 0.9;
const REVERSE: f32 = 1.3;
const TRIES: u8 = 2;
const ESCAPED: f32 = 15.0;
/// Таран: не быстрее, чем нужно, чтобы здоровый человек пережил один удар.
const RAM: Ram = Ram {
    calm: 10.0,
    bold: 5.0,
    run_up: 15.0,
    slow: 8.0,
    lead: 0.8,
    longest: 1.2,
};
const NOSE: f32 = 2.4;
const FORWARD: f32 = 9.0;

struct Ram {
    calm: f32,
    bold: f32,
    /// С какого расстояния разгоняется и как быстро отъезжает для этого.
    run_up: f32,
    slow: f32,
    /// На сколько секунд упреждает.
    lead: f32,
    longest: f32,
}

/// Бот за рулём.
#[derive(Default)]
pub struct Ride {
    pub vx: f32,
    pub vy: f32,
    pub spin: f32,
    /// Куда посчитан маршрут.
    route: Option<(Point, Option<Route>)>,
    /// Смещение от оси улицы.
    offset: Option<f32>,
    /// Уже выехал со стоянки на дорогу.
    started: bool,
    pub stuck: f32,
    /// Секунд ещё сдавать назад.
    back: f32,
    /// Сколько раз сдавал назад и всё ещё не уехал.
    pub tries: u8,
    /// Где застрял в последний раз.
    pub jam: Option<Point>,
    /// Останавливается, чтобы выйти.
    pub halts: bool,
    /// Кого давит, до какого времени и когда можно снова.
    pub prey: Option<PlayerId>,
    pub charges: f64,
    pub rests: f64,
    /// Съехал с дороги ради тарана и ещё не вернулся: заборы его не пустят.
    loose: bool,
}

/// Чем кончился шаг: едет, пора выходить или дальше не проехать.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leg {
    Driving,
    Arrived,
    Stuck,
}

/// Что рядом с машиной: сквозь cars не проехать, obstacles объезжать.
#[derive(Default)]
pub struct Traffic<'a> {
    pub cars: Vec<&'a Parked>,
    pub obstacles: Vec<Obstacle>,
}

/// Ведёт машину бота по улицам к его цели.
pub struct Wheel<'a> {
    pub ground: &'a Ground,
    pub streets: &'a Streets,
}

impl Ride {
    fn body(&self, bot: &Bot) -> Body {
        Body {
            place: bot.place,
            yaw: bot.yaw,
            vx: self.vx,
            vy: self.vy,
            spin: self.spin,
        }
    }

    fn set_speed(&mut self, body: &Body) {
        (self.vx, self.vy, self.spin) = (body.vx, body.vy, body.spin);
    }

    /// Застрявшая машина сдаёт назад, а если не помогает, её бросают.
    fn is_backing(&mut self, place: Point, speed: f32, wanted: f32, dt: f32) -> bool {
        if self.back > 0.0 {
            self.back -= dt;
            return true;
        }
        self.stuck = if speed < 0.8 && wanted > 2.0 {
            self.stuck + dt
        } else {
            (self.stuck - dt * 2.0).max(0.0)
        };
        if self.jam.is_some_and(|jam| jam.away(place) > ESCAPED) {
            (self.tries, self.jam) = (0, None);
        }
        if self.stuck > STUCK {
            (self.stuck, self.back, self.jam) = (0.0, REVERSE, Some(place));
            self.tries += 1;
        }
        false
    }
}

/// Прямо на человека, с упреждением. Проскочил: сначала отъезжает для разгона, потом разворачивается.
fn order_to_ram(bot: &Bot, prey: &Fighter) -> Order {
    let away = bot.place.away(prey.place);
    if bot.place.ahead_and_aside(bot.yaw, prey.place).0 < 0.0 && away < RAM.run_up {
        return Order {
            aim: bot.place.moved(bot.yaw, FORWARD),
            speed: RAM.slow,
            back: false,
        };
    }
    let speed = RAM.calm + RAM.bold * bot.character.boldness;
    let later = RAM.longest.min(away / speed) * RAM.lead;
    Order {
        aim: Point::new(prey.place.x + prey.vx * later, prey.place.y + prey.vy * later),
        speed,
        back: false,
    }
}

impl Wheel<'_> {
    /// Приказ на этот шаг, сколько метров осталось и далеко ли до проезжей части.
    fn order_for(&self, bot: &Bot, ride: &mut Ride, obstacles: &[Obstacle], dt: f32) -> Option<(Order, f32, f32)> {
        let goal = bot.goal?.place;
        let here = self.streets.nearest(bot.place, 2)?;
        if ride.route.as_ref().is_none_or(|(known, _)| *known != goal) {
            ride.route = Some((goal, self.streets.lead(goal, LONGEST)));
        }
        let route = ride.route.as_ref()?.1.as_ref()?;
        let left = self.streets.distance(route, &here)?;
        let points = self.streets.path(route, &here, bot.yaw);
        let current = ride.offset.unwrap_or(LANE);
        let wish = dodge(&points, obstacles, AHEAD, here.clean, LANE.min(here.clean), current);
        let offset = current + (wish - current).clamp(-WEAVE * dt, WEAVE * dt);
        ride.offset = Some(offset);
        let ceiling = SPEED.0 + SPEED.1 * bot.character.boldness;
        let braking = 2.0 + (2.0 * BRAKES * (left - SPARE).max(0.0)).sqrt();
        let order = follow(&ride.body(bot), &points, offset, ceiling.min(braking));
        Some((order, left, here.outside))
    }

    fn roll(&self, bot: &mut Bot, ride: &mut Ride, dt: f32, cars: &[&Parked]) {
        let place = Point::new(bot.place.x + ride.vx * dt, bot.place.y + ride.vy * dt);
        let nose = if speeds(&ride.body(bot)).0 < 0.0 { -NOSE } else { NOSE };
        let is_fenced =
            ride.loose && self.ground.is_open(bot.place) && !self.ground.is_open(place.moved(bot.yaw, nose));
        let height = self.ground.height_at(place, bot.height);
        let height = height.filter(|height| (height - bot.height).abs() <= STEP_UP);
        let yaw = bot.yaw + ride.spin * dt;
        match height {
            Some(height)
                if !is_fenced
                    && !self.ground.field.is_stone(place)
                    && !contact::blocked(&self.ground.field, bot, place, yaw, height, cars) =>
            {
                (bot.place, bot.height) = (place, height);
                bot.yaw = yaw;
            }
            _ => (ride.vx, ride.vy, ride.spin) = (0.0, 0.0, 0.0),
        }
    }

    fn ram(&self, bot: &mut Bot, ride: &mut Ride, dt: f32, prey: &Fighter, cars: &[&Parked]) -> Leg {
        let body = ride.body(bot);
        let order = order_to_ram(bot, prey);
        let back = ride.is_backing(bot.place, speeds(&body).0.abs(), order.speed, dt);
        ride.set_speed(&drive(&body, &Order { back, ..order }, dt));
        (ride.started, ride.loose) = (false, true);
        self.roll(bot, ride, dt, cars);
        Leg::Driving
    }

    fn follow_road(&self, bot: &mut Bot, ride: &mut Ride, dt: f32, traffic: &Traffic) -> Leg {
        let found = self.order_for(bot, ride, &traffic.obstacles, dt);
        ride.halts |= found.is_none() || ride.tries > TRIES;
        let body = ride.body(bot);
        let speed = speeds(&body).0.abs();
        let is_close = bot.goal.is_some_and(|goal| goal.place.away(bot.place) < CLOSE);
        let way = found.filter(|&(_, left, _)| !ride.halts && left >= SPARE && !is_close);
        if way.is_none() && speed < STANDING {
            return if found.is_some() && ride.tries <= TRIES {
                Leg::Arrived
            } else {
                Leg::Stuck
            };
        }
        let order = way.map_or(
            Order {
                aim: bot.place.moved(bot.yaw, FORWARD),
                speed: 0.0,
                back: false,
            },
            |(order, ..)| order,
        );
        let back = ride.is_backing(bot.place, speed, order.speed, dt);
        let mut body = drive(&body, &Order { back, ..order }, dt);
        ride.started |= found.is_some_and(|(_, _, outside)| outside <= 0.0);
        if ride.started {
            ride.loose = false;
            body = keep_on_road(body, |place| self.streets.nearest(place, 1), dt);
        }
        ride.set_speed(&body);
        self.roll(bot, ride, dt, &traffic.cars);
        Leg::Driving
    }

    /// prey: на кого ехать вместо дороги. Долгий шаг делит на короткие, иначе машина проскочила бы сквозь стену.
    pub fn step(&self, bot: &mut Bot, ride: &mut Ride, dt: f32, traffic: &Traffic, prey: Option<&Fighter>) -> Leg {
        let count = (dt / LONGEST_STEP).ceil();
        (0..count as usize)
            .map(|_| match prey {
                Some(prey) => self.ram(bot, ride, dt / count, prey, &traffic.cars),
                None => self.follow_road(bot, ride, dt / count, traffic),
            })
            .find(|&leg| leg != Leg::Driving)
            .unwrap_or(Leg::Driving)
    }
}
