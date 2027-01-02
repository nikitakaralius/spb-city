use shared::js::{int32, round, to_i16, to_u8, to_u16};

use super::edge::{Edge, flags};
use super::shape::Shape;
use crate::geometry::houses::EdgeSpan;
use crate::tiles::{TileMeshBuilder, Wall};

/// Стены плитки: по четыре числа на стену в каждом списке. Готовый буфер для видеокарты.
#[derive(Clone, Debug, Default, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct WallSet {
    /// Концы стены: восток и юг от угла плитки, шаг 5 см.
    pub positions: Vec<i16>,
    /// Низ, верх, проём арки, номер дома.
    pub heights: Vec<u16>,
    /// Цвет и стиль.
    pub colors: Vec<u8>,
    /// Признаки, случайное число дома, вид фасада и его часть. У старых домов вместо последних двух углы стыков.
    pub params: Vec<u8>,
}

impl WallSet {
    pub fn count(&self) -> usize {
        self.positions.len() / 4
    }

    pub(super) fn new(walls: &[Wall]) -> Self {
        const SCALE: f64 = 20.0;
        let mut set = Self::default();
        for wall in walls {
            set.positions.extend([wall.from[0], wall.from[1], wall.to[0], wall.to[1]].map(|v| to_i16(round(v * SCALE))));
            set.heights.extend([wall.low, wall.high].map(|v| to_u16(round(v * SCALE))));
            set.heights.extend([to_u16(wall.arch), wall.building]);
            set.colors.extend(wall.color);
            set.colors.push(to_u8(wall.style));
            set.params.extend([wall.flags, wall.roll, wall.details[0], wall.details[1]].map(to_u8));
        }
        set
    }

    /// Только стены с карнизом: старые дома и сталинские.
    pub(super) fn with_cornices(&self) -> Self {
        let mut set = Self::default();
        for i in (0..self.count()).filter(|i| matches!(self.colors[i * 4 + 3], 0 | 1 | 6)) {
            let four = i * 4..i * 4 + 4;
            set.positions.extend_from_slice(&self.positions[four.clone()]);
            set.heights.extend_from_slice(&self.heights[four.clone()]);
            set.colors.extend_from_slice(&self.colors[four.clone()]);
            set.params.extend_from_slice(&self.params[four]);
        }
        set
    }
}

/// Пишет стены дома в сетку плитки.
pub(super) struct WallWriter<'a> {
    pub shape: &'a Shape<'a>,
    pub origin: [f64; 2],
}

impl WallWriter<'_> {
    fn write(&self, mesh: &mut TileMeshBuilder, [from, to]: [[f64; 2]; 2], [low, high]: [f64; 2], wall: Wall) {
        let local = |[x, y]: [f64; 2]| [x - self.origin[0], -(y - self.origin[1])];
        mesh.walls.get_or_insert_default().push(Wall { from: local(from), to: local(to), low, high, ..wall });
    }

    fn blank(&self) -> Wall {
        Wall {
            from: [0.0; 2],
            to: [0.0; 2],
            low: 0.0,
            high: 0.0,
            arch: 0.0,
            building: self.shape.house.number as u16,
            color: self.shape.color.map(|channel| int32(channel) as u8),
            style: f64::from(self.shape.base_style),
            flags: 0.0,
            roll: (self.shape.roll * 255.0).trunc(),
            details: [0.0; 2],
        }
    }

    /// Кусок стены со своими признаками, видом и частью фасада.
    pub fn add_piece(&self, mesh: &mut TileMeshBuilder, ends: [[f64; 2]; 2], span: [f64; 2], flags: u32, details: [f64; 2]) {
        self.write(mesh, ends, span, Wall { flags: f64::from(flags), details, ..self.blank() });
    }

    /// Стенка лоджии.
    pub fn add_loggia_side(&self, mesh: &mut TileMeshBuilder, ends: [[f64; 2]; 2], span: [f64; 2], flags: u32) {
        self.add_piece(mesh, ends, span, flags, [f64::from(self.shape.facade_kind), 2.0]);
    }

    /// Стена на всё ребро.
    pub fn add_main(&self, mesh: &mut TileMeshBuilder, edge: &Edge) {
        let shape = self.shape;
        let details = if matches!(shape.wall_style, 0 | 1 | 6 | 10) {
            edge.joints
        } else {
            let kind = if shape.facade_kind != 0 { shape.facade_kind } else { shape.variant };
            [f64::from(kind), f64::from(u8::from(edge.is_end_wall))]
        };
        let blank = self.blank();
        let wall = Wall {
            arch: f64::from(edge.arch),
            color: if is_sooty_fortress_wall(shape, edge) { [138, 127, 118] } else { blank.color },
            style: f64::from(shape.wall_style),
            flags: f64::from(edge.flags),
            details,
            ..blank
        };
        self.write(mesh, [edge.from, edge.to], shape.wall_span, wall);
    }

    /// Стена, разрезанная соседними домами: закрытые куски помечены признаком.
    pub fn add_split(&self, mesh: &mut TileMeshBuilder, edge: &Edge, spans: &[EdgeSpan]) {
        let at = |t: f64| [0, 1].map(|axis| edge.from[axis] + (edge.to[axis] - edge.from[axis]) * t);
        for (i, span) in spans.iter().enumerate() {
            let flags = if span.is_covered { edge.flags | flags::DOORS } else { edge.flags & 127 };
            let left = if i > 0 || span.is_covered { 0.0 } else { edge.joints[0] };
            let right = if i + 1 < spans.len() || span.is_covered { 0.0 } else { edge.joints[1] };
            self.add_piece(mesh, [at(span.from), at(span.to)], [self.shape.base, self.shape.eave], flags, [left, right]);
        }
    }
}

/// Стены крепости со стороны реки и мостов темнее.
fn is_sooty_fortress_wall(shape: &Shape<'_>, edge: &Edge) -> bool {
    let ([ax, ay], [_, by]) = (edge.from, edge.to);
    shape.base_style == 11
        && edge.is_outer()
        && ((edge.normal[1] < -0.25 && (ay + by) / 2.0 < 1230.0)
            || (shape.eave < 10.0 && ax < 0.0 && ay < 1500.0)
            || (ay.max(by) < 1120.0 && !(-140.0..=100.0).contains(&ax)))
}
