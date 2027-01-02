//! Какие памятники просить у строителя, какой вид у каждого загружен и какой показан.

use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;

use city::landmarks::cells::{CellKey, CellLevel};
use city::landmarks::construction::LandmarkSource;
use gpu::scene::GeometryKey;
use render::landmarks::{Landmark, LandmarkShape};
use render::meshes::Cut;
use render::quality::Graphics;
use render::scene::Scene;
use shared::geometry::{CompressedMesh, PackedMesh};
use shared::js;
use shared::math::{Mat4, Sphere, Vec3, length2, length3};

use super::distances::ViewDistances;
use super::merger::MergedBatch;
use super::nearness::{Aim, Bounds, Nearness, Viewer, distance_to_rectangle, ground_distance};
use super::shapes::{MergedEntry, MergedLook, add_merged, add_packed, empty_geometry, packed_geometries};
use super::workshop::{BuiltCell, BuiltShape, CellOrder, DistantArea, FarView, Order, Workshop};

/// Дальше этого памятники далёких групп не показывают, по уровням качества.
const LIMITS_BY_CLASS: [Option<[f64; 3]>; 4] =
    [None, Some([2200.0, 3800.0, 6000.0]), Some([260.0, 450.0, 750.0]), Some([900.0, 1600.0, 2600.0])];
/// После стольких неудач строителя больше ни о чём не просят.
const MANY_FAILURES: u32 = 2;
/// Грубый вид.
const COARSEST: usize = 3;

/// Кто строит и распаковывает.
pub trait Builders {
    /// false: занят, просьбу надо повторить.
    fn request(&mut self, order: Order) -> bool;
    /// Бросает заказ. false: бросать нечего.
    fn interrupt(&mut self) -> bool;
    fn unpack(&mut self, entry: usize, level: CellLevel, mesh: Arc<CompressedMesh>);
}

impl Builders for (&mut Workshop, [f64; 2]) {
    fn request(&mut self, order: Order) -> bool {
        self.0.start(order, self.1)
    }

    fn interrupt(&mut self) -> bool {
        self.0.stop()
    }

    fn unpack(&mut self, entry: usize, level: CellLevel, mesh: Arc<CompressedMesh>) {
        self.0.unpack(entry, level, mesh);
    }
}

/// Памятник одной клетки. Его сетка и виды лежат в `Scene::landmarks` под тем же номером.
struct Entry {
    key: CellKey,
    source: LandmarkSource,
    index_count: usize,
    bounds: Bounds,
    sphere: Sphere,
    limits: Option<[f64; 3]>,
    /// подробный вид уже запрошен
    is_asked: bool,
    /// вид показан без затенения углов, приехал лучше
    wants_reload: [bool; 2],
    /// сжатые подробный и средний виды
    packed: [Option<Arc<CompressedMesh>>; 2],
    is_unpacking: bool,
    is_merged: bool,
}

/// Вид, который едет в видеокарту.
struct Sending {
    entry: usize,
    level: usize,
    shapes: [LandmarkShape; 2],
    /// его распаковывали, и этого ждут
    is_unpacked: bool,
}

fn ready(shape: &LandmarkShape) -> Option<GeometryKey> {
    if let LandmarkShape::Ready(key) = shape { Some(*key) } else { None }
}

/// Вид по номеру: подробный даёт два списка вершин, средний один.
fn slot_of(level: usize) -> usize {
    if level == 0 { 0 } else { 2 }
}

/// Все памятники города и то, что про них ещё везут.
pub struct Streamer {
    entries: Vec<Entry>,
    nearness: Nearness,
    /// далёкие группы, которые ещё не просили; None: не знаем и где они
    distant: Option<Vec<DistantArea>>,
    /// строитель ответил, где стоят далёкие группы
    has_areas: bool,
    /// группа, которая едет сейчас
    arriving: Option<DistantArea>,
    /// памятники, подробные виды которых едут сейчас
    run: Option<Vec<usize>>,
    is_urgent: bool,
    failures: u32,
    last_cells: Option<Vec<usize>>,
    last_distant: Option<DistantArea>,
    requested_at: f64,
    may_drop_run: bool,
    unpacking: usize,
    sending: VecDeque<Sending>,
    empty: GeometryKey,
    placeholder: GeometryKey,
    look: Rc<MergedLook>,
}

