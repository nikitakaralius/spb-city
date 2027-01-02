//! Остаток от деления на π/2 для больших углов и ядра синуса, косинуса, тангенса. fdlibm, как в `v8/src/base/ieee754.cc`.
//! Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Permission to use, copy, modify, and distribute this
//! software is freely granted, provided that this notice is preserved.

use super::bits::{high, with_low_zero};
use super::fused::{N, Value};

const INV_PIO2: f64 = 6.36619772367581382433e-01;
const PIO2_1: f64 = 1.57079632673412561417e+00;
const PIO2_1T: f64 = 6.07710050650619224932e-11;
const PIO2_2: f64 = 6.07710050630396597660e-11;
const PIO2_2T: f64 = 2.02226624879595063154e-21;
const PIO2_3: f64 = 2.02226624871116645580e-21;
const PIO2_3T: f64 = 8.47842766036889956997e-32;

const TWO24: f64 = 16777216.0;
const TWON24: f64 = 1.0 / TWO24;

/// Двоичные знаки 2/π по 24 в слове.
const TWO_OVER_PI: [i32; 66] = [
    0xA2F983, 0x6E4E44, 0x1529FC, 0x2757D1, 0xF534DD, 0xC0DB62, 0x95993C, 0x439041, 0xFE5163, 0xABDEBB, 0xC561B7, 0x246E3A, 0x424DD2,
    0xE00649, 0x2EEA09, 0xD1921C, 0xFE1DEB, 0x1CB129, 0xA73EE8, 0x8235F5, 0x2EBB44, 0x84E99C, 0x7026B4, 0x5F7E41, 0x3991D6, 0x398353,
    0x39F49C, 0x845F8B, 0xBDF928, 0x3B1FF8, 0x97FFDE, 0x05980F, 0xEF2F11, 0x8B5A0A, 0x6D1F6D, 0x367ECF, 0x27CB09, 0xB74F46, 0x3F669E,
    0x5FEA2D, 0x7527BA, 0xC7EBE5, 0xF17B3D, 0x0739F7, 0x8A5292, 0xEA6BFB, 0x5FB11F, 0x8D5D08, 0x560330, 0x46FC7B, 0x6BABF0, 0xCFBC20,
    0x9AF436, 0x1DA9E3, 0x91615E, 0xE61B08, 0x659985, 0x5F14A0, 0x68408D, 0xFFD880, 0x4D7327, 0x310606, 0x1556CA, 0x73A8C9, 0x60E27B,
    0xC08C6B,
];

const PIO2_PARTS: [f64; 8] = [
    1.57079625129699707031e+00,
    7.54978941586159635335e-08,
    5.39030252995776476554e-15,
    3.28200341580791294123e-22,
    1.27065575308067607349e-29,
    1.22933308981111328932e-36,
    2.73370053816464559624e-44,
    2.16741683877804819444e-51,
];

fn exponent(x: f64) -> i32 {
    high(x) >> 20 & 0x7ff
}

/// Номер четверти и остаток двумя числами.
pub fn rem_pio2(x: f64) -> (i32, f64, f64) {
    let hx = high(x);
    let ix = hx & 0x7fff_ffff;
    let side = if hx > 0 { 1.0 } else { -1.0 };
    if ix <= 0x3fe9_21fb {
        return (0, x, 0.0);
    }
    if ix < 0x4002_d97c {
        let mut z = x - side * PIO2_1;
        let mut tail = PIO2_1T;
        if ix == 0x3ff9_21fb {
            z -= side * PIO2_2;
            tail = PIO2_2T;
        }
        let y0 = z - side * tail;
        return (side as i32, y0, (z - y0) - side * tail);
    }
    if ix <= 0x4139_21fb {
        return medium(x, ix);
    }
    if ix >= 0x7ff0_0000 {
        return (0, f64::NAN, f64::NAN);
    }
    let e0 = (ix >> 20) - 1046;
    let mut z = f64::from_bits(u64::from((ix - (e0 << 20)) as u32) << 32 | x.to_bits() & 0xffff_ffff);
    let mut parts = [0.0; 3];
    for part in &mut parts[..2] {
        *part = f64::from(z as i32);
        z = (z - *part) * TWO24;
    }
    parts[2] = z;
    let count = 3 - parts.iter().rev().take_while(|&&part| part == 0.0).count();
    let (n, y0, y1) = large(&parts[..count], e0);
    if hx < 0 { (-n, -y0, -y1) } else { (n, y0, y1) }
}

