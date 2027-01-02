//! Режет сетки города на куски и говорит, какие из них видит камера.

use super::chunks::{Chunks, Sides, find_seen, slice_things, slice_triangles, slice_tufts, slice_walls};
use crate::scene::{Attribute, Geometry, Uniform, UniformValue, Uniforms, WHOLE};
use crate::shaders::engine::page::{props::shaders::GRASS_VERT, shaders::WALL_VERT, shaders::surface};
use shared::js;
use shared::math::{Mat4, Vec3};
use std::collections::HashMap;
use std::rc::Rc;

/// Что лежит в строках сетки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Walls,
    Mesh,
    Things,
    Grass,
}

/// Сетка, нарезанная на куски.
#[derive(Debug)]
pub struct Sliced {
    chunks: Option<Chunks>,
    version: (u32, usize),
    /// проход, в котором нарезали
    made_in: u32,
    /// сколько проходов подряд данные менялись: такие сетки не режем
    changes: u32,
}

/// Сдвиг и масштаб сетки из материала.
#[derive(Clone)]
pub struct Place {
    matrix: Uniform,
    scale: Uniform,
}

impl Place {
    pub fn find(uniforms: &Uniforms) -> Option<Self> {
        Some(Self { matrix: uniforms.get("uMat")?.clone(), scale: uniforms.get("uS")?.clone() })
    }

    fn read(&self) -> Option<(Mat4, f64)> {
        match (&*self.matrix.read(), &*self.scale.read()) {
            (UniformValue::Mat4(matrix), UniformValue::Number(scale)) => Some((*matrix, *scale)),
            _ => None,
        }
    }
}

const TRIANGLES: usize = 128 * 3;
const WALLS: usize = 32;
const THINGS: usize = 16;
const TUFTS: usize = 32;
const TUFT_REACH: f64 = 1.6;
/// ветер, провода и дрожь младших битов двигают вершины не дальше, м
const SWAY: f64 = 0.5;
const RESTLESS: u32 = 12;

/// По шейдеру видно, что лежит в строках сетки; незнакомые сетки рисуем целиком.
const SOURCES: [(Kind, &str); 4] =
    [(Kind::Walls, WALL_VERT), (Kind::Mesh, surface::GENERIC_VERT), (Kind::Things, surface::INSTANCED_VERT), (Kind::Grass, GRASS_VERT)];

/// Начало шейдера игра дописывает и правит, а конец оставляет как есть.
const TAIL: usize = 200;

fn tail_of(source: &str) -> &str {
    let source = source.trim();
    let start = source.char_indices().rev().nth(TAIL - 1).map_or(0, |(at, _)| at);
    &source[start..]
}

fn radius_of(places: &Attribute) -> f64 {
    let (numbers, stride) = (places.buffer.numbers(), places.buffer.stride());
    let far = |row: usize| js::hypot(&[0, 1, 2].map(|axis| numbers.get(row * stride + places.offset + axis)));
    (0..numbers.len() / stride).map(far).fold(0., js::max)
}

/// Столбец, числа которого ещё в памяти.
fn kept<'a>(geometry: &'a Geometry, name: &str) -> Option<&'a Attribute> {
    geometry.get(name).filter(|attribute| !attribute.buffer.numbers().is_empty())
}

fn make(kind: Kind, geometry: &Geometry) -> Option<Chunks> {
    match kind {
        Kind::Mesh => {
            let places = kept(geometry, "aP")?;
            let index = geometry.index().filter(|index| !index.numbers().is_empty())?.numbers();
            let numbers = places.buffer.numbers();
            slice_triangles(|i| index.get(i) as usize, index.len(), |i| numbers.get(i), places.size, TRIANGLES)
        }
        Kind::Walls => {
            let (ends, heights) = (kept(geometry, "aE")?.buffer.numbers(), kept(geometry, "aY")?.buffer.numbers());
            slice_walls(|i| ends.get(i), |i| heights.get(i), ends.len() / 4, WALLS)
        }
        Kind::Things | Kind::Grass => {
            let (places, sizes) = (kept(geometry, "iA")?.buffer.numbers(), kept(geometry, "iB")?.buffer.numbers());
            let rows = geometry.instances.filter(|&rows| rows != WHOLE)?;
            if kind == Kind::Grass {
                return slice_tufts(|i| places.get(i), rows, TUFT_REACH, TUFTS);
            }
            slice_things(|i| places.get(i), |i| sizes.get(i), rows, radius_of(kept(geometry, "position")?), THINGS)
        }
    }
}

