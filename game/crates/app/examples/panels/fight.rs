use app::screen::controls::Spots;
use app::screen::hud::battle::{BattlePanel, show_healing, show_scooter};
use app::screen::hud::bench::{Pictures, show_bench, show_search};
use app::screen::hud::wanted::WantedPanel;
use app::screen::hud::{flight, people};
use app::screen::layer::Place;
use play::battle::loot::HealingView;
use play::battle::scooters::Offer as ScooterOffer;
use play::battle::story::{
    Action, Button, Card, Gathering, Hint, KeyHint, Killer, Page, Stat, StatValue, Table, TableCell, WatchPanel, WayBack,
};
use play::health::feet::grapple::RopeLine;
use play::jet::Panel;
use play::net::protocol::Weapon;
use play::net::roster::{Member, RosterGroup, RosterTable};
use play::net::screen::{Connection, KillLine, Label};
use play::police::screen::Stars;
use play::weapon::arsenal::{Deal, DealKind};
use play::weapon::bench::Bench;
use play::weapon::models::GunModels;
use play::weapon::modules::{Modules, Stash};
use play::weapon::names::{Find, WeaponName};
use play::weapon::offers::{Offer, Thing, ThingId};
use play::weapon::pack::Pack;
use play::weapon::projection::{Placing, Size};
use play::weapon::search::{CellKind, CellView, SearchView, lay_out_menu};

use shared::math::Vec3;

use crate::gallery::Gallery;

const PAGE: [f64; 2] = [1400.0, 900.0];
const LEAVE: Button = Button { label: "В город", key: None, is_main: false, action: Action::Leave };

fn cell(value: &str, label: &'static str, is_main: bool, is_hot: bool) -> TableCell {
    TableCell { value: value.to_owned(), label, is_main, is_hot }
}

fn battle_pages() -> Vec<(&'static str, Page, [bool; 2])> {
    let cells = vec![cell("14", "живых", false, false), cell("1:07", "круг сжимается", true, true), cell("3", "убийства", false, false)];
    let main = |label, key, action| Button { label, key, is_main: true, action };
    let gathering = Page {
        table: Some(Table {
            title: "Дворцовая площадь".into(),
            cells: vec![cell("7", "человек", false, false), cell("0:42", "до вылета", true, false)],
        }),
        gathering: Some(Gathering {
            note: "Готовы 3 из 7".into(),
            buttons: vec![main("Я готов", Some("Enter"), Action::Vote), Button { label: "Позвать друзей", ..LEAVE }, LEAVE],
        }),
        ..Page::default()
    };
    let fight = Page {
        table: Some(Table { title: String::new(), cells }),
        way_back: Some(WayBack { meters: 184.0, turn: 0.8 }),
        watch: Some(WatchPanel {
            title: "Смотришь за",
            name: "Сергей".into(),
            health: Some(62),
            has_others: true,
            buttons: vec![main("Ещё раз", Some("Enter"), Action::Again), LEAVE],
        }),
        ..Page::default()
    };
    let jump =
        Hint {
            title: "Пора прыгать", big: String::new(), key: Some(KeyHint { key: "Пробел", label: "прыгнуть" }), ..Hint::default()
        };
    let fall =
        Hint { big: "86 м".into(), key: Some(KeyHint { key: "Пробел", label: "парашют" }), is_hot: true, ..Hint::default() };
    let stat = |label, value: &str| Stat { label, value: StatValue::Text(value.into()) };
    let rival = Stat {
        label: "Кто выбил",
        value: StatValue::Rival(Killer { name: "Сергей".into(), weapon: Weapon::from(Some(WeaponName::Akm)) }),
    };
    let over = Card {
        title: "5 место из 20".into(),
        big: "Тебя выбили".into(),
        stats: vec![stat("Убийства", "3"), rival],
        buttons: vec![main("Ещё раз", Some("Enter"), Action::Again), Button { label: "Смотреть", key: Some("Пробел"), ..LEAVE }, LEAVE],
        ..Card::default()
    };
    let won = Card {
        title: "1 место из 20".into(),
        big: "Победа".into(),
        text: "Ты последний живой в Петербурге".into(),
        stats: vec![stat("Убийств", "7")],
        buttons: vec![main("Ещё раз", Some("Enter"), Action::Again), LEAVE],
    };
    vec![
        ("battle-gathering", gathering, [false, false]),
        ("battle-fight", fight, [false, false]),
        ("battle-plane", Page { hint: Some(jump), ..Page::default() }, [true, false]),
        ("battle-fall", Page { hint: Some(fall), ..Page::default() }, [false, true]),
        ("battle-over", Page { card: Some(over), ..Page::default() }, [false, false]),
        ("battle-victory", Page { card: Some(won), ..Page::default() }, [false, false]),
    ]
}

