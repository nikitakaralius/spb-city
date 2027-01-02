//! Игрок на экране: здоровье, силы, крюк, надписи и просьбы из меню и с карты.

use super::keys::request_mode;
use super::{News, Player, act};
use crate::screen::command::Command;
use crate::screen::map::addresses::Stand;
use crate::screen::map::search::CityEvent;
use crate::screen::shown::Health;
use crate::world::World;
use play::health::feet::FeetEvent;
use shared::motion::PlayerMode;
use world::player::{self, Arrival, PlayerEvent};

fn move_to(world: &mut World, arrival: Arrival) {
    world.player.body.jump_to(arrival);
}

fn obey(world: &mut World, command: Command) {
    match command {
        Command::Jump(at) => {
            let keeps_flying = world.player.mode == PlayerMode::Fly;
            move_to(world, Arrival::Map { at, keeps_flying });
        }
        Command::Stand(Stand { at, yaw, pitch }) => {
            let [yaw_degrees, pitch_degrees] = [yaw, pitch].map(f64::to_degrees);
            move_to(world, Arrival::Scene { at, yaw_degrees, pitch_degrees, roof: None });
        }
        Command::Ride { name, at } => {
            act(world, 0., player::Input::default(), |body, moment| body.ride_metro(moment, &name, at));
        }
        Command::Mode(mode) => {
            let action = match mode {
                PlayerMode::Fly => "fly",
                PlayerMode::Boat => "boat",
                PlayerMode::Car => "car",
                _ => "walk",
            };
            request_mode(world, action, mode);
        }
        Command::Event(CityEvent::Colonnade) => {
            act(world, 0., player::Input::default(), |body, moment| body.climb_colonnade(moment, 322.));
        }
        _ => {}
    }
}

fn tell(world: &mut World) {
    let World { player, screen, moment, .. } = world;
    for news in &player.news {
        match news {
            News::Moved(PlayerEvent::Say(words)) => screen.say(words.as_str(), moment.now),
            News::Moved(PlayerEvent::JumpHint(words)) => screen.say(format!("Пробел{words}"), moment.now),
            News::Moved(PlayerEvent::ToastHidden) => screen.hide_words(),
            News::Moved(PlayerEvent::SightLabels(are_on)) => screen.show_sight_labels(*are_on),
            News::Feet(FeetEvent::Say(words)) => screen.say(*words, moment.now),
            _ => {}
        }
    }
}

impl Player {
    /// Исполняет просьбы из меню и кладёт на экран всё, что видно о самом игроке.
    pub fn report(world: &mut World) {
        let is_mine = |command: &Command| {
            let is_mine = matches!(
                command,
                Command::Jump(_) | Command::Stand(_) | Command::Ride { .. } | Command::Mode(_) | Command::Event(CityEvent::Colonnade)
            );
            is_mine.then(|| command.clone())
        };
        while let Some(command) = world.screen.take(is_mine) {
            obey(world, command);
        }
        tell(world);

        let World { player, screen, moment, window, launch, .. } = world;
        let (body, scene) = (player.as_body(), player.scene());
        let stamina = player.feet.stamina_bar(&body, &scene).is_shown.then(|| *player.feet.stamina());
        screen.shown.health = Some(Health::of(&player.health.screen(), stamina));
        screen.shown.rope = player.feet.grapple().rope(screen.camera(), window.width, window.height);
        screen.shown.grapple = player.feet.grapple_label(&body, &scene, moment.now);
        screen.shown.action = player.nearby.action.filter(|_| !launch.is_battle).map(|action| action.label());
        screen.shown.is_outside = player.edge.is_outside();
    }
}
