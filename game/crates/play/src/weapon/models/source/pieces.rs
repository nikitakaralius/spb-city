//! Цвета и детали, из которых собирают разное оружие.

use super::Rgb;
use super::recipe::Move::{Grow, Push, Shift, Turned};
use super::recipe::{Colors, Move, Piece};
use crate::weapon::catalog::v;
use crate::weapon::names::Part;

pub const NOSE: f64 = -9.0;
pub const TAIL: f64 = 9.0;

pub const BLACK: Rgb = [0.03, 0.031, 0.036];
pub const GRAPHITE: Rgb = [0.06, 0.063, 0.07];
const COYOTE: Rgb = [0.5, 0.27, 0.095];
const COYOTE_DARK: Rgb = [0.25, 0.135, 0.05];
pub const STEEL: Rgb = [0.24, 0.25, 0.27];
const WHITE: Rgb = [0.8, 0.8, 0.78];
const ORANGE: Rgb = [0.62, 0.17, 0.035];
const SILVER: Rgb = [0.3, 0.31, 0.33];
const SAND: Rgb = [0.44, 0.31, 0.16];
const GUNMETAL: Rgb = [0.1, 0.105, 0.12];
pub const KHAKI: Rgb = [0.27, 0.22, 0.12];
const PLUM: Rgb = [0.13, 0.04, 0.045];
pub const WOOD: Rgb = [0.4, 0.135, 0.035];
const SHELL: Rgb = [0.65, 0.03, 0.02];
const BRASS: Rgb = [0.75, 0.45, 0.1];
pub const POLYMER: Rgb = [0.022, 0.023, 0.027];
pub const BLUED: Rgb = [0.05, 0.053, 0.063];
const BAKELITE: Rgb = [0.34, 0.075, 0.025];
pub const TAN: Rgb = [0.36, 0.215, 0.1];

/// Два цвета, которые у каждого оружия свои: `Mount::paint`.
pub const ACCENT: Rgb = [1.0, 0.0, 1.0];
pub const SHADE: Rgb = [0.0, 1.0, 0.0];

const GLASS: &str = "M_PCL_Flat_Glass";
const CERULEAN: &str = "M_PCL_Flat_Blue.Cerulean";
const BRICK: &str = "M_PCL_Flat_Red.Brick";
const FLAT_BLACK: &str = "M_PCL_Flat_Black";
const LIGHTER_BLACK: &str = "M_PCL_Flat_Black_Lighter";
const DARKER_GREY: &str = "M_PCL_Flat_Grey_Darker";

/// Прозрачное: не рисуем, если модель не дала ему цвет.
pub const HOLLOW: [&str; 2] = [GLASS, CERULEAN];

/// Обычные цвета материалов.
pub fn palette_color(material: &str) -> Option<Rgb> {
    Some(match material {
        FLAT_BLACK => BLACK,
        LIGHTER_BLACK => GRAPHITE,
        DARKER_GREY => COYOTE,
        "M_PCL_Flat_Grey_Dark" | "M_PCL_Flat_Grey_Light" => STEEL,
        "M_PCL_Flat_White" => WHITE,
        "M_PCL_Flat_Brown.Chestnut" => [0.55, 0.16, 0.06],
        "M_PCL_Flat_Yellow.Brass" => BRASS,
        "M_PCL_Flat_Grey_Lighter" => [0.45, 0.45, 0.45],
        BRICK => SHELL,
        "M_PCL_Flat_Brown.Bole" => [0.2, 0.12, 0.06],
        _ => return None,
    })
}