fn version_of(geometry: &Geometry) -> (u32, usize) {
    let index = geometry.index().map_or(0, |index| index.data().version);
    let version = geometry.attributes().fold(index, |sum, (_, attribute)| sum.wrapping_add(attribute.buffer.data().version));
    (version, geometry.instances.filter(|&rows| rows != WHOLE).unwrap_or(0))
}

/// соседние сетки обычно с одной плитки: плоскости обзора у них те же
#[derive(PartialEq)]
struct Last {
    pass: u32,
    place: Option<(Mat4, f64)>,
    origin: Vec3,
}

#[derive(Default)]
pub struct Slicing {
    kinds: HashMap<Rc<str>, Option<Kind>>,
    last: Option<Last>,
    sides: Sides,
}

impl Slicing {
    pub fn kind_of(&mut self, vertex: &Rc<str>) -> Option<Kind> {
        if let Some(&known) = self.kinds.get(vertex) {
            return known;
        }
        let kind = SOURCES.iter().find(|(_, source)| vertex.contains(tail_of(source))).map(|(kind, _)| *kind);
        self.kinds.insert(Rc::clone(vertex), kind);
        kind
    }

    /// Режет, если сетка поменялась с прошлого раза.
    pub fn slice(kind: Kind, geometry: &Geometry, sliced: &mut Option<Sliced>, pass: u32) {
        let version = version_of(geometry);
        if sliced.as_ref().is_some_and(|sliced| sliced.version == version) {
            return;
        }
        let changes = sliced.as_ref().filter(|sliced| pass - sliced.made_in < RESTLESS).map_or(0, |sliced| sliced.changes + 1);
        let chunks = if changes > RESTLESS { None } else { make(kind, geometry) };
        *sliced = Some(Sliced { chunks, version, made_in: pass, changes });
    }

    /// Участки строк сетки, которые надо рисовать; None: рисовать целиком.
    pub fn seen(
        &mut self,
        sliced: &Option<Sliced>,
        place: Option<&Place>,
        world: &Mat4,
        to_screen: &Mat4,
        pass: u32,
        [first, end]: [usize; 2],
    ) -> Option<Vec<[usize; 2]>> {
        let chunks = sliced.as_ref()?.chunks.as_ref()?;
        let now = Last { pass, place: place.and_then(Place::read), origin: world.position() };
        if self.last.as_ref() != Some(&now) {
            let (mut place, mut margin) = (Mat4::IDENTITY, SWAY);
            if let Some((matrix, scale)) = now.place {
                place = matrix.scaled(Vec3::splat(scale));
                margin = SWAY / js::max(1e-6, js::hypot(&place.axis(0).to_array()));
            }
            self.sides = Sides::new(to_screen, &place.with_position(place.position() + now.origin), margin);
            self.last = Some(now);
        }
        Some(find_seen(chunks, &self.sides, first, end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_of_city_shaders_are_told_apart() {
        // Arrange
        let mut slicing = Slicing::default();
        let sources = [WALL_VERT, surface::GENERIC_VERT, surface::INSTANCED_VERT, GRASS_VERT, "чужой шейдер"];

        // Act
        let kinds = sources.map(|source| slicing.kind_of(&format!("#define LITE\n{source}\n").into()));

        // Assert
        assert_eq!(kinds, [Some(Kind::Walls), Some(Kind::Mesh), Some(Kind::Things), Some(Kind::Grass), None]);
    }
}
