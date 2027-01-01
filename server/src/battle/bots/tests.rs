use std::f32::consts::FRAC_PI_2;

use super::*;
use crate::arenas::{ARENAS, Kind as Size};
use crate::battle::bots::bot::{Goal, Kind};
use crate::battle::bots::cover::Covers;
use crate::battle::bots::gun::Gun;
use crate::battle::bots::point::is_inside;
use crate::battle::bots::senses::spot_target;
use crate::protocol::{Barrel, Caliber, Take, Weapon};
use crate::wire::Angle;

const STEP: f64 = 1000.0 / 60.0;
const WIDTH: usize = 200;
const HUMAN: PlayerId = 99;

fn at(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

fn circle(x: f32, y: f32, radius: f32) -> Circle {
    Circle { x, y, radius }
}

fn calm(circle: &Circle) -> Zone {
    Zone {
        stage: 1,
        from: circle.clone(),
        to: circle.clone(),
        since: 1e9,
        until: 1e9,
        harm: 1,
    }
}

fn guns(weapon: Weapon) -> Pack {
    Pack {
        weapons: vec![weapon],
        ..Pack::default()
    }
}

fn person(place: Point) -> Motion {
    Motion {
        at: 0.0,
        mode: Mode::Walk,
        stance: Stance::Stand,
        weapon: Weapon::Empty,
        x: place.x,
        y: place.y,
        height: 0.15,
        yaw: Angle(0.0),
        pitch: Angle(0.0),
        vx: 0.0,
        vy: 0.0,
        spin: 0.0,
    }
}

fn fighter(id: PlayerId, human: bool, place: Point) -> Fighter {
    Fighter {
        id,
        human,
        mode: Mode::Walk,
        stance: Stance::Stand,
        place,
        height: 0.15,
        vx: 0.0,
        vy: 0.0,
    }
}

/// Двор, где боты живут без остального боя. Поставить можно дома, воду, улицы, ящики и машины.
struct Yard {
    bots: Bots,
    now: f64,
    zone: Zone,
    cars: Vec<Parked>,
    human: Option<Motion>,
    acts: Vec<Act>,
}

impl Yard {
    fn new(field: Field, crates: &[Pack], places: &[Point]) -> Self {
        let stocks = crates.iter().enumerate().map(|(row, pack)| Stock {
            number: row as u16 + 1,
            cell: Take {
                column: 0,
                row: row as u16,
            },
            pack: pack.clone(),
        });
        let ids = 1..=places.len() as PlayerId;
        let mut bots = Bots::on(field, &Vec::from_iter(stocks), ids, 0.0, 7);
        for (bot, &place) in bots.herd.iter_mut().zip(places) {
            (bot.mode, bot.place, bot.height) = (Mode::Walk, place, 0.15);
        }
        Self {
            bots,
            now: 0.0,
            zone: calm(&circle(150.0, 150.0, 140.0)),
            cars: Vec::new(),
            human: None,
            acts: Vec::new(),
        }
    }

    fn armed(field: Field, places: &[Point]) -> Self {
        let mut yard = Self::new(field, &[], places);
        for bot in &mut yard.bots.herd {
            bot.collect(&guns(Weapon::Rifle), -1000.0);
        }
        yard
    }

    fn with_car(mut self, place: Point, yaw: f32) -> Self {
        self.cars.push(Parked {
            number: self.cars.len() as u8 + 1,
            driver: 0,
            x: place.x,
            y: place.y,
            height: 0.15,
            yaw: Angle(yaw),
        });
        self
    }

    fn bot(&self, id: PlayerId) -> &Bot {
        self.bots.herd.iter().find(|bot| bot.id == id).unwrap()
    }

    /// Шаги боя, пока не пройдёт seconds или stop не ответит да. Машину бой отдаёт сразу, ящики не отдаёт.
    fn run(&mut self, seconds: f64, stop: impl Fn(&Self) -> bool) -> bool {
        let until = self.now + seconds * 1000.0;
        while self.now < until {
            self.now += STEP;
            if let Some(human) = &mut self.human {
                human.at = self.now;
            }
            let acts = self.bots.step(&View {
                now: self.now,
                flight: Flight {
                    x: 0.0,
                    y: 150.0,
                    height: 200.0,
                    vx: 15.0,
                    vy: 0.0,
                    since: 0.0,
                    until: 20_000.0,
                },
                zone: self.zone.clone(),
                circle: self.zone.from.clone(),
                cars: &self.cars,
                people: self.human.iter().map(|motion| (HUMAN, motion)).collect(),
            });
            for act in &acts {
                self.settle(act);
            }
            self.acts.extend(acts);
            if stop(self) {
                return true;
            }
        }
        false
    }

    fn settle(&mut self, act: &Act) {
        match act {
            Act::Board(id, number) => {
                let car = self.cars.iter_mut().find(|car| car.number == *number);
                if let Some(car) = car.filter(|car| car.driver == 0) {
                    car.driver = *id;
                }
            }
            Act::Park(id, place) => {
                if let Some(car) = self.cars.iter_mut().find(|car| car.driver == *id) {
                    (car.driver, car.x, car.y, car.yaw) = (0, place.x, place.y, place.yaw);
                }
            }
            _ => {}
        }
    }

    fn shots(&self) -> usize {
        self.acts.iter().filter(|act| matches!(act, Act::Shoot(..))).count()
    }

    fn scene(&self) -> Scene<'_> {
        Scene {
            now: self.now,
            fighters: Vec::new(),
            others: Vec::new(),
            noises: Vec::new(),
            zone: self.zone.clone(),
            circle: self.zone.from.clone(),
            cars: &self.cars,
        }
    }
}

