//! Где в конце концов стоят столбы: место на тротуаре проверяется по готовой сетке земли, спорные места делят соседние плитки.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::painter::CrossingSpan;
use super::signs::RoadSignFace;
use crate::js::{clamp, cos, max, min, or};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum PostKind {
    TrafficLight,
    /// Знак перехода.
    CrossingSign,
    Sign(RoadSignFace),
}

impl PostKind {
    /// Имя модели.
    pub fn name(self) -> &'static str {
        match self {
            Self::TrafficLight => "trafficLight",
            Self::CrossingSign => "crossingSign",
            Self::Sign(face) => face.name(),
        }
    }

    /// Кто важнее при споре за место, меньше: важнее.
    fn rank(self) -> u8 {
        use RoadSignFace::*;
        match self {
            Self::TrafficLight => 0,
            Self::Sign(Stop | Yield | Speed20 | Speed40 | Speed50 | Speed60 | Speed70) => 1,
            Self::CrossingSign => 2,
            Self::Sign(OneWay) => 4,
            Self::Sign(_) => 3,
        }
    }
}

/// Место под столб: восток, север, высота, поворот, фаза светофора.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PostSite {
    pub kind: PostKind,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub phase: f64,
}

/// Столб со всеми местами, куда его можно сдвинуть, первое лучшее. Пустым не бывает.
#[derive(Clone, Debug, PartialEq)]
pub struct PostGroup {
    options: Vec<PostSite>,
}

impl PostGroup {
    pub fn new(options: Vec<PostSite>) -> Option<Self> {
        (!options.is_empty()).then_some(Self { options })
    }

    pub fn options(&self) -> &[PostSite] {
        &self.options
    }

    fn compare(&self, other: &Self) -> Ordering {
        let (a, b) = (&self.options[0], &other.options[0]);
        a.kind
            .rank()
            .cmp(&b.kind.rank())
            .then(a.x.total_cmp(&b.x))
            .then(a.y.total_cmp(&b.y))
            .then(a.yaw.total_cmp(&b.yaw))
            .then_with(|| a.kind.name().cmp(b.kind.name()))
    }
}

/// На каком расстоянии эти два столба мешают друг другу.
fn spacing(a: &PostSite, b: &PostSite) -> f64 {
    use RoadSignFace::{NoEntry, OneWay};
    match (a.kind, b.kind) {
        (PostKind::Sign(OneWay), PostKind::Sign(NoEntry)) | (PostKind::Sign(NoEntry), PostKind::Sign(OneWay)) => 6.0,
        (a, b) if a != b => 1.25,
        (PostKind::Sign(NoEntry), _) => 19.0,
        (PostKind::Sign(OneWay), _) => 10.0,
        _ if cos(a.yaw - b.yaw) > 0.8 => 8.0,
        _ => 1.25,
    }
}

/// Выбирает столбам места. Соседние плитки видят одни и те же группы и решают спор по месту в городе, а не по порядку загрузки.
/// `owns`: лежит ли точка в этой плитке, `is_allowed`: годится ли место.
pub fn select_posts(mut groups: Vec<PostGroup>, owns: impl Fn(f64, f64) -> bool, is_allowed: impl Fn(&PostSite) -> bool) -> Vec<PostSite> {
    groups.sort_by(PostGroup::compare);
    let mut reserved: Vec<PostSite> = vec![];
    let mut placed = vec![];
    for PostGroup { options } in groups {
        if !owns(options[0].x, options[0].y) {
            // соседняя плитка может занять любое из этих мест
            reserved.extend(options.into_iter().filter(|site| !owns(site.x, site.y)));
            continue;
        }
        let is_free = |site: &PostSite| {
            !reserved.iter().any(|other| {
                let (dx, dy) = (site.x - other.x, site.y - other.y);
                let radius = spacing(site, other);
                dx.abs() <= 19.0 && dy.abs() <= 19.0 && dx * dx + dy * dy < radius * radius
            })
        };
        if let Some(site) = options.into_iter().find(|site| owns(site.x, site.y) && is_free(site) && is_allowed(site)) {
            reserved.push(site);
            placed.push(site);
        }
    }
    placed
}

