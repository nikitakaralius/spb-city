use shared::js::{self, cos, exp, pow, sign, sin};
use shared::math::{clamp01, length3};

/// Плавный переход от 0 до 1 между двумя краями, края можно менять местами.
pub fn smooth_step(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

pub fn bump(distance: f64, width: f64) -> f64 {
    exp(-(distance / width) * (distance / width))
}

/// Какой цвет палитры человека берёт вершина.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Slot {
    Skin,
    Top,
    Pants,
    Hair,
    Shoes,
    Hat,
    Accessory,
    Lining,
    Dark,
    Light,
    Vest,
    Stripe,
    Belt,
    Legs,
    Glove,
    Band,
}

pub const SLOT_COUNT: usize = 16;

/// Узор ткани или кожи, номер читает шейдер людей.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Material {
    Skin,
    Face,
    Hair,
    Coat,
    Denim,
    Puff,
    Knit,
    Leather,
    Gloss,
    Rubber,
    Tee,
    Screen,
    Umbrella,
    Lens,
    Plaid,
    Fur,
    Reflective,
    Zip,
    Suit,
    Plain,
    Silk,
    Rib,
    OldFace,
    KidFace,
    Roll,
}

/// Точка кольца: x, y, z и затенение от 0 до 1.
pub type SkinPoint = [f64; 4];
pub type Ring = Vec<SkinPoint>;
/// Две кости и доля второй.
pub type Bones = [f64; 3];

pub const fn at(x: f64, y: f64, z: f64) -> SkinPoint {
    [x, y, z, 1.0]
}

/// Кости одни на всю деталь или свои у каждой точки.
pub trait BoneSource {
    fn bones(&self, point: &SkinPoint) -> Bones;
}

impl BoneSource for Bones {
    fn bones(&self, _: &SkinPoint) -> Bones {
        *self
    }
}

impl<Pick: Fn(&SkinPoint) -> Bones> BoneSource for Pick {
    fn bones(&self, point: &SkinPoint) -> Bones {
        self(point)
    }
}

/// Чем покрашена деталь: цвет палитры, узор и затенение.
#[derive(Clone, Copy, Debug)]
pub struct Paint {
    pub slot: Slot,
    pub material: Material,
    pub shade: f64,
}

pub const fn paint(slot: Slot, material: Material) -> Paint {
    Paint { slot, material, shade: 1.0 }
}

impl Paint {
    pub const fn shaded(self, shade: f64) -> Self {
        Self { shade, ..self }
    }
}

/// Чем закрыты концы трубы из колец.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Through,
    CapStart,
    CapEnd,
    CapBoth,
    /// Кольца не замкнуты: полоса, а не труба.
    Strip,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VertexPaint {
    pub slot: Slot,
    pub material: Material,
    pub shade: f64,
    /// Номер вещи: по нему толпа прячет лишнее. 0: видно всегда.
    pub part: u8,
}

/// Сетка человека по частям.
#[derive(Clone, Debug, Default)]
pub struct PersonMesh {
    pub positions: Vec<[f64; 3]>,
    pub normals: Vec<[f64; 3]>,
    pub paint: Vec<VertexPaint>,
    pub bones: Vec<Bones>,
    pub indices: Vec<u32>,
    /// Номер вещи, которую строят сейчас.
    pub part: u8,
    /// Сколько индексов без зонта: сухая погода рисует только их.
    pub dry: Option<usize>,
}

impl PersonMesh {
    fn push(&mut self, point: &SkinPoint, normal: [f64; 3], paint: Paint, bones: Bones) -> u32 {
        self.positions.push([point[0], point[1], point[2]]);
        self.normals.push(normal);
        self.paint.push(VertexPaint { slot: paint.slot, material: paint.material, shade: paint.shade, part: self.part });
        self.bones.push(bones);
        self.positions.len() as u32 - 1
    }

    pub fn skin(&mut self, rings: &[Ring], paint: Paint, bones: impl BoneSource, ends: Ends) {
        self.skin_shaded(rings, paint, bones, ends, |_| paint.shade);
    }