/// Дом поперёк двора: слева и справа его не обойти меньше чем за сорок метров.
fn walled() -> Field {
    Field::vacant(WIDTH).with_house(at(100.0, 145.0), at(200.0, 155.0))
}

#[test]
fn every_arena_has_a_field_with_streets_and_reachable_crates() {
    for arena in ARENAS {
        // Act
        let field = Field::read(arena.field);
        let ground = Ground::new(field);

        // Assert
        let center = at(arena.center.0, arena.center.1);
        let inside = |place: Point| place.away(center) < arena.radius;
        let crates = ground.field.crates.iter().filter(|spot| inside(spot.place)).count();
        let spots = arena
            .spots
            .iter()
            .filter(|&&(x, y)| ground.main_cell_near(at(x, y)).is_some());
        assert!(
            crates >= if arena.kind == Size::Tight { 8 } else { 60 },
            "{}: {crates}",
            arena.name
        );
        assert_eq!(spots.count(), arena.spots.len(), "{}", arena.name);
        assert!(arena.kind == Size::Tight || !ground.field.streets.is_empty());
    }
}

#[test]
fn path_goes_around_a_house_and_there_is_none_to_an_island() {
    // Arrange
    let ground = Ground::new(walled().with_water(at(20.0, 20.0), at(60.0, 60.0)));
    let mut paths = Paths::new(&ground);
    let (from, to) = (at(150.0, 130.0), at(150.0, 170.0));

    // Act
    paths.ask(1, from, to);
    paths.ask(2, from, at(40.0, 40.0));
    paths.step(&ground, 200_000);
    let path = paths.answer(1).unwrap().unwrap();

    // Assert
    let ends = std::iter::once(from).chain(path.iter().copied());
    assert!(ends.zip(&path).all(|(one, &two)| ground.is_clear(one, two)));
    assert!(path.last().unwrap().away(to) < 1.5);
    assert!(paths.answer(2).unwrap().is_none());
}

#[test]
fn flow_knows_the_real_distance_to_the_circle() {
    // Arrange
    let ground = Ground::new(walled());
    let mut flow = Flow::new(&ground);

    // Act
    flow.aim(&ground, &circle(150.0, 180.0, 10.0));
    flow.step(&ground, 200_000);
    let blocked = flow.distance(&ground, at(150.0, 130.0)).unwrap();
    let open = flow.distance(&ground, at(150.0, 230.0)).unwrap();

    // Assert
    assert!((45.0..55.0).contains(&open), "{open}");
    assert!(blocked > 110.0, "{blocked}");
}

#[test]
fn bot_sees_the_one_in_front_and_ignores_high_gliders() {
    // Arrange
    let ground = Ground::new(Field::vacant(WIDTH));
    let mut bot = Bot::new(1, &mut Dice::new(1));
    (bot.place, bot.yaw) = (at(150.0, 150.0), 0.0);
    let glider = Fighter {
        mode: Mode::Glide,
        height: 150.0,
        ..fighter(4, false, at(150.0, 160.0))
    };
    let fighters = [
        fighter(2, false, at(150.0, 120.0)),
        fighter(3, false, at(150.0, 200.0)),
        glider,
    ];

    // Act
    let target = spot_target(&bot, &fighters, &ground, |_| 0);

    // Assert
    assert_eq!(target.map(|target| target.id), Some(3));
}

