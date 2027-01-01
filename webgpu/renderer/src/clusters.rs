//! Делит сетки на кучки с коробками: видеокарта решает про каждую кучку, рисовать ли её.

use crate::city::{City, Mesh, Role};
use crate::geometry::{Geometry, PLACE_STRIDE, PROP_STRIDE, Part, SURFACE_STRIDE, WALL_STRIDE};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use std::ops::Range;

const TRIANGLES: u32 = 128;
const PLACES: u32 = 8;
/// Тонкие накладки и провода шейдер слегка раздвигает: коробка берёт с запасом, м.
const MARGIN: f32 = 0.3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Cluster {
    center: [f32; 3],
    /// где лежат слова в общем буфере
    source: u32,
    half: [f32; 3],
    words: u32,
    /// сколько прибавить к счётчику вызова: индексов или предметов
    elements: u32,
    rest: [u32; 3],
}

/// Кучки одной сетки; у каждой свой отрезок индексов или предметов.
#[derive(Clone, Default)]
pub struct Span {
    pub first: u32,
    pub starts: Vec<u32>,
}

impl Span {
    /// Кучки, которые покрывают отрезок; границы отрезка всегда совпадают с границами кучек.
    pub fn within(&self, range: &Range<u32>) -> Range<u32> {
        let at = |place| self.first + self.starts.partition_point(|start| *start < place) as u32;
        at(range.start)..at(range.end)
    }
}

pub struct Clusters {
    pub all: Vec<Cluster>,
    /// индексы, стены и предметы подряд: одни и те же слова копирует один шейдер
    pub words: Vec<u32>,
    pub spans: Vec<Span>,
}

struct Bounds(Vec3, Vec3);

impl Bounds {
    fn empty() -> Self {
        Self(Vec3::INFINITY, Vec3::NEG_INFINITY)
    }

    fn add(&mut self, low: Vec3, high: Vec3) {
        (self.0, self.1) = (self.0.min(low), self.1.max(high));
    }

    fn cluster(&self, source: u32, words: u32, elements: u32) -> Cluster {
        let center = (self.0 + self.1) / 2.;
        let half = (self.1 - self.0) / 2. + MARGIN;
        Cluster { center: center.into(), source, half: half.into(), words, elements, rest: [0; 3] }
    }
}

fn split(range: Range<u32>, cuts: &[u32], step: u32) -> Vec<Range<u32>> {
    let mut edges: Vec<u32> = cuts.iter().copied().filter(|cut| range.contains(cut)).chain([range.start, range.end]).collect();
    edges.sort_unstable();
    edges.dedup();
    edges
        .windows(2)
        .flat_map(|pair| (pair[0]..pair[1]).step_by(step as usize).map(move |start| start..(start + step).min(pair[1])))
        .collect()
}

fn floats<const N: usize>(row: &[u8]) -> [f32; N] {
    std::array::from_fn(|i| f32::from_le_bytes(row[i * 4..i * 4 + 4].try_into().unwrap()))
}

fn short(row: &[u8], at: usize) -> f32 {
    i16::from_le_bytes([row[at * 2], row[at * 2 + 1]]).into()
}

impl Clusters {
    pub fn new(city: &City, geometry: &Geometry) -> Self {
        let walls_at = geometry.indices.len() as u32;
        let places_at = walls_at + (geometry.walls.len() / 4) as u32;
        let mut words = geometry.indices.clone();
        words.extend_from_slice(bytemuck::cast_slice(&geometry.walls));
        words.extend_from_slice(bytemuck::cast_slice(&geometry.places));
        let mut clusters = Self { all: Vec::new(), words, spans: Vec::new() };
        for part in &geometry.parts {
            let mesh = &city.header.meshes[part.mesh];
            let origin = Vec3::from(mesh.origin);
            let first = clusters.all.len() as u32;
            let mut starts = Vec::new();
            let mut add = |range: &Range<u32>, cluster| {
                starts.push(range.start);
                clusters.all.push(cluster);
            };
            match mesh.role {
                Role::Cornice => {}
                Role::Wall => {
                    for range in split(part.instances.clone(), &[], PLACES) {
                        let count = range.end - range.start;
                        let bounds = wall_bounds(geometry, &range, origin);
                        add(&range, bounds.cluster(walls_at + range.start * 6, count * 6, count));
                    }
                }
                Role::Chimneys | Role::Short | Role::Props => {
                    let radius = prop_radius(geometry, part);
                    for range in split(part.instances.clone(), &[], PLACES) {
                        let count = range.end - range.start;
                        let bounds = place_bounds(geometry, &range, origin, radius);
                        add(&range, bounds.cluster(places_at + range.start * 8, count * 8, count));
                    }
                }
                _ => {
                    for range in split(part.indices.clone(), &cuts(mesh, part), TRIANGLES * 3) {
                        let count = range.end - range.start;
                        let bounds = surface_bounds(geometry, part, &range, origin, mesh.scale);
                        add(&range, bounds.cluster(range.start, count, count));
                    }
                }
            }
            clusters.spans.push(Span { first, starts });
        }
        clusters
    }
}