pub const AK12: &[(&str, Rgb)] = &[
    ("finish", BLUED),
    ("finish_milled", STEEL),
    ("polymer_furniture", POLYMER),
    ("polymer_mag", BLACK),
    ("mag_translucent", [0.16, 0.13, 0.08]),
    ("follower_indicator", ORANGE),
];
pub const M4: &[(&str, Rgb)] = &[
    ("finish", BLUED),
    ("finish_mid", STEEL),
    ("finish_secondary", GUNMETAL),
    ("finish_dark", BLACK),
    ("finish_bright", STEEL),
    ("finish_alu", GRAPHITE),
    ("chromed", STEEL),
    ("bolt", GUNMETAL),
    ("polymer", TAN),
    ("polymer_rough", COYOTE_DARK),
    ("polymer_black", POLYMER),
    ("finish_handguard", TAN),
    ("metal_FDE", TAN),
    ("mag_body", [0.27, 0.28, 0.27]),
    ("floorplate", GUNMETAL),
    ("magazine/polymer", POLYMER),
    ("longMagazine/polymer", POLYMER),
];
pub const HEXAGON: &[(&str, Rgb)] = &[("finish_handguard", TAN), ("screws", STEEL), ("suppressor", BLACK), ("secondary", STEEL)];
pub const GLOCK: &[(&str, Rgb)] = &[
    ("finish_dark", BLACK),
    ("finish_slide", [0.11, 0.115, 0.125]),
    ("polymer", POLYMER),
    ("sights", WHITE),
    ("finish", STEEL),
    ("finish_barrel", STEEL),
];
pub const M9: &[(&str, Rgb)] = &[("finish", SILVER), ("polymer", POLYMER), ("finish_bright", STEEL)];
pub const R870: &[(&str, Rgb)] =
    &[("finish", BLUED), ("finish_smooth", STEEL), ("brass", BRASS), ("shell", SHELL), ("plastic", POLYMER), ("wood", WOOD)];
pub const SCAR: &[(&str, Rgb)] = &[("white", WHITE), ("finish_black", POLYMER), ("metal_dark_shiny", POLYMER), ("metal_dark", POLYMER)];
pub const AKM: &[(&str, Rgb)] =
    &[("finish", BLUED), ("wood", WOOD), ("finish_milled", STEEL), ("wood_Inside", WOOD), ("polymer", PLUM), ("finish_mag", GUNMETAL)];
pub const VITYAZ: &[(&str, Rgb)] = &[
    ("finish", BLUED),
    ("finish_smooth", BLUED),
    ("finish_bright", STEEL),
    ("polymer_furniture", POLYMER),
    ("polymer", BLACK),
    ("polymer_smooth", GRAPHITE),
];
pub const MRAD: &[(&str, Rgb)] = &[("Material.004", KHAKI)];
pub const SVCH: &[(&str, Rgb)] = &[("Material.004", KHAKI)];
pub const SAIGA: &[(&str, Rgb)] = &[("Material.008", PLUM)];
pub const MP9: &[(&str, Rgb)] = &[("Material.004", GRAPHITE)];
/// В исходнике у Barrett цветов нет.
pub const M82: &[(&str, Rgb)] = &[
    ("Material.040", SAND),
    ("Material.042", SAND),
    ("Material.047", STEEL),
    ("Material.046", BLUED),
    ("Material.041", BLUED),
    ("Material.023", GRAPHITE),
    ("Material.026", GRAPHITE),
    ("Material.045", GUNMETAL),
    ("Material.048", GUNMETAL),
    ("material_0", GUNMETAL),
    ("Material.043", STEEL),
    ("Material.044", STEEL),
    ("Material.020", POLYMER),
    ("Material.049", STEEL),
    ("Material.050", STEEL),
    ("Material.051", STEEL),
    ("Material.052", STEEL),
    ("Material.053", STEEL),
];
pub const AKSU: &[(&str, Rgb)] = &[("finish", BLUED), ("finish_milled", STEEL), ("wood", WOOD), ("polymer_mag", PLUM)];
pub const RPK: &[(&str, Rgb)] =
    &[("finish", BLUED), ("finish_milled", STEEL), ("polymer_furniture", POLYMER), ("polymer_rough", POLYMER), ("polymer_black", POLYMER)];
pub const SCAR_L: &[(&str, Rgb)] = &[("finish_bright", STEEL), ("fde_mag", TAN)];
pub const AK_MAGAZINE: &[(&str, Rgb)] = &[("finish", BLUED), ("bakelite", BAKELITE)];

