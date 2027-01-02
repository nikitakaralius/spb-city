//! Каталог оружия. Урон, темп и дальность те же, что на сервере: `server/src/weapons.rs`.

use shared::math::Vec3;

use super::names::{Barrel, Caliber, WeaponName};
use super::reload::{PUMP_TIME, Reload, ReloadKind};

pub(crate) const fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

pub(crate) const fn minus(a: Vec3, b: Vec3) -> Vec3 {
    v(a.x - b.x, a.y - b.y, a.z - b.z)
}

pub const REST: Vec3 = Vec3::ZERO;
/// Левой руки у пистолета не видно.
const HIDDEN: Vec3 = v(-0.08, -0.5, 0.1);

/// Ручной затвор: сколько идёт цикл, когда начинается и в какой его доле вылетает гильза и досылается патрон.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoltCycle {
    pub time: f64,
    pub delay: f64,
    pub eject: f64,
    pub push: f64,
}

/// Как правая рука передёргивает затвор.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoltReach {
    pub reach: Vec3,
    pub axis: Vec3,
    pub turn: f64,
}

/// Сколько тепла и дыма даёт выстрел.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smoke {
    pub heat: f64,
    pub puffs: u32,
}

/// Оружие. Точки и сдвиги в осях оружия, углы в радианах: вверх, вправо, крен.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weapon {
    pub title: &'static str,
    pub automatic: bool,
    /// Секунд между выстрелами.
    pub interval: f64,
    pub damage: f64,
    pub range: Option<f64>,
    /// Полный урон до, дальше уже не падает, какая доля остаётся.
    pub falloff: [f64; 3],
    pub capacity: u32,
    pub reserve: u32,
    /// Затвор остаётся сзади, когда магазин пуст.
    pub bolt_locks: bool,
    /// Патроны вставляют по одному.
    pub pump: bool,
    /// Дробин в выстреле.
    pub pellets: Option<u32>,
    /// После выстрела затвор передёргивают вручную.
    pub cycle: Option<BoltCycle>,
    pub bolt: Option<BoltReach>,
    /// Место в руках от бедра.
    pub at: Vec3,
    pub turn: Vec3,
    pub muzzle: Vec3,
    pub slide_travel: f64,
    pub climb: f64,
    pub spread: f64,
    pub flash: f64,
    /// Откуда вылетает гильза и насколько сильно.
    pub port: Vec3,
    pub toss: f64,
    pub smoke: Smoke,
    /// Толчок предметов и сила, с которой падают люди.
    pub punch: f64,
    pub force: f64,
    pub hand: Vec3,
    pub grip: Vec3,
    pub grab: Vec3,
    pub reload: Reload,
    /// Глушитель.
    pub quiet: bool,
    /// Чьим голосом стреляет, если не своим.
    pub voice: Option<WeaponName>,
    /// Чем отличается от найденного: по этому сервер считает урон.
    pub caliber: Option<Caliber>,
    pub barrel: Option<Barrel>,
}

/// Где держат цевьё и как перезаряжают.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feeding {
    pub grip: Vec3,
    pub grab: Vec3,
    pub reload: Reload,
}

impl Feeding {
    /// Приставной магазин. `place`: где магазин держат, `bolt`: куда рука тянется к затвору, `by_hand`: после пустого магазина затвор дёргает правая рука.
    pub const fn swapped(grip: Vec3, place: Vec3, bolt: Option<Vec3>, tempo: f64, by_hand: bool) -> Self {
        let grab = minus(place, grip);
        let bolt = match bolt {
            Some(point) => Some(minus(point, grip)),
            None => None,
        };
        Self { grip, grab, reload: Reload::new(ReloadKind::Swapped { grab, bolt, by_hand }, tempo) }
    }

    /// Калашников. `handle`: рукоятка затвора справа.
    pub const fn rocked(grip: Vec3, place: Vec3, handle: Vec3, tempo: f64) -> Self {
        let grab = minus(place, grip);
        Self { grip, grab, reload: Reload::new(ReloadKind::Rocked { grab, handle: minus(handle, grip) }, tempo) }
    }
}

