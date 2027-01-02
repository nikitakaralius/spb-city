//! Сверка с V8 бит в бит. Эталон снимает `node game/tools/js-reference.ts`: отпечатки по тысяче чисел лежат в `js.json`,
//! а сами числа в `game/reference/js`, по ним видно, на каком входе разошлось.

#![allow(clippy::approx_constant, clippy::type_complexity)]

use std::f64::consts::{E, FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, LN_2, PI, SQRT_2};
use std::path::Path;

use shared::digest::{Dice, Digest};
use shared::js;

const SPECIAL: [f64; 51] = [
    0.0,
    1.0,
    0.5,
    2.0,
    3.0,
    10.0,
    0.1,
    1e-8,
    1e-20,
    1e-300,
    5e-324,
    2.2250738585072014e-308,
    1e8,
    1e15,
    4503599627370495.5,
    4503599627370496.0,
    9007199254740991.0,
    9007199254740992.0,
    1e22,
    1e300,
    f64::MAX,
    f64::INFINITY,
    f64::NAN,
    PI,
    FRAC_PI_2,
    FRAC_PI_4,
    E,
    LN_2,
    SQRT_2,
    FRAC_1_SQRT_2,
    127.5,
    128.0,
    255.5,
    256.0,
    32767.5,
    32768.0,
    65535.5,
    65536.0,
    2147483647.5,
    2147483648.0,
    4294967295.5,
    4294967296.0,
    4294967297.0,
    709.782712893384,
    709.7827128933841,
    745.1332191019411,
    0.49999999999999994,
    1.5,
    2.5,
    0.7853981633974483,
    0.6744,
];
const EDGES: [f64; 7] = [0.4375, 0.6875, 1.1875, 2.4375, 22.0, 0.34657359027997264, 1.0397207708399179];

fn special() -> impl Iterator<Item = f64> + Clone {
    SPECIAL.into_iter().chain(EDGES)
}

fn inputs() -> Vec<f64> {
    let mut dice = Dice::new(1);
    let mut list: Vec<f64> = special().flat_map(|value| [value, -value]).collect();
    for i in -800..=800 {
        let i = f64::from(i);
        list.extend([i, i / 8.0, (i * PI) / 4.0, (i * PI) / 180.0]);
    }
    for reach in [1e-3, 1.0, 7.0, 50.0, 800.0, 1e6] {
        list.extend((0..24000).map(|_| dice.between(-reach, reach)));
    }
    list.extend((0..24000).map(|_| dice.any_bits()));
    list
}

fn pairs() -> Vec<(f64, f64)> {
    let mut dice = Dice::new(2);
    let mut list = vec![];
    for x in special() {
        for y in special() {
            list.extend([(x, y), (-x, y), (x, -y), (-x, -y)]);
        }
    }
    for reach in [1.0, 7.0, 50.0, 2000.0] {
        for _ in 0..24000 {
            let x = dice.between(-reach, reach);
            let y = dice.between(-reach, reach);
            list.extend([(x, y), (x.abs(), y / reach), (x.abs() / reach, y / 10.0)]);
        }
    }
    for power in [2.0, 3.0, 4.0, 5.0, 6.0, 0.5, 1.5, 2.2, 0.45, 1.0 / 2.4, 2.4, -1.0, -2.0, 8.0, 1.0 / 3.0] {
        for i in 0..4000 {
            list.push((dice.between(0.0, if i & 1 == 1 { 1.0 } else { 300.0 }), power));
        }
    }
    for _ in 0..24000 {
        let x = dice.any_bits();
        list.push((x, dice.any_bits()));
    }
    list
}

fn expected(name: &str) -> Vec<String> {
    let table: serde_json::Value = serde_json::from_str(include_str!("js.json")).unwrap();
    table[name].as_str().unwrap().split(' ').map(str::to_string).collect()
}

