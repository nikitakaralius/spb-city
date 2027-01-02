//! Функции `Math` с точностью до последнего бита как в V8: fdlibm, тот же порядок действий, что в `v8/src/base/ieee754.cc`.
//! Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Permission to use, copy, modify, and distribute this
//! software is freely granted, provided that this notice is preserved.

use super::bits::{high, low, with_high, with_low_zero};
use super::fused::{N, Value};
use super::trig::{kernel_cos, kernel_sin, kernel_tan, rem_pio2};

const HUGE: f64 = 1e300;
const TWO54: f64 = 18014398509481984.0;
const TWO1023: f64 = 8.98846567431158e307;
const TWO_M1000: f64 = 9.33263618503218878990e-302;
const LN2: f64 = 6.93147180559945286227e-01;
const LN2_HI: f64 = 6.93147180369123816490e-01;
const LN2_LO: f64 = 1.90821492927058770002e-10;
const INV_LN2: f64 = 1.44269504088896338700e+00;
const OVERFLOW: f64 = 7.09782712893383973096e+02;
const HALF_OVERFLOW: f64 = 710.4758600739439;
const QUARTER_PI: i32 = 0x3fe9_21fb;

fn magnitude(x: f64) -> i32 {
    high(x) & 0x7fff_ffff
}

fn power_of_two(k: i32) -> f64 {
    f64::from_bits(u64::from((0x3ff0_0000 + (k << 20)) as u32) << 32)
}

pub fn sin(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix <= QUARTER_PI {
        return kernel_sin(x, None);
    }
    if ix >= 0x7ff0_0000 {
        return f64::NAN;
    }
    let (n, y0, y1) = rem_pio2(x);
    match n & 3 {
        0 => kernel_sin(y0, Some(y1)),
        1 => kernel_cos(y0, y1),
        2 => -kernel_sin(y0, Some(y1)),
        _ => -kernel_cos(y0, y1),
    }
}

pub fn cos(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix <= QUARTER_PI {
        return kernel_cos(x, 0.0);
    }
    if ix >= 0x7ff0_0000 {
        return f64::NAN;
    }
    let (n, y0, y1) = rem_pio2(x);
    match n & 3 {
        0 => kernel_cos(y0, y1),
        1 => -kernel_sin(y0, Some(y1)),
        2 => -kernel_cos(y0, y1),
        _ => kernel_sin(y0, Some(y1)),
    }
}

pub fn tan(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix <= QUARTER_PI {
        return kernel_tan(x, 0.0, false);
    }
    if ix >= 0x7ff0_0000 {
        return f64::NAN;
    }
    let (n, y0, y1) = rem_pio2(x);
    kernel_tan(y0, y1, n & 1 == 1)
}

const PIO2_HI: f64 = 1.57079632679489655800e+00;
const PIO2_LO: f64 = 6.12323399573676603587e-17;
const PIO4_HI: f64 = 7.85398163397448278999e-01;
const PI: f64 = std::f64::consts::PI;
const PI_LO: f64 = 1.2246467991473531772e-16;

const PS: [f64; 6] = [
    1.66666666666666657415e-01,
    -3.25565818622400915405e-01,
    2.01212532134862925881e-01,
    -4.00555345006794114027e-02,
    7.91534994289814532176e-04,
    3.47933107596021167570e-05,
];
const QS: [f64; 4] = [-2.40339491173441421878e+00, 2.02094576023350569471e+00, -6.88283971605453293030e-01, 7.70381505559019352791e-02];

fn arc_ratio(t: f64) -> f64 {
    let t = N(t);
    let p = (t * (PS[0] + t * (PS[1] + t * (PS[2] + t * (PS[3] + t * (PS[4] + t * PS[5])))))).v();
    let q = (1.0 + t * (QS[0] + t * (QS[1] + t * (QS[2] + t * QS[3])))).v();
    p / q
}

