//! Ящики города и боя, рюкзаки, меню обыска и колесо мыши.

use play::weapon::arsenal::Outfit;
use play::weapon::bags::LyingBag;
use play::weapon::crates::{BATTLE, CITY, Cell, CrateKind, Stock, arms_in};
use play::weapon::input::{Button, Key};
use play::weapon::loot::LootAccess;
use play::weapon::magazine::Rounds;
use play::weapon::names::{Find, OptionName, Slot, WeaponName};
use play::weapon::offers::ThingId;
use play::weapon::pack::Pack;
use play::weapon::search::CellKind;
use shared::motion::PlayerMode;

use crate::rig::{Rig, Town};

use WeaponName::{Barrett, Mp9, Pistol, Rifle, Scar, Shotgun};

fn prompt(rig: &Rig) -> Option<String> {
    rig.gun.hud.loot.as_ref().map(|line| line.text.clone())
}

fn city() -> Rig {
    Rig::with(Town { has_crates: true, ..Town::default() }, Outfit::start(), false)
}

/// Ставит игрока у ближайшего ящика с этим оружием.
fn stand_at(rig: &mut Rig, name: WeaponName) -> Cell {
    let here = [rig.player.look.x, rig.player.look.y];
    let cell = CITY.cells_around(here[0], here[1], 4).into_iter().find(|&cell| arms_in(cell) == name).expect("такой ящик рядом есть");
    let place = CITY.place_crate(&rig.town, cell).expect("место свободно");
    (rig.player.look.x, rig.player.look.y) = (place.x, place.y - 1.0);
    rig.frames(30);
    cell
}

fn take(rig: &mut Rig) -> bool {
    let is_taken = rig.key(Key::Take);
    rig.key_up(Key::Take);
    is_taken
}

#[test]
fn city_crate_offers_then_arms_at_once() {
    // Arrange
    let mut rig = city();
    stand_at(&mut rig, Shotgun);
    let offered = prompt(&rig);

    // Act
    let is_taken = take(&mut rig);
    rig.frames(1);

    // Assert
    assert_eq!((offered.as_deref(), is_taken), (Some("Дробовик"), true));
    assert_eq!((rig.gun.name(), rig.gun.arsenal.slots()), (Some(Shotgun), &[Some(Pistol), Some(Shotgun)][..]));
    assert_eq!((rig.gun.arsenal.rounds(Shotgun), prompt(&rig)), (Rounds { loaded: 7, reserve: 14 }, None));
}

#[test]
fn city_crate_server_gives_it_to_player_or_to_other() {
    for (is_own, held, text) in [(true, Rifle, None), (false, Pistol, Some("Тебя опередили"))] {
        // Arrange
        let mut rig = city();
        rig.town.has_server = true;
        let cell = stand_at(&mut rig, Rifle);

        // Act
        take(&mut rig);
        take(&mut rig);
        let before = rig.gun.name();
        for _ in 0..2 {
            rig.act(|gun, moment| gun.open_crate(moment, cell, 180_000.0, is_own));
        }
        rig.frames(1);

        // Assert
        assert_eq!((&rig.town.asked[..], before), (&[cell][..], Some(Pistol)));
        assert_eq!((rig.gun.name(), prompt(&rig).as_deref()), (Some(held), text));
    }
}

#[test]
fn city_crate_silent_server_is_asked_again_later() {
    // Arrange
    let mut rig = city();
    rig.town.has_server = true;
    stand_at(&mut rig, Rifle);
    take(&mut rig);

    // Act
    rig.seconds(1.6);
    take(&mut rig);

    // Assert
    assert_eq!(rig.town.asked.len(), 2);
}

#[test]
fn city_busy_player_takes_nothing() {
    let changes: [fn(&mut Rig); 2] = [|rig| rig.player.mode = PlayerMode::Car, |rig| rig.player.is_occupied = true];
    for change in changes {
        // Arrange
        let mut rig = city();
        stand_at(&mut rig, Rifle);

        // Act
        change(&mut rig);
        rig.frames(1);
        take(&mut rig);

        // Assert
        assert_eq!((rig.gun.arsenal.owned(), prompt(&rig), rig.gun.hud.mark), (vec![Pistol], None, None));
    }
}

/// Игрок с автоматом в руках и пистолетом за спиной сменил автомат на дробовик.
fn swap_in_city() -> Rig {
    let mut rig = city();
    stand_at(&mut rig, Rifle);
    take(&mut rig);
    *rig.gun.arsenal.rounds_mut(Rifle) = Rounds { loaded: 7, reserve: 11 };
    rig.gun.modules.fit(Rifle, Slot::Magazine, OptionName::Long);
    stand_at(&mut rig, Shotgun);
    take(&mut rig);
    rig
}

