//! Полторы тысячи кадров полёта со стрельбой, чужими выстрелами и крушениями: всё, что услышал и увидел город, как в старой игре.

use play::health::PlayerBody;
use play::jet::{Flight, Jet, JetEvent, Stick};
use play::net::Movement;
use play::net::peers::Peer;
use play::net::protocol::{Caliber, Fired, Mode, Ray, ServerMessage, Weapon};
use shared::digest::{Dice, Digest};
use shared::js::{cos, sin};
use shared::math::{Mat4, Vec3};
use shared::motion::PlayerMode;
use shared::random::SeededRandom;
use shared::view::CameraMatrices;
use sound::engines::Mix;

use crate::support::{REFERENCE, peer};
use crate::town::{Note, Town};

const SILENCE: Mix = Mix { level: 0.0, tone: 300.0, pan: 0.0, flap: 0.0 };

/// Голос двигателя в старой игре: заводится, когда его слышно, и через полторы секунды тишины убирается.
#[derive(Default)]
struct Voice {
    is_on: bool,
    quiet: f64,
}

impl Voice {
    fn step(&mut self, mix: Option<Mix>, dt: f64, town: &mut Town) {
        let audible = mix.filter(|mix| mix.level > 0.001);
        if !self.is_on && audible.is_none() {
            return;
        }
        self.is_on = true;
        self.quiet = if audible.is_some() { 0.0 } else { self.quiet + dt };
        if self.quiet > 1.5 {
            self.is_on = false;
            return;
        }
        let Mix { level, tone, pan, .. } = audible.unwrap_or(SILENCE);
        for value in [level, pan, tone, tone * 0.12, 400.0 + level * 4600.0] {
            town.note("tune", &[value]);
        }
    }
}

fn note_events(events: &[JetEvent], player: &mut PlayerBody, town: &mut Town) {
    for event in events {
        match event {
            JetEvent::Mode(mode) => player.mode = *mode,
            JetEvent::Eject { x, y, height, yaw, speed } => {
                town.note("eject", &[*x, *y, *height, *yaw, *speed]);
                player.mode = PlayerMode::Glide;
            }
            JetEvent::Say(text) => town.notes.extend([Note::Text("say".to_owned()), Note::Text((*text).to_owned())]),
            JetEvent::Crash { damage, .. } => town.note("hurt", &[*damage]),
            JetEvent::Blast { rays, is_quiet } => {
                for ray in rays {
                    town.note("ray", &[ray.x.into(), ray.y.into(), ray.height.into(), ray.target.into()]);
                }
                town.note("quiet", &[f64::from(u8::from(*is_quiet))]);
            }
        }
    }
}

fn flush(town: &mut Town, digest: &mut Digest) {
    for note in town.notes.drain(..) {
        match note {
            Note::Text(text) => {
                digest.text(&text);
            }
            Note::Values(values) => {
                for value in values {
                    digest.number(value + 0.0);
                }
            }
        }
    }
}

fn neighbors() -> [Peer; 3] {
    let jet = Movement {
        mode: Mode::Jet,
        x: 40.0,
        y: 300.0,
        height: 150.0,
        yaw: 1.0,
        pitch: 0.1,
        vx: 90.0,
        vy: 60.0,
        spin: 0.3,
        ..Movement::STILL
    };
    let walker = Movement { x: 3.0, y: 260.0, ..Movement::STILL };
    let wreck = Movement { mode: Mode::Car, y: 200.0, ..Movement::STILL };
    [peer(3, 100, jet), peer(4, 100, walker), peer(5, 0, wreck)]
}

fn near(actual: &[f64; 16], expected: &[f64]) -> bool {
    actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-9)
}