const fn fed(Feeding { grip, grab, reload }: Feeding) -> Weapon {
    Weapon {
        title: "",
        automatic: false,
        interval: 0.0,
        damage: 0.0,
        range: None,
        falloff: [0.0; 3],
        capacity: 0,
        reserve: 0,
        bolt_locks: false,
        pump: false,
        pellets: None,
        cycle: None,
        bolt: None,
        at: REST,
        turn: REST,
        muzzle: REST,
        slide_travel: 0.0,
        climb: 0.0,
        spread: 0.0,
        flash: 0.0,
        port: REST,
        toss: 0.0,
        smoke: Smoke { heat: 0.0, puffs: 0 },
        punch: 0.0,
        force: 0.0,
        hand: REST,
        grip,
        grab,
        reload,
        quiet: false,
        voice: None,
        caliber: None,
        barrel: None,
    }
}

/// Каким оружие описано без модулей.
pub const fn weapon(name: WeaponName) -> Weapon {
    match name {
        WeaponName::Rifle => Weapon {
            title: "M4A1",
            automatic: true,
            interval: 0.085,
            damage: 18.0,
            falloff: [40.0, 130.0, 0.5],
            capacity: 30,
            reserve: 120,
            bolt_locks: true,
            at: v(0.094, -0.09, -0.295),
            turn: v(0.015, 0.05, 0.0),
            muzzle: v(0.0, 0.0, -0.43),
            slide_travel: 0.06,
            climb: 0.0078,
            spread: 0.006,
            flash: 0.12,
            port: v(0.022, 0.002, 0.03),
            toss: 1.1,
            smoke: Smoke { heat: 0.16, puffs: 2 },
            punch: 8.0,
            force: 3.0,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.064, -0.17), v(-0.004, -0.125, 0.0), Some(v(-0.03, -0.014, 0.065)), 1.0, false))
        },
        WeaponName::Pistol => Weapon {
            title: "Пистолет",
            automatic: false,
            interval: 0.17,
            damage: 22.0,
            range: Some(150.0),
            falloff: [14.0, 45.0, 0.35],
            capacity: 15,
            reserve: 60,
            bolt_locks: true,
            at: v(0.07, -0.076, -0.21),
            turn: v(0.0, 0.03, 0.0),
            muzzle: v(0.0, 0.0248, -0.13),
            slide_travel: 0.03,
            climb: 0.017,
            spread: 0.002,
            flash: 0.075,
            port: v(0.014, 0.03, -0.01),
            toss: 0.85,
            smoke: Smoke { heat: 0.4, puffs: 3 },
            punch: 5.0,
            force: 2.0,
            hand: HIDDEN,
            ..fed(Feeding { grip: v(-0.004, -0.1, 0.06), grab: REST, reload: Reload::new(ReloadKind::Pistol, 1.0) })
        },
        WeaponName::Shotgun => Weapon {
            title: "Дробовик",
            automatic: false,
            interval: 0.8,
            damage: 14.0,
            capacity: 7,
            reserve: 28,
            pellets: Some(9),
            range: Some(50.0),
            falloff: [8.0, 22.0, 0.0],
            pump: true,
            cycle: Some(BoltCycle { time: PUMP_TIME, delay: 0.24, eject: 0.3, push: 0.5 }),
            at: v(0.1, -0.108, -0.31),
            turn: v(0.0, 0.03, 0.0),
            muzzle: v(0.0, 0.03, -0.465),
            slide_travel: 0.055,
            climb: 0.03,
            spread: 0.045,
            flash: 0.17,
            port: v(0.02, 0.028, 0.035),
            toss: 0.75,
            smoke: Smoke { heat: 0.9, puffs: 9 },
            punch: 3.0,
            force: 2.6,
            hand: REST,
            ..fed(Feeding { grip: v(0.0, -0.022, -0.17), grab: v(0.0, -0.005, 0.18), reload: Reload::new(ReloadKind::Shotgun, 1.0) })
        },
        WeaponName::Beretta => Weapon {
            title: "Beretta",
            automatic: false,
            interval: 0.21,
            damage: 28.0,
            range: Some(160.0),
            falloff: [16.0, 50.0, 0.4],
            capacity: 12,
            reserve: 48,
            bolt_locks: true,
            at: v(0.07, -0.076, -0.21),
            turn: v(0.0, 0.03, 0.0),
            muzzle: v(0.0, 0.0258, -0.14),
            slide_travel: 0.034,
            climb: 0.023,
            spread: 0.002,
            flash: 0.09,
            port: v(0.014, 0.03, -0.01),
            toss: 0.9,
            smoke: Smoke { heat: 0.45, puffs: 3 },
            punch: 6.0,
            force: 2.4,
            hand: HIDDEN,
            ..fed(Feeding { grip: v(-0.004, -0.11, 0.06), grab: REST, reload: Reload::new(ReloadKind::Pistol, 1.0) })
        },
        WeaponName::Mp9 => Weapon {
            title: "MP9",
            automatic: true,
            interval: 0.06,
            damage: 15.0,
            range: Some(180.0),
            falloff: [14.0, 45.0, 0.4],
            capacity: 30,
            reserve: 120,
            bolt_locks: true,
            at: v(0.084, -0.097, -0.25),
            turn: v(0.01, 0.045, 0.0),
            muzzle: v(0.0, 0.0127, -0.175),
            slide_travel: 0.035,
            climb: 0.0058,
            spread: 0.009,
            flash: 0.08,
            port: v(0.014, 0.016, 0.02),
            toss: 1.0,
            smoke: Smoke { heat: 0.1, puffs: 3 },
            punch: 5.0,
            force: 2.0,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.04, -0.1), v(-0.004, -0.115, 0.02), Some(v(-0.04, 0.02, 0.07)), 0.92, false))
        },
        WeaponName::Apc9 => Weapon {
            title: "APC9",
            automatic: true,
            interval: 0.07,
            damage: 15.0,
            range: Some(220.0),
            falloff: [18.0, 60.0, 0.45],
            capacity: 30,
            reserve: 120,
            bolt_locks: true,
            at: v(0.09, -0.106, -0.28),
            turn: v(0.015, 0.05, 0.0),
            muzzle: v(0.0, 0.0175, -0.235),
            slide_travel: 0.035,
            climb: 0.0062,
            spread: 0.007,
            flash: 0.1,
            port: v(0.021, 0.018, 0.0),
            toss: 1.0,
            smoke: Smoke { heat: 0.13, puffs: 2 },
            punch: 6.0,
            force: 2.4,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.041, -0.12), v(-0.004, -0.14, -0.035), Some(v(-0.045, 0.045, -0.034)), 1.0, false))
        },
        WeaponName::Scar => Weapon {
            title: "SCAR-H",
            automatic: true,
            interval: 0.115,
            damage: 24.0,
            range: Some(450.0),
            falloff: [60.0, 200.0, 0.6],
            capacity: 20,
            reserve: 80,
            bolt_locks: true,
            at: v(0.098, -0.12, -0.35),
            turn: v(0.015, 0.05, 0.0),
            muzzle: v(0.0, 0.0122, -0.56),
            slide_travel: 0.045,
            climb: 0.0135,
            spread: 0.005,
            flash: 0.15,
            port: v(0.024, 0.014, -0.01),
            toss: 1.2,
            smoke: Smoke { heat: 0.22, puffs: 3 },
            punch: 11.0,
            force: 3.6,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.051, -0.17), v(-0.004, -0.105, -0.008), Some(v(-0.04, 0.035, -0.1)), 1.08, false))
        },
        WeaponName::Aa12 => Weapon {
            title: "AA-12",
            automatic: true,
            interval: 0.22,
            damage: 9.0,
            capacity: 20,
            reserve: 40,
            pellets: Some(8),
            range: Some(50.0),
            falloff: [8.0, 22.0, 0.0],
            at: v(0.108, -0.158, -0.33),
            turn: v(0.0, 0.03, 0.0),
            muzzle: v(0.0, 0.0115, -0.455),
            slide_travel: 0.05,
            climb: 0.016,
            spread: 0.05,
            flash: 0.17,
            port: v(0.026, 0.02, 0.03),
            toss: 0.85,
            smoke: Smoke { heat: 0.5, puffs: 5 },
            punch: 3.0,
            force: 2.4,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.06, -0.17), v(-0.02, -0.17, 0.02), Some(v(-0.02, 0.09, -0.09)), 1.3, false))
        },
        WeaponName::Mrad => Weapon {
            title: "MRAD",
            automatic: false,
            interval: 1.2,
            damage: 100.0,
            range: Some(600.0),
            falloff: [400.0, 600.0, 0.8],
            capacity: 10,
            reserve: 30,
            cycle: Some(BoltCycle { time: 0.95, delay: 0.16, eject: 0.42, push: 0.5 }),
            bolt: Some(BoltReach { reach: v(0.05, 0.095, -0.1), axis: v(0.0, 0.0165, 0.0), turn: 0.9 }),
            at: v(0.105, -0.127, -0.4),
            turn: v(0.01, 0.045, 0.0),
            muzzle: v(0.0, 0.0155, -0.85),
            slide_travel: 0.09,
            climb: 0.034,
            spread: 0.0015,
            flash: 0.19,
            port: v(0.026, 0.02, 0.0),
            toss: 0.7,
            smoke: Smoke { heat: 0.8, puffs: 7 },
            punch: 18.0,
            force: 6.0,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.011, -0.1), v(-0.004, -0.08, 0.012), None, 1.12, true))
        },
        WeaponName::Barrett => Weapon {
            title: "Barrett",
            automatic: false,
            interval: 0.85,
            damage: 160.0,
            range: Some(600.0),
            falloff: [300.0, 600.0, 0.8],
            capacity: 5,
            reserve: 15,
            bolt_locks: true,
            at: v(0.112, -0.138, -0.5),
            turn: v(0.01, 0.04, 0.0),
            muzzle: v(0.0, 0.0176, -0.85),
            slide_travel: 0.1,
            climb: 0.055,
            spread: 0.0015,
            flash: 0.28,
            port: v(0.04, 0.024, 0.08),
            toss: 1.15,
            smoke: Smoke { heat: 1.0, puffs: 12 },
            punch: 26.0,
            force: 9.0,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.011, -0.1), v(-0.004, -0.13, 0.1), Some(v(-0.055, 0.02, 0.1)), 1.4, false))
        },
        WeaponName::Ak12 => Weapon {
            title: "АК-12",
            automatic: true,
            interval: 0.092,
            damage: 20.0,
            range: Some(380.0),
            falloff: [45.0, 140.0, 0.5],
            capacity: 30,
            reserve: 120,
            at: v(0.096, -0.101, -0.3),
            turn: v(0.015, 0.05, 0.0),
            muzzle: v(0.0, 0.0012, -0.53),
            slide_travel: 0.065,
            climb: 0.0086,
            spread: 0.006,
            flash: 0.14,
            port: v(0.024, 0.012, 0.0),
            toss: 1.5,
            smoke: Smoke { heat: 0.2, puffs: 2 },
            punch: 10.0,
            force: 3.2,
            hand: REST,
            ..fed(Feeding::rocked(v(0.0, -0.061, -0.157), v(-0.004, -0.125, -0.025), v(0.043, 0.014, -0.05), 0.95))
        },
        WeaponName::Akm => Weapon {
            title: "АКМ",
            automatic: true,
            interval: 0.15,
            damage: 34.0,
            range: Some(350.0),
            falloff: [35.0, 110.0, 0.5],
            capacity: 30,
            reserve: 90,
            at: v(0.096, -0.121, -0.33),
            turn: v(0.015, 0.05, 0.0),
            muzzle: v(0.0, 0.0175, -0.5),
            slide_travel: 0.075,
            climb: 0.019,
            spread: 0.007,
            flash: 0.21,
            port: v(0.026, 0.03, 0.01),
            toss: 1.9,
            smoke: Smoke { heat: 0.36, puffs: 4 },
            punch: 16.0,
            force: 5.0,
            hand: REST,
            ..fed(Feeding::rocked(v(0.0, -0.049, -0.157), v(-0.004, -0.115, -0.03), v(0.04, 0.03, -0.045), 1.05))
        },
        WeaponName::Vityaz => Weapon {
            title: "Витязь",
            automatic: true,
            interval: 0.09,
            damage: 20.0,
            range: Some(220.0),
            falloff: [20.0, 65.0, 0.45],
            capacity: 30,
            reserve: 120,
            at: v(0.09, -0.112, -0.27),
            turn: v(0.015, 0.05, 0.0),
            muzzle: v(0.0, 0.0138, -0.345),
            slide_travel: 0.055,
            climb: 0.0052,
            spread: 0.007,
            flash: 0.115,
            port: v(0.021, 0.03, 0.01),
            toss: 1.3,
            smoke: Smoke { heat: 0.12, puffs: 2 },
            punch: 7.0,
            force: 2.6,
            hand: REST,
            ..fed(Feeding::rocked(v(0.0, -0.051, -0.118), v(-0.004, -0.13, -0.055), v(0.042, 0.021, -0.05), 0.95))
        },
        WeaponName::Pp2000 => Weapon {
            title: "ПП-2000",
            automatic: true,
            interval: 0.11,
            damage: 25.0,
            range: Some(170.0),
            falloff: [12.0, 40.0, 0.35],
            capacity: 20,
            reserve: 120,
            bolt_locks: true,
            at: v(0.084, -0.105, -0.25),
            turn: v(0.01, 0.045, 0.0),
            muzzle: v(0.0, 0.0225, -0.21),
            slide_travel: 0.045,
            climb: 0.014,
            spread: 0.009,
            flash: 0.115,
            port: v(0.016, 0.026, -0.005),
            toss: 1.25,
            smoke: Smoke { heat: 0.2, puffs: 3 },
            punch: 9.0,
            force: 3.0,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.045, -0.12), v(-0.004, -0.115, 0.0), Some(v(-0.036, 0.026, -0.02)), 0.9, false))
        },
        WeaponName::Saiga => Weapon {
            title: "Сайга-12",
            automatic: false,
            interval: 0.34,
            damage: 13.0,
            capacity: 8,
            reserve: 32,
            pellets: Some(8),
            range: Some(50.0),
            falloff: [9.0, 24.0, 0.0],
            at: v(0.1, -0.135, -0.32),
            turn: v(0.0, 0.03, 0.0),
            muzzle: v(0.0, 0.0314, -0.51),
            slide_travel: 0.08,
            climb: 0.034,
            spread: 0.043,
            flash: 0.25,
            port: v(0.024, 0.034, 0.0),
            toss: 1.3,
            smoke: Smoke { heat: 0.9, puffs: 9 },
            punch: 4.0,
            force: 3.2,
            hand: REST,
            ..fed(Feeding::rocked(v(0.0, -0.031, -0.18), v(-0.004, -0.12, -0.025), v(0.045, 0.042, -0.062), 1.1))
        },
        WeaponName::Svch => Weapon {
            title: "СВЧ",
            automatic: false,
            interval: 0.45,
            damage: 55.0,
            range: Some(600.0),
            falloff: [180.0, 450.0, 0.7],
            capacity: 10,
            reserve: 40,
            bolt_locks: true,
            at: v(0.104, -0.122, -0.41),
            turn: v(0.01, 0.045, 0.0),
            muzzle: v(0.0, 0.0172, -0.545),
            slide_travel: 0.08,
            climb: 0.032,
            spread: 0.0025,
            flash: 0.23,
            port: v(0.024, 0.02, 0.03),
            toss: 1.6,
            smoke: Smoke { heat: 0.7, puffs: 7 },
            punch: 18.0,
            force: 6.0,
            hand: REST,
            ..fed(Feeding::swapped(v(0.0, -0.011, -0.165), v(-0.004, -0.11, 0.02), Some(v(-0.045, 0.033, -0.017)), 1.15, false))
        },
    }
}
