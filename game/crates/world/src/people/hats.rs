use std::f64::consts::PI;

use shared::js::{cos, sin};
use shared::math::lerp;

use super::body::outfit::{BodyOptions, Hat};
use super::head::{Face, HEAD_BONES, HairShell, add_hair_shell, edge_of, short_hairline};
use super::mesh_builder::{Ends, Material, Paint, PersonMesh, Ring, Slot, at, paint, round_ring, smooth_step};

const NECK_BONES: [f64; 3] = [1.0, 1.0, 0.0];

struct Visor {
    y: f64,
    length: f64,
    half_angle: f64,
    paint: Paint,
    thickness: f64,
    front: f64,
}

fn add_visor(mesh: &mut PersonMesh, visor: &Visor) {
    let rings = [0.0, -0.006].map(|drop| {
        let mut ring = vec![at(0.0, 0.0, 0.0); 18];
        for i in 0..9 {
            let angle = (i as f64 / 8.0 - 0.5) * 2.0 * visor.half_angle;
            let x = sin(angle) * 0.086;
            let z = visor.front + cos(angle) * 0.03;
            ring[i] = at(x, visor.y + drop - 0.006 * angle * angle, z);
            ring[17 - i] = at(x * 1.02, visor.y + drop - visor.thickness - 0.012 * angle * angle, z + visor.length * cos(angle * 0.82));
        }
        ring
    });
    mesh.skin(&rings, visor.paint, HEAD_BONES, Ends::CapBoth);
}

/// Убор из колец вокруг головы: высота, x, z, радиусы.
fn add_rings(mesh: &mut PersonMesh, rows: &[[f64; 5]], paint: Paint, sides: usize, ends: Ends) {
    let rings: Vec<Ring> = rows.iter().map(|&[y, x, z, radius_x, radius_z]| round_ring(y, x, z, radius_x, radius_z, sides)).collect();
    mesh.skin(&rings, paint, HEAD_BONES, ends);
}

