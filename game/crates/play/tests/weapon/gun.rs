//! Оружие целиком: кадры, выстрелы и отдача такие же, как в старой игре.

use play::shots::{BodyId, Instance, LooseThing, SolidCar};
use play::weapon::input::{Button, Key};
use play::weapon::magazine::Rounds;
use play::weapon::names::{GunStep, Part, WeaponName};
use play::weapon::picture::{DrawnPart, GunDraw, Picture, SpriteKind};
use play::weapon::quads::Sprite;
use play::weapon::sprint::ShiftKey;
use serde_json::{Value, json};
use shared::math::Vec3;

use crate::golden::{golden, list, matches_golden, same};
use crate::rig::{Rig, Town, man, mesh_name, sight};

type Act = fn(&mut Rig);

const NAMES: [WeaponName; 3] = [WeaponName::Pistol, WeaponName::Rifle, WeaponName::Shotgun];

fn solids(picture: &Picture) -> Value {
    let record = |draw: &GunDraw| {
        let GunDraw::Part(DrawnPart { weapon, part, held, place }) = draw else { return None };
        let mesh = mesh_name(*weapon, *part)?;
        let (offset, turn) = (list(held.shift), list(held.turn));
        let (shift, twist, pivot) = (list(place.shift), list(place.turn), list(place.pivot));
        Some(json!({ "mesh": mesh, "offset": offset, "turn": turn, "shift": shift, "twist": twist, "pivot": pivot }))
    };
    picture.draws.iter().filter_map(record).collect()
}

/// Записывает, где детали оружия, раз в `every` кадров.
fn film(rig: &mut Rig, count: usize, every: usize, mut before: impl FnMut(&mut Rig)) -> Value {
    let frames = (0..count).filter_map(|i| {
        before(rig);
        let picture = rig.picture();
        (i % every == 0).then(|| solids(&picture))
    });
    frames.collect()
}

fn walk(rig: &mut Rig, speed: f64) {
    rig.player.look.y += speed / 60.0;
    rig.player.phase += speed / 30.0;
}

fn run(rig: &mut Rig) {
    let now = rig.now;
    rig.gun.ask_run(now, &rig.player, true, 1.0);
}

fn for_each_name(check: impl Fn(WeaponName)) {
    NAMES.into_iter().for_each(check);
}

fn matches(kind: &str, name: WeaponName, actual: &Value) {
    matches_golden(&format!("weapon/weapon-{kind}-{}", name.key()), actual);
}

#[test]
fn raise_every_weapon_as_before() {
    for_each_name(|name| {
        // Arrange
        let other = if name == WeaponName::Pistol { WeaponName::Rifle } else { WeaponName::Pistol };
        let mut rig = Rig::armed(other, Town::default());
        rig.select(name);

        // Act
        let path = film(&mut rig, 48, 6, |_| ());

        // Assert
        matches("raise", name, &path);
    });
}

#[test]
fn walk_every_weapon_as_before() {
    for_each_name(|name| {
        // Arrange
        let mut rig = Rig::armed(name, Town::default());

        // Act
        let path = film(&mut rig, 60, 6, |rig| {
            walk(rig, 4.0);
            rig.player.look.yaw += 0.03;
            rig.player.look.pitch += 0.01;
        });

        // Assert
        matches("walk", name, &path);
    });
}

#[test]
fn aim_every_weapon_as_before() {
    for_each_name(|name| {
        // Arrange
        let mut rig = Rig::armed(name, Town::default());
        rig.press(Button::Aim);

        // Act
        let path = film(&mut rig, 30, 3, |_| ());

        // Assert
        matches("aim", name, &path);
    });
}

#[test]
fn recoil_hip_and_aimed_as_before() {
    for_each_name(|name| {
        // Arrange
        let (mut hip, mut aimed) = (Rig::armed(name, Town::default()), Rig::armed(name, Town::default()));
        hip.press(Button::Fire);
        aimed.press(Button::Aim);
        aimed.seconds(1.0);
        aimed.press(Button::Fire);

        // Act
        let paths = [film(&mut hip, 60, 3, |_| ()), film(&mut aimed, 45, 3, |_| ())];

        // Assert
        matches("recoil", name, &paths[0]);
        matches("recoil-aimed", name, &paths[1]);
    });
}

