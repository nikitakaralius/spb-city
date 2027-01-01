//! Складывает сетки города в несколько общих буферов: так их рисуют, почти ничего не переключая.

use crate::city::{City, Mesh, Role};
use std::collections::HashMap;
use std::ops::Range;

pub const WALL_STRIDE: usize = 24;
pub const SURFACE_STRIDE: usize = 20;
pub const PROP_STRIDE: usize = 40;
pub const PLACE_STRIDE: usize = 32;

/// Где сетка лежит в общих буферах.
pub struct Part {
    pub number: usize,
    pub mesh: usize,
    pub group: u32,
    pub indices: Range<u32>,
    pub base_vertex: i32,
    pub instances: Range<u32>,
}

/// Начало координат, масштаб, картинка: у чего они общие, рисуется подряд.
#[derive(Clone, Copy, PartialEq)]
pub struct Group {
    pub origin: [f32; 4],
    pub atlas: [f32; 2],
    pub texture: usize,
}

#[derive(Default)]
pub struct Geometry {
    pub indices: Vec<u32>,
    pub walls: Vec<u8>,
    pub surfaces: Vec<u8>,
    pub props: Vec<u8>,
    pub places: Vec<u8>,
    pub groups: Vec<Group>,
    pub parts: Vec<Part>,
}

/// Собирает столбцы в строки: вершина читается из памяти одним куском.
fn interleave(city: &City, mesh: &Mesh, columns: &[(&str, usize)], rows: &mut Vec<u8>) -> u32 {
    let columns: Vec<_> = columns.iter().map(|(name, width)| (city.bytes(mesh.attributes[*name]), *width)).collect();
    let count = columns[0].0.len() / columns[0].1;
    for row in 0..count {
        for (bytes, width) in &columns {
            rows.extend_from_slice(&bytes[row * width..][..*width]);
        }
    }
    count as u32
}

impl Geometry {
    pub fn new(city: &City) -> Self {
        let mut geometry = Self::default();
        let mut shared_indices = HashMap::new();
        let mut shared_props = HashMap::new();
        for (number, mesh) in city.header.meshes.iter().enumerate() {
            let indices = shared_indices.entry(mesh.index.piece).or_insert_with(|| {
                let start = geometry.indices.len() as u32;
                geometry.indices.extend(city.indices(&mesh.index));
                start..geometry.indices.len() as u32
            });
            let indices = indices.clone();
            let group = geometry.group(Group {
                origin: [mesh.origin[0], mesh.origin[1], mesh.origin[2], mesh.scale],
                atlas: mesh.atlas,
                texture: mesh.texture,
            });
            let (base_vertex, instances) = match mesh.role {
                Role::Wall | Role::Cornice => {
                    let first = (geometry.walls.len() / WALL_STRIDE) as u32;
                    let columns = [("aE", 8), ("aY", 8), ("aC", 4), ("aF", 4)];
                    (0, first..first + interleave(city, mesh, &columns, &mut geometry.walls))
                }
                Role::Chimneys | Role::Short | Role::Props => {
                    let base = shared_props.entry(mesh.attributes["position"]).or_insert_with(|| {
                        let base = geometry.props.len() / PROP_STRIDE;
                        interleave(city, mesh, &[("position", 12), ("normal", 12), ("color", 16)], &mut geometry.props);
                        base as i32
                    });
                    let first = (geometry.places.len() / PLACE_STRIDE) as u32;
                    (*base, first..first + interleave(city, mesh, &[("iA", 16), ("iB", 16)], &mut geometry.places))
                }
                _ => {
                    let base = geometry.surfaces.len() / SURFACE_STRIDE;
                    interleave(city, mesh, &[("aP", 8), ("aN", 4), ("aK", 4), ("aT", 4)], &mut geometry.surfaces);
                    (base as i32, 0..1)
                }
            };
            geometry.parts.push(Part { number, mesh: number, group, indices, base_vertex, instances });
        }
        geometry
    }

    fn group(&mut self, wanted: Group) -> u32 {
        let found = self.groups.iter().position(|group| *group == wanted);
        found.unwrap_or_else(|| {
            self.groups.push(wanted);
            self.groups.len() - 1
        }) as u32
    }
}