/// Головной убор: шапка, кепка, платок, капюшон и другие.
pub fn add_hat(mesh: &mut PersonMesh, hat: Hat, person: &BodyOptions, is_low_detail: bool, face: &Face) {
    let sides = if is_low_detail { 9 } else { 20 };
    let rows = if is_low_detail { 3 } else { 6 };
    let cloth = |material| paint(Slot::Hat, material);
    match hat {
        Hat::Hidden => {}
        Hat::Beanie | Hat::PomPom => add_beanie(mesh, hat == Hat::PomPom, is_low_detail, face),
        Hat::Cap => {
            let edge = edge_of(&[[0.0, 1.752], [90.0, 1.74], [180.0, 1.72]]);
            let shell = HairShell { top: 1.834, ..HairShell::new(sides, rows, &edge, &|_, t, _| 0.01 + 0.004 * sin(t * PI)) };
            add_hair_shell(mesh, face, cloth(Material::Plain), &shell);
            let visor = Visor { y: 1.752, length: 0.075, half_angle: 1.15, paint: cloth(Material::Plain), thickness: 0.012, front: 0.07 };
            add_visor(mesh, &visor);
        }
        Hat::FlatCap => {
            let rows = [
                [1.742, 0.0, -0.004, 0.083, 0.101],
                [1.752, 0.0, 0.004, 0.092, 0.112],
                [1.772, 0.0, 0.01, 0.102, 0.126],
                [1.795, 0.0, 0.004, 0.096, 0.118],
                [1.814, 0.0, -0.006, 0.07, 0.085],
                [1.822, 0.0, -0.01, 0.03, 0.04],
            ];
            add_rings(mesh, &rows, cloth(Material::Coat), sides, Ends::CapEnd);
            let visor = Visor { y: 1.752, length: 0.052, half_angle: 1.0, paint: cloth(Material::Coat), thickness: 0.012, front: 0.076 };
            add_visor(mesh, &visor);
        }
        Hat::Ushanka => {
            let shell = HairShell { top: 1.858, ..HairShell::new(sides, rows, &|_, _| 1.75, &|_, t, _| 0.02 + 0.006 * sin(t * PI)) };
            add_hair_shell(mesh, face, cloth(Material::Leather), &shell);
            let edge = edge_of(&[[0.0, 1.745], [55.0, 1.74], [72.0, 1.64], [118.0, 1.63], [135.0, 1.68], [180.0, 1.68]]);
            let flaps = HairShell { top: 1.8, ..HairShell::new(sides, 3, &edge, &|_, t, _| 0.024 + 0.006 * sin(t * PI)) };
            add_hair_shell(mesh, face, paint(Slot::Accessory, Material::Fur), &flaps);
        }
        Hat::Headscarf => add_headscarf(mesh, is_low_detail, face),
        Hat::Hood => add_raised_hood(mesh, person, is_low_detail, face),
        Hat::Beret => {
            let rows = [
                [1.762, 0.0, -0.006, 0.079, 0.094],
                [1.775, 0.004, -0.006, 0.092, 0.108],
                [1.8, 0.014, -0.012, 0.116, 0.124],
                [1.822, 0.018, -0.014, 0.1, 0.108],
                [1.836, 0.016, -0.014, 0.05, 0.055],
            ];
            add_rings(mesh, &rows, cloth(Material::Coat), sides, Ends::CapEnd);
        }
        Hat::Panama => {
            let rows = [
                [1.755, 0.0, 0.0, 0.142, 0.158],
                [1.768, 0.0, 0.0, 0.083, 0.1],
                [1.8, 0.0, 0.0, 0.08, 0.096],
                [1.838, 0.0, 0.0, 0.072, 0.086],
                [1.845, 0.0, 0.0, 0.05, 0.06],
            ];
            add_rings(mesh, &rows, cloth(Material::Plain), sides, Ends::CapEnd);
        }
        Hat::Brim => {
            let rows = [
                [1.756, 0.0, 0.0, 0.158, 0.175],
                [1.762, 0.0, 0.0, 0.155, 0.172],
                [1.768, 0.0, 0.0, 0.082, 0.1],
                [1.8, 0.0, 0.0, 0.08, 0.098],
                [1.85, 0.0, 0.0, 0.07, 0.088],
                [1.862, 0.0, 0.0, 0.045, 0.065],
            ];
            add_rings(mesh, &rows, cloth(Material::Coat), sides, Ends::CapEnd);
            let ribbon = [[1.768, 0.0, 0.0, 0.085, 0.103], [1.788, 0.0, 0.0, 0.084, 0.102]];
            add_rings(mesh, &ribbon, paint(Slot::Accessory, Material::Silk), sides, Ends::Through);
        }
        Hat::Police => {
            let rows = [
                [1.738, 0.0, 0.0, 0.081, 0.1],
                [1.772, 0.0, 0.0, 0.084, 0.102],
                [1.802, 0.0, 0.008, 0.124, 0.134],
                [1.826, 0.0, 0.004, 0.102, 0.112],
                [1.836, 0.0, 0.0, 0.04, 0.04],
            ];
            add_rings(mesh, &rows, cloth(Material::Coat), sides, Ends::CapEnd);
            let band = [[1.741, 0.0, 0.0, 0.0845, 0.1035], [1.77, 0.0, 0.0, 0.0865, 0.1045]];
            add_rings(mesh, &band, paint(Slot::Band, Material::Plain), sides, Ends::Through);
            let gloss = paint(Slot::Dark, Material::Gloss);
            add_visor(mesh, &Visor { y: 1.742, length: 0.05, half_angle: 1.05, paint: gloss, thickness: 0.022, front: 0.074 });
            mesh.block([0.0, 1.775, 0.112], [0.024, 0.028, 0.008], paint(Slot::Stripe, Material::Gloss), HEAD_BONES);
        }
        Hat::TopHat => {
            let rows = [
                [1.752, 0.0, 0.0, 0.148, 0.16],
                [1.758, 0.0, 0.0, 0.148, 0.16],
                [1.762, 0.0, 0.0, 0.083, 0.1],
                [1.86, 0.0, 0.0, 0.084, 0.1],
                [1.965, 0.0, 0.0, 0.095, 0.11],
                [1.968, 0.0, 0.0, 0.05, 0.05],
            ];
            add_rings(mesh, &rows, cloth(Material::Plain), sides, Ends::CapEnd);
        }
        Hat::Helmet => {
            let edge = edge_of(&[[0.0, 1.765], [90.0, 1.72], [180.0, 1.71]]);
            let shell = HairShell { top: 1.86, ..HairShell::new(sides, rows, &edge, &|_, _, _| 0.022) };
            add_hair_shell(mesh, face, cloth(Material::Gloss), &shell);
        }
    }
}

fn add_beanie(mesh: &mut PersonMesh, has_pom_pom: bool, is_low_detail: bool, face: &Face) {
    let knit = paint(Slot::Hat, Material::Knit);
    let sides = if is_low_detail { 9 } else { 20 };
    let edge = edge_of(&[[0.0, 1.742], [60.0, 1.735], [85.0, 1.7], [120.0, 1.69], [180.0, 1.675]]);
    let thickness = |_, t, _| 0.012 + if t < 0.5 { 0.006 } else { 0.0 };
    let shell = HairShell { top: 1.838, ..HairShell::new(sides, if is_low_detail { 3 } else { 6 }, &edge, &thickness) };
    add_hair_shell(mesh, face, knit, &shell);
    if !is_low_detail {
        let edge = edge_of(&[[0.0, 1.738], [60.0, 1.731], [85.0, 1.695], [120.0, 1.685], [180.0, 1.67]]);
        let cuff = HairShell { top: 1.775, ..HairShell::new(sides, 2, &edge, &|_, t, _| if t < 0.1 { 0.012 } else { 0.019 }) };
        add_hair_shell(mesh, face, knit, &cuff);
    }
    if has_pom_pom {
        let (sides, stacks) = if is_low_detail { (5, 2) } else { (9, 5) };
        mesh.blob([0.0, 1.878, -0.01], [0.032, 0.03, 0.032], paint(Slot::Light, Material::Fur), HEAD_BONES, sides, stacks);
    }
}