pub fn asin(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix >= 0x3ff0_0000 {
        if x.abs() == 1.0 {
            return (N(x) * PIO2_HI + N(x) * PIO2_LO).v();
        }
        return f64::NAN;
    }
    if ix < 0x3fe0_0000 {
        if ix < 0x3e40_0000 {
            return x;
        }
        return (x + N(x) * arc_ratio(x * x)).v();
    }
    let t = (1.0 - x.abs()) * 0.5;
    let s = t.sqrt();
    let w = N(arc_ratio(t));
    let angle = if ix >= 0x3fef_3333 {
        (PIO2_HI - (2.0 * (s + s * w) - PIO2_LO)).v()
    } else {
        let head = N(with_low_zero(s));
        let c = (t - head * head) / (s + head);
        let p = 2.0 * s * w - (PIO2_LO - 2.0 * c);
        let q = PIO4_HI - 2.0 * head;
        (PIO4_HI - (p - q)).v()
    };
    if x > 0.0 { angle } else { -angle }
}

pub fn acos(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix >= 0x3ff0_0000 {
        return match x {
            1.0 => 0.0,
            -1.0 => PI + 2.0 * PIO2_LO,
            _ => f64::NAN,
        };
    }
    if ix < 0x3fe0_0000 {
        if ix <= 0x3c60_0000 {
            return PIO2_HI + PIO2_LO;
        }
        return (PIO2_HI - (x - (PIO2_LO - N(x) * arc_ratio(x * x)))).v();
    }
    if x < 0.0 {
        let z = (1.0 + x) * 0.5;
        let s = z.sqrt();
        let w = N(arc_ratio(z)) * s - PIO2_LO;
        return (PI - 2.0 * (s + w)).v();
    }
    let z = (1.0 - x) * 0.5;
    let s = z.sqrt();
    let head = N(with_low_zero(s));
    let c = (z - head * head) / (s + head);
    let w = N(arc_ratio(z)) * s + c;
    (2.0 * (head + w)).v()
}

const ATAN_HI: [f64; 4] = [4.63647609000806093515e-01, 7.85398163397448278999e-01, 9.82793723247329054082e-01, 1.57079632679489655800e+00];
const ATAN_LO: [f64; 4] = [2.26987774529616870924e-17, 3.06161699786838301793e-17, 1.39033110312309984516e-17, 6.12323399573676603587e-17];
const AT: [f64; 11] = [
    3.33333333333329318027e-01,
    -1.99999999998764832476e-01,
    1.42857142725034663711e-01,
    -1.11111104054623557880e-01,
    9.09088713343650656196e-02,
    -7.69187620504482999495e-02,
    6.66107313738753120669e-02,
    -5.83357013379057348645e-02,
    4.97687799461593236017e-02,
    -3.65315727442169155270e-02,
    1.62858201153657823623e-02,
];

pub fn atan(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix >= 0x4410_0000 {
        if x.is_nan() {
            return x;
        }
        return if x > 0.0 { ATAN_HI[3] + ATAN_LO[3] } else { -ATAN_HI[3] - ATAN_LO[3] };
    }
    let size = N(x.abs());
    let (part, x1) = if ix < 0x3fdc_0000 {
        if ix < 0x3e40_0000 {
            return x;
        }
        (None, N(x))
    } else if ix < 0x3fe6_0000 {
        (Some(0), (2.0 * size - 1.0) / (2.0 + size))
    } else if ix < 0x3ff3_0000 {
        (Some(1), (size - 1.0) / (size + 1.0))
    } else if ix < 0x4003_8000 {
        (Some(2), (size - 1.5) / (1.0 + 1.5 * size))
    } else {
        (Some(3), -1.0 / size)
    };
    let z = N((x1 * x1).v());
    let w = N((z * z).v());
    let s1 = (z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))))).v();
    let s2 = (w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))))).v();
    let Some(part) = part else {
        return (x1 - x1 * (s1 + s2)).v();
    };
    let angle = (ATAN_HI[part] - ((x1 * (s1 + s2) - ATAN_LO[part]) - x1)).v();
    if x < 0.0 { -angle } else { angle }
}