#[test]
fn hit_chance_falls_with_distance_speed_and_haste_and_is_higher_against_people() {
    // Arrange
    let mut bot = Bot::new(1, &mut Dice::new(1));
    bot.place = at(0.0, 0.0);
    let gun = Gun::new(Weapon::Rifle, 0.0).unwrap();
    let near = fighter(2, true, at(0.0, 20.0));
    let chance = |target: &Fighter, aimed| hit_chance(&bot, &gun, target, aimed);

    // Act
    let usual = chance(&near, 2000.0);
    let worse = [
        chance(&fighter(2, true, at(0.0, 70.0)), 2000.0),
        chance(&Fighter { vx: 6.0, ..near }, 2000.0),
        chance(&near, 0.0),
        chance(&fighter(2, false, at(0.0, 20.0)), 2000.0),
    ];

    // Assert
    assert!(worse.iter().all(|&chance| chance < usual), "{usual} {worse:?}");
}

#[test]
fn gun_is_never_faster_than_the_weapon_allows() {
    for weapon in [
        Weapon::Rifle,
        Weapon::Mp9,
        Weapon::Barrett,
        Weapon::Shotgun,
        Weapon::Pistol,
    ] {
        // Arrange
        let (mut gun, mut dice) = (Gun::new(weapon, 0.0).unwrap(), Dice::new(3));
        let (mut now, mut last) = (0.0, f64::NEG_INFINITY);

        // Act
        let gaps = Vec::from_iter((0..100).map(|_| {
            while !gun.is_ready(now) {
                now += 1.0;
            }
            gun.pull(now, &mut dice);
            now - std::mem::replace(&mut last, now)
        }));

        // Assert
        assert!(gaps.iter().all(|&gap| gap >= gun.rules.interval), "{weapon:?}");
    }
}

#[test]
fn cover_is_behind_a_house_or_a_car_and_nowhere_in_an_open_field() {
    // Arrange
    let (from, enemy) = (at(150.0, 150.0), at(150.0, 200.0));
    let house = Yard::new(
        Field::vacant(WIDTH).with_house(at(152.0, 152.0), at(160.0, 158.0)),
        &[],
        &[],
    );
    let car = Yard::new(Field::vacant(WIDTH), &[], &[]).with_car(at(150.0, 156.0), FRAC_PI_2);
    let nothing = Yard::new(Field::vacant(WIDTH), &[], &[]);

    // Act
    let [house, car, nothing] = [house, car, nothing].map(|yard| {
        let covers = Covers {
            ground: &yard.bots.place.ground,
            scene: &yard.scene(),
        };
        let cover = covers.find(1, from, enemy, &mut Dice::new(5))?;
        let hidden = !covers.ground.sees(cover.hide, enemy);
        Some((cover.low, hidden, covers.ground.sees(cover.peek, enemy)))
    });

    // Assert
    assert_eq!(house, Some((false, true, true)));
    assert_eq!(car.map(|(low, ..)| low), Some(true));
    assert_eq!(nothing, None);
}

#[test]
fn careful_leaves_for_the_circle_before_the_bold() {
    // Arrange
    let mut yard = Yard::armed(Field::vacant(WIDTH), &[at(150.0, 60.0); 5]);
    yard.zone.to = circle(150.0, 200.0, 30.0);
    yard.zone.until = 90_000.0;

    // Act
    let leaves = |id: PlayerId| {
        (0..90).find(|&second| {
            let scene = Scene {
                now: f64::from(second) * 1000.0,
                ..yard.scene()
            };
            goals::must_move(yard.bot(id), &scene, None)
        })
    };
    let (careful, bold) = (leaves(1).unwrap(), leaves(2).unwrap());

    // Assert
    assert!(careful + 15 < bold, "{careful} {bold}");
}

#[test]
fn parked_car_stops_a_bullet_and_lets_a_walker_slide_along() {
    // Arrange
    let ground = Ground::new(Field::vacant(WIDTH).with_still(at(150.0, 150.0), 0.0));
    let shot = |height| ground.is_shot_clear((at(140.0, 150.0), height), (at(160.0, 150.0), height), 0.5);

    // Act
    let (low, high) = (shot(1.0), shot(1.8));
    let slid = ground.slide(at(148.0, 149.0), at(149.0, 149.5));

    // Assert
    assert_eq!((low, high), (false, true));
    assert!(
        (slid.x - 148.77).abs() < 0.02 && (slid.y - 149.5).abs() < 0.02,
        "{slid:?}"
    );
}

