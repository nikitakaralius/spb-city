use gpu::scene::{Attribute, Geometry};
use shared::math::length2;

/// Сторона карты берегов, м.
pub(super) const SHORE_SPAN: f64 = 1024.0;

const SHORE_WIDTH: f64 = 16.0;

/// Дальше этого от середины карты берег на неё не попадает.
pub(super) const SHORE_REACH: f64 = SHORE_SPAN / 2.0 + SHORE_WIDTH;

/// Прямоугольник в воде: опора моста или спуск с набережной.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterBox {
    pub center: [f64; 2],
    /// направление вдоль, длина 1
    pub axis: [f64; 2],
    /// половина длины и половина ширины
    pub half: [f64; 2],
}

/// Чей это берег: шейдер рисует их по-разному.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shore {
    Bank = 0,
    /// стена дома в наводнение
    House = 1,
}

/// Полосы вдоль берегов, из которых рисуется карта.
#[derive(Debug)]
pub(super) struct ShoreQuads {
    center: [f64; 2],
    places: Vec<f32>,
    segments: Vec<f32>,
    kinds: Vec<f32>,
    indices: Vec<u32>,
}

impl ShoreQuads {
    pub fn new(center: [f64; 2]) -> Self {
        Self { center, places: vec![], segments: vec![], kinds: vec![], indices: vec![] }
    }

    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn is_near(&self, [x, y]: [f64; 2]) -> bool {
        (x - self.center[0]).abs() <= SHORE_REACH && (y - self.center[1]).abs() <= SHORE_REACH
    }

    /// kind: вид и число при нём.
    pub fn add_quad(&mut self, kind: [f64; 2], corners: [[f64; 2]; 4], segment: [f64; 4]) {
        let first = self.places.len() as u32 / 3;
        for [x, y] in corners {
            self.places.extend([x as f32, y as f32, 0.0]);
            self.segments.extend(segment.map(|value| value as f32));
            self.kinds.extend([kind[0] as f32, kind[1] as f32, 0.0, 0.0]);
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    pub fn add_segment(&mut self, [ax, ay]: [f64; 2], [bx, by]: [f64; 2], shore: Shore) {
        let [x, y] = self.center;
        let is_far =
            ax.min(bx) > x + SHORE_REACH || ax.max(bx) < x - SHORE_REACH || ay.min(by) > y + SHORE_REACH || ay.max(by) < y - SHORE_REACH;
        let length = length2(bx - ax, by - ay);
        if is_far || length < 0.05 {
            return;
        }
        let (dx, dy) = ((bx - ax) * (SHORE_WIDTH / length), (by - ay) * (SHORE_WIDTH / length));
        let corners =
            [[ax - dx - dy, ay - dy + dx], [bx + dx - dy, by + dy + dx], [bx + dx + dy, by + dy - dx], [ax - dx + dy, ay - dy - dx]];
        self.add_quad([f64::from(shore as u8), 0.0], corners, [ax, ay, bx, by]);
    }

    pub fn add_box(&mut self, &WaterBox { center: [x, y], axis: [cos, sin], half: [length, width] }: &WaterBox) {
        let corners = [[length, width], [length, -width], [-length, -width], [-length, width]]
            .map(|[sx, sy]| [x + cos * sx - sin * sy, y + sin * sx + cos * sy]);
        for i in 0..4 {
            self.add_segment(corners[i], corners[(i + 1) % 4], Shore::Bank);
        }
    }

    pub fn into_geometry(self) -> Geometry {
        Geometry::new()
            .with("position", Attribute::vertices(self.places, 3))
            .with("aA", Attribute::vertices(self.segments, 4))
            .with("aB", Attribute::vertices(self.kinds, 4))
            .with_index(self.indices)
    }
}