/// Места, где сетку режут правила игры: дальняя крыша, слитая с землёй крыша, клетки двора.
fn cuts(mesh: &Mesh, part: &Part) -> Vec<u32> {
    let blocks = mesh.blocks.iter().flatten().copied();
    let ranges = [Some(mesh.mid), Some(mesh.far), mesh.end, mesh.merged].into_iter().flatten();
    blocks.chain(ranges).map(|cut| part.indices.start + cut).collect()
}

fn wall_bounds(geometry: &Geometry, range: &Range<u32>, origin: Vec3) -> Bounds {
    let mut bounds = Bounds::empty();
    for i in range.clone() {
        let row = &geometry.walls[i as usize * WALL_STRIDE..][..WALL_STRIDE];
        let height = |at: usize| f32::from(u16::from_le_bytes([row[at], row[at + 1]])) * 0.05;
        let (a, b) = (
            Vec3::new(short(row, 0) * 0.05, height(8).min(-0.3), short(row, 1) * 0.05),
            Vec3::new(short(row, 2) * 0.05, height(10), short(row, 3) * 0.05),
        );
        let bottom = if height(8) < 0.5 { -0.3 } else { height(8) };
        bounds.add(origin + Vec3::new(a.x.min(b.x), bottom, a.z.min(b.z)), origin + Vec3::new(a.x.max(b.x), b.y, a.z.max(b.z)));
    }
    bounds
}

/// Самая дальняя от оси точка предмета и его высоты, до растяжения.
fn prop_radius(geometry: &Geometry, part: &Part) -> Vec3 {
    let indices = &geometry.indices[part.indices.start as usize..part.indices.end as usize];
    indices.iter().fold(Vec3::ZERO, |most, index| {
        let row = &geometry.props[(part.base_vertex as usize + *index as usize) * PROP_STRIDE..];
        most.max(Vec3::from(floats::<3>(row)).abs())
    })
}

fn place_bounds(geometry: &Geometry, range: &Range<u32>, origin: Vec3, radius: Vec3) -> Bounds {
    let mut bounds = Bounds::empty();
    for i in range.clone() {
        let [x, y, z, _, sx, sy, sz, _] = floats::<8>(&geometry.places[i as usize * PLACE_STRIDE..]);
        let reach = radius * Vec3::new(sx, sy, sz).abs();
        let side = reach.x.hypot(reach.z);
        let (center, half) = (origin + Vec3::new(x, y, z), Vec3::new(side, reach.y, side));
        bounds.add(center - half, center + half);
    }
    bounds
}

fn surface_bounds(geometry: &Geometry, part: &Part, range: &Range<u32>, origin: Vec3, scale: f32) -> Bounds {
    let mut bounds = Bounds::empty();
    for index in &geometry.indices[range.start as usize..range.end as usize] {
        let row = &geometry.surfaces[(part.base_vertex as usize + *index as usize) * SURFACE_STRIDE..];
        let place = origin + Vec3::new(short(row, 0), short(row, 1), short(row, 2)) * scale;
        bounds.add(place, place);
    }
    bounds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_cut_inside_step_starts_new_cluster() {
        let ranges = split(0..10, &[3], 4);

        assert_eq!(ranges, [0..3, 3..7, 7..10]);
    }

    #[test]
    fn split_cuts_outside_range_are_ignored() {
        let ranges = split(10..14, &[2, 40], 4);

        assert_eq!(ranges.first(), Some(&(10..14)));
    }

    #[test]
    fn within_part_of_span_returns_its_clusters() {
        let span = Span { first: 100, starts: vec![0, 3, 7] };

        let clusters = span.within(&(3..10));

        assert_eq!(clusters, 101..103);
    }

    #[test]
    fn within_empty_range_returns_nothing() {
        let span = Span { first: 100, starts: vec![0, 3, 7] };

        let clusters = span.within(&(7..7));

        assert!(clusters.is_empty());
    }
}
