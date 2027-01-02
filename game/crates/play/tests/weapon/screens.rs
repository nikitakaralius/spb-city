//! Верстак и меню рюкзака: раскладка, движение оружия при осмотре, значки, место меню на экране.

use play::weapon::bench::{BenchMotion, ICON, Picture, bench_icons, lay_out, nearest_tile, scale_for};
use play::weapon::far_shot::{closeness_of, direction_to, loudness_at, tone_at};
use play::weapon::icons::icon;
use play::weapon::input::{Button, Key};
use play::weapon::modules::{Modules, rack};
use play::weapon::names::{OptionName, Slot, WeaponName};
use play::weapon::projection::{Placing, Size};
use play::weapon::search::{CellKind, MenuCell, Plane, cell_at, lay_out_menu, matrix_of, menu_scale};
use play::weapon::volley::power_at;
use shared::digest::{Dice, Digest};

use crate::golden::golden;
use crate::models::MODELS;
use crate::rig::{Rig, Town};
use crate::support::{camera, flag, matches_reference, vector};

fn screen(dice: &mut Dice) -> Size {
    Size { width: dice.between(320.0, 2600.0), height: dice.between(320.0, 1500.0) }
}

fn bench_layout() -> Digest {
    let (mut digest, mut dice) = (Digest::new(), Dice::new(101));
    for name in WeaponName::ALL {
        for _ in 0..12 {
            let screen = screen(&mut dice);
            let tiles = lay_out(rack(*name), screen);
            digest.number(scale_for(screen));
            for tile in &tiles {
                digest.text(tile.slot.key()).text(tile.option.key()).numbers(&[tile.x, tile.y]);
            }
            for _ in 0..20 {
                let near = nearest_tile(&tiles, [dice.between(-700.0, 700.0), dice.between(-400.0, 400.0)]);
                digest.text(&near.map_or(String::new(), |tile| format!("{} {}", tile.slot.key(), tile.option.key())));
            }
        }
    }
    digest
}

fn bench_motion() -> Digest {
    let (mut digest, mut dice) = (Digest::new(), Dice::new(102));
    let (mut motion, mut is_open) = (BenchMotion::default(), false);
    for _ in 0..4000 {
        is_open ^= dice.below(80) == 0;
        let dt = dice.between(0.004, 0.05);
        motion.step(dt, is_open, [dice.between(-1.0, 1.0), dice.between(-1.0, 1.0)]);
        let carried = Placing { shift: vector(&mut dice, 1.0), turn: vector(&mut dice, 1.0) };
        let Placing { shift, turn } = motion.place(carried, dice.unit());
        digest.numbers(&[shift.to_array(), turn.to_array()].concat());
    }
    digest
}

fn bench_pictures(name: WeaponName) -> Digest {
    let mut digest = Digest::new();
    let icons = bench_icons(name, &Modules::default(), &MODELS.parts(name));
    for (&slot, _) in rack(name) {
        let row: Vec<&Option<Picture>> = icons.iter().filter(|((own, _), _)| *own == slot).map(|(_, picture)| picture).collect();
        digest.numbers(&row.iter().map(|picture| flag(picture.is_some())).collect::<Vec<_>>());
        for face in row.iter().filter_map(|picture| picture.as_ref()).flat_map(|picture| &picture.faces) {
            let [a, b, c] = face.corners;
            digest.numbers(&[a[0], a[1], b[0], b[1], c[0], c[1], face.tone]);
        }
    }
    digest
}

fn cell_text(cell: Option<&MenuCell>) -> String {
    match cell.map(|cell| cell.kind) {
        Some(CellKind::Thing(index)) => format!("thing {index}"),
        Some(CellKind::All) => "all -1".to_owned(),
        Some(CellKind::Close) => "close -1".to_owned(),
        None => String::new(),
    }
}

fn search_layout() -> Digest {
    let (mut digest, mut dice) = (Digest::new(), Dice::new(103));
    let sizes = (0..5).flat_map(|guns| (usize::from(guns == 0)..14).flat_map(move |small| [(guns, small, false), (guns, small, true)]));
    for (guns, small, is_narrow) in sizes {
        let layout = lay_out_menu(guns, small, is_narrow);
        digest.numbers(&[layout.size.width, layout.size.height, menu_scale(layout.size, screen(&mut dice))]);
        for cell in &layout.cells {
            let (kind, index) = match cell.kind {
                CellKind::Thing(index) => ("thing", index as f64),
                CellKind::All => ("all", -1.0),
                CellKind::Close => ("close", -1.0),
            };
            digest.text(kind).numbers(&[index, cell.x, cell.y, cell.size.width, cell.size.height]);
        }
        for _ in 0..20 {
            let at = [dice.between(-60.0, layout.size.width + 60.0), dice.between(-60.0, layout.size.height + 60.0)];
            digest.text(&cell_text(cell_at(&layout, at)));
        }
    }
    digest
}

fn search_matrix() -> Digest {
    let (mut digest, mut dice) = (Digest::new(), Dice::new(104));
    for _ in 0..300 {
        let camera = camera(&mut dice);
        let plane = Plane { corner: vector(&mut dice, 60.0), right: vector(&mut dice, 0.01), down: vector(&mut dice, 0.01) };
        digest.numbers(&matrix_of(&camera, &plane, screen(&mut dice)));
    }
    digest
}

