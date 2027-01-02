use super::points::{add_hidden, add_points};
use crate::materials::MaterialOptions;
use crate::scene::Scene;
use crate::water::WaterViewer;
use gpu::scene::{Attribute, Buffer, Geometry, GeometryKey, Node, NodeKey, Store, Uniforms};
use gpu::shaders::engine::page::water::spray::shaders::{FOUNTAIN_POOL_FRAG, FOUNTAIN_POOL_VERT, FOUNTAIN_VERT, SPRAY_FRAG};
use shared::city::{Basin, Fountain, extra_jets, fountains};
use shared::js;
use shared::math::length2;
use shared::places::summer_garden;
use shared::random::Random;
use std::f64::consts::PI;

const PARTICLES: usize = 7800;
/// Дальше струй не видно, м.
const REACH: f64 = 170.0;

/// Как бьёт струя.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum JetKind {
    /// купол из чаши: капли летят от середины к краю
    Dome,
    /// столб
    Column,
    /// столб без разлёта
    Thin,
}

/// Струя фонтана.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Jet {
    place: [f64; 2],
    /// у купола радиус, у столба высота; отрицательная: струйка питьевого фонтана
    size: f64,
    kind: JetKind,
}

impl Jet {
    fn new(x: f64, y: f64, size: f64, kind: JetKind) -> Self {
        Self { place: [x, y], size, kind }
    }
}

/// Канал с рядами струй, если это он.
fn canal_of(fountain: &Fountain) -> Option<&Basin> {
    fountain.basin.as_ref().filter(|basin| basin.jet_rows > 0)
}

fn canal_jets(fountain: &Fountain, basin: &Basin) -> Vec<Jet> {
    let is_wide = basin.jet_rows > 1;
    let (gap, height) = if is_wide { (3.0, 4.0) } else { (4.0, 2.4) };
    let count = js::round(basin.length / gap) as u32;
    let place = |row: u32, i: u32| {
        let along = ((f64::from(i) + 0.5) / f64::from(count) - 0.5) * (basin.length - 3.0);
        let across = if is_wide { (f64::from(row) - 0.5) * (basin.width - 6.0) } else { 0.0 };
        let x = fountain.x + along * basin.cos_yaw - across * basin.sin_yaw;
        Jet::new(x, fountain.y + along * basin.sin_yaw + across * basin.cos_yaw, height, JetKind::Column)
    };
    (0..basin.jet_rows).flat_map(|row| (0..count).map(move |i| (row, i))).map(|(row, i)| place(row, i)).collect()
}

/// Точка внутри чаши и не ближе полуметра к борту.
fn is_deep_inside(outline: &[[f64; 2]], x: f64, y: f64) -> bool {
    let (mut is_inside, mut distance) = (false, 9.0);
    for (i, &[corner_x, corner_y]) in outline.iter().enumerate() {
        let [other_x, other_y] = outline[if i == 0 { outline.len() - 1 } else { i - 1 }];
        let (side_x, side_y) = (other_x - corner_x, other_y - corner_y);
        if (corner_y > y) != (other_y > y) && x < side_x * (y - corner_y) / side_y + corner_x {
            is_inside = !is_inside;
        }
        let squared_length = js::or(side_x * side_x + side_y * side_y, 1.0);
        let t = js::clamp(((x - corner_x) * side_x + (y - corner_y) * side_y) / squared_length, 0.0, 1.0);
        distance = js::min(distance, length2(corner_x + side_x * t - x, corner_y + side_y * t - y));
    }
    is_inside && distance > 0.55
}

/// Струи одного фонтана.
fn jets_of(fountain: &Fountain) -> Vec<Jet> {
    let &Fountain { x, y, radius, .. } = fountain;
    if let Some(basin) = canal_of(fountain) {
        return canal_jets(fountain, basin);
    }
    let Some(outline) = &fountain.outline else {
        let (size, kind) = if radius > 1.6 { (radius, JetKind::Dome) } else { (-2.0, JetKind::Column) };
        return vec![Jet::new(x, y, size, kind)];
    };
    let step = js::max(1.5, radius * 0.42);
    let size = if radius > 12.0 { 1.0 } else { 2.4 };
    let steps = || std::iter::successors(Some(-radius), move |offset| Some(offset + step)).take_while(move |&offset| offset <= radius);
    let mut jets = Vec::new();
    for dx in steps() {
        let column = steps().filter(|&dy| is_deep_inside(outline, dx, dy));
        jets.extend(column.map(|dy| Jet::new(x + dx, y + dy, size, JetKind::Column)));
    }
    if jets.is_empty() { vec![Jet::new(x, y, 0.0, JetKind::Column)] } else { jets }
}

/// Струи и чаши фонтанов. Частицы достаются восьми ближайшим.
#[derive(Debug)]
pub(super) struct Fountains {
    pub jets_node: NodeKey,
    pub pools_node: NodeKey,
    /// рядом есть хоть одна струя
    pub has_jets: bool,
    geometry: GeometryKey,
    places: Buffer,
    params: Buffer,
    fountains: Vec<Fountain>,
    /// струи без чаш
    lone_jets: Vec<Jet>,
    from: [f64; 2],
}

