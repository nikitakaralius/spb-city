//! Стены, сквозь которые не пройти: дома, проезды во дворы, памятники и ограды.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::OnceLock;

use shared::city::{Buildings, City, Passage, TILE_COUNT, tile_index_at};
use shared::math::{clamp01, length2};

use super::cells::{around, neighbour_tile};
use super::{CityGround, LandmarkWalls};

/// Насколько ниже верха ограды могут быть ноги, чтобы перемахнуть её в прыжке.
const LEG_LIFT: f64 = 0.42;

/// Выше этой ограды прыжок не достаёт.
const JUMPABLE_TOP: f64 = 1.5;

/// Отрезок стены на карте.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallSegment {
    pub from: [f64; 2],
    pub to: [f64; 2],
    /// Выше верха стена не мешает. У домов верха нет.
    pub top: f64,
    /// Ниже низа под ней можно пройти.
    pub bottom: f64,
    pub is_fence: bool,
}

impl WallSegment {
    pub fn new(from: [f64; 2], to: [f64; 2]) -> Self {
        Self { from, to, top: f64::INFINITY, bottom: f64::NEG_INFINITY, is_fence: false }
    }

    /// Из записи воркера: концы, у некоторых ещё верх и низ.
    pub fn from_slice(numbers: &[f64]) -> Self {
        let number = |index: usize| numbers.get(index).copied();
        Self {
            top: number(4).unwrap_or(f64::INFINITY),
            bottom: number(5).unwrap_or(f64::NEG_INFINITY),
            ..Self::new([numbers[0], numbers[1]], [numbers[2], numbers[3]])
        }
    }

    /// Мешает ли стена тому, кто стоит на этой высоте.
    pub fn blocks_level(&self, ground: f64) -> bool {
        self.top >= ground && self.bottom <= ground
    }
}

/// Куда отодвинули круг от стен.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pushed {
    pub x: f64,
    pub y: f64,
    /// Мешает низкая ограда: её можно перепрыгнуть.
    pub is_at_low_fence: bool,
}

struct PassageCut {
    passage: Passage,
    min: [f64; 2],
    max: [f64; 2],
}

/// Стены по плиткам. Плитка собирается, когда впервые понадобилась.
pub struct Walls {
    passages: HashMap<Option<usize>, Vec<PassageCut>>,
    fences: HashMap<usize, Vec<WallSegment>>,
    /// Последнее место у того, что за краем города.
    tiles: Box<[OnceLock<Vec<WallSegment>>]>,
    /// Сколько раз пересобирали все стены.
    revision: u64,
}

impl PassageCut {
    fn new(passage: &Passage) -> Self {
        let margin = passage.width / 2.0 + 1.18;
        let (mut min, mut max) = ([1e9_f64; 2], [-1e9_f64; 2]);
        for point in passage.path.as_chunks::<2>().0 {
            for axis in [0, 1] {
                min[axis] = min[axis].min(point[axis] - margin);
                max[axis] = max[axis].max(point[axis] + margin);
            }
        }
        Self { passage: passage.clone(), min, max }
    }
}

struct Box2 {
    min: [f64; 2],
    max: [f64; 2],
}

impl Box2 {
    fn touches(&self, WallSegment { from, to, .. }: &WallSegment) -> bool {
        [0, 1].into_iter().all(|axis| {
            (from[axis] > self.min[axis] || to[axis] > self.min[axis]) && (from[axis] < self.max[axis] || to[axis] < self.max[axis])
        })
    }
}

/// Какая доля отрезка от `start` с приращением `delta` попала между пределами.
fn clip([start, delta]: [f64; 2], [low, high]: [f64; 2], share: &mut Range<f64>) -> bool {
    if delta.abs() < 0.000001 {
        return !(start < low || start > high);
    }
    let (a, b) = ((low - start) / delta, (high - start) / delta);
    share.start = share.start.max(a.min(b));
    share.end = share.end.min(a.max(b));
    true
}

