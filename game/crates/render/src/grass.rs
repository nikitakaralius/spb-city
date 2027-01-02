use crate::frame_view::{FrameView, PlayerMode};
use crate::instances::DynamicInstances;
use crate::materials::MaterialOptions;
use crate::scene::Scene;
use gpu::scene::{Uniform, Uniforms};
use gpu::shaders::engine::page::props::shaders::{GRASS_FRAG, GRASS_VERT};
use shared::city::{CITY_MIN_X, CITY_MIN_Y, Road, TILE_COLUMNS, TILE_SIZE, tile_index_at};
use shared::geometry::PropMesh;
use shared::js;
use shared::math::{Vec3, length2};
use std::ops::Range;

/// Пучков вдоль стороны ячейки.
const TUFTS: usize = 10;
const TUFT_STEP: f64 = 0.4;
const CELL_SIZE: f64 = TUFT_STEP * TUFTS as f64;
const CELL_TUFTS: usize = TUFTS * TUFTS;
/// Сюда прячут пучок, которому здесь не расти.
const BURIED: f32 = -50.0;
/// Точек карты газонов вдоль плитки.
const MASK_SIDE: f64 = 1024.0;

/// Где в городе растёт трава.
pub trait GrassLand {
    /// Плитка построена вместе с мелочами.
    fn has_tile(&self, tile: usize) -> bool;

    /// Газоны плитки: бит на точку, 1024 на 1024, строки с севера на юг.
    fn lawns(&self, tile: usize) -> Option<&[u8]>;

    /// Дороги рядом с точкой.
    fn roads_near(&self, x: f64, y: f64) -> Vec<&Road>;
}

/// Пучок из листьев травы и цветок на стебле.
pub fn grass_tuft() -> PropMesh {
    const BLADES: u32 = 11;
    let mut mesh = PropMesh::default();
    let mut seed = 5.0;
    let mut random = || {
        seed = (seed * 16807.0) % 2147483647.0;
        seed / 2147483647.0
    };
    for blade in 0..BLADES {
        let angle = f64::from(blade) * 2.4 + random();
        let spread = 0.03 + random() * 0.24;
        let (root_x, root_z) = (js::cos(angle) * spread, js::sin(angle) * spread);
        let height = 0.55 + random() * 0.45;
        let half_width = 0.013 + random() * 0.012;
        let lean_angle = angle + (random() - 0.5) * 1.6;
        let lean = 0.05 + random() * 0.13;
        let (sin, cos) = (js::sin(lean_angle), js::cos(lean_angle));
        let point = |along: f64, across: f64| {
            let x = root_x + cos * lean * along * along + -sin * half_width * across;
            [x, height * along, root_z + sin * lean * along * along + cos * half_width * across]
        };
        let corners = [point(0.0, -1.0), point(0.0, 1.0), point(0.55, 0.8), point(0.55, -0.8), point(1.0, 0.0)];
        let [a, b, c, d, tip] = corners.map(|corner| mesh.add_vertex(corner, [cos, 0.2, sin], [0.0; 4]));
        mesh.indices.extend([a, b, c, a, c, d, d, c, tip]);
    }
    let center = mesh.add_vertex([0.0, 1.3, 0.0], [0.0, 1.0, 0.0], [1.0; 4]);
    let petals: [u32; 6] = std::array::from_fn(|petal| {
        let angle = petal as f64 * 1.047;
        mesh.add_vertex([js::cos(angle) * 0.024, 1.2, js::sin(angle) * 0.024], [0.0, 1.0, 0.0], [1.0; 4])
    });
    for i in 0..6 {
        mesh.indices.extend([center, petals[i], petals[(i + 1) % 6]]);
    }
    mesh
}

/// Кусок дороги, на котором траве не расти.
#[derive(Clone, Copy, Debug)]
struct RoadPiece {
    start: [f64; 2],
    along: [f64; 2],
    squared_length: f64,
    squared_half_width: f64,
}

