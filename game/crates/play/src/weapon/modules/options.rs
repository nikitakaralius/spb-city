//! Обычные модули: прицелы, насадки, рукояти, магазины.

use shared::math::Vec3;

use super::catalog::{Factors, Icon, ModuleOption, ModulePart, Row, Side, ViewChange, WeaponChange};
use super::mounts::mount;
use super::sights::{IRONS_PACE, SightKind, sight};
use crate::weapon::catalog::v;
use crate::weapon::names::{OptionName, Part, WeaponName};

use ModulePart::{Detail, Nothing};

/// Открытый прицел: где он, сколько до глаза, как приближает и чем нарисован.
pub struct IronsPlace {
    pub sight: Vec3,
    pub distance: f64,
    pub zoom: f64,
    pub part: ModulePart,
    pub icon: Option<Icon>,
}

/// `native`: с каким прицелом оружие описано в каталоге, `rides`: прицел сидит на затворе и ездит с ним.
pub fn sights(name: WeaponName, native: SightKind, place: IronsPlace, others: &[SightKind], rides: bool) -> Row {
    let rail = mount(name).rail;
    let usual = sight(native).pace;
    let against = |pace: f64| if pace == usual { Factors::PLAIN } else { Factors { aim_time: pace / usual, ..Factors::PLAIN } };
    let quick = IRONS_PACE < usual;
    let irons = ModuleOption {
        icon: place.icon,
        behind: true,
        at: Some(place.sight),
        view: Some(ViewChange {
            sight: Some(place.sight),
            distance: Some(place.distance),
            zoom: Some(place.zoom),
            reticle: Some(None),
            lens: Some(None),
            ..ViewChange::default()
        }),
        factors: against(IRONS_PACE),
        ..ModuleOption::new(OptionName::Irons, "Мушка и целик", place.part)
    }
    .about(
        if quick { &["быстрее вскидывается"] } else { &[] },
        if quick { &["слабо приближает"] } else { &["слабо приближает", "дольше целиться"] },
    );
    let others = others.iter().map(|&kind| {
        let seen = sight(kind);
        ModuleOption {
            rides,
            view: (kind != native).then(|| seen.view(rail)),
            factors: against(seen.pace),
            ..ModuleOption::new(kind.option(), seen.title, Detail(kind.part()))
        }
        .about(seen.good, seen.bad)
    });
    Row { title: "Прицел", side: Side::Up, at: rail + v(0.0, 0.029, 0.0), options: std::iter::once(irons).chain(others).collect() }
}

/// Детали самого оружия вместо общих. `suppressor`: где кончается его глушитель.
pub struct OwnMuzzle {
    pub hider: Part,
    pub suppressor: Option<f64>,
}

fn muzzle_at(name: WeaponName, reach: f64) -> WeaponChange {
    let mount = mount(name);
    WeaponChange { muzzle: Some(mount.bore + v(0.0, 0.0, reach * mount.girth)), ..WeaponChange::default() }
}