pub fn atan2(y: f64, x: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == 1.0 {
        return atan(y);
    }
    let is_down = y.is_sign_negative();
    let is_left = x.is_sign_negative();
    let signed = |angle: f64| if is_down { -angle } else { angle };
    if y == 0.0 {
        return if is_left { signed(PI) } else { y };
    }
    if x == 0.0 {
        return signed(PIO2_HI);
    }
    if x.is_infinite() {
        return signed(match (y.is_infinite(), is_left) {
            (true, false) => PIO4_HI,
            (true, true) => 3.0 * PIO4_HI,
            (false, false) => 0.0,
            (false, true) => PI,
        });
    }
    if y.is_infinite() {
        return signed(PIO2_HI);
    }
    let k = (magnitude(y) - magnitude(x)) >> 20;
    let (z, is_left) = if k > 60 {
        (PIO2_HI + 0.5 * PI_LO, false)
    } else if is_left && k < -60 {
        (0.0, true)
    } else {
        (atan((y / x).abs()), is_left)
    };
    match (is_left, is_down) {
        (false, false) => z,
        (false, true) => -z,
        (true, false) => PI - (z - PI_LO),
        (true, true) => (z - PI_LO) - PI,
    }
}

const EXP: [f64; 5] = [
    1.66666666666666019037e-01,
    -2.77777777770155933842e-03,
    6.61375632143793436117e-05,
    -1.65339022054652515390e-06,
    4.13813679705723846039e-08,
];

pub fn exp(x: f64) -> f64 {
    let hx = magnitude(x);
    if hx >= 0x4086_2e42 {
        if x.is_nan() {
            return x;
        }
        if x > OVERFLOW {
            return f64::INFINITY;
        }
        if x < -7.45133219101941108420e+02 {
            return 0.0;
        }
    }
    let (mut hi, mut lo, mut k, mut r) = (0.0, 0.0, 0, x);
    if hx > 0x3fd6_2e42 {
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        if hx < 0x3ff0_a2b2 {
            if x == 1.0 {
                return std::f64::consts::E;
            }
            hi = x - side * LN2_HI;
            lo = side * LN2_LO;
            k = side as i32;
        } else {
            k = (INV_LN2 * N(x) + side * 0.5).v() as i32;
            let t = N(f64::from(k));
            hi = (x - t * LN2_HI).v();
            lo = (t * LN2_LO).v();
        }
        r = hi - lo;
    } else if hx < 0x3e30_0000 {
        return 1.0 + x;
    }
    let x = N(r);
    let t = N((x * x).v());
    let c = x - t * (EXP[0] + t * (EXP[1] + t * (EXP[2] + t * (EXP[3] + t * EXP[4]))));
    if k == 0 {
        return (1.0 - ((x * c) / (c - 2.0) - x)).v();
    }
    let y = (1.0 - ((lo - (x * c) / (2.0 - c)) - hi)).v();
    if k == 1024 {
        y * 2.0 * TWO1023
    } else if k >= -1021 {
        y * power_of_two(k)
    } else {
        y * power_of_two(k + 1000) * TWO_M1000
    }
}

const EXPM1: [f64; 5] = [
    -3.33333333333331316428e-02,
    1.58730158725481460165e-03,
    -7.93650757867487942473e-05,
    4.00821782732936239552e-06,
    -2.01099218183624371326e-07,
];