#[test]
fn bot_outside_the_circle_runs_into_it_around_the_house() {
    // Arrange
    let mut yard = Yard::armed(walled(), &[at(150.0, 130.0)]);
    yard.zone = Zone {
        since: 0.0,
        until: 5000.0,
        ..calm(&circle(150.0, 190.0, 25.0))
    };

    // Act
    let is_inside = yard.run(40.0, |yard| is_inside(&yard.zone.to, yard.bot(1).place, 0.0));

    // Assert
    assert!(is_inside, "{:?}", yard.bot(1).place);
    assert!(yard.acts.iter().all(|act| match act {
        Act::Travel(_, motion) => yard.bots.place.ground.is_open(motion.into()),
        _ => true,
    }));
}

#[test]
fn unarmed_asks_for_the_gun_and_carries_only_what_the_battle_gave() {
    // Arrange
    let field = Field::vacant(WIDTH).with_crate(0, at(150.0, 180.0));
    let crates = [guns(Weapon::Rifle)];
    let mut yard = Yard::new(field, &crates, &[at(150.0, 150.0)]);

    // Act
    yard.run(20.0, |yard| yard.bot(1).asked.is_some());
    let empty = yard.bot(1).weapon();
    let carried = yard.bots.lifted(1, 1, &crates[0], Weapon::Empty, yard.now);

    // Assert
    let lift = Lift {
        number: 1,
        pack: crates[0].clone(),
        left: Weapon::Empty,
    };
    assert!(yard.acts.contains(&Act::Lift(1, lift)));
    assert_eq!((empty, carried), (Weapon::Empty, Some(guns(Weapon::Rifle))));
    assert!(!yard.bots.crates.find(1).unwrap().has_gun());
    assert_eq!(yard.bot(1).goal, None);
}

#[test]
fn bot_with_a_worse_gun_swaps_it_for_the_one_in_the_crate() {
    // Arrange
    let field = Field::vacant(WIDTH).with_crate(0, at(150.0, 180.0));
    let crates = [guns(Weapon::Rifle)];
    let mut yard = Yard::new(field, &crates, &[at(150.0, 150.0)]);
    yard.bots.herd[0].collect(&guns(Weapon::Pistol), -1000.0);

    // Act
    yard.run(20.0, |yard| yard.bot(1).asked.is_some());
    let carried = yard.bots.lifted(1, 1, &crates[0], Weapon::Pistol, yard.now);

    // Assert
    let lift = Lift {
        number: 1,
        pack: crates[0].clone(),
        left: Weapon::Pistol,
    };
    assert!(yard.acts.contains(&Act::Lift(1, lift)));
    assert_eq!(carried, Some(guns(Weapon::Rifle)));
    assert_eq!(yard.bots.crates.find(1).unwrap().pack, guns(Weapon::Pistol));
}

#[test]
fn enemies_shoot_each_other_after_a_reaction_but_not_through_a_house() {
    // Arrange
    let places = [at(150.0, 140.0), at(150.0, 160.0)];
    let mut open = Yard::armed(Field::vacant(WIDTH), &places);
    let mut walled = Yard::armed(walled(), &places);
    for yard in [&mut open, &mut walled] {
        yard.bots.herd[1].yaw = PI;
    }

    // Act
    open.run(0.2, |_| false);
    let at_once = open.shots();
    open.run(6.0, |_| false);
    walled.run(3.0, |_| false);

    // Assert
    assert_eq!((at_once, walled.shots()), (0, 0));
    assert!(open.shots() > 5, "{}", open.shots());
}

#[test]
fn bot_hears_a_shot_nearby_and_a_quiet_one_only_beside() {
    // Arrange
    let mut yard = Yard::armed(Field::vacant(WIDTH), &[at(150.0, 150.0), at(150.0, 180.0)]);
    let shot = |quiet| Shot {
        weapon: Weapon::Rifle,
        caliber: Caliber::Own,
        barrel: Barrel::Usual,
        quiet,
        rays: Vec::new(),
    };
    let zone = yard.zone.clone();
    let view = View {
        now: 5000.0,
        flight: Flight {
            x: 0.0,
            y: 0.0,
            height: 0.0,
            vx: 0.0,
            vy: 0.0,
            since: 0.0,
            until: 0.0,
        },
        circle: zone.from.clone(),
        zone,
        cars: &[],
        people: Vec::new(),
    };
    let alerted = |yard: &Yard| [1, 2].map(|id| yard.bot(id).alert.is_some());

    // Act
    yard.bots.hear(&view, HUMAN, at(150.0, 140.0), &shot(true));
    let after_quiet = alerted(&yard);
    yard.bots.hear(&view, HUMAN, at(150.0, 140.0), &shot(false));

    // Assert
    assert_eq!((after_quiet, alerted(&yard)), ([true, false], [true, true]));
}