    /// Обтягивает кольца одинаковой длины; `shade`: затенение точки поверх её собственного.
    pub fn skin_shaded(&mut self, rings: &[Ring], paint: Paint, bones: impl BoneSource, ends: Ends, shade: impl Fn(&SkinPoint) -> f64) {
        let (sides, ring_count) = (rings[0].len(), rings.len());
        let is_open = ends == Ends::Strip;
        let base = self.positions.len() as u32;
        let first_index = self.indices.len();
        let mut add = |point: &SkinPoint| {
            let darkness = (shade(point) * point[3]).clamp(0.05, 1.0);
            self.push(point, [0.0; 3], paint.shaded(darkness), bones.bones(point))
        };
        for point in rings.iter().flatten() {
            add(point);
        }
        let centers: Vec<SkinPoint> = rings
            .iter()
            .map(|ring| {
                let sum = ring.iter().fold([0.0; 3], |sum, point| [sum[0] + point[0], sum[1] + point[1], sum[2] + point[2]]);
                let count = sides as f64;
                if is_open { at(0.0, sum[1] / count, -0.02) } else { at(sum[0] / count, sum[1] / count, sum[2] / count) }
            })
            .collect();
        let start_center = matches!(ends, Ends::CapStart | Ends::CapBoth).then(|| add(&centers[0]));
        let end_center = matches!(ends, Ends::CapEnd | Ends::CapBoth).then(|| add(&centers[ring_count - 1]));

        let sides_u32 = sides as u32;
        for row in 0..ring_count as u32 - 1 {
            let start = base + row * sides_u32;
            for j in 0..if is_open { sides_u32 - 1 } else { sides_u32 } {
                let next = (j + 1) % sides_u32;
                let above = start + sides_u32;
                self.indices.extend([start + j, start + next, above + next, start + j, above + next, above + j]);
            }
        }
        if let Some(center) = start_center {
            for j in 0..sides_u32 {
                self.indices.extend([center, base + (j + 1) % sides_u32, base + j]);
            }
        }
        if let Some(center) = end_center {
            let last = base + (ring_count as u32 - 1) * sides_u32;
            for j in 0..sides_u32 {
                self.indices.extend([center, last + j, last + (j + 1) % sides_u32]);
            }
        }
        self.smooth_normals(base as usize, first_index, sides, &centers);
    }