fn add_headscarf(mesh: &mut PersonMesh, is_low_detail: bool, face: &Face) {
    let silk = paint(Slot::Hat, Material::Silk);
    let edge =
        edge_of(&[[0.0, 1.776], [22.0, 1.768], [40.0, 1.722], [54.0, 1.652], [66.0, 1.588], [80.0, 1.53], [120.0, 1.45], [180.0, 1.4]]);
    let thickness = |_, t: f64, angle: f64| 0.013 + if is_low_detail { 0.0 } else { 0.003 * sin(angle * 9.0 + t * 7.0) * t };
    let shade = |_, t: f64, angle: f64| 0.82 + 0.18 * sin(angle * 9.0 + t * 7.0);
    let fall = |[x, point_y, z]: [f64; 3], y: f64, angle: f64, degrees: f64| {
        let falling = smooth_step(1.62, 1.46, y);
        let (sine, cosine) = (sin(angle), cos(angle));
        [
            lerp(x, sine * (0.078 + 0.055 * smooth_step(90.0, 180.0, degrees)), falling),
            point_y,
            lerp(z, if cosine > 0.0 { cosine * 0.085 + 0.01 } else { cosine * 0.15 }, falling),
        ]
    };
    let shell = HairShell {
        top: 1.832,
        shade: if is_low_detail { None } else { Some(&shade) },
        fall: Some(&fall),
        ..HairShell::new(if is_low_detail { 9 } else { 20 }, if is_low_detail { 5 } else { 10 }, &edge, &thickness)
    };
    add_hair_shell(mesh, face, silk, &shell);
    if is_low_detail {
        return;
    }
    let rows = [
        [1.572, 0.0, 0.012, 0.066, 0.052],
        [1.56, 0.0, 0.012, 0.07, 0.06],
        [1.545, 0.0, 0.014, 0.058, 0.052],
        [1.535, 0.0, 0.03, 0.03, 0.03],
    ];
    add_rings(mesh, &rows, silk.shaded(0.85), 12, Ends::Through);
    mesh.blob([0.0, 1.532, 0.066 + 0.012], [0.017, 0.014, 0.013], silk, HEAD_BONES, 7, 4);
    for side in [-1.0, 1.0] {
        let rows = [
            (1.532, 0.008, 0.005, 0.066 + 0.014, 0.0),
            (1.5, 0.02, 0.005, 0.066 + 0.022, 1.0),
            (1.462, 0.026, 0.004, 0.066 + 0.045, 2.0),
            (1.44, 0.006, 0.003, 0.066 + 0.052, 3.0),
        ];
        let rings = rows.map(|(y, radius_x, radius_z, z, i)| round_ring(y, side * (0.012 + i * 0.012), z, radius_x, radius_z, 6));
        mesh.skin(&rings, silk, NECK_BONES, Ends::CapEnd);
    }
}

/// Надетый капюшон.
fn add_raised_hood(mesh: &mut PersonMesh, person: &BodyOptions, is_low_detail: bool, face: &Face) {
    if !is_low_detail {
        let edge = |degrees, angle: f64| short_hairline(degrees) - 0.004 + 0.005 * sin(angle * 19.0);
        let shell = HairShell::new(18, 4, &edge, &|_, t, _| 0.007 * (1.0 - t * 0.5));
        add_hair_shell(mesh, face, paint(Slot::Hair, Material::Hair), &shell);
    }
    let edge = edge_of(&[[0.0, 1.8], [24.0, 1.79], [40.0, 1.74], [52.0, 1.66], [64.0, 1.58], [76.0, 1.52], [180.0, 1.44]]);
    let thickness = |_, t: f64, angle: f64| {
        0.025 + 0.008 * if t > 0.9 { 1.0 } else { 0.0 } + if is_low_detail { 0.0 } else { 0.004 * sin(angle * 5.0 + t * 8.0) * t }
    };
    let fall = |[x, point_y, z]: [f64; 3], y: f64, angle: f64, _: f64| {
        let falling = smooth_step(1.64, 1.47, y);
        let (sine, cosine) = (sin(angle), cos(angle));
        [lerp(x, sine * 0.105, falling), point_y, lerp(z, if cosine > 0.0 { cosine * 0.08 } else { cosine * 0.115 }, falling)]
    };
    let shell = HairShell {
        top: 1.852,
        fall: Some(&fall),
        ..HairShell::new(if is_low_detail { 9 } else { 20 }, if is_low_detail { 5 } else { 9 }, &edge, &thickness)
    };
    add_hair_shell(mesh, face, paint(if person.has_hat_color { Slot::Hat } else { Slot::Top }, Material::Tee), &shell);
}
