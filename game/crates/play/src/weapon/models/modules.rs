use indexmap::IndexSet;
use shared::js;
use shared::math::{Vec3, clamp};

use super::mesh::{Bar, Mesh, MeshBuilder, Rgb};
use super::packed::{GunModel, Packed};
use crate::weapon::catalog::v;
use crate::weapon::modules::{Mount, SightKind, Stretch, mount, rack, sight};
use crate::weapon::names::{Part, WeaponName};

const GRAPHITE: Rgb = [0.06, 0.063, 0.07];
const STEEL: Rgb = [0.2, 0.21, 0.23];
const PORT: Rgb = [0.008, 0.008, 0.009];
const SHELL: Rgb = [0.65, 0.03, 0.02];
const BRASS: Rgb = [0.75, 0.45, 0.1];

/// Дульный тормоз с прорезями по бокам, надет на ствол.
fn compensator(Mount { bore, girth, .. }: &Mount) -> Mesh {
    let ports = [-0.018, -0.034, -0.05]
        .into_iter()
        .flat_map(|z| [Bar::new(v(0.0, 0.0, z), v(0.0318, 0.013, 0.008), PORT), Bar::new(v(0.0, 0.004, z), v(0.011, 0.0244, 0.008), PORT)]);
    let body = [
        Bar::new(v(0.0, 0.0, 0.003), v(0.027, 0.027, 0.016), STEEL).bevel(0.3),
        Bar::new(v(0.0, 0.0, -0.035), v(0.031, 0.031, 0.062), GRAPHITE).bevel(0.24),
    ];
    let end = Bar::new(v(0.0, 0.0, -0.0662), v(0.013, 0.013, 0.001), PORT).bevel(0.3);
    MeshBuilder::build(*bore, *girth, body.into_iter().chain(ports).chain([end]))
}

/// Сужение для дроби: длинное гладкое кольцо с рифлёным краем.
fn choke(Mount { bore, girth, .. }: &Mount) -> Mesh {
    let ring = |z: f64, size: f64, length: f64, color: Rgb| Bar::new(v(0.0, 0.0, z), v(size, size, length), color).bevel(0.29);
    let bars = [
        ring(-0.035, 0.028, 0.074, GRAPHITE),
        ring(-0.052, 0.031, 0.004, STEEL),
        ring(-0.06, 0.031, 0.004, STEEL),
        ring(-0.068, 0.031, 0.004, STEEL),
        ring(-0.0725, 0.018, 0.001, PORT),
    ];
    MeshBuilder::build(*bore, *girth, bars)
}

/// Сошки сложены вперёд вдоль ствола.
fn bipod(grip: Vec3, girth: f64) -> Mesh {
    let legs = [-1.0, 1.0].into_iter().flat_map(|side| {
        [
            Bar::new(v(side * 0.015, -0.014, -0.055), v(0.01, 0.01, 0.1), GRAPHITE).bevel(0.25),
            Bar::new(v(side * 0.015, -0.014, -0.128), v(0.007, 0.007, 0.06), STEEL).bevel(0.25),
            Bar::new(v(side * 0.015, -0.016, -0.16), v(0.013, 0.016, 0.012), PORT).bevel(0.3),
        ]
    });
    let base = Bar::new(v(0.0, -0.007, 0.0), v(0.034, 0.016, 0.034), GRAPHITE);
    MeshBuilder::build(grip, girth, std::iter::once(base).chain(legs))
}

/// Трубка магазина длиннее ствола, с хомутом к нему.
fn long_tube(tube: f64) -> Mesh {
    let bars = [
        Bar::new(v(0.0, 0.0, -0.02), v(0.029, 0.029, 0.075), GRAPHITE).bevel(0.29),
        Bar::new(v(0.0, 0.0, -0.06), v(0.032, 0.032, 0.01), STEEL).bevel(0.29),
        Bar::new(v(0.0, 0.014, 0.002), v(0.018, 0.02, 0.014), STEEL),
    ];
    MeshBuilder::build(v(0.0, 0.0, tube), 1.0, bars)
}

/// Мушка на конце голого ствола дробовика.
fn bead() -> Mesh {
    MeshBuilder::build(v(0.0, 0.0463, -0.45), 1.0, [Bar::new(Vec3::ZERO, v(0.006, 0.0095, 0.008), STEEL).bevel(0.25)])
}

/// Патроны в держателе на левом боку ружья.
fn carrier() -> Mesh {
    let shells = (-2..=2).map(f64::from).flat_map(|i| {
        [
            Bar::new(v(-0.0095, 0.008, i * 0.0215), v(0.0165, 0.044, 0.0165), SHELL).bevel(0.29),
            Bar::new(v(-0.0095, -0.018, i * 0.0215), v(0.0175, 0.01, 0.0175), BRASS).bevel(0.29),
        ]
    });
    let holder = Bar::new(v(0.0, 0.002, 0.0), v(0.004, 0.034, 0.112), GRAPHITE).bevel(0.1);
    MeshBuilder::build(v(-0.0195, 0.012, 0.1), 1.0, std::iter::once(holder).chain(shells))
}