#[test]
fn bench_and_search_random_screens_match_old_game() {
    // Arrange
    let pictures = WeaponName::ALL.iter().map(|&name| (format!("bench-pictures-{}", name.key()), bench_pictures(name)));

    // Act
    let digests = [
        ("bench-layout", bench_layout()),
        ("bench-motion", bench_motion()),
        ("search-layout", search_layout()),
        ("search-matrix", search_matrix()),
    ];

    // Assert
    matches_reference("screens", digests.into_iter().map(|(name, digest)| (name.to_owned(), digest)).chain(pictures));
}

#[test]
fn far_shot_random_places_sound_as_before() {
    // Arrange
    let (mut digest, mut dice) = (Digest::new(), Dice::new(105));

    // Act
    for _ in 0..2000 {
        let (from, to, ear) = (vector(&mut dice, 40.0), vector(&mut dice, 40.0), vector(&mut dice, 10.0));
        let distance = dice.between(0.0, 900.0);
        let way = direction_to(from, to);
        digest.numbers(&[closeness_of(from, to, ear), loudness_at(distance), tone_at(distance), way.x, way.y, way.z]);
        for name in WeaponName::ALL {
            digest.number(power_at(distance, play::weapon::catalog::weapon(*name).falloff));
        }
    }

    // Assert
    matches_reference("shots", [("far".to_owned(), digest)]);
}

#[test]
fn icon_every_weapon_is_as_before() {
    // Arrange
    let expected = &golden("weapon/weapon-texts")["icons"];

    // Act
    let actual: serde_json::Map<_, _> = WeaponName::ALL.iter().map(|&name| (name.key().to_owned(), icon(name).into())).collect();

    // Assert
    assert_eq!(&serde_json::Value::from(actual), expected);
}

fn inspected() -> Rig {
    let mut rig = Rig::armed(WeaponName::Rifle, Town::default());
    rig.key(Key::Inspect);
    rig
}

/// Ведёт курсор на плитку и нажимает.
fn choose(rig: &mut Rig, slot: Slot, option: OptionName) {
    let screen = rig.sight.screen;
    let tiles = lay_out(rack(WeaponName::Rifle), screen);
    let tile = tiles.iter().find(|tile| tile.slot == slot && tile.option == option).expect("такая плитка есть");
    rig.act(|gun, moment| {
        gun.move_pointer(moment, [-5000.0, -5000.0]);
        gun.move_pointer(moment, [screen.width / 2.0 + tile.x, screen.height / 2.0 + tile.y]);
    });
    rig.click();
}

#[test]
fn inspect_key_held_closes_and_tapped_stays() {
    // Arrange
    let (mut held, mut tapped) = (inspected(), inspected());

    // Act
    held.click();
    held.seconds(0.5);
    let during = (held.gun.bench.is_open(), held.gun.look_speed(&held.player), held.gun.shots());
    held.key_up(Key::Inspect);
    tapped.frames(3);
    tapped.key_up(Key::Inspect);

    // Assert
    assert_eq!(during, (true, 0.0, 0));
    assert_eq!((held.gun.bench.is_open(), held.gun.look_speed(&held.player)), (false, 1.0));
    assert!(tapped.gun.bench.is_open());
}

#[test]
fn inspect_aim_pressed_closes_and_aims() {
    // Arrange
    let mut rig = inspected();

    // Act
    rig.press(Button::Aim);
    rig.seconds(1.0);

    // Assert
    assert!(!rig.gun.bench.is_open());
    assert!((0.01..0.9).contains(&rig.gun.look_speed(&rig.player)));
}

#[test]
fn choose_short_magazine_instead_of_long_keeps_all_rounds() {
    // Arrange
    let mut rig = Rig::armed(WeaponName::Rifle, Town::default());
    rig.gun.modules.fit(WeaponName::Rifle, Slot::Magazine, OptionName::Long);
    rig.key(Key::Inspect);

    // Act
    choose(&mut rig, Slot::Magazine, OptionName::Short);

    // Assert
    let rounds = rig.gun.arsenal.rounds(WeaponName::Rifle);
    assert_eq!((rounds.loaded, rounds.reserve), (20, 130));
    assert_eq!(rig.steps(), [play::weapon::names::GunStep::MagazineIn]);
}

#[test]
fn shoot_suppressor_and_heavy_magazine_tell_server() {
    // Arrange
    let mut rig = inspected();
    choose(&mut rig, Slot::Muzzle, OptionName::Suppressor);
    choose(&mut rig, Slot::Magazine, OptionName::Heavy);
    rig.seconds(1.0);
    rig.key(Key::Inspect);
    rig.seconds(0.5);

    // Act
    rig.press(Button::Fire);
    rig.seconds(1.5);
    rig.lift(Button::Fire);

    // Assert
    let reports = rig.gun.take_reports();
    assert_eq!(rig.gun.arsenal.rounds(WeaponName::Rifle).loaded, 9);
    assert_eq!(reports.len(), 1);
    assert_eq!((reports[0].is_quiet, reports[0].caliber), (true, Some(play::weapon::names::Caliber::Heavy)));
}

#[test]
fn bench_view_opened_names_every_row_and_marks_fitted() {
    // Arrange
    let mut rig = inspected();
    rig.seconds(0.6);

    // Act
    let view = rig.gun.bench_view(&rig.sight).expect("верстак открыт");

    // Assert
    let rows = rack(WeaponName::Rifle);
    assert_eq!(view.rows.len(), rows.len());
    assert_eq!(view.tiles.len(), rows.values().map(|row| row.options.len()).sum::<usize>());
    assert_eq!(
        view.tiles.iter().filter(|tile| tile.is_fitted).count() + rows.len() - view.rows.iter().filter(|row| row.line.is_some()).count(),
        rows.len()
    );
    assert_eq!((ICON.width, view.scale), (116.0, 1.0));
}
