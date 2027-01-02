//! Шаг улиц за кадр.

use super::{Bell, Streets, TOO_HIGH, viewer_of};
use crate::pacing::Chore;
use crate::world::World;
use render::quality::Graphics;
use render::settings::Setting;
use render::stage::Stage;
use shared::math::Vec4;
use shared::motion::PlayerMode;
use world::physics::ground::{self, CityGround};
use world::physics::loose::{MovingTram, StreetCar};
use world::traffic::cars::{PlayerCar, StreetSurroundings};
use world::traffic::motorcade::MotorcadeCall;
use world::traffic::ships::Waters;
use world::traffic::street::is_road_shut;
use world::traffic::trams::{BellKind, TramSection, TramSurroundings};

/// Вода поднялась до улиц: машины останавливаются.
const STREETS_STOP: f64 = -0.2;
/// Выше этого вода уже на мостовой, и пустые улицы не заполняются.
const STREETS_FULL: f64 = 1.;
/// Обычный уровень воды ниже этого: под мостами можно ходить.
const CALM_WATER: f64 = -1.;
/// Дальше предметы трамвая не замечают.
const TRAM_TOUCH: f64 = 60.;
/// Игрок внутри: звонок слышен с такого расстояния.
const BELL_INSIDE: f64 = 9.;