impl RoadPiece {
    /// Куда от точки до ближайшего места куска.
    fn offset_from(&self, x: f64, y: f64) -> [f64; 2] {
        let ([ax, ay], [dx, dy]) = (self.start, self.along);
        let share = js::clamp(((x - ax) * dx + (y - ay) * dy) / self.squared_length, 0.0, 1.0);
        [ax + dx * share - x, ay + dy * share - y]
    }

    fn covers(&self, x: f64, y: f64) -> bool {
        let [dx, dy] = self.offset_from(x, y);
        dx * dx + dy * dy < self.squared_half_width
    }
}

/// Ячейка, которую ещё надо засадить.
#[derive(Clone, Copy, Debug)]
struct Pending {
    place: [i32; 2],
    /// номер в окне
    cell: usize,
    distance: f64,
}

/// Что из двух буферов отдать видеокарте.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GrassChanges {
    pub is_whole: bool,
    /// чисел, по четыре на пучок
    pub ranges: Vec<Range<usize>>,
    /// начало координат пучков сменилось
    pub has_moved: bool,
}

/// Окно ячеек травы вокруг игрока, только на газонах. Расчёт без видеокарты.
#[derive(Debug)]
pub struct GrassField {
    /// место пучка и поворот
    pub places: Vec<f32>,
    /// высота, ширина, цветок и своё случайное число
    pub params: Vec<f32>,
    pub origin: [f64; 2],
    grid: usize,
    /// какая ячейка города сейчас в каждой ячейке окна
    known: Vec<Option<[i32; 2]>>,
    slot_of_cell: Vec<Option<usize>>,
    cell_of_slot: Vec<usize>,
    pending: Vec<Pending>,
    window: Option<[i32; 2]>,
    roads: Vec<RoadPiece>,
    roads_at: Option<[f64; 2]>,
    tiles: Option<[Option<usize>; 4]>,
}

/// Случайное число ячейки, одно и то же при каждом вызове.
fn cell_hash(x: i32, y: i32) -> f64 {
    let mixed = x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263));
    let mixed = (mixed ^ ((mixed as u32) >> 13) as i32).wrapping_mul(1274126177);
    f64::from((mixed ^ ((mixed as u32) >> 16) as i32) as u32) / 4294967296.0
}

/// Газон ли в точке карты. lawns: газоны плитки, как в [`GrassLand::lawns`].
pub fn is_lawn<'a>(lawns: impl FnOnce(usize) -> Option<&'a [u8]>, x: f64, y: f64) -> bool {
    let Some(tile) = tile_index_at(x, y) else { return false };
    let Some(mask) = lawns(tile) else { return false };
    let left = CITY_MIN_X + (tile % TILE_COLUMNS) as f64 * TILE_SIZE;
    let bottom = CITY_MIN_Y + (tile / TILE_COLUMNS) as f64 * TILE_SIZE;
    let column = ((x - left) * MASK_SIDE / TILE_SIZE).floor();
    let row = ((TILE_SIZE - (y - bottom)) * MASK_SIDE / TILE_SIZE).floor();
    if !(0.0..MASK_SIDE).contains(&column) || !(0.0..MASK_SIDE).contains(&row) {
        return false;
    }
    let bit = (row * MASK_SIDE + column) as usize;
    mask[bit >> 3] >> (bit & 7) & 1 == 1
}

impl GrassField {
    pub fn new(capacity: usize) -> Self {
        Self {
            places: vec![0.0; capacity * 4],
            params: vec![0.0; capacity * 4],
            origin: [1e9; 2],
            grid: 0,
            known: vec![],
            slot_of_cell: vec![],
            cell_of_slot: vec![],
            pending: vec![],
            window: None,
            roads: vec![],
            roads_at: None,
            tiles: None,
        }
    }

    /// Сколько пучков рисовать.
    pub fn count(&self) -> usize {
        self.cell_of_slot.len() * CELL_TUFTS
    }

