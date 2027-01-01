use crate::protocol::{Barrel, Caliber, Weapon};

const THROUGH_CAR: f32 = 0.5;

/// Скорострельность и дробь те же, что в браузере: src/weapon/catalog.ts.
#[derive(Clone, Copy)]
pub struct Rules {
    pub interval: f64,
    pub rays: usize,
    pub range: f32,
    pub damage: f32,
    /// Полный урон до, дальше уже не падает, какая доля остаётся.
    falloff: (f32, f32, f32),
}

const RIFLE: Rules = Rules {
    interval: 85.0,
    rays: 1,
    range: 350.0,
    damage: 18.0,
    falloff: (40.0, 130.0, 0.5),
};
/// M4, пересобранная под пистолетный патрон.
const RIFLE_NINE: Rules = Rules {
    interval: 64.0,
    rays: 1,
    range: 200.0,
    damage: 15.0,
    falloff: (18.0, 60.0, 0.45),
};
/// M4, пересобранная под крупный патрон.
const RIFLE_HEAVY: Rules = Rules {
    interval: 360.0,
    rays: 1,
    range: 350.0,
    damage: 55.0,
    falloff: (60.0, 200.0, 0.6),
};
const PISTOL: Rules = Rules {
    interval: 170.0,
    rays: 1,
    range: 150.0,
    damage: 22.0,
    falloff: (14.0, 45.0, 0.35),
};
const SHOTGUN: Rules = Rules {
    interval: 800.0,
    rays: 9,
    range: 50.0,
    damage: 14.0,
    falloff: (8.0, 22.0, 0.0),
};
const BERETTA: Rules = Rules {
    interval: 210.0,
    rays: 1,
    range: 160.0,
    damage: 28.0,
    falloff: (16.0, 50.0, 0.4),
};
const MP9: Rules = Rules {
    interval: 60.0,
    rays: 1,
    range: 180.0,
    damage: 15.0,
    falloff: (14.0, 45.0, 0.4),
};
const APC9: Rules = Rules {
    interval: 70.0,
    rays: 1,
    range: 220.0,
    damage: 15.0,
    falloff: (18.0, 60.0, 0.45),
};
const SCAR: Rules = Rules {
    interval: 115.0,
    rays: 1,
    range: 450.0,
    damage: 24.0,
    falloff: (60.0, 200.0, 0.6),
};
const AA12: Rules = Rules {
    interval: 220.0,
    rays: 8,
    range: 50.0,
    damage: 9.0,
    falloff: (8.0, 22.0, 0.0),
};
const MRAD: Rules = Rules {
    interval: 1200.0,
    rays: 1,
    range: 600.0,
    damage: 100.0,
    falloff: (400.0, 600.0, 0.8),
};
const BARRETT: Rules = Rules {
    interval: 850.0,
    rays: 1,
    range: 600.0,
    damage: 160.0,
    falloff: (300.0, 600.0, 0.8),
};
const AK12: Rules = Rules {
    interval: 92.0,
    rays: 1,
    range: 380.0,
    damage: 20.0,
    falloff: (45.0, 140.0, 0.5),
};
const AKM: Rules = Rules {
    interval: 150.0,
    rays: 1,
    range: 350.0,
    damage: 34.0,
    falloff: (35.0, 110.0, 0.5),
};
const VITYAZ: Rules = Rules {
    interval: 90.0,
    rays: 1,
    range: 220.0,
    damage: 20.0,
    falloff: (20.0, 65.0, 0.45),
};
const PP2000: Rules = Rules {
    interval: 110.0,
    rays: 1,
    range: 170.0,
    damage: 25.0,
    falloff: (12.0, 40.0, 0.35),
};
const SAIGA: Rules = Rules {
    interval: 340.0,
    rays: 8,
    range: 50.0,
    damage: 13.0,
    falloff: (9.0, 24.0, 0.0),
};
const SVCH: Rules = Rules {
    interval: 450.0,
    rays: 1,
    range: 600.0,
    damage: 55.0,
    falloff: (180.0, 450.0, 0.7),
};