/// Готовый тротуар плитки по её сетке. Ось дороги тут не поможет: скруглённые углы, снятые островки и вода в ней не видны.
pub struct Sidewalk<'a> {
    /// По четыре числа на вершину: x, высота, z и материал, 1 это тротуар.
    positions: &'a [i16],
    /// Сколько единиц сетки в метре.
    scale: f64,
    triangles: Vec<[usize; 3]>,
    /// Края тротуара, включая край плитки.
    boundary: Vec<[usize; 2]>,
}

impl<'a> Sidewalk<'a> {
    pub fn new(positions: &'a [i16], indices: &[u32], scale: f64) -> Self {
        let mut triangles = vec![];
        // ребро двух треугольников внутреннее и из списка уходит
        let mut edges: BTreeMap<[usize; 2], [usize; 2]> = BTreeMap::new();
        let at = |vertex: usize, axis: usize| i32::from(positions[vertex + axis]);
        for triangle in indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|index| index as usize * 4);
            if [a, b, c].iter().any(|&vertex| at(vertex, 3) != 1) {
                continue;
            }
            if (at(b, 0) - at(a, 0)) * (at(c, 2) - at(a, 2)) == (at(b, 2) - at(a, 2)) * (at(c, 0) - at(a, 0)) {
                continue;
            }
            triangles.push([a, b, c]);
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let key = [from.min(to), from.max(to)];
                if edges.remove(&key).is_none() {
                    edges.insert(key, [from, to]);
                }
            }
        }
        Self { positions, scale, triangles, boundary: edges.into_values().collect() }
    }

    fn corner(&self, vertex: usize) -> [f64; 2] {
        [f64::from(self.positions[vertex]), f64::from(self.positions[vertex + 2])]
    }

    /// Стоит ли точка на тротуаре не ближе 65 сантиметров к краю. Восток и север от угла плитки.
    pub fn contains(&self, east: f64, north: f64) -> bool {
        let (x, z) = (east * self.scale, -north * self.scale);
        let is_inside = self.triangles.iter().any(|triangle| {
            let [a, b, c] = triangle.map(|vertex| self.corner(vertex));
            let cross = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]);
            let (i, j, k) = (cross(a, b), cross(b, c), cross(c, a));
            min(min(i, j), k) >= 0.0 || max(max(i, j), k) <= 0.0
        });
        let margin = 0.65 * self.scale;
        is_inside
            && !self.boundary.iter().any(|edge| {
                let [a, b] = edge.map(|vertex| self.corner(vertex));
                let (u, v, dx, dz) = (b[0] - a[0], b[1] - a[1], x - a[0], z - a[1]);
                let t = clamp((dx * u + dz * v) / or(u * u + v * v, 1.0), 0.0, 1.0);
                let (gap_x, gap_z) = (dx - u * t, dz - v * t);
                gap_x * gap_x + gap_z * gap_z < margin * margin
            })
    }

    /// Свободный поперечник перехода между настоящими бортами, край плитки бортом не считается. Место от угла плитки, `tile_size` в метрах.
    pub fn crossing_width(&self, span: CrossingSpan, tile_size: f64) -> [f64; 2] {
        let CrossingSpan { x, y, dx, dy, half_length, half_width, .. } = span;
        let (mut low, mut high) = (-half_width, half_width);
        let length = half_length + 0.06;
        let far = tile_size * self.scale;
        for edge in &self.boundary {
            let [a, b] = edge.map(|vertex| self.corner(vertex));
            if (a[0] == b[0] && (a[0] == 0.0 || a[0] == far)) || (a[1] == b[1] && (a[1] == 0.0 || a[1] == -far)) {
                continue;
            }
            let local = |p: [f64; 2]| [p[0] / self.scale - x, -p[1] / self.scale - y];
            let ([ax, ay], [bx, by]) = (local(a), local(b));
            let (s, t) = (ax * dx + ay * dy, bx * dx + by * dy);
            if min(s, t) > length || max(s, t) < -length {
                continue;
            }
            let (left, right) = (ay * dx - ax * dy, by * dx - bx * dy);
            let at = |u: f64| left + (right - left) * clamp((u - s) / (t - s), 0.0, 1.0);
            let (m, n) = if s == t { (left, right) } else { (at(-length), at(length)) };
            if min(m, n) > 0.0 {
                high = min(high, min(m, n) - 0.08);
            }
            if max(m, n) < 0.0 {
                low = max(low, max(m, n) + 0.08);
            }
        }
        [low, high]
    }
}