/// `own`: детали самого оружия или, если их нет, где кончается цевьё: на значке виден только ствол впереди него.
/// `choke`: сужение дроби вместо компенсатора. `brake`: тормоз уже стоит.
pub fn muzzles(name: WeaponName, standard: &str, own: Result<OwnMuzzle, f64>, choke: bool, brake: bool) -> Row {
    let bore = mount(name).bore;
    let (own, tip) = match own {
        Ok(own) => (Some(own), None),
        Err(tip) => (None, Some(tip)),
    };
    let own_suppressor = own.as_ref().and_then(|own| own.suppressor);
    let quiet = match own_suppressor {
        Some(tip) => WeaponChange { muzzle: Some(v(0.0, bore.y, 0.0) + v(0.0, 0.0, tip)), ..WeaponChange::default() },
        None => muzzle_at(name, -0.15),
    };
    let hider = ModuleOption {
        tip,
        icon: own.is_none().then_some(Icon { part: Part::Guard, above: -1.0 }),
        ..ModuleOption::new(OptionName::Hider, standard, own.map_or(ModulePart::BuiltIn, |own| Detail(own.hider)))
    };
    let suppressor = ModuleOption {
        weapon: Some(WeaponChange { quiet: true, ..quiet }),
        factors: Factors { flash: 0.12, aim_time: 1.15, sway: 1.25, ..Factors::PLAIN },
        ..ModuleOption::new(
            OptionName::Suppressor,
            "Глушитель",
            Detail(if own_suppressor.is_some() { Part::OwnSuppressor } else { Part::Suppressor }),
        )
    };
    let mut options = vec![
        hider.about(&["без минусов"], &[]),
        suppressor.about(&["тебя не слышно издалека", "нет вспышки"], &["дольше целиться", "сильнее качает"]),
    ];
    if choke {
        let choke = ModuleOption {
            weapon: Some(muzzle_at(name, -0.085)),
            factors: Factors { cone: 0.68, hip: 0.8, aim_time: 1.12, ..Factors::PLAIN },
            ..ModuleOption::new(OptionName::Choke, "Чок", Detail(Part::Choke))
        };
        options.push(choke.about(&["дробь летит кучнее"], &["дольше целиться"]));
    } else if !brake {
        let compensator = ModuleOption {
            weapon: Some(muzzle_at(name, -0.075)),
            factors: Factors { climb: 0.6, kick: 0.75, cone: 1.35, flash: 1.45, ..Factors::PLAIN },
            ..ModuleOption::new(OptionName::Compensator, "Компенсатор", Detail(Part::Compensator))
        };
        options.push(compensator.about(&["меньше подбрасывает"], &["больше разброс", "ярче вспышка"]));
    }
    Row { title: "Насадка", side: Side::Left, at: bore + v(0.0, 0.0, -0.04), options }
}

fn grip_of(name: WeaponName) -> Vec3 {
    mount(name).grip.expect("у этого оружия есть планка под рукоять")
}

pub fn grips(name: WeaponName) -> Row {
    let bare = ModuleOption {
        hand: Some(Part::OpenHand),
        factors: Factors { climb: 1.25, kick: 1.15, sway: 1.2, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Empty, "Без рукояти", Nothing)
    };
    let angled = ModuleOption {
        factors: Factors { aim_time: 0.78, climb: 1.2, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Angled, "Угловая", Detail(Part::Angled))
    };
    let pointer = ModuleOption {
        hand: Some(Part::OpenHand),
        factors: Factors { hip: 0.6, climb: 1.25, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Pointer, "Лазер", Detail(Part::Pointer))
    };
    Row {
        title: "Рукоять",
        side: Side::Down,
        at: grip_of(name) + v(0.0, -0.026, 0.0),
        options: vec![
            bare.about(&[], &["сильнее подбрасывает", "сильнее качает"]),
            ModuleOption::new(OptionName::Vertical, "Вертикальная", Detail(Part::Vertical))
                .about(&["меньше подбрасывает", "меньше качает"], &[]),
            angled.about(&["быстрее вскидывается"], &["сильнее подбрасывает"]),
            pointer.about(&["точнее от бедра"], &["сильнее подбрасывает"]),
        ],
    }
}

fn nothing_under() -> ModuleOption {
    ModuleOption::new(OptionName::Empty, "Пусто", Nothing).about(&["без минусов"], &[])
}

/// Под стволом пистолета место только для лазера.
pub fn lasers(name: WeaponName) -> Row {
    let pointer = ModuleOption {
        factors: Factors { hip: 0.65, aim_time: 1.1, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Pointer, "Лазер", Detail(Part::Pointer))
    };
    Row {
        title: "Под стволом",
        side: Side::Down,
        at: mount(name).laser.expect("у этого оружия есть место под лазер") + v(0.0, -0.012, 0.0),
        options: vec![nothing_under(), pointer.about(&["точнее от бедра"], &["дольше целиться"])],
    }
}