/// Зовёт дело, показывая ему воду глазами капитанов.
fn with_waters<T>(ground: &CityGround, water_level: f64, work: impl FnOnce(Waters<'_>) -> T) -> T {
    let is_water = |x: f64, y: f64| {
        ground.is_water(x, y)
            && !ground.piers.contains(x, y)
            && !ground.is_water_blocked(x, y, false)
            && (water_level < CALM_WATER || ground.deck_height(x, y, 30.).is_none_or(|height| height < -5.))
    };
    let is_bridge = |x: f64, y: f64| ground.deck_height(x, y, 60.).is_some_and(|height| height > 0.5);
    work(Waters { is_water: &is_water, is_bridge: &is_bridge })
}

/// Расставляет суда по причалам.
pub fn berth(world: &mut World) {
    let World { streets, ground, outdoors, random, .. } = world;
    with_waters(ground, outdoors.flood.water_level(), |waters| streets.ships.berth_all(waters, random));
    streets.is_berthed = true;
}

/// Какую долю обычного числа машин держать.
fn density(graphics: &Graphics) -> f64 {
    let share = if graphics.economy > 0 {
        0.7
    } else if graphics.care.is_middling && !graphics.care.is_weak {
        0.65
    } else {
        1.
    };
    share * graphics.settings[Setting::Crowd] * graphics.care.crowd
}

/// Убавили людей и машин в настройках: лишние машины уходят сразу.
fn thin_out(streets: &mut Streets, crowd: f64) {
    let share = crowd / std::mem::replace(&mut streets.crowd, crowd);
    if share < 1. {
        let kept = (streets.traffic.cars().len() as f64 * share) as usize;
        while streets.traffic.cars().len() > kept {
            streets.traffic.remove(streets.traffic.cars().len() - 1);
        }
    }
}

/// Даёт потоку машин город вокруг игрока.
fn on_roads<T>(
    world: &mut World,
    density: f64,
    work: impl FnOnce(&mut world::traffic::cars::CarTraffic, &mut StreetSurroundings<'_>) -> T,
) -> T {
    let viewer = viewer_of(world);
    let World { streets, city, ground, player, car, outdoors, random, moment, platform, .. } = world;
    let Streets { traffic, standing, trams, walkers, tram_passengers, nearby, .. } = streets;
    let state = &car.vehicle.state;
    let player_car = (player.mode == PlayerMode::Car).then_some(PlayerCar {
        x: state.x,
        y: state.y,
        ground: state.ground,
        yaw: state.heading,
        speed: state.speed,
        side_speed: state.side_speed,
    });
    let raise = ground.palace_bridge.raise();
    let is_free = matches!(player.mode, PlayerMode::Walk | PlayerMode::Fly | PlayerMode::Roof | PlayerMode::Top);
    let mut around = StreetSurroundings {
        viewer,
        player_car,
        people: walkers,
        tram_passengers,
        standing_cars: standing,
        trams: &trams.trams,
        roads: nearby,
        is_road_shut: &|road| is_road_shut(city, road, raise),
        density,
        allows_motorcade: is_free && outdoors.flood.water_level() < CALM_WATER,
        sky: outdoors.day.sky(),
        time: moment.seconds % 3600.,
        clock: &mut || platform.clock.now(),
        random,
    };
    work(traffic, &mut around)
}

/// Зовёт кортеж к игроку. false: подходящей улицы рядом нет.
pub fn start_motorcade(world: &mut World, call: MotorcadeCall) -> bool {
    on_roads(world, 1., |traffic, around| traffic.start_motorcade(call, around))
}

fn step_cars(world: &mut World, stage: &mut Stage, dt: f64) {
    let graphics = &stage.scene.graphics;
    thin_out(&mut world.streets, graphics.settings[Setting::Crowd]);
    let water = world.outdoors.flood.water_level();
    let is_empty = world.streets.traffic.cars().is_empty();
    if water > STREETS_STOP && (!is_empty || water > STREETS_FULL) {
        world.streets.traffic.cars_mut().iter_mut().for_each(|car| car.speed = 0.);
        return;
    }
    if world.streets.nearby.is_empty() {
        return;
    }
    let is_riding = matches!(world.player.mode, PlayerMode::Car | PlayerMode::Tram);
    let dt = if is_riding { world.pacer.go_now(Chore::Cars, dt) } else { world.pacer.go(Chore::Cars, dt) };
    if dt <= 0. {
        return;
    }
    let news = on_roads(world, density(graphics), |traffic, around| traffic.step(dt, around));
    world.streets.siren = news.siren;
    if news.is_passing_by {
        world.screen.say("Кортеж. Весь город подождёт", world.moment.now);
    }
    let [x, z, tail_x, tail_z] = world.streets.traffic.motorcade_lights();
    stage.scene.shared.sirens.set(Vec4::new(x, z, tail_x, tail_z));
}

fn step_trams(world: &mut World, dt: f64) {
    let World { streets, city, ground, player, outdoors, random, moment, screen, .. } = world;
    let Streets { trams, traffic, signals, bells, .. } = streets;
    if outdoors.flood_news.loses_tram {
        trams.trams.retain(|tram| !tram.has_player);
    }
    let at = [player.x, player.y];
    let rung = trams.step(
        if outdoors.flood.water_level() > 0. { 0. } else { dt },
        &mut TramSurroundings {
            city,
            player: at,
            is_player_in_the_way: player.mode == PlayerMode::Walk,
            signals: &signals.posts,
            time: moment.seconds % 3600.,
            block_distance: &|tram| traffic.tram_block_distance(tram),
            is_free: &|x, y| traffic.is_spot_free(x, y),
            ground_height: &mut |x, y, level| ground.height(x, y, level),
            random,
        },
    );
    for bell in rung {
        let Some(tram) = trams.get(bell.tram) else { continue };
        let Some(place) = tram.place else { continue };
        let here = [place.x, place.y];
        let (at, distance) = if tram.has_player { (at, BELL_INSIDE) } else { (here, place.distance) };
        bells.push(Bell { at, distance, kind: bell.kind });
        if bell.kind == BellKind::Doors {
            let street = ground.street_name(here[0], here[1], 60.).map_or(String::new(), |name| format!(": {name}"));
            screen.say(format!("Остановка{street}"), moment.now);
        }
    }
}

fn step_ships(world: &mut World, dt: f64) {
    if !world.streets.is_berthed {
        berth(world);
    }
    let World { streets, ground, player, outdoors, random, .. } = world;
    with_waters(ground, outdoors.flood.water_level(), |waters| streets.ships.step(dt, [player.x, player.y], waters, random));
    streets.ships.is_icy = outdoors.day.sky().winter > 0.6;
}

pub fn step(world: &mut World, stage: &mut Stage, dt: f64) {
    if world.launch.is_battle {
        // бой идёт в пустом городе: из машин на улицах только стоящие
        if world.streets.is_berthed || !world.streets.traffic.cars().is_empty() {
            world.streets.empty();
        }
        return;
    }
    if world.player.eye_height > TOO_HIGH {
        return;
    }
    step_cars(world, stage, dt);
    if !matches!(world.player.mode, PlayerMode::Intro | PlayerMode::Sub) {
        step_trams(world, dt);
        step_ships(world, dt);
    }
}

/// Говорит предметам на улице, кто их заденет.
pub fn tell_props(world: &mut World) {
    let World { streets, props, .. } = world;
    let passing = &mut props.passing;
    let standing = streets.standing.iter().filter(|(_, car)| car.is_shown);
    let touchable = standing.map(|(_, car)| StreetCar {
        x: car.x,
        y: car.y,
        yaw: car.yaw,
        speed: 0.,
        height: car.z,
        is_bus: false,
        has_alarm: car.lit == 0.,
    });
    passing.standing_cars = touchable.collect();
    let moving = streets.traffic.cars().iter().map(|car| StreetCar {
        x: car.x,
        y: car.y,
        yaw: car.yaw,
        speed: car.speed,
        height: car.z,
        is_bus: car.is_bus,
        has_alarm: false,
    });
    passing.cars = moving.collect();
    let near = streets.trams.trams.iter().filter_map(|tram| Some((tram, tram.place?)));
    passing.trams = near
        .filter(|(_, place)| place.distance < TRAM_TOUCH)
        .map(|(tram, place)| {
            let section = |section: TramSection| ground::TramSection { x: section.x, y: section.y, heading: section.yaw };
            MovingTram {
                sections: place.sections.map(section).to_vec(),
                height: tram.height.unwrap_or(0.),
                speed: tram.speed,
                distance: place.distance,
            }
        })
        .collect();
}