/// Вырезает в стенах сквозной проход между соседними точками пути.
fn cut_by_piece(segments: Vec<WallSegment>, from: [f64; 2], to: [f64; 2], half_width: f64) -> Vec<WallSegment> {
    let length = length2(to[0] - from[0], to[1] - from[1]);
    if length < 0.1 {
        return segments;
    }
    let [along_x, along_y] = [(to[0] - from[0]) / length, (to[1] - from[1]) / length];
    let margin = half_width + 1.3;
    let bounds =
        Box2 { min: [0, 1].map(|axis| from[axis].min(to[axis]) - margin), max: [0, 1].map(|axis| from[axis].max(to[axis]) + margin) };
    if !segments.iter().any(|segment| bounds.touches(segment)) {
        return segments;
    }
    let mut pieces = Vec::with_capacity(segments.len() + 4);
    for segment in segments {
        if !bounds.touches(&segment) {
            pieces.push(segment);
            continue;
        }
        let local = |[x, y]: [f64; 2]| {
            let (dx, dy) = (x - from[0], y - from[1]);
            [dx * along_x + dy * along_y, -dx * along_y + dy * along_x]
        };
        let (start, end) = (local(segment.from), local(segment.to));
        let mut share = 0.0..1.0;
        let is_along = clip([start[0], end[0] - start[0]], [-1.2, length + 1.2], &mut share);
        let is_across = clip([start[1], end[1] - start[1]], [-half_width, half_width], &mut share);
        if !is_along || !is_across || share.start >= share.end {
            pieces.push(segment);
            continue;
        }
        let point = |t: f64| [0, 1].map(|axis| segment.from[axis] + (segment.to[axis] - segment.from[axis]) * t);
        if share.start > 0.001 {
            pieces.push(WallSegment::new(segment.from, point(share.start)));
        }
        if share.end < 0.999 {
            pieces.push(WallSegment::new(point(share.end), segment.to));
        }
    }
    pieces
}

fn cut_by_passages(mut segments: Vec<WallSegment>, passages: &[&PassageCut], own: Option<&PassageCut>) -> Vec<WallSegment> {
    let (mut min, mut max) = ([1e9_f64; 2], [-1e9_f64; 2]);
    for WallSegment { from, to, .. } in &segments {
        for axis in [0, 1] {
            min[axis] = min[axis].min(from[axis]).min(to[axis]);
            max[axis] = max[axis].max(from[axis]).max(to[axis]);
        }
    }
    for cut in passages {
        let is_far = [0, 1].into_iter().any(|axis| cut.min[axis] > max[axis] || cut.max[axis] < min[axis]);
        if is_far || own.is_some_and(|own| std::ptr::eq(own, *cut)) {
            continue;
        }
        let half_width = cut.passage.width / 2.0 - 0.12;
        for pair in cut.passage.path.as_chunks::<2>().0.windows(2) {
            segments = cut_by_piece(segments, pair[0], pair[1], half_width);
        }
    }
    segments
}

/// Стены дома с вырезанными арками.
fn building_edges(buildings: &Buildings, building: usize) -> Vec<WallSegment> {
    let arches = buildings.arches.get(&building);
    let mut edges = Vec::new();
    let mut edge = 0;
    for points in buildings.rings_of(building).map(|ring| buildings.points_of_ring(ring)) {
        for index in points.clone() {
            let next = if index + 1 < points.end { index + 1 } else { points.start };
            let (from, to) = (buildings.point(index), buildings.point(next));
            match arches.and_then(|arches| arches.iter().find(|arch| arch.edge == edge)) {
                Some(arch) => {
                    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                    let length = length2(dx, dy);
                    let half_width = if arch.is_narrow { 1.0 } else { 1.55 };
                    let point = |offset: f64| [from[0] + dx * (offset / length), from[1] + dy * (offset / length)];
                    edges.push(WallSegment::new(from, point(arch.offset - half_width)));
                    edges.push(WallSegment::new(point(arch.offset + half_width), to));
                }
                None => edges.push(WallSegment::new(from, to)),
            }
            edge += 1;
        }
    }
    edges
}

/// Боковые стенки проезда.
fn passage_sides(passage: &Passage) -> Vec<WallSegment> {
    let mut sides = Vec::new();
    for pair in passage.path.as_chunks::<2>().0.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = shared::js::or(length2(dx, dy), 1.0);
        let half_width = passage.width / 2.0;
        let offset = [(-dy / length) * half_width, (dx / length) * half_width];
        for side in [1.0, -1.0] {
            let shifted = |point: [f64; 2]| [point[0] + offset[0] * side, point[1] + offset[1] * side];
            sides.push(WallSegment::new(shifted(from), shifted(to)));
        }
    }
    sides
}

impl Walls {
    pub(super) fn new(city: &City) -> Self {
        let mut passages: HashMap<Option<usize>, Vec<PassageCut>> = HashMap::new();
        for passage in &city.passages {
            passages.entry(tile_index_at(passage.path[0], passage.path[1])).or_default().push(PassageCut::new(passage));
        }
        Self { passages, fences: HashMap::new(), tiles: (0..=TILE_COUNT).map(|_| OnceLock::new()).collect(), revision: 0 }
    }

