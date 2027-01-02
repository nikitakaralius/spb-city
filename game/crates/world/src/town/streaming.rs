use std::collections::HashSet;

use render::frame_view::{FrameView, PlayerMode};
use render::quality::Graphics;
use render::settings::Setting;
use render::tiles::TileLayer;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_COUNT, TILE_ROWS, TILE_SIZE, tile_index_at};
use shared::js;
use shared::math::length2;

use super::builder::{TileBuilder, TileJob};
use super::motion::Motion;

/// На сколько миллисекунд за шаг хватает уборки старых плиток.
const DROP_BUDGET: f64 = 2.0;
/// Сначала то, что вокруг игрока.
const KEPT_PENALTY: f64 = 1.0;
/// Пока игрок ждёт нового места, его старые окрестности уходят в конец очереди.
const LEFT_PENALTY: f64 = 4000.0;

/// Дальности, с которыми новое место уже можно показать на телефоне.
pub const QUICK_READY_RADII: [f64; 2] = [520.0, 250.0];

/// Насколько далеко видно с такой высоты.
pub fn view_distance_for_altitude(altitude: f64) -> f64 {
    if altitude <= 25.0 {
        4200.0
    } else if altitude >= 300.0 {
        9500.0
    } else {
        4200.0 + 5300.0 * js::pow((altitude - 25.0) / 275.0, 0.6)
    }
}

/// Место, вокруг которого нужен город.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamCenter {
    pub x: f64,
    pub y: f64,
    /// дальность домов и подробных улиц, м
    pub far: f64,
    pub near: f64,
    /// прибавка к расстоянию в очереди; ноль: там игрок
    pub penalty: f64,
}

/// Место, которое скоро понадобится: его плитки готовят заранее и не выбрасывают.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptPlace {
    pub x: f64,
    pub y: f64,
    /// высота, с которой на него будут смотреть
    pub height: f64,
}

/// Что об игре знает очередь.
#[derive(Clone, Copy, Debug)]
pub struct StreamScene<'a> {
    pub view: &'a FrameView,
    pub graphics: &'a Graphics,
    /// город уже показан
    pub is_world_ready: bool,
    /// памятники ещё строятся в фоне
    pub is_building_landmarks: bool,
    /// после падений игра просит пока ничего не грузить
    pub is_on_hold: bool,
    /// у телефона больше 4 ГБ памяти
    pub has_much_memory: bool,
}

/// Построенные плитки: очередь спрашивает, что есть, и просит убрать лишнее.
pub trait TileShelf {
    fn has(&self, job: TileJob) -> bool;

    /// Номера плиток в порядке появления.
    fn numbers(&self, layer: TileLayer) -> Vec<usize>;

    fn remove(&mut self, job: TileJob);

    /// Приехали, но ещё не собраны.
    fn waiting(&self) -> usize;
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    key: f64,
    job: TileJob,
}

/// Очередь плиток: что строить, в каком порядке и что уже не нужно.
#[derive(Debug)]
pub struct Streaming {
    pub motion: Motion,
    /// места, которые игрок ждёт: прыжок на карте, высадка
    extra: Vec<StreamCenter>,
    /// extra поменяли: пересмотреть всё сразу
    is_extra_new: bool,
    pub kept: Vec<KeptPlace>,
    /// заказаны и ещё не собраны
    pending: HashSet<TileJob>,
    /// сколько плиток не хватало в прошлый раз
    missing: usize,
    calls: u32,
    busy_since: f64,
    next_job_not_before: f64,
}

pub fn tile_center(tile: usize) -> [f64; 2] {
    [CITY_MIN_X + ((tile % TILE_COLUMNS) as f64 + 0.5) * TILE_SIZE, CITY_MIN_Y + ((tile / TILE_COLUMNS) as f64 + 0.5) * TILE_SIZE]
}