#[test]
fn city_swap_old_weapon_returns_with_rounds_and_modules() {
    // Arrange
    let mut rig = swap_in_city();
    rig.seconds(1.0);
    let (swapped, offered) = (rig.gun.arsenal.owned(), prompt(&rig));

    // Act
    take(&mut rig);
    rig.frames(1);

    // Assert
    assert_eq!((swapped, offered.as_deref()), (vec![Pistol, Shotgun], Some("M4A1 ⇄ Дробовик")));
    assert_eq!((rig.gun.arsenal.owned(), rig.gun.arsenal.rounds(Rifle)), (vec![Pistol, Rifle], Rounds { loaded: 7, reserve: 11 }));
    assert_eq!(rig.gun.modules.fitted(Rifle)[&Slot::Magazine], OptionName::Long);
    assert_eq!(rig.gun.bags.all().map(|bag| bag.pack.weapons.clone()).collect::<Vec<_>>(), [[Shotgun]]);
}

#[test]
fn city_swap_second_quick_press_does_not_swap_back() {
    // Arrange
    let mut rig = swap_in_city();
    rig.frames(5);

    // Act
    take(&mut rig);
    rig.frames(1);

    // Assert
    assert_eq!(rig.gun.arsenal.owned(), [Pistol, Shotgun]);
}

#[test]
fn city_mark_leads_to_crate_until_reserve_is_full() {
    // Arrange
    let mut rig = city();
    rig.frames(30);
    let free = rig.gun.hud.mark;
    stand_at(&mut rig, Rifle);
    take(&mut rig);

    // Act
    let marks = [29, 30].map(|reserve| {
        rig.gun.arsenal.rounds_mut(Rifle).reserve = reserve;
        rig.frames(1);
        rig.gun.hud.mark.is_some()
    });

    // Assert
    assert!(free.is_some_and(|mark| mark.distance > 2.2));
    assert_eq!(marks, [true, false]);
}

fn pack() -> Pack {
    Pack { weapons: vec![Shotgun], kits: 2, modules: vec![Find::Suppressor, Find::Long] }
}

fn bag(number: u32, pack: Pack, y: f64) -> LyingBag {
    LyingBag { number, pack, x: 0.0, y, height: 0.0 }
}

/// Бой без ящиков, у ног рюкзак.
fn battle(pack: Pack) -> Rig {
    let mut rig = Rig::with(Town::default(), Outfit::bare(), true);
    rig.gun.bags.add(bag(7, pack, 1.5));
    rig.frames(1);
    rig
}

fn give(rig: &mut Rig, names: &[WeaponName]) {
    let got = Pack { weapons: names.to_vec(), ..Pack::default() };
    rig.act(|gun, moment| gun.lift_things(moment, 0, &got, true, None));
    rig.seconds(1.0);
}

fn belongings(rig: &Rig) -> Pack {
    Pack { weapons: rig.gun.arsenal.owned(), kits: rig.gun.kits.count(), modules: rig.gun.stash.found().collect() }
}

fn left(rig: &Rig) -> Vec<Pack> {
    rig.gun.bags.all().map(|bag| bag.pack.clone()).collect()
}

fn open(rig: &mut Rig) {
    take(rig);
    rig.seconds(1.0);
}

#[test]
fn bag_many_things_opens_and_takes_nothing() {
    // Arrange
    let mut rig = battle(pack());
    let offered = prompt(&rig);

    // Act
    open(&mut rig);

    // Assert
    assert_eq!((offered.as_deref(), rig.gun.search.store()), (Some("Рюкзак"), Some(7)));
    assert_eq!((left(&rig), belongings(&rig)), (vec![pack()], Pack::default()));
}

#[test]
fn bag_second_press_takes_thing_under_cursor() {
    // Arrange
    let mut rig = battle(pack());
    open(&mut rig);

    // Act
    open(&mut rig);

    // Assert
    assert_eq!(belongings(&rig), Pack::of_weapon(Shotgun));
    assert_eq!(left(&rig), [Pack { weapons: Vec::new(), ..pack() }]);
}