#[test]
fn run_and_sprint_every_weapon_as_before() {
    for_each_name(|name| {
        // Arrange
        let (mut slow, mut fast) = (Rig::armed(name, Town::default()), Rig::armed(name, Town::default()));
        for _ in 0..2 {
            fast.key(Key::Shift(ShiftKey::Left));
            fast.frames(2);
        }

        // Act
        let paths = [(&mut slow, 7.0), (&mut fast, 9.0)].map(|(rig, speed)| {
            film(rig, 60, 6, |rig| {
                run(rig);
                walk(rig, speed);
            })
        });

        // Assert
        matches("run", name, &paths[0]);
        matches("sprint", name, &paths[1]);
    });
}

#[test]
fn reload_partial_and_empty_as_before() {
    for_each_name(|name| {
        for (kind, loaded) in [("reload-partial", 5), ("reload-empty", 0)] {
            // Arrange
            let mut rig = Rig::armed(name, Town::default());
            *rig.gun.arsenal.rounds_mut(name) = Rounds { loaded, reserve: 2 };
            rig.act(|gun, moment| gun.reload(moment.player));

            // Act
            let path = film(&mut rig, 156, 6, |_| ());

            // Assert
            matches(kind, name, &path);
        }
    });
}

#[test]
fn shot_every_weapon_kicks_look_as_before() {
    for_each_name(|name| {
        // Arrange
        let mut rig = Rig::armed(name, Town::default());

        // Act
        rig.click();
        let path: Value = (0..60)
            .map(|_| {
                let look = json!([rig.player.look.pitch, rig.player.look.yaw]);
                rig.frames(1);
                look
            })
            .step_by(3)
            .collect();

        // Assert
        matches("kick", name, &path);
    });
}

fn sprite_record(kind: SpriteKind, sprites: &[Sprite]) -> Value {
    let (layer, uniforms, depth) = match kind {
        SpriteKind::Glow => ("glow", json!({}), false),
        SpriteKind::HiddenGlow => ("glow", json!({}), true),
        SpriteKind::SoftSmoke => ("smoke", json!({ "soft": 1 }), false),
        SpriteKind::Smoke => ("smoke", json!({ "soft": 0 }), false),
        SpriteKind::Reticle => ("reticle", json!({}), true),
        SpriteKind::Lens => ("lens", json!({}), false),
    };
    let blend = if kind == SpriteKind::Lens { Value::Null } else { json!([2048, 4096]) };
    let vertex = |sprite: &Sprite| {
        let values = sprite.map(|value| f64::from(value as f32) + 0.0);
        json!([values[..4], values[4..8], values[8..]])
    };
    let vertices: Value = sprites.iter().take(60).enumerate().filter(|(i, _)| i % 6 < 2).map(|(_, sprite)| vertex(sprite)).collect();
    json!({ "layer": layer, "count": sprites.len(), "vertices": vertices, "uniforms": uniforms, "depth": depth, "blend": blend })
}

#[test]
fn shot_every_weapon_draws_flash_smoke_and_tracers_as_before() {
    for_each_name(|name| {
        // Arrange
        let mut rig = Rig::armed(name, Town::default());
        rig.press(Button::Fire);

        // Act
        let pictures = [rig.picture(), rig.picture()];

        // Assert
        let sprites = pictures.iter().flat_map(|picture| &picture.draws).filter_map(|draw| match draw {
            GunDraw::Sprites(kind, sprites) => Some(sprite_record(*kind, sprites)),
            GunDraw::Part(_) => None,
        });
        matches("shot", name, &sprites.collect());
    });
}

fn instances(list: &[Instance]) -> Value {
    list.iter().map(|instance| json!(instance.map(|four| four.map(|value| f64::from(value as f32) + 0.0)))).collect()
}

#[test]
fn shot_every_weapon_throws_case_as_before() {
    for_each_name(|name| {
        // Arrange
        let mut rig = Rig::armed(name, Town::default());
        rig.turn_camera(0.6, 0.2);
        rig.player.look.yaw = 0.6;
        rig.click();

        // Act
        let path: Value = (0..60)
            .map(|_| {
                let shells = instances(&rig.gun.shells.instances());
                rig.frames(1);
                shells
            })
            .step_by(6)
            .collect();

        // Assert
        matches("case", name, &path);
    });
}

#[test]
fn camera_shot_aimed_and_reload_shakes_as_before() {
    let scenes: [(&str, Act); 3] = [
        ("shot", |rig| rig.press(Button::Fire)),
        ("aimed", |rig| {
            rig.press(Button::Aim);
            rig.seconds(1.0);
            rig.press(Button::Fire);
        }),
        ("reload", |rig| {
            rig.gun.arsenal.rounds_mut(WeaponName::Shotgun).loaded = 5;
            rig.act(|gun, moment| gun.reload(moment.player));
        }),
    ];
    for (name, begin) in scenes {
        // Arrange
        let mut rig = Rig::armed(WeaponName::Shotgun, Town::default());
        begin(&mut rig);

        // Act
        let path: Value = (0..60)
            .map(|_| {
                let (angles, zoom) = rig.gun.shake(&rig.player, Vec3::ZERO);
                rig.frames(1);
                json!([list(angles), 60.0 * zoom])
            })
            .step_by(3)
            .collect();

        // Assert
        matches_golden(&format!("weapon/weapon-camera-{name}"), &path);
    }
}