fn medium(x: f64, ix: i32) -> (i32, f64, f64) {
    let t = N(x.abs());
    let n = (t * INV_PIO2 + 0.5).v() as i32;
    let times = N(f64::from(n));
    let mut r = (t - times * PIO2_1).v();
    let mut w = (times * PIO2_1T).v();
    let mut y0 = r - w;
    let is_clear = n < 32 && ix != high(f64::from(n) * std::f64::consts::FRAC_PI_2);
    if !is_clear {
        let j = ix >> 20;
        for (head, tail, limit) in [(PIO2_2, PIO2_2T, 16), (PIO2_3, PIO2_3T, 49)] {
            if j - exponent(y0) <= limit {
                break;
            }
            let t = r;
            w = (times * head).v();
            r = t - w;
            w = (times * tail - ((t - r) - w)).v();
            y0 = r - w;
        }
    }
    let y1 = (r - y0) - w;
    if x < 0.0 { (-n, -y0, -y1) } else { (n, y0, y1) }
}

fn scale(x: f64, power: i32) -> f64 {
    libm::scalbn(x, power)
}

fn large(x: &[f64], e0: i32) -> (i32, f64, f64) {
    const JK: usize = 4;
    let jx = x.len() - 1;
    let jv = ((e0 - 3) / 24).max(0);
    let q0 = e0 - 24 * (jv + 1);
    let word = |index: i32| if index < 0 { 0.0 } else { f64::from(TWO_OVER_PI[index as usize]) };
    let mut f = [0.0; 20];
    for (i, cell) in f.iter_mut().enumerate().take(jx + JK + 1) {
        *cell = word(jv - jx as i32 + i as i32);
    }
    let dot = |f: &[f64; 20], i: usize| x.iter().enumerate().fold(0.0, |sum, (j, &part)| (sum + N(part) * f[jx + i - j]).v());
    let mut q = [0.0; 20];
    for (i, cell) in q.iter_mut().enumerate().take(JK + 1) {
        *cell = dot(&f, i);
    }
    let mut iq = [0i32; 20];
    let mut jz = JK;
    let (mut z, mut n, mut half);
    loop {
        z = q[jz];
        for (i, j) in (1..=jz).rev().enumerate() {
            let fw = f64::from((TWON24 * z) as i32);
            iq[i] = (z - TWO24 * fw) as i32;
            z = q[j - 1] + fw;
        }
        z = scale(z, q0);
        z -= 8.0 * (z * 0.125).floor();
        n = z as i32;
        z -= f64::from(n);
        half = 0;
        if q0 > 0 {
            let i = iq[jz - 1] >> (24 - q0);
            n += i;
            iq[jz - 1] -= i << (24 - q0);
            half = iq[jz - 1] >> (23 - q0);
        } else if q0 == 0 {
            half = iq[jz - 1] >> 23;
        } else if z >= 0.5 {
            half = 2;
        }
        if half > 0 {
            n += 1;
            let mut carry = false;
            for cell in &mut iq[..jz] {
                if carry {
                    *cell = 0xff_ffff - *cell;
                } else if *cell != 0 {
                    carry = true;
                    *cell = 0x100_0000 - *cell;
                }
            }
            match q0 {
                1 => iq[jz - 1] &= 0x7f_ffff,
                2 => iq[jz - 1] &= 0x3f_ffff,
                _ => {}
            }
            if half == 2 {
                z = 1.0 - z;
                if carry {
                    z -= scale(1.0, q0);
                }
            }
        }
        if z == 0.0 && iq[JK..jz].iter().all(|&cell| cell == 0) {
            let extra = (1..=JK).find(|&k| iq[JK - k] != 0).unwrap_or(JK);
            for i in jz + 1..=jz + extra {
                f[jx + i] = word(jv + i as i32);
                q[i] = dot(&f, i);
            }
            jz += extra;
            continue;
        }
        break;
    }
    let mut q0 = q0;
    if z == 0.0 {
        jz -= 1;
        q0 -= 24;
        while iq[jz] == 0 {
            jz -= 1;
            q0 -= 24;
        }
    } else {
        z = scale(z, -q0);
        if z >= TWO24 {
            let fw = f64::from((TWON24 * z) as i32);
            iq[jz] = (z - TWO24 * fw) as i32;
            jz += 1;
            q0 += 24;
            iq[jz] = fw as i32;
        } else {
            iq[jz] = z as i32;
        }
    }
    let mut fw = scale(1.0, q0);
    for i in (0..=jz).rev() {
        q[i] = fw * f64::from(iq[i]);
        fw *= TWON24;
    }
    let mut fq = [0.0; 20];
    for i in (0..=jz).rev() {
        fq[jz - i] = (0..=JK.min(jz - i)).fold(0.0, |sum, k| (sum + N(PIO2_PARTS[k]) * q[i + k]).v());
    }
    let sum = fq[..=jz].iter().rev().fold(0.0, |sum, part| sum + part);
    let rest = fq[1..=jz].iter().fold(fq[0] - sum, |sum, part| sum + part);
    if half == 0 { (n & 7, sum, rest) } else { (n & 7, -sum, -rest) }
}