    /// Радиус травы вокруг игрока, м.
    pub fn radius(&self) -> f64 {
        (self.grid as f64 * 0.5 - 0.6) * CELL_SIZE
    }

    fn resize(&mut self, grid: usize) {
        self.grid = grid;
        self.known = vec![None; grid * grid];
        self.slot_of_cell = vec![None; grid * grid];
        self.cell_of_slot.clear();
        self.places.iter_mut().skip(1).step_by(4).for_each(|height| *height = BURIED);
        self.params.as_chunks_mut::<4>().0.iter_mut().for_each(|tuft| (tuft[0], tuft[1]) = (0.0, 0.0));
    }

    /// Начало координат ближе к игроку: далеко от него у чисел не хватает точности.
    fn move_origin(&mut self, x: f64, y: f64) -> bool {
        if (x - self.origin[0]).abs() <= 250.0 && (y - self.origin[1]).abs() <= 250.0 {
            return false;
        }
        let origin = [x, y].map(|value| js::round(value / 50.0) * 50.0);
        let [right, up] = [0, 1].map(|axis| js::clamp(self.origin[axis] - origin[axis], -1e6, 1e6));
        for tuft in self.places.as_chunks_mut::<4>().0 {
            tuft[0] = (f64::from(tuft[0]) + right) as f32;
            tuft[2] = (f64::from(tuft[2]) - up) as f32;
        }
        self.origin = origin;
        true
    }

    /// Собирает список ячеек, которых в окне ещё нет. Ближние в конце, их берут первыми.
    fn find_pending(&mut self, x: f64, y: f64, [left, bottom]: [i32; 2]) {
        let grid = self.grid as i32;
        self.pending.clear();
        for row in 0..grid {
            for column in 0..grid {
                let place = [left + column, bottom + row];
                let cell = (place[1].rem_euclid(grid) * grid + place[0].rem_euclid(grid)) as usize;
                if self.known[cell] != Some(place) {
                    let [dx, dy] = [(f64::from(place[0]) + 0.5) * CELL_SIZE - x, (f64::from(place[1]) + 0.5) * CELL_SIZE - y];
                    self.pending.push(Pending { place, cell, distance: length2(dx, dy) });
                }
            }
        }
        self.pending.sort_by(|a, b| b.distance.total_cmp(&a.distance));
    }

    fn find_roads(&mut self, x: f64, y: f64, land: &dyn GrassLand) {
        if self.roads_at.is_some_and(|[at_x, at_y]| length2(x - at_x, y - at_y) <= 18.0) {
            return;
        }
        self.roads_at = Some([x, y]);
        self.roads.clear();
        let reach = self.grid as f64 * CELL_SIZE * 0.72 + 30.0;
        for road in land.roads_near(x, y) {
            if road.heights.as_ref().is_some_and(|heights| heights.iter().any(|&height| height > 1.0)) {
                continue;
            }
            let half_width = road.width / 2.0 + 0.45;
            for pair in road.points.as_chunks::<2>().0.windows(2) {
                let [start, end] = [pair[0].map(f64::from), pair[1].map(f64::from)];
                let along = [end[0] - start[0], end[1] - start[1]];
                let squared_length = along[0] * along[0] + along[1] * along[1] + 0.000001;
                let piece = RoadPiece { start, along, squared_length, squared_half_width: half_width * half_width };
                let [dx, dy] = piece.offset_from(x, y);
                if length2(dx, dy) < reach + half_width {
                    self.roads.push(piece);
                }
            }
        }
    }