/// Номера плиток в квадрате вокруг точки, строка за строкой.
fn tiles_in_square(x: f64, y: f64, radius: f64) -> impl Iterator<Item = usize> {
    let reach = (radius / TILE_SIZE).ceil();
    let span = move |place: f64, low: f64, count: usize| {
        let middle = ((place - low) / TILE_SIZE).floor();
        let (from, to) = (js::max(0.0, middle - reach), js::min(count as f64 - 1.0, middle + reach));
        from as i64..=to as i64
    };
    let columns = span(x, CITY_MIN_X, TILE_COLUMNS);
    span(y, CITY_MIN_Y, TILE_ROWS).flat_map(move |row| columns.clone().map(move |column| row as usize * TILE_COLUMNS + column as usize))
}

fn square_distance(x: f64, y: f64) -> f64 {
    js::max(x.abs(), y.abs())
}

/// Плитки вокруг места запуска: сначала дома, потом улицы, ближние первыми.
pub fn tiles_around(x: f64, y: f64, far: f64, near: f64) -> Vec<TileJob> {
    let mut jobs = Vec::new();
    for tile in 0..TILE_COUNT {
        let [tile_x, tile_y] = tile_center(tile);
        let (dx, dy) = ((tile_x - x).abs(), (tile_y - y).abs());
        let distance = length2(dx, dy);
        if distance < far {
            jobs.push(Candidate { key: distance, job: TileJob { layer: TileLayer::City, tile } });
        }
        if js::max(dx, dy) < near {
            jobs.push(Candidate { key: distance + far, job: TileJob { layer: TileLayer::Detail, tile } });
        }
    }
    jobs.sort_by(|a, b| a.key.total_cmp(&b.key));
    jobs.into_iter().map(|candidate| candidate.job).collect()
}

/// Все ли плитки вокруг точки собраны.
pub fn are_tiles_ready(shelf: &impl TileShelf, x: f64, y: f64, far: f64, near: f64) -> bool {
    tiles_in_square(x, y, far).all(|tile| {
        let [tile_x, tile_y] = tile_center(tile);
        let (dx, dy) = (tile_x - x, tile_y - y);
        let has = |layer| shelf.has(TileJob { layer, tile });
        (length2(dx, dy) >= far || has(TileLayer::City)) && (square_distance(dx, dy) >= near || has(TileLayer::Detail))
    })
}

fn is_airborne(mode: PlayerMode) -> bool {
    matches!(mode, PlayerMode::Fly | PlayerMode::Plane | PlayerMode::Glide)
}

impl StreamScene<'_> {
    /// Дальность домов при взгляде с высоты height.
    pub fn view_distance(&self, height: f64) -> f64 {
        let Graphics { device, economy, care, settings, .. } = self.graphics;
        let level = self.graphics.level();
        let share = if *economy > 0 || self.graphics.is_light_desktop() {
            if level > 0 && *economy == 0 { 0.5 } else { 0.75 }
        } else if device.is_mobile && is_airborne(self.view.mode) {
            0.82
        } else if device.is_mobile && !self.has_much_memory && self.view.eye_height < 40.0 {
            0.75
        } else {
            1.0
        };
        let distance = if self.view.mode == PlayerMode::Intro { 0.0 } else { view_distance_for_altitude(height) };
        distance * settings[Setting::Reach] * care.reach * share
    }

    fn detail_radius(&self, height: f64, motion: &Motion) -> f64 {
        let is_fast_flight = self.graphics.device.is_mobile && is_airborne(self.view.mode) && motion.is_fast();
        if height > 350.0 || is_fast_flight {
            0.0
        } else if self.graphics.is_weak_and_low() {
            if height > 45.0 { 0.0 } else { 250.0 }
        } else if height > 120.0 || self.graphics.level() < 1 {
            500.0
        } else {
            720.0
        }
    }
}

impl Default for Streaming {
    fn default() -> Self {
        Self {
            motion: Motion::default(),
            extra: Vec::new(),
            is_extra_new: true,
            kept: Vec::new(),
            pending: HashSet::new(),
            missing: 99,
            calls: 0,
            busy_since: 0.0,
            next_job_not_before: 0.0,
        }
    }
}

impl Streaming {
    /// Места, которые нужны кроме окрестностей игрока.
    pub fn set_extra(&mut self, centers: Vec<StreamCenter>) {
        self.extra = centers;
        self.is_extra_new = true;
    }