fn compare(name: &str, results: &[f64], input: impl Fn(usize) -> String) {
    let prints: Vec<String> = results.chunks(1000).map(|block| Digest::new().numbers(block).hex()).collect();
    if prints == expected(name) {
        return;
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../reference/js/{name}.f64"));
    let bytes = std::fs::read(file).unwrap_or_default();
    let want = bytes.chunks(8).map(|cell| f64::from_le_bytes(cell.try_into().unwrap()));
    let bad =
        results.iter().zip(want).enumerate().find(|(_, (got, want))| got.to_bits() != want.to_bits() && !(got.is_nan() && want.is_nan()));
    let place = bad.map(|(i, (got, want))| format!("от {}: вышло {got:e}, надо {want:e}", input(i)));
    panic!("{name} {}", place.unwrap_or("разошлось, место покажет node game/tools/js-reference.ts".into()));
}

#[test]
#[cfg_attr(not(target_arch = "aarch64"), ignore = "эталон снят на ARM, где V8 сливает умножение со сложением")]
fn math_same_inputs_matches_v8() {
    // Arrange
    let inputs = inputs();
    let functions: [(&str, fn(f64) -> f64); 34] = [
        ("sin", js::sin),
        ("cos", js::cos),
        ("tan", js::tan),
        ("asin", js::asin),
        ("acos", js::acos),
        ("atan", js::atan),
        ("sinh", js::sinh),
        ("cosh", js::cosh),
        ("tanh", js::tanh),
        ("asinh", js::asinh),
        ("acosh", js::acosh),
        ("atanh", js::atanh),
        ("exp", js::exp),
        ("expm1", js::expm1),
        ("log", js::log),
        ("log1p", js::log1p),
        ("log2", js::log2),
        ("log10", js::log10),
        ("cbrt", js::cbrt),
        ("sqrt", f64::sqrt),
        ("round", js::round),
        ("sign", js::sign),
        ("fround", js::fround),
        ("floor", f64::floor),
        ("ceil", f64::ceil),
        ("trunc", f64::trunc),
        ("clz32", |x| f64::from(js::uint32(x).leading_zeros())),
        ("int32", |x| f64::from(js::int32(x))),
        ("uint32", |x| f64::from(js::uint32(x))),
        ("to_i8", |x| f64::from(js::to_i8(x))),
        ("to_u8", |x| f64::from(js::to_u8(x))),
        ("to_i16", |x| f64::from(js::to_i16(x))),
        ("to_u16", |x| f64::from(js::to_u16(x))),
        ("clamped_u8", |x| f64::from(js::clamped_u8(x))),
    ];

    for (name, run) in functions {
        // Act
        let results: Vec<f64> = inputs.iter().map(|&x| run(x)).collect();

        // Assert
        compare(name, &results, |i| format!("{:e}", inputs[i]));
    }
}

#[test]
#[cfg_attr(not(target_arch = "aarch64"), ignore = "эталон снят на ARM, где V8 сливает умножение со сложением")]
fn math_same_pairs_matches_v8() {
    // Arrange
    let pairs = pairs();
    let functions: [(&str, fn(f64, f64) -> f64); 8] = [
        ("pow", js::pow),
        ("atan2", js::atan2),
        ("hypot", |x, y| js::hypot(&[x, y])),
        ("hypot3", |x, y| js::hypot(&[x, y, x - y])),
        ("imul", |x, y| f64::from(js::imul(x, y))),
        ("min", js::min),
        ("max", js::max),
        ("rem", |x, y| x % y),
    ];

    for (name, run) in functions {
        // Act
        let results: Vec<f64> = pairs.iter().map(|&(x, y)| run(x, y)).collect();

        // Assert
        compare(name, &results, |i| format!("{:?}", pairs[i]));
    }
}

#[test]
fn number_to_text_same_inputs_matches_v8() {
    // Arrange
    let inputs = inputs();
    let samples: Vec<f64> = inputs[..7000].iter().copied().chain(inputs[7000..].iter().copied().step_by(7)).collect();
    let mut fixed = Digest::new();
    let mut shown = Digest::new();

    // Act
    for digits in [0, 1, 2, 3, 4, 6, 8] {
        for &value in &samples {
            fixed.text(&js::to_fixed(value, digits));
        }
    }
    for &value in &inputs {
        shown.text(&js::to_text(value));
    }

    // Assert
    assert_eq!(js::to_fixed(-2.5, 0), "-3");
    assert_eq!(js::to_fixed(0.045, 2), "0.04");
    assert_eq!(js::to_text(1e-7), "1e-7");
    assert_eq!(shown.hex(), expected("to_text")[0]);
    assert_eq!(fixed.hex(), expected("to_fixed")[0]);
}