#[test]
fn bag_key_held_takes_everything() {
    // Arrange
    let mut rig = battle(pack());

    // Act
    rig.key(Key::Take);
    rig.seconds(0.2);
    let early = rig.gun.search_view(&rig.sight).expect("меню открыто").held;
    rig.seconds(0.8);

    // Assert
    assert!(early > 0.0 && early < 1.0);
    assert_eq!(belongings(&rig), pack());
    assert_eq!((left(&rig).len(), rig.gun.search.store(), prompt(&rig)), (0, None, None));
}

#[test]
fn bag_key_held_keeps_own_weapons() {
    // Arrange
    let mut rig = battle(Pack { weapons: vec![Scar], ..pack() });
    give(&mut rig, &[Rifle, Pistol]);

    // Act
    rig.key(Key::Take);
    rig.seconds(1.0);

    // Assert
    assert_eq!(rig.gun.arsenal.owned(), [Rifle, Pistol]);
    assert_eq!(left(&rig), [Pack::of_weapon(Scar)]);
}

/// Ведёт курсор на плитку: сначала в угол, он всегда в одном месте.
fn point(rig: &mut Rig, kind: CellKind) {
    let view = rig.gun.search_view(&rig.sight).expect("меню открыто");
    let cell = view.cells.iter().find(|cell| cell.cell.kind == kind).expect("плитка есть").cell;
    let at = [30.0 + cell.x + cell.size.width / 2.0, 30.0 + cell.y + cell.size.height / 2.0];
    rig.act(|gun, moment| {
        gun.move_pointer(moment, [-5000.0, -5000.0]);
        gun.move_pointer(moment, at);
    });
    rig.frames(1);
}

#[test]
fn menu_click_chooses_tile_under_cursor() {
    let only = Pack::of_module(Find::Suppressor);
    for (kind, expected, is_open) in
        [(CellKind::Thing(2), only, true), (CellKind::All, pack(), false), (CellKind::Close, Pack::default(), false)]
    {
        // Arrange
        let mut rig = battle(pack());
        open(&mut rig);

        // Act
        point(&mut rig, kind);
        rig.click();
        rig.frames(1);

        // Assert
        assert_eq!((belongings(&rig), rig.gun.is_searching()), (expected, is_open));
        let gone =
            rig.gun.search_view(&rig.sight).map(|view| view.cells.iter().filter(|cell| cell.id.is_some() && cell.thing.is_none()).count());
        assert_eq!(gone, is_open.then_some(1));
    }
}

#[test]
fn menu_open_player_does_not_shoot_or_look() {
    // Arrange
    let mut rig = battle(pack());
    give(&mut rig, &[Pistol]);
    open(&mut rig);

    // Act
    rig.click();
    rig.seconds(1.0);

    // Assert
    assert_eq!((rig.gun.shots(), rig.gun.look_speed(&rig.player)), (0, 0.0));
}

#[test]
fn menu_walked_away_aimed_or_in_car_closes() {
    let acts: [fn(&mut Rig); 3] = [|rig| rig.player.look.y = -6.0, |rig| rig.press(Button::Aim), |rig| rig.player.mode = PlayerMode::Car];
    for act in acts {
        // Arrange
        let mut rig = battle(pack());
        give(&mut rig, &[Pistol]);
        open(&mut rig);
        assert!(rig.gun.is_searching());

        // Act
        act(&mut rig);
        rig.frames(2);

        // Assert
        assert_eq!((rig.gun.is_searching(), left(&rig)), (false, vec![pack()]));
    }
}

#[test]
fn menu_other_takes_things_tiles_go_empty_in_place() {
    // Arrange
    let mut rig = battle(pack());
    open(&mut rig);

    // Act
    rig.act(|gun, moment| gun.lift_things(moment, 7, &Pack { modules: Vec::new(), ..pack() }, false, None));
    rig.frames(1);

    // Assert
    let view = rig.gun.search_view(&rig.sight).expect("меню открыто");
    let ids: Vec<_> = view.cells.iter().filter(|cell| cell.thing.is_none()).filter_map(|cell| cell.id).collect();
    assert_eq!(ids, [ThingId::Weapon(Shotgun), ThingId::Medkit]);
    assert_eq!(rig.gun.search.choice(), None);
}

