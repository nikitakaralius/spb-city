//! Чужой патрон: после него это уже другое оружие. Урон, темп и дальность проверяет сервер: `server/src/weapons.rs`.

use super::catalog::{Factors, ModuleOption, ModulePart, WeaponChange, rack};
use super::options::rounds_of;
use crate::weapon::catalog::{BoltCycle, Smoke};
use crate::weapon::names::{Caliber, OptionName, Part, Slot, WeaponName};

struct Rounds {
    title: &'static str,
    count: u32,
    part: Option<Part>,
    good: &'static [&'static str],
    bad: &'static [&'static str],
    weapon: WeaponChange,
    factors: Factors,
}

fn foreign(name: OptionName, Rounds { title, count, part, good, bad, weapon, factors }: Rounds) -> ModuleOption {
    let caliber = match name {
        OptionName::Small => Caliber::Light,
        OptionName::Heavy => Caliber::Heavy,
        OptionName::Slug => Caliber::Slug,
        _ => Caliber::Auto,
    };
    let title = if name == OptionName::Slug { format!("{title}, {count}") } else { format!("{title}, {}", rounds_of(count)) };
    ModuleOption {
        is_magazine: part.is_some(),
        weapon: Some(WeaponChange { capacity: Some(count), caliber: Some(caliber), ..weapon }),
        factors,
        ..ModuleOption::new(name, title, part.map_or(ModulePart::Nothing, ModulePart::Detail))
    }
    .about(good, bad)
}

const STRONG: [&[&str]; 2] = [&["намного сильнее патрон"], &["сильнее отдача", "стреляет реже"]];
const SINGLE: [&[&str]; 2] = [&["одна тяжёлая пуля", "бьёт намного дальше"], &["надо попасть", "сильнее отдача"]];
const AUTOMATIC: [&[&str]; 2] = [&["стреляет очередью"], &["сильно уводит", "слабее вдали"]];
const WEAKER: &[&str] = &["слабее патрон"];
const PLAIN: Factors = Factors::PLAIN;
/// Пуля летит точно, а не снопом.
const SLUG: Factors = Factors { cone: 0.1, hip: 0.5, climb: 1.25, kick: 1.15, reload: 1.05, ..PLAIN };

fn strikes(damage: f64, interval: f64, falloff: [f64; 3], punch: f64, force: f64) -> WeaponChange {
    WeaponChange {
        damage: Some(damage),
        interval: Some(interval),
        falloff: Some(falloff),
        punch: Some(punch),
        force: Some(force),
        ..WeaponChange::default()
    }
}

fn puffs(heat: f64, puffs: u32) -> Option<Smoke> {
    Some(Smoke { heat, puffs })
}