#[test]
fn camera_running_shakes_as_before() {
    // Arrange
    let mut rig = Rig::armed(WeaponName::Rifle, Town::default());

    // Act
    let path: Value = (0..60)
        .map(|_| {
            run(&mut rig);
            walk(&mut rig, 7.0);
            let (angles, _) = rig.gun.shake(&rig.player, Vec3::ZERO);
            rig.frames(1);
            list(angles)
        })
        .step_by(3)
        .collect();

    // Assert
    matches_golden("weapon/weapon-camera-run", &path);
}

fn frame_of(picture: &Picture) -> DrawnPart {
    let frame = picture.draws.iter().find_map(|draw| match draw {
        GunDraw::Part(part) if part.part == Part::Frame => Some(*part),
        _ => None,
    });
    frame.expect("рама нарисована")
}

#[test]
fn frame_narrow_screen_keeps_weapon_in_view() {
    // Arrange
    let mut rig = Rig::new(Town::default());
    rig.sight.screen = sight(400.0, 860.0).screen;
    rig.arm(WeaponName::Rifle);

    // Act
    let picture = rig.picture();

    // Assert
    let expected = golden("weapon/weapon-narrow");
    let actual = json!({ "lens": picture.lens, "offset": list(frame_of(&picture).held.shift), "viewport": expected["viewport"] });
    same(&actual, &expected, "weapon-narrow");
}

#[test]
fn light_camera_turned_as_before() {
    // Arrange
    let mut rig = Rig::armed(WeaponName::Pistol, Town::default());
    rig.turn_camera(0.8, 0.3);

    // Act
    let light = rig.picture().light;

    // Assert
    let actual = json!({ "sun": list(light.sun), "sunColor": list(light.sun_color), "sky": list(light.sky), "earth": list(light.earth) });
    matches_golden("weapon/weapon-light", &actual);
}

const fn thing() -> LooseThing {
    LooseThing { id: BodyId(1), place: Vec3::new(0.0, 1.72, -5.0), inverse_mass: 1.0, radius: 0.4 }
}

#[test]
fn shot_at_everything_throws_particles_as_before() {
    let targets = [
        ("wall", Town { roof: |_, y| if y > 10.0 { 20.0 } else { -1.0 }, ..Town::default() }, 0.0),
        ("car", Town { cars: vec![SolidCar { x: 0.0, y: 10.0, yaw: 0.0, is_bus: false, remote_height: None }], ..Town::default() }, -0.08),
        ("water", Town { roof: |_, _| -9.0, water: true, ground: None, water_level: -2.2, ..Town::default() }, -0.5),
        ("ground", Town::default(), -0.5),
        ("thing", Town { things: vec![thing()], ..Town::default() }, 0.0),
        ("person", Town { men: vec![man(5.0)], ..Town::default() }, 0.0),
    ];
    for (name, town, pitch) in targets {
        // Arrange
        // Act
        let rig = Rig::shot(WeaponName::Pistol, town, pitch);

        // Assert
        matches_golden(&format!("weapon/weapon-hit-{name}"), &rig.town.log.clone().into());
    }
}

#[test]
fn shot_person_near_corner_stains_as_before() {
    // Arrange
    let town = Town { roof: |x, y| if y > 7.0 || x > 1.5 { 20.0 } else { -1.0 }, men: vec![man(5.0)], ..Town::default() };
    let mut rig = Rig::armed(WeaponName::Pistol, town);

    // Act
    rig.click();
    rig.seconds(1.0);

    // Assert
    let Town { pools, time, .. } = &rig.town;
    matches_golden("weapon/weapon-stains", &json!({ "floor": instances(&pools.floor(*time)), "walls": instances(&pools.walls(*time)) }));
}

#[test]
fn shot_every_weapon_plays_its_sound() {
    for_each_name(|name| {
        // Arrange
        let mut rig = Rig::armed(name, Town::default());

        // Act
        rig.click();

        // Assert
        assert_eq!(rig.town.heard.iter().map(|heard| (heard.step, heard.weapon)).collect::<Vec<_>>(), [(GunStep::Shot, Some(name))]);
    });
}