#[test]
fn bot_flies_falls_glides_and_lands_on_its_feet() {
    // Arrange
    let mut yard = Yard::new(Field::vacant(WIDTH), &[], &[at(0.0, 0.0)]);
    yard.bots.herd[0].mode = Mode::Plane;
    yard.zone.stage = 0;

    // Act
    let landed = yard.run(60.0, |yard| yard.bot(1).mode == Mode::Walk);

    // Assert
    let mut modes = Vec::from_iter(yard.acts.iter().filter_map(|act| match act {
        Act::Travel(_, motion) => Some(motion.mode),
        _ => None,
    }));
    modes.dedup();
    assert!(landed);
    assert_eq!(modes, [Mode::Plane, Mode::Fall, Mode::Glide, Mode::Walk]);
    assert!(yard.bots.place.ground.is_open(yard.bot(1).place));
}

/// Улица с юга на север и бот на ней, которому надо в круг на другом конце.
fn street() -> Yard {
    let field = Field::vacant(400).with_street(&[at(300.0, 30.0), at(300.0, 300.0), at(300.0, 570.0)]);
    let mut yard = Yard::armed(field, &[at(306.0, 60.0)]).with_car(at(302.0, 66.0), 0.0);
    yard.zone = Zone {
        since: 0.0,
        until: 60_000.0,
        ..calm(&circle(300.0, 520.0, 40.0))
    };
    yard
}

#[test]
fn bot_drives_to_a_distant_circle_and_steps_out_there() {
    // Arrange
    let mut yard = street();

    // Act
    let drove = yard.run(20.0, |yard| yard.bot(1).mode == Mode::Car);
    let arrived = yard.run(45.0, |yard| yard.bot(1).mode == Mode::Walk);

    // Assert
    let car = &yard.cars[0];
    assert!(drove && arrived);
    assert_eq!(car.driver, 0);
    assert!(car.y > 440.0, "{}", car.y);
    assert!((1.5..6.0).contains(&yard.bot(1).place.away(car.into())));
}

#[test]
fn bot_goes_on_foot_when_the_car_is_taken_and_returns_a_late_one() {
    // Arrange
    let mut yard = street();
    yard.run(20.0, |yard| yard.bot(1).car.is_some());

    // Act
    yard.cars[0].driver = HUMAN;
    yard.run(3.0, |_| false);
    let walks = (yard.bot(1).mode, yard.bot(1).car);
    yard.cars[0].driver = 1;
    yard.run(0.1, |_| false);

    // Assert
    assert_eq!(walks, (Mode::Walk, None));
    assert_eq!((yard.bot(1).mode, yard.cars[0].driver), (Mode::Walk, 0));
}

#[test]
fn rammed_car_of_a_bot_is_pushed_aside() {
    // Arrange
    let mut yard = street();
    yard.run(20.0, |yard| yard.bot(1).mode == Mode::Car);
    let before = yard.bot(1).place.x;

    // Act
    yard.bots.shove(&Rammed {
        by: HUMAN,
        car: 0,
        target: 1,
        officer: 0,
        x: 9.0,
        y: 0.0,
        spin: 0.0,
    });
    yard.run(0.3, |_| false);

    // Assert
    assert!(yard.bot(1).place.x > before + 0.5);
}

#[test]
fn bold_driver_runs_a_person_over_but_not_through_a_house() {
    let ram = |field: Field, place: Point| {
        // Arrange
        let mut yard = street();
        yard.bots.place.ground = Ground::new(field);
        yard.bots.herd[0].character = Bot::new(2, &mut Dice::new(1)).character;
        yard.run(20.0, |yard| yard.bot(1).mode == Mode::Car);
        yard.zone.from = circle(300.0, 300.0, 300.0);
        yard.human = Some(person(place));

        // Act
        yard.run(10.0, |yard| yard.bot(1).place.away(place) < 3.0)
    };

    // Assert
    let house = Field::vacant(400).with_house(at(310.0, 60.0), at(316.0, 160.0));
    assert!(ram(Field::vacant(400), at(325.0, 110.0)));
    assert!(!ram(house, at(325.0, 110.0)));
}