/// Те же цвета, но некоторые материалы покрашены иначе.
pub fn recolored(base: &[(&'static str, Rgb)], other: &[(&'static str, Rgb)]) -> Colors {
    [base, other].concat()
}

pub fn dark_hexagon() -> Colors {
    recolored(HEXAGON, &[("finish_handguard", GRAPHITE)])
}

pub const fn shift(x: f64, y: f64, z: f64) -> Move {
    Shift(v(x, y, z))
}

pub const fn push(from: f64, by: f64) -> Move {
    Push { from, by }
}

/// Модули, общие для всего оружия. Каждый стоит в нуле, на место его ставит `models::modules`.
pub fn shared_modules() -> Vec<(Part, Vec<Piece>)> {
    let lens = (GLASS, [0.012, 0.03, 0.05]);
    let shared = |file: &'static str, colors: &[(&'static str, Rgb)]| vec![Piece::new(file, &[], colors)];
    let mut dot = shared("RedDot_West", &[(CERULEAN, ACCENT)]);
    dot[0].drops_dot = true;
    vec![
        (Part::Holographic, shared("Holographic_West", &[])),
        (Part::Collimator, dot),
        (Part::Reflex, shared("Reflex_West", &[])),
        (Part::Magnifier, shared("Magnified_West", &[lens, (CERULEAN, ACCENT)])),
        (Part::Scope, shared("Scope_West", &[lens, (DARKER_GREY, BLACK), (CERULEAN, ACCENT)])),
        (Part::HeavyScope, shared("Scope_East", &[lens, (DARKER_GREY, GRAPHITE), (BRICK, ACCENT)])),
        (Part::Suppressor, shared("Suppressor_West", &[(LIGHTER_BLACK, SHADE)])),
        (Part::Vertical, shared("Foregrip_West", &[(FLAT_BLACK, SHADE), (LIGHTER_BLACK, SHADE)])),
        (Part::Angled, shared("Foregrip_East", &[(FLAT_BLACK, SHADE), (LIGHTER_BLACK, SHADE)])),
        (Part::Pointer, shared("Laser_East", &[(DARKER_GREY, ACCENT), (BRICK, [0.9, 0.05, 0.03])])),
    ]
}

const HONEY: &str = "Honey_Badger_TastyTony";