pub fn expm1(x: f64) -> f64 {
    let hx = magnitude(x);
    if hx >= 0x4043_687a {
        if x.is_nan() {
            return x;
        }
        if x > OVERFLOW {
            return f64::INFINITY;
        }
        if x < 0.0 {
            return -1.0;
        }
    }
    let (mut k, mut c, mut r) = (0, 0.0, x);
    if hx > 0x3fd6_2e42 {
        let side = if x < 0.0 { -1.0 } else { 1.0 };
        let (hi, lo) = if hx < 0x3ff0_a2b2 {
            k = side as i32;
            (x - side * LN2_HI, side * LN2_LO)
        } else {
            k = (INV_LN2 * N(x) + side * 0.5).v() as i32;
            let t = N(f64::from(k));
            ((x - t * LN2_HI).v(), (t * LN2_LO).v())
        };
        r = hi - lo;
        c = (hi - r) - lo;
    } else if hx < 0x3c90_0000 {
        return x;
    }
    let x = N(r);
    let half = N((0.5 * x).v());
    let hxs = N((x * half).v());
    let r1 = 1.0 + hxs * (EXPM1[0] + hxs * (EXPM1[1] + hxs * (EXPM1[2] + hxs * (EXPM1[3] + hxs * EXPM1[4]))));
    let t = 3.0 - r1 * half;
    let e = N((hxs * ((r1 - t) / (6.0 - x * t))).v());
    if k == 0 {
        return (x - (x * e - hxs)).v();
    }
    let e = x * (e - c) - c;
    let e = e - hxs;
    match k {
        -1 => (0.5 * (x - e) - 0.5).v(),
        1 if x.0 < -0.25 => (-2.0 * (e - (x + 0.5))).v(),
        1 => (1.0 + 2.0 * (x - e)).v(),
        _ if !(-1..=56).contains(&k) => {
            let y = (1.0 - (e - x)).v();
            let y = if k == 1024 { y * 2.0 * TWO1023 } else { y * power_of_two(k) };
            y - 1.0
        }
        _ if k < 20 => {
            let t = with_high(1.0, 0x3ff0_0000 - (0x20_0000 >> k));
            (t - (e - x)).v() * power_of_two(k)
        }
        _ => {
            let y = (x - (e + power_of_two(-k))).v();
            (y + 1.0) * power_of_two(k)
        }
    }
}

const LG: [f64; 7] = [
    6.666666666666735130e-01,
    3.999999999940941908e-01,
    2.857142874366239149e-01,
    2.222219843214978396e-01,
    1.818357216161805012e-01,
    1.531383769920937332e-01,
    1.479819860511658591e-01,
];

pub fn log(x: f64) -> f64 {
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x < 0.0 || x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return x;
    }
    let (x, mut k) = if high(x) < 0x0010_0000 { (x * TWO54, -54) } else { (x, 0) };
    let hx = high(x);
    k += (hx >> 20) - 1023;
    let hx = hx & 0xf_ffff;
    let i = (hx + 0x9_5f64) & 0x10_0000;
    let x = with_high(x, hx | (i ^ 0x3ff0_0000));
    k += i >> 20;
    let f = N(x - 1.0);
    let dk = N(f64::from(k));
    if 0xf_ffff & (2 + hx) < 3 {
        if f.0 == 0.0 {
            return if k == 0 { 0.0 } else { (dk * LN2_HI + dk * LN2_LO).v() };
        }
        let r = N((f * f * (0.5 - 0.33333333333333333 * f)).v());
        return if k == 0 { (f - r).v() } else { (dk * LN2_HI - ((r - dk * LN2_LO) - f)).v() };
    }
    let s = f / (2.0 + f);
    let z = N((s * s).v());
    let w = N((z * z).v());
    let t1 = (w * (LG[1] + w * (LG[3] + w * LG[5]))).v();
    let t2 = (z * (LG[0] + w * (LG[2] + w * (LG[4] + w * LG[6])))).v();
    let r = N(t2 + t1);
    if (hx - 0x6_147a) | (0x6_b851 - hx) > 0 {
        let half = N((0.5 * f * f).v());
        if k == 0 { (f - (half - s * (half + r))).v() } else { (dk * LN2_HI - ((half - (s * (half + r) + dk * LN2_LO)) - f)).v() }
    } else if k == 0 {
        (f - s * (f - r)).v()
    } else {
        (dk * LN2_HI - ((s * (f - r) - dk * LN2_LO) - f)).v()
    }
}

const LP: [f64; 7] = [
    6.666666666666735130e-01,
    3.999999999940941908e-01,
    2.857142874366239149e-01,
    2.222219843214978396e-01,
    1.818357216161805012e-01,
    1.531383769920937332e-01,
    1.479819860511658591e-01,
];

