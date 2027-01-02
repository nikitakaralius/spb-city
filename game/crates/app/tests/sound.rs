//! Звук игры целиком: город без окна, колонок нет, всё считается в память.

mod common;

use app::input::{InputEvent, MouseButton};
use common::{Listening, key, listen, load, open};
use sound::city::Hit;
use std::time::Duration;

const PLACE: &str = "--seed 1 --at 201.375,-311.5 --look 258,0 --time 14:00 --weather clear --quality 0";

#[test]
fn step_open_street_sounds_and_mute_silences_it() {
    // Arrange
    let mut game = open(PLACE);
    load(&mut game);
    let mut ear = listen(&mut game);
    ear.play(&mut game, 60);
    std::thread::sleep(Duration::from_secs(2));

    // Act
    let street = ear.play(&mut game, 240);
    game.world.sound.city.hit(Hit::Metal, 1., 0.);
    let blow = ear.play(&mut game, 30);
    game.handle(&key("KeyV"));
    ear.play(&mut game, 60);
    let muted = ear.play(&mut game, 120);
    game.handle(&key("KeyV"));
    ear.play(&mut game, 60);
    let back = ear.play(&mut game, 120);

    // Assert
    println!("улица {street:?}, удар {blow:?}, выключен {muted:?}, снова включён {back:?}");
    assert!(street.loudness > 1e-4, "улица молчит: {street:?}");
    assert!(blow.peak > street.loudness * 2., "{blow:?}");
    assert!([street, blow, back].iter().all(|part| part.peak <= 1.));
    assert!(muted.peak < 1e-4, "{muted:?}");
    assert!(back.loudness > 1e-4, "{back:?}");
}

#[test]
fn handle_hidden_game_never_opens_speakers() {
    // Arrange
    let mut game = open(PLACE);

    // Act
    game.handle(&key("KeyW"));
    game.handle(&InputEvent::KeyUp { code: "KeyW".into() });

    // Assert
    assert!(game.world.platform.speakers.is_none());
    assert!(game.world.sound.city.context().is_none());
}

#[test]
fn step_motor_of_players_car_rises_with_gas() {
    // Arrange
    let mut game = open(PLACE);
    load(&mut game);
    let mut ear: Listening = listen(&mut game);
    ear.play(&mut game, 200);
    common::board(&mut game);
    ear.play(&mut game, 30);
    std::thread::sleep(Duration::from_secs(2));

    // Act
    let idle = ear.play(&mut game, 90);
    game.handle(&key("KeyW"));
    ear.play(&mut game, 120);
    let gas = ear.play(&mut game, 60);

    // Assert
    println!("холостой ход {idle:?}, газ {gas:?}");
    assert!(idle.loudness > 1e-3, "{idle:?}");
    assert!(gas.loudness > idle.loudness * 1.3, "{idle:?} {gas:?}");
    assert!(gas.peak <= 1.);
}

#[test]
fn step_pistol_fires_at_the_street_shots_are_heard() {
    // Arrange
    let mut game = open(PLACE);
    load(&mut game);
    let mut ear = listen(&mut game);
    ear.play(&mut game, 60);
    std::thread::sleep(Duration::from_secs(2));
    game.handle(&InputEvent::Captured(true));
    let street = ear.play(&mut game, 120);

    // Act
    game.handle(&InputEvent::MouseDown(MouseButton::Left));
    let mut loudest = street;
    for _ in 0..40 {
        let heard = ear.play(&mut game, 1);
        if heard.peak > loudest.peak {
            loudest = heard;
        }
    }
    game.handle(&InputEvent::MouseUp(MouseButton::Left));

    // Assert
    println!("улица {street:?}, громче всего {loudest:?}");
    assert!(loudest.peak > street.peak * 1.5 && loudest.peak <= 1.);
    assert!(game.world.weapon.noises.is_empty(), "звук забирает всё, что услышал");
}

#[test]
fn step_jet_roars_above_city_and_wind_stays_under_canopy() {
    // Arrange
    let mut game = open(PLACE);
    load(&mut game);
    let mut ear = listen(&mut game);
    ear.play(&mut game, 60);
    std::thread::sleep(Duration::from_secs(2));

    // Act
    let street = ear.play(&mut game, 60);
    game.handle(&key("KeyZ"));
    ear.play(&mut game, 60);
    let jet = ear.play(&mut game, 90);
    let roar = game.world.sound.hum;
    game.handle(&key("KeyZ"));
    ear.play(&mut game, 120);
    let canopy = ear.play(&mut game, 60);
    let wind = game.world.sound.hum;

    // Assert
    println!("улица {street:?}, истребитель {jet:?} {roar:?}, под куполом {canopy:?} {wind:?}");
    assert!(roar.jet.is_some() && wind.jet.is_none() && wind.wind.is_some());
    assert!(jet.loudness > canopy.loudness * 1.3 && canopy.loudness > 1e-4, "{jet:?} {canopy:?}");
    assert!(jet.peak <= 1.);
}