    pub fn extra(&self) -> &[StreamCenter] {
        &self.extra
    }

    pub fn missing(&self) -> usize {
        self.missing
    }

    pub fn is_pending(&self, job: TileJob) -> bool {
        self.pending.contains(&job)
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Заказывает плитку мимо очереди.
    pub fn order(&mut self, builder: &mut dyn TileBuilder, job: TileJob) {
        self.pending.insert(job);
        builder.start(job);
    }

    /// Плитку начали собирать: она больше не заказана.
    pub fn settle(&mut self, job: TileJob) {
        self.pending.remove(&job);
    }

    /// Убирает дальние плитки и заказывает нужные. now: часы в миллисекундах.
    pub fn step(
        &mut self,
        scene: &StreamScene<'_>,
        shelf: &mut impl TileShelf,
        builder: &mut dyn TileBuilder,
        now: &mut dyn FnMut() -> f64,
    ) {
        let view = scene.view;
        self.motion.step([view.x, view.y], view.eye_height, now());
        if self.missing == 0 && !self.is_extra_new {
            self.calls += 1;
            if !self.calls.is_multiple_of(8) {
                return;
            }
        }
        let centers = self.centers(scene);
        self.is_extra_new = !self.drop_far(scene, &centers, shelf, now);
        let is_phone_busy = scene.graphics.device.is_mobile && shelf.waiting() > 1;
        if builder.idle() == 0 || is_phone_busy || scene.is_on_hold {
            return;
        }
        let candidates = self.candidates(&centers, shelf);
        self.order_best(scene, &candidates, builder, now);
    }

    fn centers(&self, scene: &StreamScene<'_>) -> Vec<StreamCenter> {
        let view = scene.view;
        let around = |x, y, height, penalty| StreamCenter {
            x,
            y,
            far: scene.view_distance(height),
            near: scene.detail_radius(height, &self.motion),
            penalty,
        };
        let penalty = if view.is_jumping && !view.is_veiled { LEFT_PENALTY } else { 0.0 };
        let kept = if scene.graphics.device.is_mobile { &[][..] } else { &self.kept };
        let mut centers = vec![around(view.x, view.y, view.eye_height, penalty)];
        centers.extend(&self.extra);
        centers.extend(kept.iter().map(|place| around(place.x, place.y, place.height, KEPT_PENALTY)));
        centers
    }

    /// false: времени не хватило, остальное в другой раз.
    fn drop_far(
        &self,
        scene: &StreamScene<'_>,
        centers: &[StreamCenter],
        shelf: &mut impl TileShelf,
        now: &mut dyn FnMut() -> f64,
    ) -> bool {
        let (view, is_fine) = (scene.view, scene.graphics.level() > 0);
        let deadline = now() + if view.is_jumping || view.is_veiled { 1e9 } else { DROP_BUDGET };
        let margin = if is_fine {
            1800.0
        } else if scene.graphics.device.is_mobile && is_airborne(view.mode) {
            450.0
        } else {
            900.0
        };
        let near_margin = if is_fine { 400.0 } else { 260.0 };
        let mut has_time = true;
        for layer in [TileLayer::City, TileLayer::Detail] {
            for tile in shelf.numbers(layer) {
                let [x, y] = tile_center(tile);
                let is_far = match layer {
                    TileLayer::City => {
                        let margin = self.motion.keep(x, y, margin);
                        centers.iter().all(|center| length2(x - center.x, y - center.y) > center.far + margin)
                    }
                    TileLayer::Detail => {
                        centers.iter().all(|center| square_distance(x - center.x, y - center.y) > center.near + near_margin)
                    }
                };
                if !is_far {
                    continue;
                }
                if now() >= deadline {
                    has_time = false;
                    break;
                }
                shelf.remove(TileJob { layer, tile });
            }
        }
        has_time
    }

    /// Чего не хватает, в порядке важности. Одна плитка может быть нужна нескольким местам.
    fn candidates(&self, centers: &[StreamCenter], shelf: &impl TileShelf) -> Vec<Candidate> {
        let mut candidates = Vec::new();
        let is_wanted = |job: TileJob| !shelf.has(job) && !self.pending.contains(&job);
        for center in centers {
            for tile in tiles_in_square(center.x, center.y, center.far) {
                let [x, y] = tile_center(tile);
                let distance = length2(x - center.x, y - center.y) + center.penalty;
                let is_own = center.penalty == 0.0;
                if distance - center.penalty > center.far || (is_own && self.motion.is_past(x, y, distance)) {
                    continue;
                }
                let job = TileJob { layer: TileLayer::City, tile };
                if is_wanted(job) {
                    candidates.push(Candidate { key: if is_own { self.motion.key(x, y, distance) } else { distance }, job });
                }
                let job = TileJob { layer: TileLayer::Detail, tile };
                if square_distance(x - center.x, y - center.y) < center.near && is_wanted(job) {
                    candidates.push(Candidate { key: distance + 200.0, job });
                }
            }
        }
        candidates.sort_by(|a, b| a.key.total_cmp(&b.key));
        candidates
    }

    fn order_best(
        &mut self,
        scene: &StreamScene<'_>,
        candidates: &[Candidate],
        builder: &mut dyn TileBuilder,
        now: &mut dyn FnMut() -> f64,
    ) {
        let (view, graphics) = (scene.view, scene.graphics);
        let is_weak = graphics.is_weak_and_low();
        let is_constrained = is_weak || (graphics.care.is_middling && graphics.level() == 0);
        self.missing = 0;
        let nearest = candidates.first().map(|candidate| candidate.key);
        let is_far_away =
            |nearest: f64| !view.is_jumping && self.extra.is_empty() && nearest > if self.motion.speed() > 25.0 { 700.0 } else { 1500.0 };
        // всё важное уже есть: строим по одной, не мешая игре
        let is_relaxed = scene.is_world_ready && nearest.is_some_and(|nearest| is_constrained || is_far_away(nearest));
        let can_pause = is_relaxed
            && nearest.is_some_and(|nearest| {
                if is_constrained { !view.is_jumping && nearest > 300.0 } else { view.eye_height > 30.0 && nearest > 1800.0 }
            });
        if is_constrained && can_pause && scene.is_building_landmarks && nearest.is_some_and(|nearest| nearest > 700.0) {
            self.missing = candidates.len();
            return;
        }
        if !self.pending.is_empty() {
            if self.busy_since == 0.0 {
                self.busy_since = now();
            }
        } else if self.busy_since != 0.0 {
            let now = now();
            let busy = now - self.busy_since;
            self.next_job_not_before = now + if is_weak { js::min(1500.0, js::max(250.0, busy)) } else { js::min(700.0, busy * 0.8) };
            self.busy_since = 0.0;
        }
        let mut seen = HashSet::new();
        for &Candidate { job, .. } in candidates {
            if !seen.insert(job) {
                continue;
            }
            self.missing += 1;
            if is_relaxed && (!self.pending.is_empty() || (can_pause && now() < self.next_job_not_before)) {
                continue;
            }
            if builder.idle() > 0 {
                self.order(builder, job);
            }
        }
    }

    /// На какое расстояние вокруг игрока город уже без дыр.
    #[expect(clippy::approx_constant, reason = "в старой игре шаг угла записан четырьмя знаками")]
    pub fn loaded_distance(&self, scene: &StreamScene<'_>, shelf: &impl TileShelf) -> f64 {
        const STEP: f64 = 400.0;
        const MARGIN: f64 = 420.0;
        let view = scene.view;
        let limit = scene.view_distance(view.eye_height);
        let mut nearest_gap = 1e9;
        for direction in 0..16 {
            let angle = f64::from(direction) * 0.3927;
            let mut distance = STEP;
            while distance <= limit {
                let (x, y) = (view.x + js::cos(angle) * distance, view.y + js::sin(angle) * distance);
                let has = |tile| shelf.has(TileJob { layer: TileLayer::City, tile });
                if tile_index_at(x, y).is_some_and(|tile| !has(tile)) {
                    nearest_gap = js::min(nearest_gap, distance - MARGIN);
                    break;
                }
                distance += STEP;
            }
        }
        js::max(0.0, js::min(nearest_gap, limit - MARGIN))
    }
}
