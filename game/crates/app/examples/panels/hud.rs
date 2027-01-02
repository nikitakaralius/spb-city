use app::screen::hud::health::{Body, HealthPanel};
use app::screen::hud::{car, kill, shot, weapon};
use play::battle::scooters::Charge;
use play::car::{Dash, Offer};
use play::health::feet::Stamina;
use play::health::{life::LifeBar, screen::HealthView};
use play::kill::{Kill, KillMark};
use play::police::screen::LifeBar as Wounded;
use play::weapon::hud::{ArmsList, Counter, CrateMark, Crosshair, Hud, LootLine};
use play::weapon::kits::Kits;
use play::weapon::magazine::Rounds;
use play::weapon::names::WeaponName;

use crate::gallery::Gallery;

const PAGE: [f64; 2] = [1280.0, 720.0];

fn armed() -> Hud {
    let mut kits = Kits::default();
    kits.add();
    kits.add();
    kits.is_offered = true;
    let mut hud = Hud::default();
    hud.is_armed = true;
    hud.crosshair = Crosshair { opacity: 0.9, gap: 4.0 };
    hud.arms =
        Some(ArmsList { slots: vec![Some(WeaponName::Pistol), Some(WeaponName::Akm), None], held: Some(WeaponName::Akm), is_idle: false });
    hud.fit = Some(true);
    hud.kits = Some(kits);
    hud.counter = Some(Counter { rounds: Rounds { loaded: 7, reserve: 90 }, capacity: 30, is_reloading: false });
    hud.mark = Some(CrateMark { name: WeaponName::Shotgun, at: [400.0, 220.0], distance: 42.0 });
    hud.loot = Some(LootLine { text: "Ящик с оружием".to_owned(), is_ready: true });
    hud
}

pub fn shoot(gallery: &mut Gallery, wanted: &str) {
    let is_wanted = |name: &str| name.contains(wanted);
    if is_wanted("weapon") {
        let hud = armed();
        gallery.shoot("weapon", PAGE, 2.0, 0.0, |desk| weapon::show(desk, &hud, weapon::Cover { has_list: true, has_finds: true }));
    }
    if is_wanted("fight") {
        let mut mark = KillMark::default();
        for (is_head, distance) in [(false, 12.0), (true, 85.0)] {
            mark.show(&Kill { name: "Сергей".to_owned(), is_officer: false, is_head, distance }, 1000.0);
        }
        let bars = [Wounded { at: [0.3, 0.4], health: 62.0, scale: 1.0 }];
        gallery.shoot("fight", PAGE, 2.0, 1900.0, |desk| {
            shot::show_hit(desk, 0.9, true);
            shot::show_arrow(desk, (0.9, 1.0));
            shot::show_wounded(desk, &bars);
            kill::show(desk, &mark);
        });
    }
    if is_wanted("car") {
        let dash = Dash { gear: "3".to_owned(), speed: 74, revs: 0.62, is_hot: false, is_inside: false };
        let offers = [Offer::Board, Offer::Mark { at: [-0.5, 0.4], distance: 128, is_hurried: false }];
        gallery.shoot("car", PAGE, 2.0, 0.0, |desk| {
            car::show_dash(desk, &dash);
            offers.iter().for_each(|offer| car::show_offer(desk, offer));
        });
    }
    if is_wanted("health") {
        let bar = LifeBar { part: 0.34, is_low: true, is_shown: true };
        let mut stamina = Stamina::default();
        stamina.step(1.0, 5.0);
        let body = |death| Body {
            health: HealthView { bar, redness: 0.7, death },
            stamina: Some(stamina),
            charge: Some(Charge { left: 0.8, is_low: false }),
            is_battle: true,
            is_cold: false,
        };
        let mut panel = HealthPanel::default();
        gallery.shoot("health", PAGE, 2.0, 5000.0, |desk| {
            panel.show_edges(desk, &body(None));
            panel.show_bars(desk, [170.0, 600.0], &body(None));
        });
        let mut panel = HealthPanel::default();
        let mut now = 5000.0;
        gallery.shoot("health-death", PAGE, 1.0, now, |desk| {
            (desk.now, now) = (now, now + 3000.0);
            panel.show_death(desk, Some("Застрелил полицейский"));
        });
    }
}