    pub(super) fn forget(&mut self) {
        self.tiles.iter_mut().for_each(|tile| *tile = OnceLock::new());
        self.revision += 1;
    }

    /// Меняется, когда стены плитки собирают заново.
    pub fn revision(&self, tile: Option<usize>) -> u64 {
        self.revision * 2 + u64::from(tile.is_some_and(|tile| self.fences.contains_key(&tile)))
    }

    pub(super) fn add_fences(&mut self, tile: usize, fences: &[[f64; 5]]) {
        if fences.is_empty() || self.fences.contains_key(&tile) {
            return;
        }
        let fence = |numbers: &[f64; 5]| WallSegment { is_fence: true, ..WallSegment::from_slice(numbers) };
        self.fences.insert(tile, fences.iter().map(fence).collect());
        self.tiles[tile] = OnceLock::new();
    }

    pub(super) fn in_tile(&self, buildings: &Buildings, landmarks: &LandmarkWalls, tile: Option<usize>) -> &[WallSegment] {
        self.tiles[tile.unwrap_or(TILE_COUNT)].get_or_init(|| self.build(buildings, landmarks, tile))
    }

    fn build(&self, buildings: &Buildings, landmarks: &LandmarkWalls, tile: Option<usize>) -> Vec<WallSegment> {
        let mut segments = Vec::new();
        if let Some(tile) = tile {
            let near = around().filter_map(|(column, row)| neighbour_tile(tile, column, row));
            let near: Vec<&PassageCut> = near.filter_map(|tile| self.passages.get(&Some(tile))).flatten().collect();
            for building in buildings.in_tile(Some(tile)) {
                if buildings.base_height_quarters[building] <= 9 {
                    segments.extend(cut_by_passages(building_edges(buildings, building), &near, None));
                }
            }
            for cut in self.passages.get(&Some(tile)).into_iter().flatten() {
                segments.extend(cut_by_passages(passage_sides(&cut.passage), &near, Some(cut)));
            }
        }
        let is_here = |segment: &&WallSegment| tile_index_at(segment.from[0], segment.from[1]) == tile;
        segments.extend(landmarks.segments.iter().filter(is_here));
        segments.extend(tile.and_then(|tile| self.fences.get(&tile)).into_iter().flatten());
        segments
    }
}

impl CityGround {
    /// Отодвигает круг от стен. `ground`: на какой высоте стоит тело, `feet`: где его ноги в прыжке.
    pub fn push_out_of_walls(&self, x: f64, y: f64, radius: f64, ground: f64, feet: f64) -> Pushed {
        let mut to = Pushed { x, y, is_at_low_fence: false };
        for _ in 0..3 {
            let mut was_pushed = false;
            for (column, row) in around() {
                let tile = tile_index_at(to.x + f64::from(column) * 40.0, to.y + f64::from(row) * 40.0);
                if (column != 0 || row != 0) && tile == tile_index_at(to.x, to.y) {
                    continue;
                }
                for segment in self.wall_segments(tile) {
                    was_pushed |= to.push_from(segment, radius, ground, feet);
                }
            }
            if !was_pushed {
                break;
            }
        }
        to
    }
}

impl Pushed {
    fn push_from(&mut self, segment: &WallSegment, radius: f64, ground: f64, feet: f64) -> bool {
        let WallSegment { from, to, top, is_fence, .. } = *segment;
        if !segment.blocks_level(ground)
            || (is_fence && feet > top - LEG_LIFT)
            || from[0].min(to[0]) > self.x + radius
            || from[0].max(to[0]) < self.x - radius
            || from[1].min(to[1]) > self.y + radius
            || from[1].max(to[1]) < self.y - radius
        {
            return false;
        }
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let t = clamp01(((self.x - from[0]) * dx + (self.y - from[1]) * dy) / (dx * dx + dy * dy + 1e-9));
        let (away_x, away_y) = (self.x - from[0] - dx * t, self.y - from[1] - dy * t);
        let distance = length2(away_x, away_y);
        if distance >= radius || distance <= 0.000001 {
            return false;
        }
        self.x += (away_x / distance) * (radius - distance);
        self.y += (away_y / distance) * (radius - distance);
        self.is_at_low_fence |= is_fence && top < JUMPABLE_TOP;
        true
    }
}