pub fn log1p(x: f64) -> f64 {
    if x == -1.0 {
        return f64::NEG_INFINITY;
    }
    if x < -1.0 || x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() {
        return x;
    }
    let hx = high(x);
    let (mut k, mut f, mut hu, mut c) = (1, 0.0, 1, 0.0);
    if hx < 0x3fda_827a {
        let ax = hx & 0x7fff_ffff;
        if ax < 0x3e20_0000 {
            return if ax < 0x3c90_0000 { x } else { (x - N(x * x) * 0.5).v() };
        }
        if hx > 0 || hx <= 0xbfd2_bec4_u32 as i32 {
            k = 0;
            f = x;
        }
    }
    if k != 0 {
        let mut u = x;
        if hx < 0x4340_0000 {
            u = 1.0 + x;
            k = (high(u) >> 20) - 1023;
            c = if k > 0 { 1.0 - (u - x) } else { x - (u - 1.0) };
            c /= u;
        } else {
            k = (hx >> 20) - 1023;
        }
        hu = high(u) & 0xf_ffff;
        if hu < 0x6_a09e {
            u = with_high(u, hu | 0x3ff0_0000);
        } else {
            k += 1;
            u = with_high(u, hu | 0x3fe0_0000);
            hu = (0x10_0000 - hu) >> 2;
        }
        f = u - 1.0;
    }
    let f = N(f);
    let dk = N(f64::from(k));
    let half = N((0.5 * f * f).v());
    if hu == 0 {
        if f.0 == 0.0 {
            return if k == 0 { 0.0 } else { (dk * LN2_HI + (c + dk * LN2_LO)).v() };
        }
        let r = N((half * (1.0 - 0.66666666666666666 * f)).v());
        return if k == 0 { (f - r).v() } else { (dk * LN2_HI - ((r - (dk * LN2_LO + c)) - f)).v() };
    }
    let s = f / (2.0 + f);
    let z = N((s * s).v());
    let r = N((z * (LP[0] + z * (LP[1] + z * (LP[2] + z * (LP[3] + z * (LP[4] + z * (LP[5] + z * LP[6]))))))).v());
    if k == 0 { (f - (half - s * (half + r))).v() } else { (dk * LN2_HI - ((half - (s * (half + r) + (dk * LN2_LO + c))) - f)).v() }
}

const IVLN2_HI: f64 = 1.44269504072144627571e+00;
const IVLN2_LO: f64 = 1.67517131648865118353e-10;

pub fn log2(x: f64) -> f64 {
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x < 0.0 || x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() || x == 1.0 {
        return if x == 1.0 { 0.0 } else { x };
    }
    let (x, mut k) = if high(x) < 0x0010_0000 { (x * TWO54, -54) } else { (x, 0) };
    let hx = high(x);
    k += (hx >> 20) - 1023;
    let hx = hx & 0xf_ffff;
    let i = (hx + 0x9_5f64) & 0x10_0000;
    let x = with_high(x, hx | (i ^ 0x3ff0_0000));
    k += i >> 20;
    let f = N(x - 1.0);
    let half = N((0.5 * f * f).v());
    let s = f / (2.0 + f);
    let z = N((s * s).v());
    let w = N((z * z).v());
    let t1 = (w * (LG[1] + w * (LG[3] + w * LG[5]))).v();
    let t2 = (z * (LG[0] + w * (LG[2] + w * (LG[4] + w * LG[6])))).v();
    let r = (s * (half + (t2 + t1))).v();
    let hi = N(with_low_zero((f - half).v()));
    let lo = (f - hi) - half + r;
    let value_hi = (hi * IVLN2_HI).v();
    let value_lo = ((lo + hi) * IVLN2_LO + lo * IVLN2_HI).v();
    let y = f64::from(k);
    let w = y + value_hi;
    (value_lo + ((y - w) + value_hi)) + w
}

const IVLN10: f64 = 4.34294481903251816668e-01;
const LOG10_2_HI: f64 = 3.01029995663611771306e-01;
const LOG10_2_LO: f64 = 3.69423907715893078616e-13;

pub fn log10(x: f64) -> f64 {
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x < 0.0 || x.is_nan() {
        return f64::NAN;
    }
    if x.is_infinite() || x == 1.0 {
        return if x == 1.0 { 0.0 } else { x };
    }
    let (x, mut k) = if high(x) < 0x0010_0000 { (x * TWO54, -54) } else { (x, 0) };
    let hx = high(x);
    k += (hx >> 20) - 1023;
    let i = i32::from(k < 0);
    let y = N(f64::from(k + i));
    let x = with_high(x, hx & 0xf_ffff | (0x3ff - i) << 20);
    let z = (y * LOG10_2_LO + IVLN10 * N(log(x))).v();
    (z + y * LOG10_2_HI).v()
}