/// Коробчатый магазин вместо барабана.
fn box_magazine() -> Mesh {
    let rib = |z: f64| Bar::new(v(0.0, -0.02, z), v(0.033, 0.075, 0.006), PORT);
    let bars = [
        Bar::new(Vec3::ZERO, v(0.03, 0.14, 0.078), GRAPHITE).bevel(0.12),
        Bar::new(v(0.0, -0.072, 0.0), v(0.036, 0.012, 0.086), PORT),
        rib(-0.02),
        rib(0.0),
        rib(0.02),
    ];
    MeshBuilder::build(v(0.0, -0.075, 0.021), 1.0, bars)
}

/// Тянет магазин за дно: чем ниже точка, тем дальше она уходит.
fn stretched(magazine: &Mesh, Stretch { from, by }: Stretch) -> Mesh {
    let bottom = magazine.iter().fold(0.0, |low, vertex| js::min(low, vertex[1]));
    let mut mesh = magazine.clone();
    for vertex in &mut mesh {
        let share = clamp((from - vertex[1]) / (from - bottom), 0.0, 1.0);
        for (value, by) in vertex.iter_mut().zip(by.to_array()) {
            *value += by * share;
        }
    }
    mesh
}

fn moved(mut mesh: Mesh, to: Vec3, girth: f64) -> Mesh {
    for vertex in &mut mesh {
        for (value, to) in vertex.iter_mut().zip(to.to_array()) {
            *value = *value * girth + to;
        }
    }
    mesh
}

/// Лазер висит под планкой вверх ногами.
fn upside_down(mut mesh: Mesh) -> Mesh {
    for vertex in &mut mesh {
        for axis in [0, 1, 3, 4] {
            vertex[axis] = -vertex[axis];
        }
    }
    mesh
}

/// Первые два цвета общих модулей у каждого оружия свои.
fn painted(shared: &Packed, part: Part, paint: [Rgb; 2]) -> Option<Mesh> {
    let values = shared.parts.get(&part)?.clone();
    let palette = paint.iter().chain(shared.palette.iter().skip(paint.len())).copied().collect();
    Packed { palette, parts: std::iter::once((part, values)).collect() }.unpack_part(part)
}

fn built(mount: &Mount, shared: Option<&Packed>, magazine: &Mesh, part: Part) -> Option<Mesh> {
    let common = |part: Part| shared.and_then(|shared| painted(shared, part, mount.paint)).unwrap_or_default();
    if let Some(&kind) = SightKind::ALL.iter().find(|kind| kind.part() == part) {
        return Some(moved(common(part), mount.rail + v(0.0, 0.0, sight(kind).back), 1.0));
    }
    Some(match part {
        Part::Suppressor => moved(common(part), mount.bore, mount.girth),
        Part::Vertical => moved(common(part), mount.grip?, 1.0),
        Part::Angled => moved(common(part), mount.angled.or(mount.grip)?, 1.0),
        Part::Pointer => moved(upside_down(common(part)), mount.laser?, 1.0),
        Part::Compensator => compensator(mount),
        Part::Choke => choke(mount),
        Part::Bipod => bipod(mount.grip?, mount.girth),
        Part::LongTube => long_tube(mount.tube?),
        Part::Carrier => carrier(),
        Part::Bead => bead(),
        Part::LongMagazine => mount.long.map_or_else(|| magazine.clone(), |long| stretched(magazine, long)),
        Part::ShortMagazine => mount.short.map_or_else(box_magazine, |short| stretched(magazine, short)),
        _ => return None,
    })
}

/// Сетка сменного модуля. `None`: у этого оружия такой детали нет.
pub fn module_mesh(name: WeaponName, model: &GunModel, shared: Option<&Packed>, magazine: &Mesh, part: Part) -> Option<Mesh> {
    model.modules.unpack_part(part).or_else(|| built(&mount(name), shared, magazine, part))
}

/// Все сменные детали оружия.
pub fn module_parts(name: WeaponName, model: &GunModel) -> IndexSet<Part> {
    let options = rack(name).values().flat_map(|row| &row.options);
    let wanted = options.filter_map(|option| option.part.detail()).filter(|&part| part != Part::Magazine);
    model.modules.parts.keys().copied().chain(wanted).collect()
}

/// Глушитель, прицел и рукоять в ряд: их кладут на ящик с модулем.
pub fn some_modules(shared: Option<&Packed>) -> Mesh {
    let Some(shared) = shared else { return Mesh::new() };
    let paint = mount(WeaponName::Rifle).paint;
    let places = [(Part::Suppressor, v(0.0, 0.0, -0.02)), (Part::Holographic, v(0.0, -0.02, 0.05)), (Part::Vertical, v(0.0, 0.03, 0.14))];
    places.into_iter().filter_map(|(part, to)| Some(moved(painted(shared, part, paint)?, to, 1.0))).flatten().collect()
}