pub fn from_honey(bones: &[&'static str]) -> Piece {
    Piece::new(HONEY, &[], &[]).only(bones)
}

/// Откидные мушка и целик для винтовок, у которых своих нет.
pub fn flip_up(x: f64, y: f64, z: f64) -> Piece {
    Piece { moves: vec![shift(x, y, z)], ..from_honey(&["irons"]) }
}

/// Детали, из которых собирают разные M4.
pub fn from_m4(moves: &[Move], bones: &[&'static str]) -> Piece {
    Piece::new("M4A1_notcplkerry", moves, M4).only(bones)
}

pub fn from_m4_parts(moves: &[Move], bones: &[&'static str]) -> Piece {
    Piece::new("M4_Parts_notcplkerry", moves, M4).only(bones)
}

pub fn m4_magazine(x: f64, z: f64, bones: &[&'static str]) -> Piece {
    Piece::new("M4_Magazines_notcplkerry", &[shift(x, 0.0, z)], M4).only(bones)
}

const FULL_STOCK: &[&str] = &["stock_base", "stock", "stock_butt", "shoulder_pad"];

/// Приклады с других моделей: `y` и `z`, где у оружия кончается коробка.
pub fn pdw_stock(y: f64, z: f64) -> Piece {
    Piece { moves: vec![shift(0.0, y, z - 0.163)], ..from_honey(&["stock"]) }
}

pub fn scar_stock(moved: Move, color: Rgb) -> Piece {
    let colors = recolored(SCAR, &[("tan_stock", color)]);
    Piece::new("SCAR_notcplkerry", &[moved], &colors).only(FULL_STOCK)
}

pub fn sniper_stock(y: f64, z: f64, color: Rgb) -> Piece {
    let colors = recolored(
        SCAR,
        &[
            ("tan_stock", color),
            ("tan_stock.001", color),
            ("plastic_black.001", POLYMER),
            ("metal_dark_shiny.001", POLYMER),
            ("plastic_black", POLYMER),
            ("tan_grip", POLYMER),
            ("polymer", POLYMER),
        ],
    );
    Piece::new("SCAR_PR_notcplkerry", &[shift(0.0, y, z - 0.255)], &colors).only(&["stock_base", "stock_butt", "shoulder_pad"])
}

pub fn folding_stock(y: f64, z: f64) -> Piece {
    Piece::new("AKS74UN_notcplkerry", &[shift(0.0, y, z)], AKSU).only(&["folding_stock"])
}

pub fn club_stock(y: f64, color: Rgb) -> Piece {
    Piece::new("RPK74M_notcplkerry", &[shift(0.0, y, 0.0)], &recolored(RPK, &[("polymer_furniture", color)])).only(&["folding_stock"])
}

pub fn polymer_stock(y: f64, z: f64) -> Piece {
    Piece::new("AK12_notcplkerry", &[shift(0.0, y, z - 0.185)], AK12).only(&["stock", "folding_stock"])
}

/// Складной приклад от MP9 на рукояти пистолета.
pub fn pistol_stock(y: f64, z: f64) -> Piece {
    Piece::new("MP9_TastyTony", &[shift(0.0, y - 0.012, z - 0.135)], MP9).only(&["frame"]).sliced(z, TAIL)
}

/// Барабан от M4, подогнанный под чужую шахту: где его верх и во сколько раз он больше.
pub fn drum_at(y: f64, z: f64, size: f64) -> Piece {
    let moves = [shift(0.0, 0.0, 0.695), Grow { around: v(0.0, 0.0, 0.0), times: v(size, size, size) }, shift(0.0, y, z)];
    Piece::new("M4_Magazines_notcplkerry", &moves, M4).only(&["Magpul_PMAG_D60"])
}

/// Всё, что у Калашникова впереди коробки.
const AK_FRONT: &[&str] = &["receiver", "gas_tube", "gas_plug", "cleaning_rod", "lower_handguard_cover", "lower_handguard_retainer"];
pub const GUARDS: &[&str] = &["handguard_lower", "handguard_upper"];
pub const AK_CUT: f64 = -0.115;

pub fn ak_front(file: &'static str, colors: &[(&'static str, Rgb)], moved: Move, guards: &[&'static str]) -> Vec<Piece> {
    let front = Piece::new(file, &[moved], colors).only(AK_FRONT).sliced(NOSE, AK_CUT);
    std::iter::once(front).chain(guards.iter().map(|&guard| Piece::new(file, &[moved], colors).only(&[guard]))).collect()
}

pub fn hexagon_guard(colors: &[(&'static str, Rgb)], y: f64, z: f64) -> Piece {
    Piece::new("AK_Hexagon_notcplkerry", &[shift(0.0, 0.1 + y, z)], colors).only(&["handguard_carbine_length"])
}

pub fn bipod_of(y: f64, z: f64) -> Piece {
    Piece::new("RPK74M_notcplkerry", &[shift(0.0, y, z)], RPK).only(&["bipod_R", "bipod_L", "bipods_base"])
}

pub fn ak_drum(y: f64) -> Piece {
    let colors = [("finish", BLUED), ("polymer", POLYMER)];
    Piece::new("RPK16_notcplkerry", &[Turned, shift(0.0, y, 0.0)], &colors).only(&["magazine"])
}

pub fn suppressor(y: f64, z: f64) -> Piece {
    Piece::new("AK_Suppressor_notcplkerry", &[shift(0.0, y, z)], HEXAGON).only(&["full_suppressor"])
}

pub fn ak_magazine(x: f64, y: f64, z: f64, colors: &[(&'static str, Rgb)], bone: &'static str) -> Piece {
    Piece::new("AK_Magazines_notcplkerry", &[shift(x, y, z)], colors).only(&[bone])
}