const CBRT: [f64; 5] =
    [1.87595182427177009643, -1.88497979543377169875, 1.621429720105354466140, -0.758397934778766047437, 0.145996192886612446982];

pub fn cbrt(x: f64) -> f64 {
    let hx = magnitude(x);
    if hx >= 0x7ff0_0000 || x == 0.0 {
        return x + x;
    }
    let guess = if hx < 0x0010_0000 { magnitude(x * TWO54) / 3 + 696_219_795 } else { hx / 3 + 715_094_163 };
    let t = with_high(0.0, guess | (high(x) as u32 & 0x8000_0000) as i32);
    let r = N((t * t) * (t / x));
    let t = t * ((CBRT[0] + r * (CBRT[1] + r * CBRT[2])) + ((r * r) * r) * (CBRT[3] + r * CBRT[4])).v();
    let t = N(f64::from_bits(t.to_bits().wrapping_add(0x8000_0000) & 0xffff_ffff_c000_0000));
    let r = x / (t * t);
    let r = (r - t) / ((t + t) + r);
    (t + t * r).v()
}

pub fn sinh(x: f64) -> f64 {
    let size = x.abs();
    let half = if x < 0.0 { -0.5 } else { 0.5 };
    if size < 22.0 {
        if size < 3.725290298461914e-9 {
            return x;
        }
        let t = N(expm1(size));
        let sum = if size < 1.0 { 2.0 * t - t * t / (t + 1.0) } else { t + t / (t + 1.0) };
        return half * sum.v();
    }
    if size < 709.7822265625 {
        return half * exp(size);
    }
    if size <= HALF_OVERFLOW {
        let w = exp(0.5 * size);
        return half * w * w;
    }
    x * f64::INFINITY
}

pub fn cosh(x: f64) -> f64 {
    let ix = magnitude(x);
    if ix < 0x3fd6_2e43 {
        let t = N(expm1(x.abs()));
        let w = 1.0 + t;
        return if ix < 0x3c80_0000 { w.v() } else { (1.0 + (t * t) / (w + w)).v() };
    }
    if ix < 0x4036_0000 {
        let t = N(exp(x.abs()));
        return (0.5 * t + 0.5 / t).v();
    }
    if ix < 0x4086_2e42 {
        return 0.5 * exp(x.abs());
    }
    if x.abs() <= HALF_OVERFLOW {
        let w = exp(0.5 * x.abs());
        return 0.5 * w * w;
    }
    x * x * HUGE * HUGE
}

pub fn tanh(x: f64) -> f64 {
    let ix = magnitude(x);
    if x.is_nan() {
        return x;
    }
    let z = if ix >= 0x4036_0000 {
        1.0
    } else if ix < 0x3e30_0000 {
        return x;
    } else if ix >= 0x3ff0_0000 {
        1.0 - 2.0 / (expm1(2.0 * x.abs()) + 2.0)
    } else {
        let t = expm1(-2.0 * x.abs());
        -t / (t + 2.0)
    };
    if x < 0.0 { -z } else { z }
}

pub fn asinh(x: f64) -> f64 {
    let ix = magnitude(x);
    if !(0x3e30_0000..0x7ff0_0000).contains(&ix) {
        return x;
    }
    let size = N(x.abs());
    let w = if ix > 0x41b0_0000 {
        log(size.0) + LN2
    } else if ix > 0x4000_0000 {
        log((2.0 * size + 1.0 / (sqrt(size * size + 1.0) + size)).v())
    } else {
        let t = N((size * size).v());
        log1p((size + t / (1.0 + sqrt(1.0 + t))).v())
    };
    if x > 0.0 { w } else { -w }
}

pub fn acosh(x: f64) -> f64 {
    if x < 1.0 || x.is_nan() {
        return f64::NAN;
    }
    if x == 1.0 {
        return 0.0;
    }
    let hx = high(x);
    if hx >= 0x41b0_0000 {
        return if x.is_infinite() { x } else { log(x) + LN2 };
    }
    let size = N(x);
    if hx > 0x4000_0000 {
        let t = N((size * size).v());
        return log((2.0 * size - 1.0 / (size + sqrt(t - 1.0))).v());
    }
    let t = N(x - 1.0);
    log1p((t + sqrt(2.0 * t + t * t)).v())
}

