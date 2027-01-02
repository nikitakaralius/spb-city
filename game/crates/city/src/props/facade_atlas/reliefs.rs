//! Глубина лепнины: 16 клеток 256 на 128, по 4 в ряд. `x` от середины клетки, `y` снизу от 0 до 1.

use shared::js::{atan2, cos, exp, max, min, sin, to_u8};
use shared::math::{clamp, clamp01, length2};

const ASPECT: f64 = 0.72;

const RELIEFS: [fn(f64, f64) -> f64; 16] = [
    triangular_pediment,
    curved_pediment,
    straight_pediment,
    mascaron_keystone,
    small_mascaron_keystone,
    plain_keystone,
    garland,
    window_sill,
    balustrade,
    parapet_panel,
    brackets,
    medallion,
    bracket_leaf,
    capital,
    fan_lintel,
    frieze,
];

pub fn carve(atlas: &mut [u8], atlas_width: usize) {
    for (index, relief) in RELIEFS.iter().enumerate() {
        let (left, top) = (index % 4 * 256, (index >> 2) * 128);
        for py in 0..128 {
            for px in 0..256 {
                let depth = relief(((px as f64 + 0.5) / 128.0 - 1.0) * 1.35 * ASPECT, (py as f64 + 0.5) / 128.0);
                let offset = ((top + py) * atlas_width + left + px) * 4;
                let level = to_u8(clamp01((depth + 0.05) / 0.35) * 255.0);
                atlas[offset..offset + 4].copy_from_slice(&[level, level, level, 255]);
            }
        }
    }
}

fn square(x: f64) -> f64 {
    x * x
}

fn max_of<const N: usize>(values: [f64; N]) -> f64 {
    values.into_iter().fold(f64::NEG_INFINITY, max)
}

/// Остаток от повтора с шагом 1, сдвинутый так, что ноль в середине шага.
fn phase(x: f64) -> f64 {
    (x % 1.0 + 1.5) % 1.0
}

fn smooth_step(from: f64, to: f64, x: f64) -> f64 {
    let x = clamp01((x - from) / (to - from));
    x * x * (3.0 - 2.0 * x)
}

fn safe_sqrt(x: f64) -> f64 {
    max(0.0, x).sqrt()
}

/// 1, если `x` не больше края.
fn step_below(x: f64, edge: f64) -> f64 {
    if x <= edge { 1.0 } else { 0.0 }
}