fn fly(name: &str, seed: u32) -> (String, Vec<[f64; 16]>) {
    let is_city = name == "city";
    let roof: fn(f64, f64) -> f64 =
        if is_city { |x, y| if sin(x * 0.02) * cos(y * 0.03) > 0.7 { 60.0 } else { -1.0 } } else { |_, _| -1.0 };
    let (mut town, mut player, mut jet) = (Town { roof, ..Town::default() }, PlayerBody::default(), Jet::default());
    let (mut dice, mut random, mut digest, mut voice) = (Dice::new(seed), SeededRandom::new(1), Digest::new(), Voice::default());
    let peers = neighbors();
    let (mut stick, mut now, mut cameras) = (Stick::default(), 0.0, Vec::new());
    for i in 0..1500 {
        macro_rules! flight {
            ($fire:expr) => {
                Flight {
                    town: &mut town,
                    player: &mut player,
                    random: &mut random,
                    peers: &peers,
                    is_seated: &|_| false,
                    is_dead: false,
                    is_covered: false,
                    wants_fire: $fire,
                    now,
                }
            };
        }
        if i % 500 == 0 || dice.below(400) == 0 {
            let events = jet.press(&mut flight!(false), true);
            note_events(&events, &mut player, &mut town);
        }
        if dice.below(150) == 0 {
            jet.press_view(&player, false);
        }
        if dice.below(40) == 0 {
            stick = Stick { throttle: f64::from(dice.below(3)) - 1.0, turn: dice.between(-1.2, 1.2), is_boosted: dice.below(3) == 0 };
        }
        if dice.below(30) == 0 {
            player.pitch = dice.between(-0.25, if is_city { 0.1 } else { 0.2 });
        }
        let wants_fire = dice.below(4) != 0;
        if dice.below(60) == 0 {
            let quiet = dice.below(2) == 0;
            let rays = vec![Ray { x: (player.x + 5.0) as f32, y: (player.y + 9.0) as f32, height: 4.0, target: 0, officer: 0 }];
            let fired = ServerMessage::Fired(Fired { id: 3, weapon: Weapon::Empty, caliber: Caliber::Own, quiet, rays });
            jet.receive(&fired, Some(&peers[0].place), &mut flight!(false));
        }
        let (ms, before) = (dice.between(8.0, 30.0), now);
        now += ms;
        let dt = shared::js::min(0.1, (now - before) / 1000.0);
        let (roar, events) = jet.step(&mut flight!(wants_fire), dt);
        note_events(&events, &mut player, &mut town);
        voice.step(roar.engine, dt, &mut town);
        let camera = CameraMatrices { world: Mat4::IDENTITY, projection: Mat4::IDENTITY };
        let text = jet.panel(&player, &camera, false, now).map(|panel| panel.text);
        let flown = jet.fly(&mut flight!(wants_fire), stick, ms / 1000.0);
        let flew = flown.is_some();
        note_events(&flown.unwrap_or_default(), &mut player, &mut town);
        if player.mode == PlayerMode::Glide {
            player.mode = PlayerMode::Walk;
        }
        if !flew {
            player.eye_height = 1.72;
        }
        flush(&mut town, &mut digest);
        let flag = |value: bool| f64::from(u8::from(value));
        digest.numbers(&[player.x, player.y, player.eye_height, player.yaw, player.pitch, flag(player.is_jet), flag(flew)]);
        digest.text(text.as_deref().filter(|_| flew && player.is_jet).unwrap_or(""));
        if i % 100 == 0 {
            cameras.push(jet.camera(&player, now).elements);
        }
    }
    (digest.hex(), cameras)
}

#[test]
fn fly_shoot_and_crash_as_before() {
    for (seed, name) in [(1, "sky"), (2, "city")] {
        // Act
        let (hex, cameras) = fly(name, seed);

        // Assert
        let expected = &REFERENCE["flights"][name];
        for (actual, old) in cameras.iter().zip(expected["cameras"].as_array().expect("камеры записаны")) {
            let old: Vec<f64> = old.as_array().expect("это матрица").iter().filter_map(serde_json::Value::as_f64).collect();
            assert!(near(actual, &old), "{name}: {actual:?} {old:?}");
        }
        assert_eq!(expected["digest"], hex, "{name}");
    }
}

#[test]
fn bursts_live_a_second_and_tracers_are_short() {
    // Arrange
    let mut bursts = play::jet::Bursts::default();
    let (from, to) = (Vec3::ZERO, Vec3::new(9.0, 0.0, 0.0));
    bursts.add(from, to, true, 0.0);
    bursts.add(from, to, false, 0.0);
    bursts.add(to, to, true, 0.0);

    // Act
    let counts = [100.0, 500.0, 1100.0].map(|now| bursts.instances(now).len());

    // Assert
    assert_eq!(counts, [4, 2, 0]);
}