pub fn atanh(x: f64) -> f64 {
    let size = x.abs();
    if size > 1.0 || x.is_nan() {
        return f64::NAN;
    }
    if size == 1.0 {
        return x * f64::INFINITY;
    }
    if magnitude(x) < 0x3e30_0000 {
        return x;
    }
    let t = if size < 0.5 {
        let t = N(size + size);
        0.5 * log1p((t + t * size / (1.0 - size)).v())
    } else {
        0.5 * log1p((size + size) / (1.0 - size))
    };
    if x < 0.0 { -t } else { t }
}

fn sqrt(x: N) -> N {
    N(x.0.sqrt())
}

const DP_H: [f64; 2] = [0.0, 5.84962487220764160156e-01];
const DP_L: [f64; 2] = [0.0, 1.35003920212974897128e-08];
const L: [f64; 6] = [
    5.99999999999994648725e-01,
    4.28571428578550184252e-01,
    3.33333329818377432918e-01,
    2.72728123808534006489e-01,
    2.30660745775561754067e-01,
    2.06975017800338417784e-01,
];
const LG2_H: f64 = 6.93147182464599609375e-01;
const LG2_L: f64 = -1.90465429995776804525e-09;
const OVT: f64 = 8.0085662595372944372e-17;
const CP: f64 = 9.61796693925975554329e-01;
const CP_H: f64 = 9.61796700954437255859e-01;
const CP_L: f64 = -7.02846165095275826516e-09;
const IV_H: f64 = 1.44269502162933349609e+00;
const IV_L: f64 = 1.92596299112661746887e-08;

/// Нечётное ли целое число: от этого зависит знак степени отрицательного числа.
enum Whole {
    No,
    Odd,
    Even,
}

fn whole(y: f64) -> Whole {
    if y.is_infinite() || y.fract() != 0.0 {
        return if y.is_infinite() { Whole::Even } else { Whole::No };
    }
    if y.abs() < 9007199254740992.0 && y as i64 & 1 == 1 { Whole::Odd } else { Whole::Even }
}

pub fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        return 1.0;
    }
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    let size = x.abs();
    if y.is_infinite() {
        return if size == 1.0 {
            f64::NAN
        } else if (size > 1.0) == (y > 0.0) {
            f64::INFINITY
        } else {
            0.0
        };
    }
    if y == 1.0 {
        return x;
    }
    if y == -1.0 {
        return 1.0 / x;
    }
    if y == 2.0 {
        return x * x;
    }
    if y == 0.5 && !x.is_sign_negative() {
        return x.sqrt();
    }
    let parity = if x.is_sign_negative() { whole(y) } else { Whole::Even };
    if size == 0.0 || size == 1.0 || size.is_infinite() {
        let z = if y < 0.0 { 1.0 / size } else { size };
        return match parity {
            Whole::No if size == 1.0 => f64::NAN,
            Whole::Odd => -z,
            _ => z,
        };
    }
    let side = match parity {
        Whole::No => return f64::NAN,
        Whole::Odd => -1.0,
        Whole::Even => 1.0,
    };
    side * power_of_positive(size, y)
}

