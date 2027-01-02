//! Что игрок просит у улиц из меню и поиска: кортеж и поездку на трамвае.

use super::life::start_motorcade;
use crate::parts::player::act;
use crate::screen::command::Command;
use crate::screen::map::search::CityEvent;
use crate::world::World;
use shared::motion::PlayerMode;
use world::player::{self, Arrival, TRAM_CALL};
use world::traffic::motorcade::MotorcadeCall;

/// Отсюда кортеж видно лучше всего: место, курс и наклон взгляда в градусах.
const LOOKOUT: ([f64; 2], f64, f64) = ([700.8, -424.2], 106., 1.146);
/// Столько миллисекунд улицы заполняются, прежде чем пустить по ним кортеж.
const SETTLING: f64 = 700.;
/// Рядом с игроком кортеж появляется на столько метров раньше него.
const CLOSE_LEAD: f64 = 32.;
const NEARBY: &str = "Кортеж уже рядом, слышно сирену";

/// Заказанный кортеж.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Motorcade {
    #[default]
    Idle,
    /// игрока переносят туда, где он проедет
    Moving,
    /// пора выезжать, миллисекунды
    Leaves(f64),
}

fn call_motorcade(world: &mut World) {
    world.outdoors.dry();
    let call = MotorcadeCall { faces_player: true, lead_distance: CLOSE_LEAD, ..MotorcadeCall::default() };
    if matches!(world.player.mode, PlayerMode::Walk | PlayerMode::Fly) && start_motorcade(world, call) {
        world.screen.say(NEARBY, world.moment.now);
        return;
    }
    let (at, yaw_degrees, pitch_degrees) = LOOKOUT;
    world.player.body.jump_to(Arrival::Scene { at, yaw_degrees, pitch_degrees, roof: None });
    world.streets.motorcade = Motorcade::Moving;
}

fn ride_tram(world: &mut World) {
    world.outdoors.dry();
    let World { streets, city, random, .. } = world;
    let called = streets.trams.call(city, TRAM_CALL, 0., random);
    let Some(tram) = called.and_then(|id| streets.trams.get(id)).cloned() else {
        world.screen.say("Трамвай не нашёлся", world.moment.now);
        return;
    };
    act(world, 0., player::Input::default(), |body, moment| body.ride_called_tram(moment, &tram));
}

/// Исполняет просьбы и выпускает заказанный кортеж, когда улицы заполнились.
pub fn obey(world: &mut World) {
    let wanted = world.screen.take(|command| match command {
        Command::Event(event @ (CityEvent::Motorcade | CityEvent::Tram)) => Some(*event),
        _ => None,
    });
    match wanted.filter(|_| !world.launch.is_battle) {
        Some(CityEvent::Motorcade) => call_motorcade(world),
        Some(CityEvent::Tram) => ride_tram(world),
        _ => {}
    }
    if matches!(world.streets.motorcade, Motorcade::Leaves(at) if world.moment.now >= at) {
        world.streets.motorcade = Motorcade::Idle;
        start_motorcade(world, MotorcadeCall { faces_player: true, ..MotorcadeCall::default() });
        world.screen.say(NEARBY, world.moment.now);
    }
}

/// Игрока перенесли.
pub fn arrive(world: &mut World) {
    let streets = &mut world.streets;
    streets.motorcade = match streets.motorcade {
        Motorcade::Moving => Motorcade::Leaves(world.moment.now + SETTLING),
        Motorcade::Idle | Motorcade::Leaves(_) => Motorcade::Idle,
    };
}