#[test]
fn battle_swap_asks_to_leave_weapon_and_it_returns_with_rounds() {
    // Arrange
    let mut rig = battle(Pack::of_weapon(Mp9));
    give(&mut rig, &[Rifle, Scar]);
    *rig.gun.arsenal.rounds_mut(Scar) = Rounds { loaded: 3, reserve: 9 };
    rig.town.has_server = true;

    // Act
    open(&mut rig);
    rig.act(|gun, moment| gun.lift_things(moment, 7, &Pack::of_weapon(Mp9), true, Some(Scar)));
    let (swapped, inside) = (rig.gun.arsenal.owned(), left(&rig));
    rig.seconds(1.0);
    open(&mut rig);
    rig.act(|gun, moment| gun.lift_things(moment, 7, &Pack::of_weapon(Scar), true, Some(Mp9)));

    // Assert
    let asked = [(7, Pack::of_weapon(Mp9), Some(Scar)), (7, Pack::of_weapon(Scar), Some(Mp9))];
    assert_eq!(rig.town.asked_things, asked);
    assert_eq!((swapped, inside), (vec![Rifle, Mp9], vec![Pack::of_weapon(Scar)]));
    assert_eq!((rig.gun.arsenal.owned(), rig.gun.arsenal.rounds(Scar)), (vec![Rifle, Scar], Rounds { loaded: 3, reserve: 9 }));
}

#[test]
fn battle_left_weapon_taken_by_other_comes_back_full() {
    // Arrange
    let mut rig = battle(Pack::of_weapon(Mp9));
    give(&mut rig, &[Rifle, Scar]);
    *rig.gun.arsenal.rounds_mut(Scar) = Rounds { loaded: 3, reserve: 9 };
    let mut lift = |got, is_own, left| rig.act(|gun, moment| gun.lift_things(moment, 7, &Pack::of_weapon(got), is_own, Some(left)));

    // Act
    lift(Mp9, true, Scar);
    lift(Scar, false, Pistol);
    lift(Pistol, false, Scar);
    lift(Scar, true, Mp9);

    // Assert
    assert_eq!(rig.gun.arsenal.rounds(Scar).loaded, rig.gun.modules.of(Scar).weapon.capacity);
}

#[test]
fn battle_late_player_is_told() {
    // Arrange
    let mut rig = battle(Pack::of_weapon(Shotgun));
    rig.town.has_server = true;
    take(&mut rig);

    // Act
    rig.act(|gun, moment| {
        gun.lift_things(moment, 7, &Pack::of_weapon(Shotgun), false, None);
        gun.lift_things(moment, 7, &Pack::default(), true, None);
    });
    rig.frames(1);

    // Assert
    let line = rig.gun.hud.loot.as_ref().expect("новость на экране");
    assert_eq!((&line.text[..], line.is_ready, rig.gun.arsenal.owned().len()), ("Тебя опередили", false, 0));
}

#[test]
fn battle_start_hands_are_empty_and_everything_works() {
    // Arrange
    let mut rig = Rig::with(Town { has_crates: true, ..Town::default() }, Outfit::bare(), true);

    // Act
    rig.click();
    rig.key(Key::Reload);
    rig.key(Key::Slot(0));
    rig.now += 1000.0;
    rig.act(|gun, moment| gun.wheel(moment, 100.0));
    rig.seconds(1.0);

    // Assert
    assert_eq!((rig.gun.name(), rig.gun.arsenal.owned().len(), rig.gun.shots(), rig.gun.picture.is_none()), (None, 0, 0, true));
    assert_eq!((rig.gun.walk_speed(&rig.player), rig.gun.look_speed(&rig.player)), (1.0, 1.0));
    assert_eq!((rig.gun.hud.is_armed, rig.gun.hud.counter), (false, None));
}

/// Раскладывает вещи по ящикам с номерами от единицы и ставит игрока у первого.
fn battle_with_crates(packs: &[Pack]) -> Rig {
    let mut rig = Rig::with(Town { has_crates: true, ..Town::default() }, Outfit::bare(), true);
    let cells = BATTLE.cells_around(0.0, 0.0, 2);
    let stock = packs.iter().enumerate().map(|(i, pack)| (cells[i], Stock { number: i as u32 + 1, pack: pack.clone() }));
    rig.gun.crates.fill(stock);
    let place = BATTLE.place_crate(&rig.town, cells[0]).expect("место свободно");
    (rig.player.look.x, rig.player.look.y) = (place.x, place.y - 1.0);
    rig.frames(130);
    rig
}