fn shoot_peers(gallery: &mut Gallery) {
    let label = |name: &str, x: f64, health, scale| Label { name: name.into(), at: [x, 0.45], health, scale, opacity: 1.0 };
    let labels = [label("Сергей", 0.3, 100, 1.0), label("Маша", 0.5, 40, 0.9), label("Пётр", 0.7, 0, 0.75)];
    let line = |killer: &str, victim: &str, weapon, is_own| KillLine { killer: killer.into(), victim: victim.into(), weapon, is_own };
    let lines = [
        line("Сергей", "Маша", Some(Weapon::from(Some(WeaponName::Akm))), false),
        line("Никита", "Пётр", Some(Weapon::from(Some(WeaponName::Shotgun))), true),
        line("Маша", "Олег", None, false),
    ];
    let connection = Connection { people: 5, is_ready: true, ..Connection::default() };
    let mut wanted = WantedPanel::default();
    let stars = Stars { level: 3, fresh_from: 2, is_lost: false };
    for now in [0.0, 100.0, 200.0, 300.0] {
        gallery.shoot("peers", PAGE, 1.0, now, |desk| {
            people::show_names(desk, &labels);
            people::show_kills(desk, lines.iter());
            wanted.show(desk, &stars, 24.0);
            desk.put("online", people::Online::new("В игре: 5 · убито: 2".into(), &connection), Place::new(180.0, 850.0, [0.0, 0.0]));
        });
    }
    let member = |index: usize| Member {
        name: format!("Игрок с длинным именем {index}").chars().take(20).collect(),
        is_bot: index > 8,
        is_own: index == 2,
        kills: (index % 5) as u8,
        is_out: index % 4 == 3,
    };
    let group = |title, range: std::ops::Range<usize>| RosterGroup { title, members: range.map(member).collect() };
    let table = RosterTable { groups: vec![group("Люди", 0..4), group("Боты", 9..25)], is_scored: true };
    gallery.shoot("roster", PAGE, 1.0, 0.0, |desk| {
        people::show_roster(desk, &table);
    });
}

fn shoot_arms(gallery: &mut Gallery) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/models");
    let models = GunModels::load(&folder).expect("модели оружия на месте");
    let (modules, mut stash, mut bench, mut pictures) = (Modules::default(), Stash::new(false), Bench::default(), Pictures::default());
    for find in [Find::Dot, Find::Suppressor, Find::Long, Find::Vertical] {
        stash.add(find);
    }
    let screen = Size { width: PAGE[0], height: PAGE[1] };
    bench.press(WeaponName::Akm, 0.0, &modules, screen);
    bench.move_pointer([20.0, -260.0], screen);
    let held = Placing::new(Vec3::new(0.0, 0.0, -1.5), Vec3::new(0.0, 1.5, 0.0));
    let view = bench.view(&modules, &stash, &held, screen).expect("крестовина открыта");
    gallery.shoot("bench", PAGE, 1.0, 0.0, |desk| {
        show_bench(desk, &mut pictures, (WeaponName::Akm, &view), &models, 1.0);
    });
    let thing = |id, offer| Thing { id, offer, pack: Pack::default() };
    let deal = |name, kind| thing(ThingId::Weapon(name), Offer::Weapon(Deal { kind, name }));
    let things = [
        deal(WeaponName::Shotgun, DealKind::Swap(WeaponName::Pistol)),
        deal(WeaponName::Akm, DealKind::Ammo),
        thing(ThingId::Medkit, Offer::Kits(2)),
        thing(ThingId::Module(Find::Scope), Offer::Module(Find::Scope)),
        thing(ThingId::Module(Find::Drum), Offer::Module(Find::Drum)),
    ];
    let layout = lay_out_menu(2, 3, false);
    let cells = layout.cells.iter().map(|cell| {
        let thing = if let CellKind::Thing(index) = cell.kind { things.get(index) } else { None };
        CellView { cell: *cell, id: thing.map(|one| one.id), thing: thing.cloned(), is_near: cell.kind == CellKind::Thing(3) }
    });
    // щит, чуть отвёрнутый от глаз
    let matrix = [1.0, 0.03, 0.0, 0.00008, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 480.0, 260.0, 0.0, 1.0];
    let view = SearchView { size: layout.size, cells: cells.collect(), pointer: [230.0, 170.0], held: 0.6, matrix };
    gallery.shoot("loot", PAGE, 1.0, 0.0, |desk| show_search(desk, &mut pictures, &view, &models, 1.0));
}

pub fn shoot(gallery: &mut Gallery, wanted: &str) {
    let is_wanted = |name: &str| name.contains(wanted);
    if is_wanted("peers") || is_wanted("roster") {
        shoot_peers(gallery);
    }
    for (name, page, flight) in battle_pages() {
        if is_wanted(name) {
            let mut panel = BattlePanel::default();
            for now in [1000.0, 1700.0] {
                gallery.shoot(name, PAGE, 1.0, now, |desk| {
                    let mut spots = Spots::default();
                    panel.show(desk, &mut spots, &page, flight);
                    panel.show_card(desk, &mut spots, &page, name.ends_with("victory"));
                });
            }
        }
    }
    if is_wanted("jet") {
        let panel = Panel {
            text: "F-16   342 км/ч    181 м    ФОРСАЖ".into(),
            heat: 0.4,
            heat_color: "#ffc468",
            reticle: Some([0.52, 0.46]),
            reticle_color: "#acffd2",
            horizon: Some([0.3, 40.0]),
        };
        let healing = HealingView { progress: Some((0.35, 2.4)), has_button: true, kits: 2 };
        gallery.shoot("jet", PAGE, 1.0, 0.0, |desk| {
            flight::show_jet(desk, &panel);
            flight::show_grapple(desk, Some(RopeLine { length: 560.0, turn: -1.9 }), Some("Q · 34 м"));
            show_healing(desk, &healing);
            show_scooter(desk, &ScooterOffer::Mount { charge: 0.72 });
        });
    }
    if is_wanted("bench") || is_wanted("loot") {
        shoot_arms(gallery);
    }
}