pub fn rules(weapon: Weapon) -> Option<&'static Rules> {
    match weapon {
        Weapon::Empty => None,
        Weapon::Rifle => Some(&RIFLE),
        Weapon::Pistol => Some(&PISTOL),
        Weapon::Shotgun => Some(&SHOTGUN),
        Weapon::Beretta => Some(&BERETTA),
        Weapon::Mp9 => Some(&MP9),
        Weapon::Apc9 => Some(&APC9),
        Weapon::Scar => Some(&SCAR),
        Weapon::Aa12 => Some(&AA12),
        Weapon::Mrad => Some(&MRAD),
        Weapon::Barrett => Some(&BARRETT),
        Weapon::Ak12 => Some(&AK12),
        Weapon::Akm => Some(&AKM),
        Weapon::Vityaz => Some(&VITYAZ),
        Weapon::Pp2000 => Some(&PP2000),
        Weapon::Saiga => Some(&SAIGA),
        Weapon::Svch => Some(&SVCH),
    }
}

/// Правила для пересобранного оружия. None, если такого собрать нельзя.
pub fn built(weapon: Weapon, caliber: Caliber, barrel: Barrel) -> Option<Rules> {
    if weapon != Weapon::Rifle && (caliber != Caliber::Own || barrel != Barrel::Usual) {
        return None;
    }
    let base = match caliber {
        Caliber::Own => *rules(weapon)?,
        Caliber::Nine => RIFLE_NINE,
        Caliber::Heavy => RIFLE_HEAVY,
    };
    Some(base.reaching(match barrel {
        Barrel::Usual => 1.0,
        Barrel::Short => 0.6,
        Barrel::Long => 1.9,
    }))
}

impl Rules {
    fn reaching(self, reach: f32) -> Self {
        let (full, far, least) = self.falloff;
        Self {
            falloff: (full * reach, far * reach, least),
            ..self
        }
    }

    pub fn damage(&self, distance: f32, in_car: bool) -> f32 {
        let (full, far, least) = self.falloff;
        let power = least + (1.0 - least) * ((far - distance) / (far - full)).clamp(0.0, 1.0);
        self.damage * power * if in_car { THROUGH_CAR } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_fades_with_distance_to_its_least_share() {
        assert_eq!(SHOTGUN.damage(5.0, false), 14.0);
        assert_eq!(SHOTGUN.damage(15.0, false), 7.0);
        assert_eq!(SHOTGUN.damage(30.0, false), 0.0);
        assert_eq!(PISTOL.damage(10.0, false), 22.0);
        assert!((PISTOL.damage(100.0, false) - 7.7).abs() < 1e-3);
    }

    #[test]
    fn sniper_kills_with_one_bullet_from_afar_and_rifle_does_not() {
        assert_eq!(MRAD.damage(400.0, false), 100.0);
        assert!(BARRETT.damage(600.0, false) > 100.0);
        assert!(RIFLE.damage(200.0, false) < 10.0);
    }

    #[test]
    fn barrel_changes_reach_of_rifle_only() {
        let damage = |barrel| built(Weapon::Rifle, Caliber::Own, barrel).unwrap().damage(70.0, false);
        assert!(damage(Barrel::Short) < damage(Barrel::Usual) && damage(Barrel::Usual) < damage(Barrel::Long));
        assert!(built(Weapon::Pistol, Caliber::Own, Barrel::Long).is_none());
        assert!(built(Weapon::Pistol, Caliber::Heavy, Barrel::Usual).is_none());
    }

    #[test]
    fn heavy_rifle_kills_with_two_bullets() {
        let heavy = built(Weapon::Rifle, Caliber::Heavy, Barrel::Usual).unwrap();
        assert!(heavy.damage(50.0, false) * 2.0 >= 100.0);
    }

    #[test]
    fn car_takes_half() {
        assert_eq!(PISTOL.damage(5.0, true), 11.0);
        assert_eq!(MRAD.damage(5.0, true), 50.0);
    }
}