#[allow(clippy::too_many_lines)]
pub fn foreign_rounds(name: WeaponName) -> Vec<ModuleOption> {
    use OptionName::{Auto, Heavy, Slug, Small};
    use WeaponName as W;
    let slug = |count, part, weapon: WeaponChange, factors| {
        let weapon = WeaponChange { single: true, range: Some(150.0), ..weapon };
        foreign(Slug, Rounds { title: "Пули", count, part, good: SINGLE[0], bad: SINGLE[1], weapon, factors })
    };
    match name {
        W::Rifle => vec![
            foreign(
                Small,
                Rounds {
                    title: "9 мм",
                    count: 32,
                    part: Some(Part::SwiftMagazine),
                    good: &["стреляет намного чаще", "почти нет отдачи"],
                    bad: &["слабый патрон", "бьёт недалеко"],
                    weapon: WeaponChange { range: Some(200.0), voice: Some(W::Apc9), ..strikes(15.0, 0.064, [18.0, 60.0, 0.45], 5.0, 2.2) },
                    factors: Factors { climb: 0.55, kick: 0.55, reload: 0.85, aim_time: 0.92, ..PLAIN },
                },
            ),
            foreign(
                Heavy,
                Rounds {
                    title: ".50",
                    count: 10,
                    part: Some(Part::HeavyMagazine),
                    good: &["убивает за два выстрела"],
                    bad: &["только одиночные", "сильная отдача", "мало патронов"],
                    weapon: WeaponChange {
                        automatic: Some(false),
                        voice: Some(W::Svch),
                        toss: Some(1.5),
                        smoke: puffs(0.6, 5),
                        ..strikes(55.0, 0.36, [60.0, 200.0, 0.6], 18.0, 6.0)
                    },
                    factors: Factors { climb: 3.2, kick: 1.9, flash: 1.7, reload: 1.1, ..PLAIN },
                },
            ),
        ],
        W::Ak12 => vec![foreign(
            Heavy,
            Rounds {
                title: "7,62",
                count: 30,
                part: Some(Part::HeavyMagazine),
                good: STRONG[0],
                bad: STRONG[1],
                weapon: WeaponChange { voice: Some(W::Akm), smoke: puffs(0.32, 4), ..strikes(30.0, 0.13, [55.0, 160.0, 0.55], 15.0, 4.6) },
                factors: Factors { climb: 1.9, kick: 1.45, flash: 1.4, reload: 1.15, aim_time: 1.1, ..PLAIN },
            },
        )],
        W::Akm => vec![foreign(
            Small,
            Rounds {
                title: "5,45",
                count: 30,
                part: Some(Part::SwiftMagazine),
                good: &["стреляет намного чаще", "намного меньше отдача"],
                bad: WEAKER,
                weapon: WeaponChange { voice: Some(W::Ak12), smoke: puffs(0.2, 2), ..strikes(20.0, 0.1, [40.0, 130.0, 0.5], 10.0, 3.2) },
                factors: Factors { climb: 0.48, kick: 0.65, flash: 0.7, cone: 0.75, ..PLAIN },
            },
        )],
        W::Scar => vec![foreign(
            Small,
            Rounds {
                title: "5,56",
                count: 30,
                part: Some(Part::SwiftMagazine),
                good: &["стреляет чаще", "намного меньше отдача"],
                bad: WEAKER,
                weapon: WeaponChange {
                    range: Some(350.0),
                    voice: Some(W::Rifle),
                    smoke: puffs(0.16, 2),
                    ..strikes(18.0, 0.09, [40.0, 130.0, 0.5], 8.0, 3.0)
                },
                factors: Factors { climb: 0.55, kick: 0.65, flash: 0.8, reload: 0.9, ..PLAIN },
            },
        )],
        W::Apc9 => vec![foreign(
            Heavy,
            Rounds {
                title: ".45",
                count: 25,
                part: Some(Part::HeavyMagazine),
                good: STRONG[0],
                bad: STRONG[1],
                weapon: WeaponChange { range: Some(150.0), voice: Some(W::Vityaz), ..strikes(24.0, 0.095, [12.0, 40.0, 0.35], 9.0, 3.2) },
                factors: Factors { climb: 1.8, kick: 1.4, flash: 1.2, reload: 1.1, ..PLAIN },
            },
        )],
        W::Shotgun => vec![slug(7, None, strikes(90.0, 0.8, [30.0, 90.0, 0.5], 16.0, 6.0), SLUG)],
        W::Aa12 => {
            vec![slug(8, Some(Part::ShortMagazine), strikes(45.0, 0.26, [20.0, 70.0, 0.4], 13.0, 5.0), Factors { climb: 1.6, ..SLUG })]
        }
        W::Saiga => vec![slug(5, Some(Part::ShortMagazine), strikes(60.0, 0.34, [25.0, 80.0, 0.45], 15.0, 5.6), SLUG)],
        W::Mrad => vec![foreign(
            Small,
            Rounds {
                title: ".308",
                count: 10,
                part: Some(Part::SwiftMagazine),
                good: &["быстрее передёргивается", "меньше отдача", "быстрее вскидывается"],
                bad: &["не убивает с одного попадания"],
                weapon: WeaponChange {
                    cycle: Some(BoltCycle { time: 0.6, delay: 0.12, eject: 0.42, push: 0.5 }),
                    voice: Some(W::Svch),
                    ..strikes(85.0, 0.8, [200.0, 500.0, 0.7], 15.0, 5.0)
                },
                factors: Factors { climb: 0.65, kick: 0.7, aim_time: 0.85, pace: 1.04, reload: 0.9, ..PLAIN },
            },
        )],
        W::Svch => vec![foreign(
            Heavy,
            Rounds {
                title: ".338",
                count: 8,
                part: Some(Part::HeavyMagazine),
                good: &["почти убивает с одного попадания", "бьёт намного дальше"],
                bad: &["сильная отдача", "стреляет реже"],
                weapon: WeaponChange { voice: Some(W::Mrad), ..strikes(95.0, 0.75, [350.0, 600.0, 0.8], 22.0, 7.5) },
                factors: Factors { climb: 1.6, kick: 1.4, flash: 1.3, aim_time: 1.2, reload: 1.1, pace: 0.95, ..PLAIN },
            },
        )],
        W::Pistol => vec![foreign(
            Auto,
            Rounds {
                title: "Авто",
                count: 33,
                part: Some(Part::AutoMagazine),
                good: AUTOMATIC[0],
                bad: AUTOMATIC[1],
                weapon: WeaponChange {
                    damage: Some(16.0),
                    interval: Some(0.06),
                    automatic: Some(true),
                    falloff: Some([10.0, 35.0, 0.3]),
                    voice: Some(W::Mp9),
                    smoke: puffs(0.14, 2),
                    ..WeaponChange::default()
                },
                factors: Factors { climb: 0.75, kick: 0.6, cone: 1.3, hip: 1.25, reload: 1.3, aim_time: 1.1, ..PLAIN },
            },
        )],
        W::Beretta => vec![foreign(
            Auto,
            Rounds {
                title: "Авто",
                count: 20,
                part: Some(Part::LongMagazine),
                good: AUTOMATIC[0],
                bad: AUTOMATIC[1],
                weapon: WeaponChange {
                    damage: Some(18.0),
                    interval: Some(0.07),
                    automatic: Some(true),
                    falloff: Some([12.0, 40.0, 0.35]),
                    smoke: puffs(0.16, 2),
                    ..WeaponChange::default()
                },
                factors: Factors { climb: 0.6, kick: 0.6, cone: 1.25, hip: 1.2, reload: 1.2, aim_time: 1.08, ..PLAIN },
            },
        )],
        W::Mp9 | W::Barrett | W::Vityaz | W::Pp2000 => Vec::new(),
    }
}

/// Каким голосом стреляет собранное оружие.
pub fn voice_of(name: WeaponName, caliber: Caliber) -> WeaponName {
    let changes = rack(name)[&Slot::Magazine].options.iter().filter_map(|option| option.weapon);
    changes.filter(|change| change.caliber == Some(caliber)).find_map(|change| change.voice).unwrap_or(name)
}