#[test]
fn battle_crate_many_things_held_key_takes_all() {
    // Arrange
    let inside = Pack { weapons: vec![Scar], kits: 1, modules: vec![Find::Dot] };
    let mut rig = battle_with_crates(std::slice::from_ref(&inside));
    let offered = prompt(&rig);

    // Act
    rig.key(Key::Take);
    rig.frames(1);
    let is_opened = rig.gun.is_searching();
    rig.seconds(1.0);

    // Assert
    assert_eq!((offered.as_deref(), is_opened), (Some("Ящик"), true));
    assert_eq!(rig.town.asked_things, [(1, inside.clone(), None)]);
    assert_eq!((belongings(&rig), rig.gun.is_searching(), prompt(&rig)), (inside, false, None));
}

#[test]
fn battle_map_useless_crate_is_not_shown() {
    // Arrange
    let mut rig = battle_with_crates(&[Pack::of_module(Find::Dot), Pack::of_module(Find::Dot)]);
    let here = [rig.player.look.x, rig.player.look.y];
    let before = rig.gun.finds_on_map(here).places(0.0, 1.0, 200.0);

    // Act
    take(&mut rig);
    rig.frames(1);

    // Assert
    assert_eq!(before.iter().map(|(kind, _)| *kind).collect::<Vec<_>>(), [Some(CrateKind::Module); 2]);
    assert!(rig.gun.finds_on_map(here).places(0.0, 1.0, 200.0).is_empty());
}

#[test]
fn battle_nearest_bag_wins_over_crate() {
    // Arrange
    let mut rig = battle_with_crates(&[Pack::of_weapon(Rifle)]);
    let y = rig.player.look.y;
    rig.gun.bags.add(LyingBag { x: rig.player.look.x, ..bag(7, Pack::of_weapon(Barrett), y - 0.2) });

    // Act
    take(&mut rig);

    // Assert
    assert_eq!(rig.gun.name(), Some(Barrett));
}

#[test]
fn battle_closed_crates_offer_nothing() {
    // Arrange
    let mut rig = battle_with_crates(&[Pack::of_weapon(Rifle)]);

    // Act
    rig.gun.allow_loot(LootAccess { is_shown: false, is_open: false });
    rig.frames(1);
    take(&mut rig);

    // Assert
    assert_eq!((rig.gun.arsenal.owned().len(), prompt(&rig), rig.gun.hud.mark), (0, None, None));
}

#[test]
fn battle_reset_everything_is_as_at_start() {
    // Arrange
    let mut rig = battle(Pack::of_weapon(Shotgun));
    take(&mut rig);
    rig.gun.bags.add(bag(9, pack(), 1.0));
    rig.gun.kits.add();

    // Act
    rig.act(|gun, moment| gun.reset(moment));
    rig.frames(1);

    // Assert
    assert_eq!((rig.gun.name(), belongings(&rig), left(&rig).len()), (None, Pack::default(), 0));
}

#[test]
fn battle_mark_and_map_reach_only_near_finds() {
    for (distance, is_marked) in [(50.0, true), (70.0, false)] {
        // Arrange
        let mut rig = Rig::with(Town::default(), Outfit::bare(), true);

        // Act
        rig.gun.bags.add(bag(7, Pack::of_weapon(Shotgun), distance));
        rig.gun.bags.add(bag(8, Pack::of_weapon(Shotgun), 80.0));
        rig.frames(1);

        // Assert
        assert_eq!(rig.gun.hud.mark.is_some(), is_marked);
        assert_eq!(rig.gun.finds_on_map([0.0, 0.0]).places(0.0, 1.0, 130.0).len(), 1);
    }
}

#[test]
fn run_calm_or_right_after_shot_is_not_allowed() {
    // Arrange
    let mut rig = battle(Pack::of_weapon(Shotgun));
    let ask = |rig: &mut Rig| {
        let now = rig.now;
        rig.gun.ask_run(now, &rig.player, true, 1.0)
    };

    // Act
    rig.gun.keep_calm(true);
    let calm = ask(&mut rig);
    rig.gun.keep_calm(false);
    let free = ask(&mut rig);
    take(&mut rig);
    rig.seconds(1.0);
    rig.click();
    let after_shot = ask(&mut rig);

    // Assert
    assert_eq!([calm, free, after_shot], [false, true, false]);
}

#[test]
fn wheel_every_step_takes_next_weapon() {
    // Arrange
    let mut rig = Rig::new(Town::default());

    // Act
    let names = [100.0, 100.0, 100.0, -100.0, 2.0].map(|delta| {
        rig.seconds(0.5);
        rig.act(|gun, moment| gun.wheel(moment, delta));
        rig.gun.name()
    });

    // Assert
    assert_eq!(names, [Some(Pistol), Some(Shotgun), Some(Rifle), Some(Shotgun), Some(Shotgun)]);
}