    fn smooth_normals(&mut self, base: usize, first_index: usize, sides: usize, centers: &[SkinPoint]) {
        let mut orientation = 0.0;
        for face in self.indices[first_index..].as_chunks::<3>().0 {
            let corners = [face[0] as usize, face[1] as usize, face[2] as usize];
            let [a, b, c] = corners.map(|corner| self.positions[corner]);
            let (abx, aby, abz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
            let (acx, acy, acz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
            let (nx, ny, nz) = (aby * acz - abz * acy, abz * acx - abx * acz, abx * acy - aby * acx);
            let center = centers[((corners[0] - base) / sides).min(centers.len() - 1)];
            orientation += nx * (a[0] - center[0]) + ny * (a[1] - center[1]) + nz * (a[2] - center[2]);
            for corner in corners {
                let normal = &mut self.normals[corner];
                normal[0] += nx;
                normal[1] += ny;
                normal[2] += nz;
            }
        }
        let orientation = if orientation < 0.0 { -1.0 } else { 1.0 };
        for normal in &mut self.normals[base..] {
            let [nx, ny, nz] = *normal;
            let scale = orientation / js::or((nx * nx + ny * ny + nz * nz).sqrt(), 1.0);
            *normal = [nx * scale, ny * scale, nz * scale];
        }
    }

    /// Брусок: середина низа и размеры.
    pub fn block(&mut self, [x, y, z]: [f64; 3], [width, height, depth]: [f64; 3], paint: Paint, bones: impl BoneSource) {
        const FACES: [[[f64; 3]; 5]; 6] = [
            [[-1.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [-1.0, 1.0, 1.0], [0.0, 0.0, 1.0]],
            [[1.0, 0.0, -1.0], [-1.0, 0.0, -1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, -1.0], [0.0, 0.0, -1.0]],
            [[1.0, 0.0, 1.0], [1.0, 0.0, -1.0], [1.0, 1.0, -1.0], [1.0, 1.0, 1.0], [1.0, 0.0, 0.0]],
            [[-1.0, 0.0, -1.0], [-1.0, 0.0, 1.0], [-1.0, 1.0, 1.0], [-1.0, 1.0, -1.0], [-1.0, 0.0, 0.0]],
            [[-1.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 1.0, -1.0], [-1.0, 1.0, -1.0], [0.0, 1.0, 0.0]],
            [[-1.0, 0.0, -1.0], [1.0, 0.0, -1.0], [1.0, 0.0, 1.0], [-1.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        ];
        for [corners @ .., normal] in FACES {
            let quad = corners.map(|corner| {
                let point = at(x + corner[0] * width / 2.0, y + corner[1] * height, z + corner[2] * depth / 2.0);
                self.push(&point, normal, paint, bones.bones(&point))
            });
            self.indices.extend([quad[0], quad[1], quad[2], quad[0], quad[2], quad[3]]);
        }
    }

    /// Труба по узлам: x, y, z и радиус.
    pub fn tube(&mut self, path: &[[f64; 4]], paint: Paint, bones: impl BoneSource, sides: usize) {
        let rings: Vec<Ring> = (0..path.len())
            .map(|i| {
                let node = path[i];
                let previous = path[i.saturating_sub(1)];
                let next = path[(i + 1).min(path.len() - 1)];
                let tangent = [next[0] - previous[0], next[1] - previous[1], next[2] - previous[2]];
                let length = js::or(length3(tangent[0], tangent[1], tangent[2]), 1.0);
                let tangent = tangent.map(|part| part / length);
                let helper = if tangent[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
                let side = cross(helper, tangent);
                let length = length3(side[0], side[1], side[2]);
                let side = side.map(|part| part / length);
                let binormal = cross(tangent, side);
                ring(sides, |angle| {
                    let (along, across) = (cos(angle) * node[3], sin(angle) * node[3]);
                    at(
                        node[0] + side[0] * along + binormal[0] * across,
                        node[1] + side[1] * along + binormal[1] * across,
                        node[2] + side[2] * along + binormal[2] * across,
                    )
                })
            })
            .collect();
        self.skin(&rings, paint, bones, Ends::CapBoth);
    }

    /// Шар с тремя радиусами: сколько сторон и сколько поясов.
    pub fn blob(
        &mut self,
        [x, y, z]: [f64; 3],
        [radius_x, radius_y, radius_z]: [f64; 3],
        paint: Paint,
        bones: impl BoneSource,
        sides: usize,
        stacks: usize,
    ) {
        let rings: Vec<Ring> = (0..=stacks)
            .map(|i| {
                let polar = 0.12 + (i as f64 / stacks as f64) * (std::f64::consts::PI - 0.24);
                let wide = sin(polar);
                round_ring(y - cos(polar) * radius_y, x, z, radius_x * wide, radius_z * wide, sides)
            })
            .collect();
        self.skin(&rings, paint, bones, Ends::CapBoth);
    }

    pub fn wheel(&mut self, [x, y, z]: [f64; 3], radius: f64, width: f64, paint: Paint, bones: impl BoneSource, segments: usize) {
        let rings = [(radius * 0.7, -width / 2.0), (radius, -width / 2.0), (radius, width / 2.0), (radius * 0.7, width / 2.0)]
            .map(|(radius, offset)| ring(segments, |angle| at(x + offset, y + cos(angle) * radius, z + sin(angle) * radius)));
        self.skin(&rings, paint, bones, Ends::CapBoth);
    }
}

pub(super) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn ring_angle(index: usize, sides: usize) -> f64 {
    index as f64 / sides as f64 * 2.0 * std::f64::consts::PI
}

/// Кольцо из точек по углам круга.
pub fn ring(sides: usize, point: impl Fn(f64) -> SkinPoint) -> Ring {
    (0..sides).map(|i| point(ring_angle(i, sides))).collect()
}

/// Кольцо с прямоугольностью: 2 это эллипс, больше: ближе к прямоугольнику.
pub fn squared_ring(y: f64, center_x: f64, center_z: f64, radius_x: f64, radius_z: f64, sides: usize, squareness: f64) -> Ring {
    let exponent = 2.0 / squareness;
    ring(sides, |angle| {
        let (sin, cos) = (sin(angle), cos(angle));
        at(center_x + sign(sin) * pow(sin.abs(), exponent) * radius_x, y, center_z + sign(cos) * pow(cos.abs(), exponent) * radius_z)
    })
}

pub fn round_ring(y: f64, center_x: f64, center_z: f64, radius_x: f64, radius_z: f64, sides: usize) -> Ring {
    squared_ring(y, center_x, center_z, radius_x, radius_z, sides, 2.0)
}

/// Эрмитов сплайн по таблице опорных строк: первое число строки это x.
pub struct Spline<const ROW: usize, const OUT: usize> {
    keys: Vec<[f64; ROW]>,
    slopes: Vec<[f64; ROW]>,
}

impl<const ROW: usize, const OUT: usize> Spline<ROW, OUT> {
    pub fn new(keys: &[[f64; ROW]]) -> Self {
        let slopes = (0..keys.len())
            .map(|i| {
                let (previous, next) = (keys[i.saturating_sub(1)], keys[(i + 1).min(keys.len() - 1)]);
                std::array::from_fn(|column| if column == 0 { 0.0 } else { (next[column] - previous[column]) / (next[0] - previous[0]) })
            })
            .collect();
        Self { keys: keys.to_vec(), slopes }
    }

    pub fn at(&self, x: f64) -> [f64; OUT] {
        let last = self.keys.len() - 1;
        let x = shared::math::clamp(x, self.keys[0][0], self.keys[last][0]);
        let mut index = 1;
        while index < last && x > self.keys[index][0] {
            index += 1;
        }
        let (from, to) = (self.keys[index - 1], self.keys[index]);
        let span = to[0] - from[0];
        let t = (x - from[0]) / span;
        let t2 = t * t;
        let t3 = t2 * t;
        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = 3.0 * t2 - 2.0 * t3;
        let h11 = t3 - t2;
        std::array::from_fn(|i| {
            let column = i + 1;
            h00 * from[column] + h10 * span * self.slopes[index - 1][column] + h01 * to[column] + h11 * span * self.slopes[index][column]
        })
    }
}