    /// Сажает ячейку на место slot. Ответ: выросло ли хоть что-нибудь.
    fn fill_cell(&mut self, [cell_x, cell_y]: [i32; 2], slot: usize, land: &dyn GrassLand) -> bool {
        let (center_x, center_y) = ((f64::from(cell_x) + 0.5) * CELL_SIZE, (f64::from(cell_y) + 0.5) * CELL_SIZE);
        let is_near = |road: &&RoadPiece| {
            let [dx, dy] = road.offset_from(center_x, center_y);
            length2(dx, dy) < road.squared_half_width.sqrt() + 3.2
        };
        let roads: Vec<RoadPiece> = self.roads.iter().filter(is_near).copied().collect();
        let farness = js::clamp((length2(center_x, center_y) - 3200.0) / 2200.0, 0.0, 1.0);
        let [origin_x, origin_y] = self.origin;
        let mut has_grass = false;
        for tuft in 0..CELL_TUFTS {
            let (column, row) = ((tuft % TUFTS) as i32, (tuft / TUFTS) as i32);
            let (grid_x, grid_y) = (cell_x * TUFTS as i32 + column, cell_y * TUFTS as i32 + row);
            let jitter = cell_hash(grid_x, grid_y);
            let x = (f64::from(grid_x) + 0.15 + 0.7 * jitter) * TUFT_STEP;
            let y = (f64::from(grid_y) + 0.15 + 0.7 * cell_hash(grid_x + 9, grid_y - 5)) * TUFT_STEP;
            let grows = [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)]
                .iter()
                .all(|(right, up)| is_lawn(|tile| land.lawns(tile), x + right, y + up))
                && !roads.iter().any(|road| road.covers(x, y));
            let at = (slot * CELL_TUFTS + tuft) * 4;
            let (place, params) = (&mut self.places[at..at + 4], &mut self.params[at..at + 4]);
            if !grows {
                (params[0], params[1]) = (0.0, 0.0);
                (place[0], place[1], place[2]) = ((center_x - origin_x) as f32, BURIED, (origin_y - center_y) as f32);
                continue;
            }
            has_grass = true;
            let patch = cell_hash(grid_x.div_euclid(9), grid_y.div_euclid(9));
            let size = cell_hash(grid_x * 3, grid_y * 7);
            place.copy_from_slice(&[x - origin_x, 0.14, -(y - origin_y), jitter * 6.283].map(|value| value as f32));
            let width = (0.085 + 0.06 * size) * (1.0 + farness * (0.7 + 1.1 * patch * patch));
            let flower = if patch > 0.45 { 1.0 } else { 0.0 };
            params.copy_from_slice(&[0.9 + 0.5 * size, width, flower, cell_hash(grid_x + 77, grid_y + 31)].map(|value| value as f32));
        }
        has_grass
    }

    /// Убирает пустую ячейку: на её место переезжает последняя. None: переезжать нечему.
    fn free_slot(&mut self, cell: usize, slot: usize) -> Option<usize> {
        let last_cell = self.cell_of_slot.pop()?;
        let last = self.cell_of_slot.len();
        self.slot_of_cell[cell] = None;
        if slot == last {
            return None;
        }
        let size = CELL_TUFTS * 4;
        for numbers in [&mut self.places, &mut self.params] {
            numbers.copy_within(last * size..(last + 1) * size, slot * size);
        }
        self.cell_of_slot[slot] = last_cell;
        self.slot_of_cell[last_cell] = Some(slot);
        Some(slot)
    }

    /// Сажает до четырёх ячеек за кадр. grid: сколько ячеек в стороне окна.
    pub fn step(&mut self, x: f64, y: f64, grid: usize, land: &dyn GrassLand) -> GrassChanges {
        let mut changes = GrassChanges::default();
        if grid != self.grid {
            self.resize(grid);
            changes.is_whole = true;
        }
        let corners = [(-25.0, -25.0), (25.0, -25.0), (-25.0, 25.0), (25.0, 25.0)];
        let tiles = corners.map(|(right, up)| tile_index_at(x + right, y + up).filter(|&tile| land.has_tile(tile)));
        if self.tiles != Some(tiles) {
            self.tiles = Some(tiles);
            self.known.fill(None);
            self.roads_at = None;
        }
        if self.move_origin(x, y) {
            (changes.has_moved, changes.is_whole) = (true, true);
        }
        let start = [x, y].map(|value| js::round(value / CELL_SIZE) as i32 - (grid >> 1) as i32);
        if self.window != Some(start) || self.roads_at.is_none() || changes.is_whole {
            self.window = Some(start);
            self.find_pending(x, y, start);
        } else if self.pending.is_empty() {
            return changes;
        }
        self.find_roads(x, y, land);
        for _ in 0..4 {
            let Some(Pending { place, cell, .. }) = self.pending.pop() else { break };
            self.known[cell] = Some(place);
            let slot = self.slot_of_cell[cell];
            let has_grass = self.fill_cell(place, slot.unwrap_or(self.cell_of_slot.len()), land);
            let changed = match slot {
                None if has_grass => {
                    self.slot_of_cell[cell] = Some(self.cell_of_slot.len());
                    self.cell_of_slot.push(cell);
                    self.slot_of_cell[cell]
                }
                Some(slot) if !has_grass => self.free_slot(cell, slot),
                slot => slot,
            };
            let size = CELL_TUFTS * 4;
            changes.ranges.extend(changed.map(|slot| slot * size..(slot + 1) * size));
        }
        changes
    }

    /// Трава есть или вот-вот вырастет.
    pub fn is_alive(&self) -> bool {
        !self.cell_of_slot.is_empty() || !self.pending.is_empty()
    }
}