impl Streamer {
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            entries: Vec::new(),
            nearness: Nearness::default(),
            distant: None,
            has_areas: false,
            arriving: None,
            run: None,
            is_urgent: false,
            failures: 0,
            last_cells: None,
            last_distant: None,
            requested_at: f64::NEG_INFINITY,
            may_drop_run: false,
            unpacking: 0,
            sending: VecDeque::new(),
            empty: scene.store.add_geometry(empty_geometry()),
            placeholder: scene.store.add_geometry(empty_geometry()),
            look: Rc::default(),
        }
    }

    /// Пустая сетка тех, кого сейчас рисует общая.
    pub fn placeholder(&self) -> GeometryKey {
        self.placeholder
    }

    pub fn is_started(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Сколько ещё везти, чтобы вокруг стояло всё, хотя бы грубо: далёкие группы и виды, которые распаковываются.
    pub fn left(&self, viewer: &Viewer) -> usize {
        if self.failures > MANY_FAILURES {
            return 0;
        }
        let at = [viewer.x, viewer.y];
        let is_wanted = |(source, boxes): &&DistantArea| boxes.iter().any(|area| distance_to_rectangle(area, at) < reach_of(*source));
        let areas = self.distant.iter().flatten().filter(is_wanted).count();
        areas + usize::from(self.arriving.is_some()) + usize::from(!self.has_areas) + self.unpacking
    }

    /// Ставит приехавшие памятники: пока с грубым видом.
    pub fn add_cells(&mut self, scene: &mut Scene, cells: Vec<BuiltCell>, batches: Vec<MergedBatch>) {
        if !self.entries.is_empty() {
            self.arriving = None;
        }
        for cell in cells {
            self.add_cell(scene, cell);
        }
        for batch in batches {
            for part in &batch.parts {
                self.entries[part.entry].is_merged = true;
            }
            let entry_of = |entry: usize| {
                let Entry { sphere, bounds, .. } = self.entries[entry];
                MergedEntry { sphere, bounds, node: scene.meshes[scene.landmarks[entry].mesh].node }
            };
            let entries: Vec<_> = (0..self.entries.len()).map(entry_of).collect();
            add_merged(scene, batch, |entry| MergedEntry { ..entries[entry] }, &self.look, self.placeholder);
        }
    }

    fn add_cell(&mut self, scene: &mut Scene, cell: BuiltCell) {
        let BuiltCell { key, source, index_count, x, z, bounds, far } = cell;
        let [min_x, max_x, min_y, max_y, min_z, max_z] = bounds;
        let center = Vec3::new((min_x + max_x) / 2.0, (min_y + max_y) / 2.0, (min_z + max_z) / 2.0);
        let sphere = Sphere { center, radius: length3(max_x - min_x, max_y - min_y, max_z - min_z) / 2.0 };
        let far = match far {
            FarView::Missing => LandmarkShape::Missing,
            FarView::Merged => LandmarkShape::Ready(self.placeholder),
            FarView::Own(mesh) => self.make_shapes(scene, mesh, sphere).next().unwrap_or_default(),
        };
        let (geometry, is_on) = match far {
            LandmarkShape::Ready(geometry) => (geometry, true),
            _ => (self.empty, false),
        };
        let mesh = add_packed(scene, geometry, [x, z], Mat4::IDENTITY);
        let (node, placeholder) = (scene.meshes[mesh].node, self.placeholder);
        let cut: Cut = Box::new(move |_, store| store[node].geometry() != Some(placeholder));
        scene.meshes[mesh].is_on = is_on;
        scene.meshes[mesh].bounds = Some(bounds);
        scene.meshes[mesh].cut = Some(cut);
        let shapes = vec![LandmarkShape::Loading, LandmarkShape::Loading, LandmarkShape::Loading, far];
        scene.landmarks.push(Landmark { mesh, shapes, level: COARSEST, is_on });
        self.look.shown.borrow_mut().push(is_on);
        self.entries.push(Entry {
            key,
            source,
            index_count,
            bounds,
            sphere,
            limits: LIMITS_BY_CLASS[source.range_class()],
            is_asked: false,
            wants_reload: [false; 2],
            packed: [None, None],
            is_unpacking: false,
            is_merged: false,
        });
    }

    fn make_shapes(&mut self, scene: &mut Scene, mesh: PackedMesh, sphere: Sphere) -> impl Iterator<Item = LandmarkShape> + use<> {
        let mut shapes = Vec::new();
        for geometry in packed_geometries(mesh, Some(sphere)) {
            shapes.push(geometry.map_or(LandmarkShape::Missing, |geometry| {
                let key = scene.store.add_geometry(geometry);
                LandmarkShape::Ready(key)
            }));
        }
        shapes.into_iter()
    }

    pub fn add_shape(&mut self, scene: &mut Scene, entry: usize, level: CellLevel, shape: BuiltShape) {
        match shape {
            BuiltShape::Ready(mesh) => self.send(scene, entry, level as usize, mesh, false),
            BuiltShape::Packed(packed) => {
                let level = level as usize;
                if scene.landmarks[entry].shapes[slot_of(level)] != LandmarkShape::Loading {
                    self.entries[entry].wants_reload[level] = true;
                }
                self.entries[entry].packed[level] = Some(packed);
            }
        }
    }

    pub fn finish_unpacking(&mut self, scene: &mut Scene, entry: usize, level: CellLevel, mesh: Option<PackedMesh>) {
        match mesh {
            Some(mesh) => self.send(scene, entry, level as usize, mesh, true),
            None => {
                self.entries[entry].packed[level as usize] = None;
                self.count_unpacked(entry);
            }
        }
    }

    fn count_unpacked(&mut self, entry: usize) {
        self.unpacking -= 1;
        self.entries[entry].is_unpacking = false;
    }

    /// Меняет вид на новый, старый выбрасывает.
    fn replace(&mut self, scene: &mut Scene, entry: usize, level: usize, shapes: [LandmarkShape; 2], keeps_shown: bool) {
        let landmark = &mut scene.landmarks[entry];
        let slots = if level == 0 { 0..2 } else { 2..3 };
        let old: Vec<LandmarkShape> = landmark.shapes[slots.clone()].to_vec();
        landmark.shapes[slots.clone()].copy_from_slice(&shapes[..slots.len()]);
        let node = scene.meshes[landmark.mesh].node;
        let shown = scene.store[node].geometry();
        let coarsest = ready(&landmark.shapes[COARSEST]);
        if !keeps_shown {
            let suitable = landmark.shapes.iter().skip(landmark.level).find_map(ready);
            scene.store[node].set_geometry(suitable.or(coarsest).unwrap_or(self.empty));
        } else if old.iter().any(|shape| ready(shape).is_some() && ready(shape) == shown) {
            scene.store[node].set_geometry(coarsest.unwrap_or(self.empty));
        }
        for key in old.iter().filter_map(ready) {
            scene.store.remove_geometry(key);
        }
    }

    /// Отправляет вид в видеокарту. Встанет он, когда доедет: до тех пор памятник показан прежним.
    fn send(&mut self, scene: &mut Scene, entry: usize, level: usize, mesh: PackedMesh, is_unpacked: bool) {
        let sphere = self.entries[entry].sphere;
        let mut made = self.make_shapes(scene, mesh, sphere);
        let shapes = [made.next().unwrap_or_default(), made.next().unwrap_or_default()];
        let mesh = scene.landmarks[entry].mesh;
        shapes.iter().filter_map(ready).for_each(|geometry| scene.send_ahead(geometry, mesh));
        self.sending.push_back(Sending { entry, level, shapes, is_unpacked });
        self.install_sent(scene);
    }

    pub fn is_all_installed(&self) -> bool {
        self.sending.is_empty()
    }

    /// Ставит виды, которые уже в видеокарте.
    pub fn install_sent(&mut self, scene: &mut Scene) {
        let is_sent = |sending: &Sending| sending.shapes.iter().filter_map(ready).all(|geometry| scene.is_sent(geometry));
        let count = self.sending.iter().take_while(|sending| is_sent(sending)).count();
        for Sending { entry, level, shapes, is_unpacked } in self.sending.drain(..count).collect::<Vec<_>>() {
            if is_unpacked {
                self.count_unpacked(entry);
            }
            self.replace(scene, entry, level, shapes, false);
        }
    }

    fn unload(&mut self, scene: &mut Scene, entry: usize, level: usize) {
        self.replace(scene, entry, level, [LandmarkShape::Loading; 2], true);
    }

    pub fn set_areas(&mut self, areas: Vec<DistantArea>) {
        self.distant = Some(areas);
        self.has_areas = true;
    }

    /// Строитель закончил заказ.
    pub fn finish(&mut self) {
        self.run = None;
        self.is_urgent = false;
    }

    /// Строитель сломался: то, что он вёз, надо просить снова.
    pub fn fail(&mut self) {
        self.failures += 1;
        self.arriving = None;
        self.run = None;
        match (&self.last_cells, &self.last_distant) {
            (Some(cells), _) => cells.iter().for_each(|&entry| self.entries[entry].is_asked = false),
            (None, Some(area)) => self.distant.get_or_insert_default().push(area.clone()),
            (None, None) => self.distant = None,
        }
    }

    /// Показывает каждому памятнику вид по расстоянию.
    pub fn choose_levels(&mut self, scene: &mut Scene, viewer: Viewer, distances: &ViewDistances) {
        self.nearness.viewer = viewer;
        self.look.viewer.set(viewer);
        self.look.is_lean.set(scene.graphics.is_lean || scene.graphics.is_light_desktop());
        let quality = scene.graphics.level();
        let Scene { landmarks, store, meshes, graphics, .. } = scene;
        let mut shown = self.look.shown.borrow_mut();
        for ((entry, landmark), shown) in self.entries.iter().zip(landmarks.iter_mut()).zip(shown.iter_mut()) {
            let distance = viewer.distance_to(&entry.bounds);
            let finest = first_level(graphics, entry.sphere.radius);
            let level = (finest..COARSEST).find(|&level| distance <= distances[level]).unwrap_or(COARSEST);
            landmark.level = level;
            landmark.is_on = landmark.show(store, meshes, level) && entry.limits.is_none_or(|limits| distance < limits[quality]);
            *shown = landmark.is_on;
            let mesh = &mut meshes[landmark.mesh];
            mesh.distance = distance;
            let is_in_batch = level == COARSEST && store[mesh.node].geometry() == Some(self.placeholder);
            mesh.is_on = landmark.is_on && !is_in_batch;
        }
    }

    /// Просит недостающее и распаковывает ближайшее. now: миллисекунды.
    pub fn step(&mut self, scene: &mut Scene, builders: &mut impl Builders, distances: &ViewDistances, now: f64) {
        self.drop_slow_run(scene, builders, now);
        self.ask_more(scene, builders, distances);
        self.load_nearest(scene, builders, distances);
    }

    /// Памятники рядом, которых ещё нет. Те, что уже едут, тоже считаются.
    fn missing_nearby(&self, scene: &Scene) -> Vec<usize> {
        const SOON: f64 = 150.0;
        let is_coming = |entry: usize| self.run.as_ref().is_some_and(|run| run.contains(&entry)) && self.entries[entry].packed[0].is_none();
        let is_missing = |&(index, entry): &(usize, &Entry)| {
            scene.landmarks[index].shapes[0] == LandmarkShape::Loading
                && (!entry.is_asked || is_coming(index))
                && self.nearness.soon_distance(&entry.bounds) < SOON
        };
        self.entries.iter().enumerate().filter(is_missing).map(|(index, _)| index).collect()
    }

    fn cancel_run(&mut self) {
        for entry in self.run.take().into_iter().flatten() {
            let entry = &mut self.entries[entry];
            if entry.packed.iter().any(Option::is_none) {
                entry.is_asked = false;
            }
        }
    }

    /// Бросает долгий заказ, если рядом появилось то, чего в нём нет.
    fn drop_slow_run(&mut self, scene: &Scene, builders: &mut impl Builders, now: f64) {
        const PATIENCE: f64 = 1200.0;
        self.nearness.track_velocity(now);
        let may_wait = self.nearness.aim.is_some() || self.run.is_none() || self.is_urgent || now - self.requested_at < PATIENCE;
        if !may_wait && !self.missing_nearby(scene).is_empty() && builders.interrupt() {
            self.requested_at = now;
            self.cancel_run();
        }
    }

    fn ask_more(&mut self, scene: &Scene, builders: &mut impl Builders, distances: &ViewDistances) {
        if self.failures > MANY_FAILURES {
            return;
        }
        let Some(distant) = &mut self.distant else {
            if builders.request(Order::Boxes) {
                self.distant = Some(Vec::new());
            }
            return;
        };
        let nearness = &self.nearness;
        let is_near = |(source, boxes): &DistantArea| boxes.iter().any(|area| nearness.is_rectangle_near(area, reach_of(*source)));
        let near_area = distant.iter().position(is_near);
        let urgent: Vec<usize> = if self.nearness.aim.is_some() {
            Vec::new()
        } else {
            self.missing_nearby(scene).into_iter().filter(|&entry| !self.entries[entry].is_asked).collect()
        };
        if let Some(index) = near_area.filter(|_| urgent.is_empty()) {
            let distant = self.distant.get_or_insert_default();
            if builders.request(Order::Distant { source: distant[index].0, first: self.entries.len() }) {
                let area = distant.remove(index);
                self.last_distant = Some(area.clone());
                self.arriving = Some(area);
                self.last_cells = None;
            }
            return;
        }
        let candidates = self.find_candidates(&scene.graphics, &urgent, distances);
        if candidates.is_empty() {
            return;
        }
        let batch = self.take_batch(&scene.graphics, &candidates);
        let source = self.entries[batch[0]].source;
        let order = CellOrder {
            source,
            cells: batch.iter().map(|&entry| (entry, self.entries[entry].key)).collect(),
            circle: (source == LandmarkSource::Core).then(|| self.circle_around(&batch)),
        };
        if builders.request(Order::Cells(order)) {
            batch.iter().for_each(|&entry| self.entries[entry].is_asked = true);
            self.last_cells = Some(batch.clone());
            self.run = Some(batch);
            self.is_urgent = !urgent.is_empty();
        }
    }

    /// Памятники без подробного вида, самые нужные первыми.
    fn find_candidates(&self, graphics: &Graphics, urgent: &[usize], distances: &ViewDistances) -> Vec<(f64, usize)> {
        let reach = if graphics.device.is_mobile { distances[2] + 550.0 } else { f64::INFINITY };
        let score = |(index, entry): (usize, &Entry)| {
            let distance = self.nearness.distance_to(&entry.bounds);
            (!entry.is_asked && distance < reach).then(|| (distance + self.nearness.behind_penalty(&entry.bounds), index))
        };
        let mut candidates: Vec<(f64, usize)> = self.entries.iter().enumerate().filter_map(score).collect();
        if candidates.is_empty() {
            return candidates;
        }
        if let Some(aim) = self.nearness.aim {
            let is_aimed = |&&(_, entry): &&(f64, usize)| ground_distance(&self.entries[entry].bounds, aim.at) < aim.radius;
            let aimed: Vec<_> = candidates.iter().filter(is_aimed).copied().collect();
            if !aimed.is_empty() {
                candidates = aimed;
            }
        } else if !urgent.is_empty() {
            candidates = urgent.iter().map(|&entry| (self.nearness.soon_distance(&self.entries[entry].bounds), entry)).collect();
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        candidates
    }

    /// Сколько памятников одной группы строить за раз.
    fn take_batch(&self, graphics: &Graphics, candidates: &[(f64, usize)]) -> Vec<usize> {
        let (nearest, first) = candidates[0];
        let limit = match (graphics.device.is_mobile, nearest < 700.0) {
            (true, _) => 2_200_000,
            (false, true) => 6_000_000,
            (false, false) => 12_000_000,
        };
        let mut total = 0;
        let mut batch = Vec::new();
        for entry in candidates.iter().map(|&(_, entry)| entry) {
            let Entry { source, index_count, .. } = self.entries[entry];
            if source == self.entries[first].source && (total == 0 || total + index_count < limit) {
                batch.push(entry);
                total += index_count;
            }
        }
        batch
    }

    /// Круг, в который попадают все памятники заказа, с запасом.
    fn circle_around(&self, batch: &[usize]) -> [f64; 3] {
        const MARGIN: f64 = 250.0;
        let mut area = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for &entry in batch {
            let [min_x, max_x, _, _, min_z, max_z] = self.entries[entry].bounds;
            area = [js::min(area[0], min_x), js::max(area[1], max_x), js::min(area[2], -max_z), js::max(area[3], -min_z)];
        }
        let [min_x, max_x, min_y, max_y] = area;
        [(min_x + max_x) / 2.0, (min_y + max_y) / 2.0, length2(max_x - min_x, max_y - min_y) / 2.0 + MARGIN]
    }

    /// Распаковывает один самый нужный вид и выгружает далёкие.
    fn load_nearest(&mut self, scene: &mut Scene, builders: &mut impl Builders, distances: &ViewDistances) {
        const MOST_AT_ONCE: usize = 2;
        let mut best: Option<(f64, usize, usize)> = None;
        for index in 0..self.entries.len() {
            let distance = self.nearness.distance_to(&self.entries[index].bounds);
            for (level, [margin, keep]) in [[160.0, 200.0], [150.0, 450.0]].into_iter().enumerate() {
                let range = distances[level + 1] + margin;
                let is_loaded = scene.landmarks[index].shapes[slot_of(level)] != LandmarkShape::Loading;
                let entry = &mut self.entries[index];
                let can_load = entry.packed[level].is_some() && !entry.is_unpacking;
                if distance > range + keep {
                    entry.wants_reload[level] = false;
                    if is_loaded && can_load {
                        self.unload(scene, index, level);
                    }
                } else if distance < range && (!is_loaded || entry.wants_reload[level]) && can_load && self.unpacking < MOST_AT_ONCE {
                    let bounds = entry.bounds;
                    let score = distance + self.nearness.behind_penalty(&bounds) + if is_loaded { 400.0 } else { 0.0 };
                    if best.is_none_or(|best| score < best.0) {
                        best = Some((score, index, level));
                    }
                }
            }
        }
        let Some((_, index, level)) = best else { return };
        let entry = &mut self.entries[index];
        if let Some(packed) = &entry.packed[level] {
            self.unpacking += 1;
            entry.is_unpacking = true;
            entry.wants_reload[level] = false;
            builders.unpack(index, if level == 0 { CellLevel::Detailed } else { CellLevel::Middle }, Arc::clone(packed));
        }
    }

    /// Нет ли рядом с точкой далёкой группы, которой ещё нет в городе.
    fn is_settled(&self, at: [f64; 2], radius: f64) -> bool {
        let mut areas = self.distant.iter().flatten().chain(&self.arriving);
        !areas.any(|(_, boxes)| boxes.iter().any(|area| distance_to_rectangle(area, at) < radius))
    }

    /// Готовит место, куда игрок перенесётся. radii: где нужны подробный и средний вид. true: там всё готово.
    pub fn aim(
        &mut self,
        scene: &mut Scene,
        builders: &mut impl Builders,
        distances: &ViewDistances,
        now: f64,
        (at, radii): ([f64; 2], [f64; 2]),
    ) -> bool {
        if self.nearness.aim.is_none() {
            self.may_drop_run = true;
        }
        self.nearness.aim = Some(Aim { at, radius: radii[0] });
        let is_wanted = |entry: &Entry| !entry.is_asked && ground_distance(&entry.bounds, at) < radii[0];
        if self.may_drop_run && self.run.is_some() && self.entries.iter().any(is_wanted) && builders.interrupt() {
            self.may_drop_run = false;
            self.cancel_run();
        }
        self.step(scene, builders, distances, now);
        let is_ready = |(entry, landmark): (&Entry, &Landmark)| {
            let distance = ground_distance(&entry.bounds, at);
            let is_loaded = |slot: usize| landmark.shapes[slot] != LandmarkShape::Loading;
            (distance >= radii[0] || is_loaded(0)) && (distance >= radii[1] || is_loaded(2))
        };
        let has_all = self.is_settled(at, radii[0]) && self.entries.iter().zip(&scene.landmarks).all(is_ready);
        has_all || self.failures > MANY_FAILURES
    }

    /// Есть ли вокруг точки хотя бы грубые виды.
    pub fn is_rough_ready(&self, at: [f64; 2], radius: f64) -> bool {
        self.distant.is_some() && !self.entries.is_empty() && self.is_settled(at, radius)
    }

    pub fn forget_aim(&mut self) {
        self.nearness.aim = None;
    }
}

fn first_level(graphics: &Graphics, radius: f64) -> usize {
    usize::from(graphics.is_low_mobile() && radius > 12.0)
}

/// За сколько метров до группы её пора строить.
fn reach_of(source: LandmarkSource) -> f64 {
    match source {
        LandmarkSource::WesternDiameter => 3000.0,
        LandmarkSource::Ground => 1100.0,
        _ => 3800.0,
    }
}