const S1: f64 = -1.66666666666666324348e-01;
const S2: f64 = 8.33333333332248946124e-03;
const S3: f64 = -1.98412698298579493134e-04;
const S4: f64 = 2.75573137070700676789e-06;
const S5: f64 = -2.50507602534068634195e-08;
const S6: f64 = 1.58969099521155010221e-10;

pub fn kernel_sin(x: f64, tail: Option<f64>) -> f64 {
    if high(x) & 0x7fff_ffff < 0x3e40_0000 {
        return x;
    }
    let x = N(x);
    let z = N((x * x).v());
    let v = N((z * x).v());
    let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
    match tail {
        None => (x + v * (S1 + z * r)).v(),
        Some(y) => (x - ((z * (0.5 * N(y) - v * r) - y) - v * S1)).v(),
    }
}

const C1: f64 = 4.16666666666666019037e-02;
const C2: f64 = -1.38888888888741095749e-03;
const C3: f64 = 2.48015872894767294178e-05;
const C4: f64 = -2.75573143513906633035e-07;
const C5: f64 = 2.08757232129817482790e-09;
const C6: f64 = -1.13596475577881948265e-11;

pub fn kernel_cos(x: f64, y: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix < 0x3e40_0000 {
        return 1.0;
    }
    let x = N(x);
    let z = N((x * x).v());
    let r = N((z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))))).v());
    if ix < 0x3fd3_3333 {
        return (1.0 - (0.5 * z - (z * r - x * y))).v();
    }
    let qx = if ix > 0x3fe9_0000 { 0.28125 } else { f64::from_bits(u64::from((ix - 0x0020_0000) as u32) << 32) };
    let iz = (0.5 * z - qx).v();
    let a = 1.0 - qx;
    (a - (iz - (z * r - x * y))).v()
}

const T: [f64; 13] = [
    3.33333333333334091986e-01,
    1.33333333333201242699e-01,
    5.39682539762260521377e-02,
    2.18694882948595424599e-02,
    8.86323982359930005737e-03,
    3.59207910759131235356e-03,
    1.45620945432529025516e-03,
    5.88041240820264096874e-04,
    2.46463134818469906812e-04,
    7.81794442939557092300e-05,
    7.14072491382608190305e-05,
    -1.85586374855275456654e-05,
    2.59073051863633712884e-05,
];
const PIO4: f64 = 7.85398163397448278999e-01;
const PIO4_LO: f64 = 3.06161699786838301793e-17;

pub fn kernel_tan(x: f64, y: f64, is_odd: bool) -> f64 {
    let hx = high(x);
    let ix = hx & 0x7fff_ffff;
    let (mut x, mut y) = (x, y);
    if ix < 0x3e30_0000 {
        if !is_odd {
            return x;
        }
        if ix == 0 && x == 0.0 {
            return 1.0 / x.abs();
        }
        let w = x + y;
        return minus_inverse(x, y, w);
    }
    let is_big = ix >= 0x3fe5_9428;
    if is_big {
        if hx < 0 {
            x = -x;
            y = -y;
        }
        x = (PIO4 - x) + (PIO4_LO - y);
        y = 0.0;
    }
    let big_x = N(x);
    let z = N((big_x * big_x).v());
    let w = N((z * z).v());
    let r = T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * (T[9] + w * T[11]))));
    let v = N((z * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * (T[10] + w * T[12])))))).v());
    let s = N((z * big_x).v());
    let r = y + z * (s * (r + v) + y);
    let r = r + T[0] * s;
    let w = big_x + r;
    if is_big {
        let v = if is_odd { -1.0 } else { 1.0 };
        let side = if hx < 0 { -1.0 } else { 1.0 };
        return (side * (v - 2.0 * (big_x - (w * w / (w + v) - r)))).v();
    }
    if is_odd { minus_inverse(x, r.v(), w.v()) } else { w.v() }
}

/// -1 / (x + r) точнее, чем делением.
fn minus_inverse(x: f64, r: f64, w: f64) -> f64 {
    let z = with_low_zero(w);
    let v = r - (z - x);
    let a = N(-1.0 / w);
    let t = N(with_low_zero(a.0));
    let s = 1.0 + t * z;
    (t + a * (s + t * v)).v()
}