/// Трава вокруг игрока в сцене.
#[derive(Debug)]
pub struct Grass {
    field: GrassField,
    instances: DynamicInstances,
    radius: Uniform,
}

impl Grass {
    pub fn new(scene: &mut Scene) -> Self {
        let capacity = if scene.graphics.device.is_mobile { 3600 } else { 14400 };
        let radius = Uniform::new(20.0);
        let uniforms = Uniforms::new().with_shared("uR", &radius);
        let options = MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
        let instances = DynamicInstances::new(scene, &grass_tuft(), capacity, 0.0, (GRASS_VERT, GRASS_FRAG), uniforms, &options);
        scene.meshes[instances.mesh].is_on = false;
        Self { field: GrassField::new(capacity), instances, radius }
    }

    /// Ячеек в стороне окна на этом качестве.
    fn grid(scene: &Scene) -> usize {
        let graphics = &scene.graphics;
        let by_level: [usize; 3] = match (graphics.device.is_mobile, graphics.is_light_desktop()) {
            (true, _) => [5, 6, 6],
            (_, true) => [4, 4, 4],
            _ => [5, 9, 12],
        };
        by_level[graphics.level().min(2)]
    }

    /// Траву видно летом и с земли.
    fn is_wanted(scene: &Scene, view: &FrameView) -> bool {
        !matches!(view.mode, PlayerMode::Metro | PlayerMode::Intro)
            && view.eye_height < 16.0
            && view.sky.winter < 0.5
            && view.water_level < 0.05
            && scene.graphics.economy == 0
            && !scene.graphics.is_lean
    }

    pub fn step(&mut self, scene: &mut Scene, view: &FrameView, land: &dyn GrassLand) {
        let is_wanted = Self::is_wanted(scene, view);
        if is_wanted {
            let changes = self.field.step(view.x, view.y, Self::grid(scene), land);
            self.show(scene, &changes);
        }
        scene.meshes[self.instances.mesh].is_on = is_wanted && self.field.is_alive();
    }

    fn show(&self, scene: &mut Scene, changes: &GrassChanges) {
        let DynamicInstances { places, params, origin, .. } = &self.instances;
        if changes.is_whole {
            places.replace(self.field.places.clone());
            params.replace(self.field.params.clone());
            self.radius.set(self.field.radius());
        } else {
            for range in &changes.ranges {
                places.write(range.start, &self.field.places[range.clone()]);
                params.write(range.start, &self.field.params[range.clone()]);
            }
        }
        if changes.has_moved {
            origin.set(Vec3::new(self.field.origin[0], 0.0, -self.field.origin[1]));
        }
        self.instances.set_count(scene, self.field.count());
    }
}