pub fn bipods(name: WeaponName) -> Row {
    let bipod = ModuleOption {
        factors: Factors { sway: 0.55, climb: 0.8, kick: 0.85, aim_time: 1.15, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Bipod, "Сошки", Detail(Part::Bipod))
    };
    Row {
        title: "Под стволом",
        side: Side::Down,
        at: grip_of(name),
        options: vec![nothing_under(), bipod.about(&["прицел почти не качает", "меньше отдача"], &["дольше целиться"])],
    }
}

/// «2 патрона», «20 патронов».
pub fn rounds_of(count: u32) -> String {
    let few = count % 10 > 1 && count % 10 < 5 && count / 10 != 1;
    format!("{count} {}", if few { "патрона" } else { "патронов" })
}

/// Сколько патронов входит в обычный магазин, в большой и, если он есть, в маленький. Оружие находят с самым маленьким.
/// Большой магазин тянет оружие вниз: с ним дольше всё. С большим магазином пистолета бежать легче, чем с автоматным.
pub fn magazines(at: Vec3, standard: u32, long: u32, short: Option<u32>, pistol: bool) -> Row {
    let part = |name: OptionName, count: u32, part: Part| ModuleOption {
        is_magazine: true,
        ..ModuleOption::new(name, rounds_of(count), Detail(part))
    };
    let holds = |count: u32| Some(WeaponChange { capacity: Some(count), ..WeaponChange::default() });
    let small = short.map(|count| {
        ModuleOption {
            weapon: holds(count),
            factors: Factors { reload: 0.75, aim_time: 0.92, pace: 1.04, ..Factors::PLAIN },
            ..part(OptionName::Short, count, Part::ShortMagazine)
        }
        .about(&["быстрее бег", "быстрее перезарядка", "быстрее вскидывается"], &["мало патронов"])
    });
    let usual = part(OptionName::Standard, standard, Part::Magazine);
    let big = ModuleOption {
        weapon: holds(long),
        factors: Factors { reload: 1.5, aim_time: 1.3, pace: if pistol { 0.95 } else { 0.9 }, ..Factors::PLAIN },
        ..part(OptionName::Long, long, Part::LongMagazine)
    };
    let has_small = small.is_some();
    let options = small.into_iter().chain([
        if has_small {
            usual.about(&["больше патронов"], &["дольше перезаряжать"])
        } else {
            usual.about(&["без минусов"], &[])
        },
        big.about(
            if has_small { &["больше всего патронов"] } else { &["больше патронов"] },
            &["медленнее бег", "дольше перезаряжать", "дольше целиться"],
        ),
    ]);
    Row { title: "Магазин", side: Side::Right, at, options: options.collect() }
}

/// Помповое ружьё заряжают по патрону: у него меняют трубку и вешают патронташ.
pub fn tube_shells() -> Row {
    let long = ModuleOption {
        weapon: Some(WeaponChange { capacity: Some(10), ..WeaponChange::default() }),
        factors: Factors { aim_time: 1.25, pace: 0.95, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Long, "10 патронов", Detail(Part::LongTube))
    };
    let carrier = ModuleOption {
        factors: Factors { reload: 0.72, sway: 1.15, ..Factors::PLAIN },
        ..ModuleOption::new(OptionName::Carrier, "Патронташ", Detail(Part::Carrier))
    };
    Row {
        title: "Патроны",
        side: Side::Right,
        at: v(0.0, 0.01, 0.13),
        options: vec![
            ModuleOption::new(OptionName::Standard, "7 патронов", Nothing).about(&["без минусов"], &[]),
            long.about(&["больше патронов"], &["медленнее бег", "дольше целиться"]),
            carrier.about(&["быстрая перезарядка"], &["сильнее качает"]),
        ],
    }
}