fn dome(x: f64, y: f64, radius_x: f64, radius_y: f64) -> f64 {
    safe_sqrt(1.0 - square(x / radius_x) - square(y / radius_y))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hair {
    Curly,
    Bearded,
}

/// Маскарон: лицо и волосы.
fn mascaron(x: f64, y: f64, size: f64, hair: Hair) -> f64 {
    let (x, y) = (x / size, y / size);
    let distance = length2(x * 1.2, y);
    let angle = atan2(x, y);
    let mut depth = dome(x, y, 0.78, 1.0);
    if depth > 0.0 {
        depth -= 0.3 * exp(-(square(x.abs() - 0.3) + square(y - 0.12)) / 0.014);
        depth += 0.32 * exp(-(x * x) / 0.012) * smooth_step(-0.3, -0.2, y) * smooth_step(0.3, 0.05, y);
        depth += 0.12 * exp(-square(x.abs() - 0.3) / 0.03 - square(y - 0.3) / 0.008);
        depth -= 0.2 * exp(-(x * x) / 0.05 - square(y + 0.42) / 0.004);
        depth += 0.1 * exp(-(square(x.abs() - 0.42) + square(y + 0.15)) / 0.03);
    }
    let (hair_radius, curls) = if hair == Hair::Curly { (1.7, 13.0) } else { (1.35, 9.0) };
    if distance > 0.68 && distance < hair_radius {
        let strand = smooth_step(hair_radius, 0.8, distance) * smooth_step(0.66, 0.85, distance);
        depth = max(depth, strand * (0.62 + 0.3 * sin(angle * curls + distance * 7.0)));
    }
    if hair == Hair::Bearded && y < -0.4 && x.abs() < 0.6 && y > -1.7 {
        depth = max(depth, smooth_step(1.7, 0.9, -y) * (0.7 - x.abs()) * (1.0 + 0.35 * sin(x * 26.0 + y * 6.0)));
    }
    clamp(depth, 0.0, 1.2)
}

/// Провисающая гирлянда с лентами.
fn hanging_garland(x: f64, y: f64, half_span: f64, sag: f64) -> f64 {
    let u = x / half_span;
    if u.abs() > 1.06 {
        return 0.0;
    }
    let center_y = -sag * (1.0 - u * u);
    let thickness = 0.035 + 0.05 * (1.0 - u * u);
    let across = (y - center_y) / thickness;
    let depth = if u.abs() < 1.0 {
        let leaves = (sin(u * half_span * 48.0) * cos(across * 3.1 + u * half_span * 30.0)).abs();
        safe_sqrt(1.0 - across * across) * (0.62 + 0.38 * leaves)
    } else {
        0.0
    };
    let from_end = (u.abs() - 1.0).abs();
    let ribbon = smooth_step(0.035, 0.015, (from_end * half_span - 0.03 * sin(y * 22.0)).abs());
    max_of([
        depth,
        smooth_step(0.1, 0.04, length2(from_end * half_span, y)) * 0.9,
        ribbon * smooth_step(-0.3, -0.24, y) * step_below(y, 0.02) * 0.6,
    ])
}

fn consoles(x: f64, y: f64, offset_x: f64) -> f64 {
    let distance = (x.abs() - offset_x).abs();
    if distance < 0.05 && y > 0.03 && y < 0.32 { 0.06 + 0.13 * smooth_step(0.03, 0.3, y) + 0.02 * cos(distance * 90.0) } else { 0.0 }
}

fn cornice(x: f64, y: f64) -> f64 {
    if x.abs() < 0.88 && y > 0.32 && y < 0.5 {
        0.13 + 0.03 * step_below(0.36, y) + 0.05 * step_below(0.41, y) + 0.03 * step_below(0.46, y)
    } else {
        0.0
    }
}

fn triangular_pediment(x: f64, y: f64) -> f64 {
    let depth = max(consoles(x, y, 0.6), cornice(x, y));
    let gable_height = (0.9 - x.abs()) * 0.47;
    if !(y >= 0.48 && y - 0.48 < gable_height) {
        return depth;
    }
    let under_gable = gable_height - (y - 0.48);
    let inside = if under_gable < 0.1 {
        0.2 + 0.04 * step_below(under_gable, 0.05)
    } else {
        0.05 + 0.13 * mascaron(x, y - 0.66, 0.1, Hair::Bearded) + 0.05 * hanging_garland(x.abs() - 0.3, y - 0.56, 0.16, 0.03)
    };
    max(depth, inside)
}

fn curved_pediment(x: f64, y: f64) -> f64 {
    let depth = max(consoles(x, y, 0.6), cornice(x, y));
    let arch_height = 0.42 * safe_sqrt(1.0 - square(x / 0.9));
    if !(y >= 0.48 && y - 0.48 < arch_height) {
        return depth;
    }
    let under_arch = arch_height - (y - 0.48);
    let inside = if under_arch < 0.09 {
        0.2 + 0.04 * step_below(under_arch, 0.045)
    } else {
        let wings = 0.7 * dome(x.abs() - 0.27, y - 0.6 + x.abs() * 0.1, 0.16, 0.05) * (1.0 + 0.4 * sin(x * 60.0));
        0.05 + 0.12 * max(dome(x, y - 0.66, 0.13, 0.16), wings)
    };
    max(depth, inside)
}

fn straight_pediment(x: f64, y: f64) -> f64 {
    let garlands = if y > 0.06 && y < 0.3 && x.abs() < 0.5 {
        0.03 + 0.07 * hanging_garland((x + 0.5) % 0.334 - 0.167, y - 0.25, 0.15, 0.11)
    } else {
        0.0
    };
    max_of([consoles(x, y, 0.6), cornice(x, y), garlands])
}

fn mascaron_keystone(x: f64, y: f64) -> f64 {
    let half_width = 0.14 + y * 0.2;
    max_of([
        if y < 0.56 && x.abs() < half_width { 0.07 + 0.14 * mascaron(x, y - 0.27, 0.17, Hair::Curly) } else { 0.0 },
        if y > 0.52 && y < 0.6 && x.abs() < 0.27 { 0.2 } else { 0.0 },
        0.09 * hanging_garland(x.abs() - 0.5, y - 0.4, 0.26, 0.14),
    ])
}

fn small_mascaron_keystone(x: f64, y: f64) -> f64 {
    let half_width = 0.12 + y * 0.18;
    max_of([
        if y < 0.5 && x.abs() < half_width { 0.07 + 0.14 * mascaron(x, y - 0.25, 0.15, Hair::Bearded) } else { 0.0 },
        if y > 0.47 && y < 0.54 && x.abs() < 0.23 { 0.2 } else { 0.0 },
        0.08 * hanging_garland(x.abs() - 0.45, y - 0.36, 0.23, 0.15),
    ])
}

fn plain_keystone(x: f64, y: f64) -> f64 {
    let half_width = 0.1 + y * 0.2;
    if y < 0.36 && x.abs() < half_width {
        0.11 + 0.02 * step_below(x.abs(), half_width - 0.035)
    } else if y > 0.34 && y < 0.41 && x.abs() < half_width + 0.05 {
        0.15
    } else {
        0.0
    }
}

fn garland(x: f64, y: f64) -> f64 {
    let rosette = 0.1 * dome(x, y - 0.46, 0.09, 0.12) * (1.0 + 0.3 * cos(atan2(x, y - 0.46) * 8.0));
    max(0.1 * hanging_garland(x, y - 0.42, 0.72, 0.24), rosette)
}

fn window_sill(x: f64, y: f64) -> f64 {
    if y > 0.2 && y < 0.4 && x.abs() < 0.88 {
        0.1 + 0.05 * step_below(0.27, y) + 0.05 * step_below(0.34, y)
    } else {
        consoles(x, y * 1.5, 0.62) * 0.8
    }
}

fn balustrade(x: f64, y: f64) -> f64 {
    if x.abs() > 0.68 {
        return 0.0;
    }
    if !(0.12..=0.86).contains(&y) {
        return 0.075;
    }
    let local_x = (phase(x / 0.17) - 0.5).abs() * 0.17;
    let t = (y - 0.12) / 0.74;
    let radius = 0.018
        + 0.04 * smooth_step(0.0, 0.3, t) * smooth_step(0.75, 0.3, t)
        + 0.02 * smooth_step(0.12, 0.0, t)
        + 0.02 * smooth_step(0.88, 1.0, t)
        + 0.012 * exp(-square(t - 0.8) / 0.002);
    if local_x < radius { -0.045 + 0.1 * safe_sqrt(1.0 - square(local_x / radius)) } else { -0.05 }
}

fn parapet_panel(x: f64, y: f64) -> f64 {
    let inset = min(0.66 - x.abs(), min(y - 0.1, 0.88 - y) * 0.62);
    if inset < 0.0 {
        0.0
    } else if inset < 0.05 {
        0.06 * smooth_step(0.0, 0.012, inset)
    } else if inset < 0.075 {
        0.015
    } else {
        let up = (y - 0.49) * 0.62;
        let rosette = dome(x, up, 0.12, 0.12) * (1.0 + 0.35 * cos(atan2(x, up) * 8.0));
        let scrolls = 0.8 * dome(x.abs() - 0.3, up - 0.03 * sin(x * 22.0), 0.17, 0.045);
        0.022 + 0.07 * max_of([0.0, rosette, scrolls])
    }
}

fn brackets(x: f64, y: f64) -> f64 {
    if (x.abs() - 0.58).abs() < 0.06 && y > 0.35 { 0.05 + 0.09 * smooth_step(0.35, 0.95, y) } else { 0.0 }
}

fn medallion(x: f64, y: f64) -> f64 {
    let (x, y) = (x * 1.05, (y - 0.5) * 2.0);
    let radius = length2(x, y);
    if radius < 0.52 {
        0.035 + 0.12 * mascaron(x - 0.02, y + 0.02, 0.36, Hair::Bearded)
    } else if radius < 0.68 {
        0.1 + 0.035 * cos((radius - 0.6) * 36.0) + 0.02 * sin(atan2(x, y) * 22.0)
    } else {
        max(0.09 * hanging_garland(x, y + 0.62, 0.5, 0.2), 0.1 * dome(x.abs() - 0.12, y - 0.78, 0.16, 0.09))
    }
}

fn bracket_leaf(x: f64, y: f64) -> f64 {
    let from_top = 1.0 - y;
    let half_width = 0.16 + 0.2 * from_top * (1.0 - from_top) * 4.0;
    if y > 0.93 && x.abs() < 0.3 {
        0.08
    } else if x.abs() < half_width {
        0.09 * safe_sqrt(1.0 - square(x / half_width)) * (0.6 + 0.4 * (sin(x * 22.0) * cos(from_top * 21.0)).abs())
    } else {
        0.0
    }
}

fn capital(x: f64, y: f64) -> f64 {
    let mut depth = 0.03;
    for (leaf_base, shift) in [(0.02, 0.0), (0.3, 0.5)] {
        let t = (y - leaf_base) / 0.38;
        let u = phase(x / 0.7 * 3.5 + shift) - 0.5;
        if t > 0.0 && t < 1.0 && u.abs() < 0.48 * safe_sqrt(1.0 - t * t) + 0.05 {
            depth = max(depth, 0.05 + 0.07 * smooth_step(0.2, 1.0, t) + 0.02 * cos(u * 24.0));
        }
    }
    let volute = length2(x.abs() - 0.55, y - 0.76);
    if volute < 0.22 {
        depth = max(depth, 0.12 + 0.03 * cos(volute * 45.0));
    }
    if y > 0.9 {
        depth = 0.16;
    }
    if x.abs() < 0.72 + 0.12 * step_below(0.88, y) { depth } else { 0.0 }
}

fn fan_lintel(x: f64, y: f64) -> f64 {
    if y > 0.46 && !(x.abs() < 0.24 && y < 0.56) {
        return 0.0;
    }
    let fan_x = x / (1.0 + y * 0.7);
    let flute = (phase(fan_x / 0.26) - 0.5).abs() * 0.26;
    let half_width = 0.13 + y * 0.13;
    if x.abs() < half_width && y < 0.56 {
        if y > 0.48 { 0.2 } else { 0.1 + 0.11 * mascaron(x, y - 0.24, 0.14, Hair::Curly) }
    } else if x.abs() < 0.95 && y < 0.44 {
        0.05 * smooth_step(0.0, 0.025, 0.13 - flute)
    } else {
        0.0
    }
}

fn frieze(x: f64, y: f64) -> f64 {
    let cell_x = (x / 0.45 % 1.0 + 1.0) % 1.0 - 0.5;
    let leaves = max_of([
        dome(cell_x, y - 0.35, 0.12, 0.3),
        dome(cell_x.abs() - 0.22, y - 0.3, 0.08, 0.22),
        0.8 * dome(cell_x.abs() - 0.45, y - 0.25, 0.07, 0.16),
        step_below(0.86, y),
        step_below(y, 0.08),
    ]);
    0.02 + 0.05 * leaves
}
