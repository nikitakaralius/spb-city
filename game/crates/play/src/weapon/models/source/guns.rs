//! Из чего сделано каждое оружие.

use super::Rgb;
use super::pieces::*;
use super::recipe::Move::{Grow, Longer, TallPost, Turned};
use super::recipe::{Bones, GunSource, Move, Piece};
use crate::weapon::catalog::v;
use crate::weapon::names::{Part, WeaponName};

type Modules = Vec<(Part, Vec<Piece>)>;
type Paint = &'static [(&'static str, Rgb)];

/// Модель, разрезанная на детали с именами рамы, затвора и магазина.
struct Cut {
    file: &'static str,
    colors: Paint,
}

impl Cut {
    fn piece(&self, moves: &[Move]) -> Piece {
        Piece::new(self.file, moves, self.colors)
    }

    /// Перед слитой модели.
    fn front(&self, to: f64, moves: &[Move]) -> Piece {
        self.piece(moves).only(&["frame"]).sliced(NOSE, to)
    }

    /// Её зад.
    fn back(&self, from: f64, moves: &[Move]) -> Piece {
        self.piece(moves).only(&["frame"]).sliced(from, TAIL)
    }

    /// `own`: какая деталь модели каким модулем стала.
    fn gun(&self, own: &[(Part, &'static str)], more: Modules, trim: [f64; 2]) -> GunSource {
        let bones: Vec<&'static str> = own.iter().map(|(_, bone)| *bone).collect();
        let mut modules: Modules = own.iter().map(|&(part, bone)| (part, vec![self.piece(&[]).only(&[bone])])).collect();
        for (part, pieces) in more {
            match modules.iter_mut().find(|(one, _)| *one == part) {
                Some((_, old)) => *old = pieces,
                None => modules.push((part, pieces)),
            }
        }
        GunSource {
            bones: Bones::new(&[("slide", Part::Slide), ("magazine", Part::Magazine)]).without(&bones),
            pieces: vec![self.piece(&[])],
            trim: Some(trim),
            modules,
        }
    }
}

const APC9: Cut = Cut { file: "APC9_TastyTony", colors: &[] };

/// Само оружие без модулей.
pub fn gun_source(name: WeaponName) -> GunSource {
    match name {
        WeaponName::Pistol => pistol(),
        WeaponName::Rifle => rifle(),
        WeaponName::Shotgun => shotgun(),
        WeaponName::Beretta => beretta(),
        WeaponName::Mp9 => mp9(),
        WeaponName::Apc9 => apc9(),
        WeaponName::Scar => scar(),
        WeaponName::Aa12 => aa12(),
        WeaponName::Mrad => mrad(),
        WeaponName::Barrett => barrett(),
        WeaponName::Ak12 => ak12(),
        WeaponName::Akm => akm(),
        WeaponName::Vityaz => vityaz(),
        WeaponName::Pp2000 => pp2000(),
        WeaponName::Saiga => saiga(),
        WeaponName::Svch => svch(),
    }
}

fn pistol() -> GunSource {
    const HOME: Move = shift(0.0, 0.0248, -0.002);
    let glock = |moves: &[Move]| Piece::new("Glock17_notcplkerry", moves, GLOCK);
    GunSource {
        bones: Bones::new(&[
            ("slide", Part::Slide),
            ("rear_sight", Part::Slide),
            ("front_sight", Part::Slide),
            ("extractor", Part::Slide),
            ("magazine", Part::Magazine),
        ])
        .without(&["barrel", "magazine_follower", "9mm", "Circle", "recoil_spring_guide"]),
        pieces: vec![glock(&[HOME])],
        trim: None,
        modules: vec![
            (Part::Guard, vec![glock(&[HOME]).only(&["barrel"])]),
            (Part::LongBarrel, vec![glock(&[HOME, push(-0.09, -0.045)]).only(&["barrel"])]),
            (Part::SteadyStock, vec![pistol_stock(0.008, 0.072)]),
            (Part::AutoMagazine, vec![Piece::new("G18_notcplkerry", &[shift(-0.1, 0.0248, -0.002)], GLOCK).only(&["magazine_33rnd"])]),
        ],
    }
}

fn rifle() -> GunSource {
    const HANDGUARD: &[&str] = &["handguard_upper", "handguard_lower", "handguard_cap_rear", "handguard_cap_front"];
    let ris = || from_m4_parts(&[shift(0.1, -0.3, 0.0)], &["M4A1_RIS", "M4A1_RIS_lower"]);
    let recolored_m4 = |file: &'static str, moves: &[Move], polymer: Rgb| Piece::new(file, moves, &recolored(M4, &[("polymer", polymer)]));
    GunSource {
        bones: Bones::new(&[("bolt_carrier", Part::Slide), ("bolt", Part::Slide)])
            .without(&[
                "carryhandle",
                "rear_sight",
                "rear_sight_base",
                "gas_block",
                "flash_hider",
                "magazine",
                "follower",
                "M855 - light AP",
            ])
            .without(HANDGUARD)
            .without(&["heeatshield", "barrel", "gas_tube", "buttstock", "buffer_tube"]),
        pieces: vec![
            Piece::new("M4A1_notcplkerry", &[], M4),
            Piece { part: Some(Part::Magazine), ..m4_magazine(-0.1, 0.2, &["PMAG_30", "floorplate"]) },
        ],
        trim: None,
        modules: vec![
            (Part::Irons, vec![from_m4(&[], &["gas_block"]), from_m4_parts(&[shift(0.0, 0.0, -0.1)], &["sights", "rear_sight"])]),
            (Part::Guard, vec![from_m4(&[], &["barrel"]), ris()]),
            (
                Part::Classic,
                vec![
                    recolored_m4("M4A1_notcplkerry", &[], POLYMER).only(HANDGUARD),
                    from_m4(&[], &["barrel"]),
                    from_m4_parts(&[shift(0.1, 0.0, 0.084)], &["gas_block"]),
                ],
            ),
            (
                Part::ShortBarrel,
                vec![from_m4_parts(&[], &["barrel"]), from_m4_parts(&[shift(0.1, -0.1, 0.0)], &["Mk18_RIS", "Mk18_RIS_lower"])],
            ),
            (Part::LongBarrel, vec![from_m4(&[Longer], &["barrel"]), ris()]),
            (Part::PdwBarrel, vec![from_honey(&["guard", "suppressor"])]),
            (Part::Stock, vec![from_m4(&[], &["buttstock", "buffer_tube"])]),
            (Part::NoStock, vec![from_m4(&[], &["buffer_tube"])]),
            (Part::PdwStock, vec![from_honey(&["stock"])]),
            (Part::SteadyStock, vec![scar_stock(shift(0.0, 0.0, -0.045), TAN)]),
            (Part::FlipIrons, vec![flip_up(0.0, 0.005, 0.0)]),
            (Part::DrumMagazine, vec![m4_magazine(0.0, 0.715, &["Magpul_PMAG_D60"])]),
            (Part::SwiftMagazine, vec![APC9.piece(&[]).only(&["magazine"])]),
            (Part::HeavyMagazine, vec![recolored_m4("M4_Magazines_notcplkerry", &[shift(-0.3, 0.0, 0.2)], TAN).only(&["PMAG_10"])]),
            (Part::Hider, vec![from_m4(&[], &["flash_hider"])]),
            (Part::OwnSuppressor, vec![from_m4_parts(&[], &["suppressor"])]),
            (Part::ShortMagazine, vec![m4_magazine(0.0, 0.1, &["magazine_20rnd"])]),
            (Part::LongMagazine, vec![m4_magazine(0.1, 0.2, &["PMAG_40"])]),
        ],
    }
}

fn shotgun() -> GunSource {
    const HOME: Move = shift(0.0, 0.03, 0.008);
    let r870 = |moves: &[Move]| Piece::new("R870_notcplkerry", moves, R870);
    let barrel = |moves: &[Move]| vec![r870(moves).only(&["barrel"])];
    let stock = || r870(&[HOME]).only(&["buttstock_wooden"]);
    GunSource {
        bones: Bones::new(&[("forend_tube_assembly", Part::Slide), ("handguard_wooden", Part::Slide)]).without(&[
            "shell",
            "barrel",
            "buttstock_wooden",
        ]),
        pieces: vec![r870(&[HOME]), Piece { part: Some(Part::Magazine), ..r870(&[shift(0.0, 0.0, 0.04)]).only(&["shell"]) }],
        trim: None,
        modules: vec![
            (Part::Guard, barrel(&[HOME])),
            (Part::ShortBarrel, barrel(&[HOME, push(-0.4, 0.14)])),
            (Part::LongBarrel, barrel(&[HOME, push(-0.4, -0.12)])),
            (Part::Stock, vec![stock()]),
            (Part::NoStock, vec![stock().sliced(NOSE, 0.272)]),
            (Part::SteadyStock, vec![stock().sliced(NOSE, 0.262), polymer_stock(0.008, 0.235)]),
        ],
    }
}

fn beretta() -> GunSource {
    const HOME: Move = shift(0.0, 0.0258, -0.004);
    let m9 = |moves: &[Move]| Piece::new("M9_notcplkerry", moves, M9);
    GunSource {
        bones: Bones::new(&[("slide", Part::Slide), ("rear_sight", Part::Slide), ("safety", Part::Slide), ("magazine", Part::Magazine)])
            .without(&["barrel", "cartridge", "magazine_follower", "sear", "trigger_bar", "recoil_spring_guide"]),
        pieces: vec![m9(&[HOME])],
        trim: None,
        modules: vec![
            (Part::Guard, vec![m9(&[HOME]).only(&["barrel"])]),
            (Part::LongBarrel, vec![m9(&[HOME, push(-0.09, -0.06)]).only(&["barrel"])]),
            (Part::SteadyStock, vec![pistol_stock(0.005, 0.078)]),
        ],
    }
}

fn mp9() -> GunSource {
    let gun = Cut { file: "MP9_TastyTony", colors: MP9 };
    let more = vec![
        (Part::Guard, vec![gun.front(-0.115, &[])]),
        (Part::LongBarrel, vec![gun.front(-0.115, &[push(-0.145, -0.1)])]),
        (Part::Stock, vec![gun.back(0.135, &[])]),
        (Part::SteadyStock, vec![APC9.back(0.145, &[shift(0.0, -0.034, -0.014)])]),
        (Part::DrumMagazine, vec![drum_at(-0.07, 0.01, 0.8)]),
    ];
    gun.gun(&[(Part::Irons, "irons"), (Part::Vertical, "grip")], more, [-0.115, 0.135])
}

fn apc9() -> GunSource {
    let grown = Grow { around: v(0.0, -0.06, -0.035), times: v(1.25, 0.85, 1.35) };
    let more = vec![
        (Part::Guard, vec![APC9.front(-0.07, &[])]),
        (Part::ShortBarrel, vec![APC9.front(-0.07, &[]).sliced(-0.132, -0.07), APC9.front(-0.13, &[shift(0.0, 0.0, 0.052)])]),
        (Part::LongBarrel, vec![APC9.front(-0.07, &[push(-0.2, -0.13)])]),
        (Part::Stock, vec![APC9.back(0.145, &[])]),
        (Part::PdwStock, vec![pdw_stock(0.02, 0.145)]),
        (Part::SteadyStock, vec![scar_stock(shift(0.0, 0.012, 0.145 - 0.21), GRAPHITE)]),
        (Part::DrumMagazine, vec![drum_at(-0.045, -0.035, 0.8)]),
        (Part::HeavyMagazine, vec![APC9.piece(&[grown]).only(&["magazine"])]),
    ];
    APC9.gun(&[(Part::Irons, "irons")], more, [-0.07, 0.145])
}

fn scar() -> GunSource {
    const HOME: Move = shift(0.0, 0.0122, -0.0345);
    const IRONS: &[&str] = &["rearsight", "rearsight_base", "frontsight", "frontsight_base"];
    let gun = |moves: &[Move]| Piece::new("SCAR_notcplkerry", moves, SCAR);
    let front = |moves: &[Move]| vec![gun(moves).only(&["upper", "rail_sides"]).sliced(NOSE, -0.16)];
    let marksman = Piece::new("SCAR_PR_notcplkerry", &[shift(0.0, 0.0122, -0.0745), push(-0.5, -0.03)], SCAR);
    GunSource {
        bones: Bones::new(&[("Charging_handle", Part::Slide), ("bolt_carrier_group", Part::Slide), ("mag", Part::Magazine)])
            .without(IRONS)
            .without(&["muzzle_brake", "308 lol", "308 lol.001", "stock_base", "stock", "stock_butt", "shoulder_pad"]),
        pieces: vec![gun(&[HOME])],
        trim: Some([-0.16, TAIL]),
        modules: vec![
            (Part::Irons, vec![gun(&[HOME]).only(IRONS)]),
            (Part::Hider, vec![gun(&[HOME]).only(&["muzzle_brake"])]),
            (Part::OwnSuppressor, vec![Piece::new("SCAR_Parts_notcplkerry", &[shift(0.0, 0.0122, -0.0745)], SCAR).only(&["silencer"])]),
            (Part::Guard, front(&[HOME])),
            (Part::ShortBarrel, front(&[HOME, push(-0.37, 0.11)])),
            (Part::LongBarrel, vec![marksman.only(&["lower"]).sliced(NOSE, -0.16)]),
            (Part::Stock, vec![scar_stock(shift(0.0, 0.0122, 0.1755 - 0.21), TAN)]),
            (Part::NoStock, vec![gun(&[HOME]).only(&["stock_base"])]),
            (Part::PdwStock, vec![pdw_stock(0.02, 0.18)]),
            (Part::SteadyStock, vec![sniper_stock(0.0122, 0.18, TAN)]),
            (
                Part::DrumMagazine,
                vec![
                    Piece::new("Drum308_notcplkerry", &[shift(0.0, 0.0122, 0.012)], &[("polymer_black", POLYMER)])
                        .only(&["Magpul_PMAG_D50_LR_SR"]),
                ],
            ),
            (Part::SwiftMagazine, vec![Piece::new("SCAR_L_notcplkerry", &[HOME], SCAR_L).only(&["magazine"])]),
        ],
    }
}

fn aa12() -> GunSource {
    let gun = Cut { file: "AA12_TastyTony", colors: &[] };
    let more = vec![
        (Part::Irons, vec![gun.piece(&[TallPost]).only(&["irons"])]),
        (Part::Guard, vec![gun.front(-0.34, &[])]),
        (Part::ShortBarrel, vec![gun.front(-0.34, &[push(-0.4, 0.06)])]),
        (Part::LongBarrel, vec![gun.front(-0.34, &[push(-0.4, -0.14)])]),
        (Part::Stock, vec![gun.back(0.25, &[])]),
        (Part::PdwStock, vec![pdw_stock(0.03, 0.25)]),
        (Part::DrumMagazine, vec![drum_at(0.0, -0.03, 1.25)]),
    ];
    gun.gun(&[(Part::Irons, "irons")], more, [-0.34, 0.25])
}

/// Магазин на десять винтовочных патронов.
fn ten_rounds(y: f64, z: f64) -> Piece {
    let colors = recolored(SCAR, &[("tan_grip", POLYMER), ("mag_fde", POLYMER)]);
    Piece::new("SCAR_PR_notcplkerry", &[shift(0.0, y, z)], &colors).only(&["mag_10"])
}

fn mrad() -> GunSource {
    let gun = Cut { file: "MRAD_TastyTony", colors: MRAD };
    let more = vec![
        (Part::Irons, vec![flip_up(0.0, 0.023, 0.0)]),
        (Part::Guard, vec![gun.front(-0.35, &[])]),
        (Part::ShortBarrel, vec![gun.front(-0.35, &[push(-0.6, 0.22)])]),
        (Part::LongBarrel, vec![gun.front(-0.35, &[push(-0.6, -0.12)])]),
        (Part::Stock, vec![gun.back(0.235, &[])]),
        (Part::PdwStock, vec![pdw_stock(0.016, 0.235)]),
        (Part::SwiftMagazine, vec![ten_rounds(-0.01, -0.065)]),
    ];
    gun.gun(&[(Part::Hider, "hider")], more, [-0.35, 0.235])
}

fn barrett() -> GunSource {
    let gun = Cut { file: "Barrett_M82_TastyTony", colors: M82 };
    let more = vec![
        (Part::Irons, vec![flip_up(0.0, 0.034, 0.05)]),
        (Part::Guard, vec![gun.front(-0.34, &[])]),
        (Part::ShortBarrel, vec![gun.front(-0.34, &[push(-0.6, 0.2)])]),
        (Part::LongBarrel, vec![gun.front(-0.34, &[push(-0.6, -0.13)])]),
    ];
    gun.gun(&[(Part::Hider, "hider")], more, [-0.34, TAIL])
}

const HOME: Move = shift(0.0, 0.0, 0.0);
const AK_BOLT: [(&str, Part); 3] = [("bolt_carrier", Part::Slide), ("bolt", Part::Slide), ("magazine", Part::Magazine)];

fn ak12() -> GunSource {
    let gun = || Piece::new("AK12_notcplkerry", &[], AK12);
    let guards = [GUARDS, &["side_rails"]].concat();
    let carbine = recolored(AKSU, &[("wood", POLYMER)]);
    let mut hexagon = ak_front("AK12_notcplkerry", AK12, HOME, &[]);
    hexagon.push(hexagon_guard(HEXAGON, 0.0, 0.0));
    let mut long = ak_front("AK12_notcplkerry", AK12, push(-0.4, -0.14), &[]);
    long.extend([Piece::new("RPK16_notcplkerry", &[Turned], AK12).only(&["handguard", "side_rails"]), bipod_of(0.0, 0.03)]);
    GunSource {
        bones: Bones::new(&AK_BOLT)
            .without(&[
                "rear_sight",
                "handguard_lower",
                "handguard_upper",
                "side_rails",
                "QD_muzzle_brake",
                "stock",
                "folding_stock",
                "gas_plug",
            ])
            .without(&[
                "sear",
                "hammer",
                "recoil_spring",
                "recoil_spring_guide",
                "recoil_spring_guide_rear",
                "follower",
                "545",
                "casing_545",
            ]),
        pieces: vec![gun()],
        trim: Some([AK_CUT, 0.2]),
        modules: vec![
            (Part::Irons, vec![gun().only(&["rear_sight"])]),
            (Part::Guard, ak_front("AK12_notcplkerry", AK12, HOME, &guards)),
            (Part::Brake, vec![gun().only(&["QD_muzzle_brake"])]),
            (Part::Hexagon, hexagon),
            (Part::ShortBarrel, ak_front("AKS74UN_notcplkerry", &carbine, HOME, GUARDS)),
            (Part::LongBarrel, long),
            (Part::Stock, vec![polymer_stock(0.0, 0.185)]),
            (Part::PdwStock, vec![folding_stock(0.0, 0.0)]),
            (Part::SteadyStock, vec![club_stock(0.0, POLYMER)]),
            (Part::DrumMagazine, vec![ak_drum(0.0)]),
            (Part::HeavyMagazine, vec![ak_magazine(0.1, 0.0, 0.3, AKM, "mag_AKM_ribbed")]),
            (Part::LongMagazine, vec![ak_magazine(0.1, 0.0, 0.0, AK_MAGAZINE, "mag_RPK_bake")]),
            (Part::OwnSuppressor, vec![suppressor(0.0, -0.41)]),
        ],
    }
}

fn akm() -> GunSource {
    const UP: f64 = 0.0175;
    const HOME: Move = shift(0.0, UP, 0.0);
    let gun = || Piece::new("AKM_notcplkerry", &[HOME], AKM);
    let mut hexagon = ak_front("AKM_notcplkerry", AKM, HOME, &[]);
    hexagon.push(hexagon_guard(&dark_hexagon(), UP, 0.0));
    let wooden = recolored(RPK, &[("polymer_furniture", WOOD), ("polymer_rough", WOOD)]);
    let mut long = ak_front("RPK74M_notcplkerry", &wooden, HOME, GUARDS);
    long.push(bipod_of(UP, 0.0));
    GunSource {
        bones: Bones::new(&AK_BOLT)
            .without(&[
                "rear_sight",
                "muzzle_brake",
                "handguard_lower",
                "handguard_upper",
                "lower_handguard_cover",
                "gas_tube",
                "cleaning_rod",
                "stock",
            ])
            .without(&["sear", "hammer", "recoil_spring_guide", "recoil_spring_guide_rear", "magazine_follower", "Circle"]),
        pieces: vec![gun()],
        trim: Some([AK_CUT, 0.2]),
        modules: vec![
            (Part::Irons, vec![gun().only(&["rear_sight"])]),
            (Part::Guard, ak_front("AKM_notcplkerry", AKM, HOME, GUARDS)),
            (Part::Hexagon, hexagon),
            (Part::ShortBarrel, ak_front("AKS74UN_notcplkerry", AKSU, HOME, GUARDS)),
            (Part::LongBarrel, long),
            (Part::Stock, vec![gun().only(&["stock"])]),
            (Part::PdwStock, vec![folding_stock(UP, 0.0)]),
            (Part::SteadyStock, vec![club_stock(UP, WOOD)]),
            (Part::DrumMagazine, vec![ak_drum(UP)]),
            (Part::SwiftMagazine, vec![ak_magazine(0.0, UP, -0.3, AK_MAGAZINE, "mag_74_bake")]),
            (Part::Brake, vec![gun().only(&["muzzle_brake"])]),
            (Part::LongMagazine, vec![ak_magazine(0.0, UP, 0.0, AKM, "mag_RPK_ribbed")]),
            (Part::OwnSuppressor, vec![suppressor(UP, -0.425)]),
        ],
    }
}

fn vityaz() -> GunSource {
    const HOME: Move = shift(0.0, 0.0138, -0.0135);
    let gun = |moves: &[Move]| Piece::new("Vityaz_notcplkerry", moves, VITYAZ);
    let front = |moves: &[Move], guards: &[&'static str]| gun(moves).only(&[&["barrel"], guards].concat());
    let drum = Piece::new("Bizon_TastyTony", &[shift(0.0, 0.002, -0.08)], &[("Material.002", GRAPHITE), ("Material.007", POLYMER)]);
    GunSource {
        bones: Bones::new(&[("bolt", Part::Slide), ("mag", Part::Magazine)])
            .without(&["rear_sight", "muzzle_brake", "handguard_lower", "handguard_upper", "barrel", "folding_stock"])
            .without(&["hammer", "recoil_spring", "recoil_spring_guide", "recoil_spring_guide_rear", "mag_follower", "9mm", "9mm.006"]),
        pieces: vec![gun(&[HOME])],
        trim: None,
        modules: vec![
            (Part::Irons, vec![gun(&[HOME]).only(&["rear_sight"])]),
            (Part::Guard, vec![front(&[HOME], GUARDS)]),
            (Part::Hexagon, vec![front(&[HOME], &[]), hexagon_guard(&dark_hexagon(), 0.0138, -0.0135)]),
            (Part::LongBarrel, vec![front(&[HOME, push(-0.27, -0.13)], &["handguard_upper"]), hexagon_guard(HEXAGON, 0.0138, -0.0135)]),
            (Part::Stock, vec![gun(&[HOME]).only(&["folding_stock"])]),
            (Part::SteadyStock, vec![polymer_stock(0.0138, 0.137)]),
            (Part::DrumMagazine, vec![drum.only(&["magazine"])]),
            (Part::Brake, vec![gun(&[HOME]).only(&["muzzle_brake"])]),
            (Part::OwnSuppressor, vec![suppressor(0.0138, -0.262)]),
        ],
    }
}

fn pp2000() -> GunSource {
    let gun = Cut { file: "PP2000_TastyTony", colors: &[] };
    let more = vec![
        (Part::Guard, vec![gun.front(-0.15, &[])]),
        (Part::LongBarrel, vec![gun.front(-0.15, &[push(-0.185, -0.11)])]),
        (Part::Stock, vec![gun.back(0.135, &[])]),
        (Part::SteadyStock, vec![pdw_stock(0.018, 0.135)]),
    ];
    gun.gun(&[(Part::Irons, "irons")], more, [-0.15, 0.135])
}

fn saiga() -> GunSource {
    let gun = Cut { file: "Saiga12_TastyTony", colors: SAIGA };
    let more = vec![
        (Part::Guard, vec![gun.front(-0.3, &[])]),
        (Part::ShortBarrel, vec![gun.front(-0.3, &[push(-0.4, 0.13)])]),
        (Part::LongBarrel, vec![gun.front(-0.3, &[push(-0.4, -0.13)])]),
        (Part::Stock, vec![gun.back(0.175, &[])]),
        (Part::PdwStock, vec![folding_stock(0.024, -0.02)]),
        (Part::SteadyStock, vec![polymer_stock(0.03, 0.17)]),
        (Part::DrumMagazine, vec![drum_at(0.015, -0.055, 1.2)]),
    ];
    gun.gun(&[(Part::Irons, "irons")], more, [-0.3, 0.175])
}

fn svch() -> GunSource {
    let gun = Cut { file: "SVCh_TastyTony", colors: SVCH };
    let more = vec![
        (Part::Guard, vec![gun.front(-0.345, &[])]),
        (Part::ShortBarrel, vec![gun.front(-0.345, &[push(-0.43, 0.075)])]),
        (Part::LongBarrel, vec![gun.front(-0.345, &[push(-0.43, -0.15)])]),
        (Part::Stock, vec![gun.back(0.238, &[])]),
        (Part::PdwStock, vec![pdw_stock(0.018, 0.238)]),
        (Part::SteadyStock, vec![sniper_stock(0.014, 0.238, KHAKI)]),
        (Part::HeavyMagazine, vec![ten_rounds(-0.02, -0.055)]),
    ];
    gun.gun(&[(Part::Irons, "irons"), (Part::Hider, "hider")], more, [-0.345, 0.238])
}