#[test]
fn armed_bot_leaves_the_crate_to_an_unarmed_neighbor() {
    // Arrange
    let field = Field::vacant(WIDTH).with_crate(0, at(150.0, 180.0));
    let mut yard = Yard::new(field, &[guns(Weapon::Barrett)], &[at(150.0, 150.0), at(100.0, 100.0)]);
    yard.bots.herd[0].collect(&guns(Weapon::Pistol), -1000.0);

    // Act
    let mut wanted = [false; 2];
    for _ in 0..60 {
        yard.run(0.05, |_| false);
        for (index, wants) in wanted.iter_mut().enumerate() {
            let goal = yard.bots.herd[index].goal;
            *wants |= matches!(
                goal,
                Some(Goal {
                    kind: Kind::Crate(1),
                    ..
                })
            );
        }
    }

    // Assert
    assert_eq!(wanted, [false, true]);
}

#[test]
fn dead_bot_does_nothing() {
    // Arrange
    let mut yard = Yard::armed(Field::vacant(WIDTH), &[at(150.0, 140.0), at(150.0, 160.0)]);

    // Act
    yard.bots.drop(1);
    yard.run(2.0, |_| false);

    // Assert
    assert!(yard.acts.iter().all(|act| matches!(act, Act::Travel(2, _))));
}

#[test]
fn walker_facing_the_side_of_a_parked_car_gets_past_it() {
    // Arrange
    let field = Field::vacant(WIDTH).with_still(at(150.0, 150.0), FRAC_PI_2);
    let mut yard = Yard::armed(field, &[at(148.2, 145.0)]);
    let mut bot = yard.bots.herd.remove(0);
    bot.path = vec![at(151.5, 200.0)];

    // Act
    for _ in 0..200 {
        let scene = &yard.scene();
        let ground = &yard.bots.place.ground;
        Walk { ground, scene }.follow(&mut bot, 5.0, 0.05);
    }

    // Assert
    assert!(bot.place.y > 160.0, "{:?}", bot.place);
}

#[test]
fn walker_wedged_between_a_house_and_a_car_gets_out() {
    // Arrange
    let field = Field::vacant(WIDTH).with_house(at(140.0, 146.0), at(148.5, 160.0));
    let mut yard = Yard::armed(field, &[at(149.3, 145.0)]).with_car(at(151.0, 147.0), 0.0);
    let mut bot = yard.bots.herd.remove(0);
    bot.path = vec![at(149.3, 200.0)];

    // Act
    for _ in 0..200 {
        let scene = &yard.scene();
        let ground = &yard.bots.place.ground;
        Walk { ground, scene }.follow(&mut bot, 5.0, 0.05);
    }

    // Assert
    assert!(bot.place.y > 160.0, "{:?}", bot.place);
}

#[test]
fn bot_who_cannot_reach_the_car_goes_to_the_circle_on_foot() {
    // Arrange
    let field = Field::vacant(400)
        .with_street(&[at(300.0, 30.0), at(300.0, 300.0), at(300.0, 570.0)])
        .with_house(at(270.0, 34.0), at(330.0, 36.0))
        .with_house(at(270.0, 94.0), at(330.0, 96.0))
        .with_house(at(270.0, 34.0), at(272.0, 96.0))
        .with_house(at(328.0, 34.0), at(330.0, 96.0));
    let mut yard = Yard::armed(field, &[at(335.0, 60.0)]).with_car(at(302.0, 66.0), 0.0);
    yard.zone = street().zone;

    // Act
    let wanted = yard.run(20.0, |yard| yard.bot(1).car.is_some());
    let walked = yard.run(20.0, |yard| yard.bot(1).place.y > 120.0);

    // Assert
    assert!(wanted && walked, "{:?}", yard.bot(1).place);
}

#[test]
fn bot_who_lost_the_car_far_from_the_circle_still_gets_there_on_foot() {
    // Arrange
    let mut yard = street();
    yard.bots.herd[0].walks = f64::INFINITY;
    yard.run(1.0, |_| false);
    let place = yard.bot(1).place;
    let bot = &mut yard.bots.herd[0];
    (bot.path, bot.walks) = (Vec::new(), 0.0);
    yard.bots.paths.ask(1, place, at(-500.0, -500.0));

    // Act
    let walked = yard.run(10.0, |yard| yard.bot(1).place.y > 90.0);

    // Assert
    assert!(walked && yard.bot(1).mode == Mode::Walk, "{:?}", yard.bot(1).place);
}