/// Чаши всех фонтанов одной сеткой.
fn pools_mesh(fountains: &[Fountain]) -> Geometry {
    let (mut places, mut radii, mut indices) = (Vec::<f32>::new(), Vec::<f32>::new(), Vec::<u32>::new());
    for fountain in fountains {
        let Fountain { x, y, radius, outline, .. } = fountain;
        let first = radii.len() as u32;
        let sides = outline.as_ref().map_or(32, Vec::len) as u32;
        let size = match outline {
            _ if canal_of(fountain).is_some() => 400.0,
            Some(_) => radius * 1.2,
            None => *radius,
        };
        for i in 0..=sides {
            let corner = match outline {
                _ if i == 0 => [0.0; 2],
                Some(outline) => outline[i as usize - 1],
                None => {
                    let angle = f64::from(i) * PI / 16.0;
                    [js::cos(angle) * (radius - 0.03), js::sin(angle) * (radius - 0.03)]
                }
            };
            places.extend([*x, *y, corner[0], corner[1]].map(|value| value as f32));
            radii.push(size as f32);
            if i > 0 {
                indices.extend([first, first + i, first + if i < sides { i + 1 } else { 1 }]);
            }
        }
    }
    Geometry::new().with("position", Attribute::vertices(places, 4)).with("aR", Attribute::vertices(radii, 1)).with_index(indices)
}

impl Fountains {
    /// Все фонтаны города и Летнего сада.
    pub fn new(scene: &mut Scene) -> Self {
        let garden = summer_garden::FOUNTAINS.map(|[x, y, radius]| Fountain { x, y, radius, outline: None, basin: None });
        let fountains: Vec<Fountain> = garden.into_iter().chain(fountains().iter().cloned()).collect();
        let lone_jets = extra_jets().map(|jet| Jet::new(jet.x, jet.y, jet.height, JetKind::Thin)).to_vec();
        let places = Buffer::vertices(vec![0f32; PARTICLES * 4], 4);
        let params = Buffer::vertices(vec![0f32; PARTICLES * 4], 4);
        let geometry = Geometry::new().with("position", Attribute::new(places.clone())).with("aV", Attribute::new(params.clone()));
        let jets_node = add_points(scene, geometry, (FOUNTAIN_VERT, SPRAY_FRAG));
        let geometry = scene.store[jets_node].geometry().expect("точки с сеткой");
        let shaders = (FOUNTAIN_POOL_VERT, FOUNTAIN_POOL_FRAG);
        let material = scene.create_material(shaders, &Uniforms::new(), &MaterialOptions::default());
        let mesh = scene.store.add_geometry(pools_mesh(&fountains));
        let pools_node = add_hidden(scene, Node::mesh(mesh, material), 0.0);
        Self { jets_node, pools_node, has_jets: false, geometry, places, params, fountains, lone_jets, from: [1e9, 0.0] }
    }

    fn nearby_jets(&self, [x, y]: [f64; 2]) -> Vec<Jet> {
        let mut nearby: Vec<(f64, &Fountain)> = self
            .fountains
            .iter()
            .filter_map(|fountain| {
                let (distance, is_canal) = (length2(fountain.x - x, fountain.y - y), canal_of(fountain).is_some());
                let is_near = distance < REACH + if is_canal { 20.0 } else { 0.0 };
                is_near.then_some((if is_canal { distance - fountain.radius - 20.0 } else { distance }, fountain))
            })
            .collect();
        nearby.sort_by(|a, b| a.0.total_cmp(&b.0));
        let lone = self.lone_jets.iter().filter(|jet| length2(jet.place[0] - x, jet.place[1] - y) < REACH);
        nearby.iter().take(8).flat_map(|(_, fountain)| jets_of(fountain)).chain(lone.copied()).collect()
    }

    /// Раздаёт частицы ближним струям, если игрок отошёл.
    pub fn refresh(&mut self, store: &mut Store, viewer: &WaterViewer, random: &mut dyn Random) {
        if length2(viewer.x - self.from[0], viewer.y - self.from[1]) < 12.0 {
            return;
        }
        self.from = [viewer.x, viewer.y];
        let jets = self.nearby_jets(self.from);
        let share_of = |jet: &Jet| if jet.kind == JetKind::Dome { 6 } else { 1 };
        let total: usize = jets.iter().map(share_of).sum();
        let per_share = (PARTICLES / total.max(1)).min(200);
        let (mut places, mut params) = (Vec::new(), Vec::new());
        for jet in &jets {
            let is_column = jet.kind == JetKind::Column;
            for i in 0..per_share * share_of(jet) {
                let rises = jet.kind != JetKind::Dome || i % 4 == 3;
                let angle = if rises { random.unit() * 6.283 } else { (i % 10) as f64 * 0.6283 };
                let (start, spread) = (random.unit(), random.unit());
                let place = [jet.place[0], jet.place[1], jet.size, f64::from(u8::from(is_column))];
                places.extend(place.map(|value| value as f32));
                params.extend([angle, start, f64::from(u8::from(rises)), spread].map(|value| value as f32));
            }
        }
        store[self.geometry].set_draw_range(0, places.len() / 4);
        self.places.write(0, &places);
        self.params.write(0, &params);
        self.has_jets = !places.is_empty();
    }
}