fn power_of_positive(x: f64, y: f64) -> f64 {
    let (ix, iy) = (high(x), magnitude(y));
    let (t1, t2);
    if iy > 0x41e0_0000 {
        let grows = |is_big: bool| if is_big { f64::INFINITY } else { 0.0 };
        if iy > 0x43f0_0000 {
            return grows(if ix <= 0x3fef_ffff { y < 0.0 } else { y > 0.0 });
        }
        if ix < 0x3fef_ffff {
            return grows(y < 0.0);
        }
        if ix > 0x3ff0_0000 {
            return grows(y > 0.0);
        }
        let t = N(x - 1.0);
        let w = N(((t * t) * (0.5 - t * (0.3333333333333333333333 - t * 0.25))).v());
        let u = (IV_H * t).v();
        let v = (t * IV_L - w * INV_LN2).v();
        t1 = with_low_zero(u + v);
        t2 = v - (t1 - u);
    } else {
        let (mut ax, mut n) = if ix < 0x0010_0000 { (x * 9007199254740992.0, -53) } else { (x, 0) };
        let mut ix = high(ax);
        n += (ix >> 20) - 0x3ff;
        let j = ix & 0xf_ffff;
        ix = j | 0x3ff0_0000;
        let mut k = 0;
        if j > 0x3_988e {
            if j < 0xb_b67a {
                k = 1;
            } else {
                n += 1;
                ix -= 0x0010_0000;
            }
        }
        ax = with_high(ax, ix);
        let base = [1.0, 1.5][k];
        let u = ax - base;
        let v = N(1.0 / (ax + base));
        let ss = N((u * v).v());
        let s_h = N(with_low_zero(ss.0));
        let t_h = N(with_high(0.0, ((ix >> 1) | 0x2000_0000) + 0x0008_0000 + ((k as i32) << 18)));
        let t_l = N(ax - (t_h.0 - base));
        let s_l = N((v * ((u - s_h * t_h) - s_h * t_l)).v());
        let s2 = N((ss * ss).v());
        let r = N((s2 * s2 * (L[0] + s2 * (L[1] + s2 * (L[2] + s2 * (L[3] + s2 * (L[4] + s2 * L[5])))))).v());
        let r = r + s_l * (s_h + ss);
        let s2 = N((s_h * s_h).v());
        let t_h = N(with_low_zero((3.0 + s2 + r).v()));
        let t_l = r - ((t_h - 3.0) - s2);
        let u = (s_h * t_h).v();
        let v = (s_l * t_h + t_l * ss).v();
        let p_h = N(with_low_zero(u + v));
        let p_l = N(v - (p_h.0 - u));
        let z_h = (CP_H * p_h).v();
        let z_l = (CP_L * p_h + p_l * CP + DP_L[k]).v();
        let t = f64::from(n);
        t1 = with_low_zero(((z_h + z_l) + DP_H[k]) + t);
        t2 = z_l - (((t1 - t) - DP_H[k]) - z_h);
    }
    let y1 = with_low_zero(y);
    let p_l = (N(y - y1) * t1 + N(y) * t2).v();
    let p_h = y1 * t1;
    let z = p_l + p_h;
    let (j, i) = (high(z), low(z));
    if j >= 0x4090_0000 {
        if (j - 0x4090_0000) | i != 0 || p_l + OVT > z - p_h {
            return f64::INFINITY;
        }
    } else if j & 0x7fff_ffff >= 0x4090_cc00 && (j.wrapping_sub(0xc090_cc00_u32 as i32) | i != 0 || p_l <= z - p_h) {
        return 0.0;
    }
    two_to(j, p_h, p_l)
}

/// 2 в степени `p_h + p_l`, `j` это старшее слово их суммы.
fn two_to(j: i32, mut p_h: f64, p_l: f64) -> f64 {
    let i = j & 0x7fff_ffff;
    let mut n = 0;
    if i > 0x3fe0_0000 {
        let k = (i >> 20) - 0x3ff;
        n = j.wrapping_add(0x0010_0000 >> (k + 1));
        let k = ((n & 0x7fff_ffff) >> 20) - 0x3ff;
        let t = with_high(0.0, n & !(0xf_ffff >> k));
        n = ((n & 0xf_ffff) | 0x10_0000) >> (20 - k);
        if j < 0 {
            n = -n;
        }
        p_h -= t;
    }
    let t = N(with_low_zero(p_l + p_h));
    let u = (t * LG2_H).v();
    let v = (N(p_l - (t.0 - p_h)) * LN2 + t * LG2_L).v();
    let z = N(u + v);
    let w = N(v - (z.0 - u));
    let t = N((z * z).v());
    let t1 = z - t * (EXP[0] + t * (EXP[1] + t * (EXP[2] + t * (EXP[3] + t * EXP[4]))));
    let r = (z * t1) / ((t1 - 2.0) - (w + z * w));
    let z = (1.0 - (r - z)).v();
    let j = high(z).wrapping_add(n << 20);
    if j >> 20 <= 0 { libm::scalbn(z, n) } else { with_high(z, j) }
}
