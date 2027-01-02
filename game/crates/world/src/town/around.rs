use std::collections::{HashMap, HashSet, VecDeque};

use gpu::scene::{MaterialKey, Uniforms};
use gpu::shaders::engine::page::shaders::surface::{GENERIC_FRAG, GENERIC_VERT};
use gpu::shaders::engine::page::shaders::{WALL_FRAG, WALL_VERT};
use indexmap::IndexMap;
use render::frame_view::FrameView;
use render::materials::{LITE_DEFINE, MaterialOptions, WET_GROUND_DEFINE};
use render::quality::Graphics;
use render::scene::Scene;
use render::tiles::TileLayer;

use super::builder::{BuiltTile, TileBuilder, TileJob};
use super::building::{self, Barriers};
use super::kit::TownKit;
use super::streaming::{StreamScene, Streaming, TileShelf, are_tiles_ready, loaded_distance};
use super::street;
use super::tile::{TownStreet, TownTile, drop_tile};
use super::visibility::{Visibility, set_wet_look};
use crate::physics::ground::CityGround;
use crate::physics::loose::EmbankmentWall;

/// Сколько миллисекунд за кадр собирать приехавшие плитки: в игре и пока игрок ждёт.
const ASSEMBLY_BUDGET: [f64; 2] = [4.0, 14.0];
/// До первого кадра собирают не больше трёх за раз.
const FIRST_TILES: usize = 3;
const FAST_WALLS: &str = "#define FAST\n";

/// Кто ещё сажает своё на плитку: деревья и кусты. И кому нужна сама плитка: машине игрока.
pub trait TileGuest {
    /// Плитку построили, сейчас её соберут.
    fn greet(&mut self, _built: &BuiltTile) {}

    /// Плитка собирается. Сетки, которые гость добавит в сцену, станут её частью и уйдут вместе с ней.
    fn settle(&mut self, scene: &mut Scene, tile: &TownTile);

    /// Плитку убрали.
    fn leave(&mut self, _tile: usize) {}

    /// Убрали улицы плитки: дома ещё могут стоять.
    fn leave_street(&mut self, _tile: usize) {}
}

/// Плитка без зелени.
impl TileGuest for () {
    fn settle(&mut self, _: &mut Scene, _: &TownTile) {}
}

/// Чем рисуются стены: пока полный шейдер собирается, лёгким.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct WallShader(Option<&'static str>);

impl WallShader {
    pub fn is_full(self) -> bool {
        self.0.is_some()
    }

    pub fn defines(self) -> &'static str {
        self.0.unwrap_or(LITE_DEFINE)
    }
}

/// Куда встают плитки.
pub struct Site<'a> {
    pub scene: &'a mut Scene,
    pub ground: &'a mut CityGround,
    pub guest: &'a mut dyn TileGuest,
}

/// Что об игре знает очередь плиток, кроме графики: её даёт сцена.
#[derive(Clone, Copy, Debug)]
pub struct StreamMoment<'a> {
    pub view: &'a FrameView,
    /// город уже показан
    pub is_world_ready: bool,
    /// памятники ещё строятся в фоне
    pub is_building_landmarks: bool,
    /// после падений игра просит пока ничего не грузить
    pub is_on_hold: bool,
    /// у телефона больше 4 ГБ памяти
    pub has_much_memory: bool,
}

impl StreamMoment<'_> {
    fn scene<'a>(&'a self, graphics: &'a Graphics) -> StreamScene<'a> {
        let Self { view, is_world_ready, is_building_landmarks, is_on_hold, has_much_memory } = *self;
        StreamScene { view, graphics, is_world_ready, is_building_landmarks, is_on_hold, has_much_memory }
    }
}

/// Устройство глазами строителей плиток.
#[derive(Clone, Copy, Debug)]
pub struct Machine {
    pub cores: usize,
    /// у телефона больше 4 ГБ памяти
    pub has_much_memory: bool,
}

impl Machine {
    /// Сколько строителей нужно, пока город открывается.
    pub fn first_builders(&self, graphics: &Graphics) -> usize {
        if graphics.device.is_mobile {
            1 + usize::from(self.has_much_memory && self.cores > 5 && !graphics.care.is_weak)
        } else {
            self.cores.saturating_sub(2).min([2, 3, 4][graphics.level()]).max(2)
        }
    }

    /// И сколько потом, в игре.
    pub fn steady_builders(&self, graphics: &Graphics) -> usize {
        let is_mobile = graphics.device.is_mobile;
        if graphics.level() < 1 || (is_mobile && !self.has_much_memory) {
            1
        } else if self.cores > 11 && !is_mobile {
            3
        } else {
            2
        }
    }
}

/// Дальности, с которыми город можно показать первый раз.
pub fn first_ready_radii(graphics: &Graphics) -> [f64; 2] {
    if graphics.care.is_weak {
        [380.0, 130.0]
    } else if graphics.device.is_mobile {
        super::QUICK_READY_RADII
    } else {
        [900.0, if graphics.level() < 1 { 400.0 } else { 500.0 }]
    }
}

/// Город вокруг игрока.
///
/// Порядок кадра: [`collect`](Self::collect), [`assemble`](Self::assemble), [`stream`](Self::stream),
/// [`tend_builders`](Self::tend_builders), перед рисованием [`see`](Self::see).
#[derive(Debug, Default)]
pub struct Town {
    pub streaming: Streaming,
    pub tiles: IndexMap<usize, TownTile>,
    pub streets: IndexMap<usize, TownStreet>,
    /// парапеты набережных по номерам плиток
    parapets: HashMap<usize, Vec<EmbankmentWall>>,
    /// не построились: второй раз не просим
    failed: HashSet<TileJob>,
    arrived: VecDeque<BuiltTile>,
    kit: TownKit,
    walls: WallShader,
    visibility: Visibility,
    arrivals: u64,
    yards: u64,
    version: u64,
    lights_version: u64,
}

/// Полка плиток на время шага очереди.
struct Shelf<'a> {
    tiles: &'a mut IndexMap<usize, TownTile>,
    streets: &'a mut IndexMap<usize, TownStreet>,
    parapets: &'a mut HashMap<usize, Vec<EmbankmentWall>>,
    failed: &'a HashSet<TileJob>,
    version: &'a mut u64,
    waiting: usize,
    scene: &'a mut Scene,
    guest: &'a mut dyn TileGuest,
}

impl TileShelf for Shelf<'_> {
    fn has(&self, job: TileJob) -> bool {
        has_tile(self.tiles, self.streets, self.failed, job)
    }

    fn numbers(&self, layer: TileLayer) -> Vec<usize> {
        match layer {
            TileLayer::City => self.tiles.keys().copied().collect(),
            TileLayer::Detail => self.streets.keys().copied().collect(),
        }
    }

    fn remove(&mut self, TileJob { layer, tile }: TileJob) {
        let props = match layer {
            TileLayer::City => self.tiles.shift_remove(&tile).map(|gone| gone.look.props),
            TileLayer::Detail => self.streets.shift_remove(&tile).map(|gone| gone.look.props),
        };
        let Some(props) = props else { return };
        drop_tile(self.scene, layer, tile, props);
        if layer == TileLayer::City {
            self.parapets.remove(&tile);
            self.guest.leave(tile);
        } else {
            self.guest.leave_street(tile);
        }
        *self.version += 1;
    }

    fn waiting(&self) -> usize {
        self.waiting
    }
}

fn has_tile(tiles: &IndexMap<usize, TownTile>, streets: &IndexMap<usize, TownStreet>, failed: &HashSet<TileJob>, job: TileJob) -> bool {
    let is_built = match job.layer {
        TileLayer::City => tiles.contains_key(&job.tile),
        TileLayer::Detail => streets.contains_key(&job.tile),
    };
    is_built || failed.contains(&job)
}

impl Town {
    pub fn new() -> Self {
        Self::default()
    }

    /// Меняется, когда плитка появилась или ушла.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Меняется, когда вокруг появились огни: карту света пора перерисовать.
    pub fn lights_version(&self) -> u64 {
        self.lights_version
    }

    /// Сколько построенных плиток ждёт сборки.
    pub fn waiting(&self) -> usize {
        self.arrived.len()
    }

    pub fn has(&self, job: TileJob) -> bool {
        has_tile(&self.tiles, &self.streets, &self.failed, job)
    }

    /// Парапеты набережных по номерам плиток.
    pub fn parapets(&self) -> &HashMap<usize, Vec<EmbankmentWall>> {
        &self.parapets
    }

    /// Забирает построенное в фоне.
    pub fn collect(&mut self, builder: &mut dyn TileBuilder) {
        self.arrived.extend(builder.take_built());
    }

    /// До первого кадра: несколько плиток за раз, на время не смотрит.
    pub fn assemble_first(&mut self, site: &mut Site<'_>) {
        for _ in 0..FIRST_TILES {
            if !self.assemble_next(site) {
                return;
            }
        }
    }

    /// Собирает приехавшие плитки, пока не вышло время. `may_work` спрашивают перед каждой: нет ли в кадре другой тяжёлой работы.
    pub fn assemble(
        &mut self,
        site: &mut Site<'_>,
        view: &FrameView,
        is_city_ready: bool,
        now: &mut dyn FnMut() -> f64,
        may_work: &mut dyn FnMut() -> bool,
    ) {
        let budget = ASSEMBLY_BUDGET[usize::from(!is_city_ready || view.is_jumping)];
        let started = now();
        while !self.arrived.is_empty() && now() - started < budget && (view.is_jumping || view.is_veiled || may_work()) {
            self.assemble_next(site);
        }
    }

    fn assemble_next(&mut self, site: &mut Site<'_>) -> bool {
        let Some(built) = self.arrived.pop_front() else { return false };
        let job = built.job();
        self.streaming.settle(job);
        self.arrivals += 1;
        site.guest.greet(&built);
        match built {
            BuiltTile::City(built) => {
                let (tile, Barriers { parapets, fences }) =
                    building::assemble(site.scene, &mut self.kit, site.guest, self.walls, *built, self.arrivals);
                if !fences.is_empty() {
                    site.ground.add_fences(job.tile, &fences);
                }
                self.parapets.insert(job.tile, parapets);
                self.tiles.insert(job.tile, tile);
                self.lights_version += 1;
            }
            BuiltTile::Street(built) => {
                let street = street::assemble(site.scene, &mut self.kit, *built, self.arrivals, &mut self.yards);
                self.lights_version += u64::from(!street.lights.is_empty());
                self.streets.insert(job.tile, street);
            }
            BuiltTile::Failed(_) => {
                self.failed.insert(job);
            }
        }
        self.version += 1;
        true
    }

    /// Убирает дальние плитки и заказывает нужные. now: часы в миллисекундах.
    pub fn stream(&mut self, site: &mut Site<'_>, builder: &mut dyn TileBuilder, moment: &StreamMoment<'_>, now: &mut dyn FnMut() -> f64) {
        let graphics = site.scene.graphics.clone();
        let mut streaming = std::mem::take(&mut self.streaming);
        streaming.step(&moment.scene(&graphics), &mut self.shelf(site), builder, now);
        self.streaming = streaming;
    }

    fn shelf<'a>(&'a mut self, site: &'a mut Site<'_>) -> Shelf<'a> {
        let Self { tiles, streets, parapets, failed, arrived, version, .. } = self;
        Shelf { tiles, streets, parapets, failed, version, waiting: arrived.len(), scene: site.scene, guest: site.guest }
    }

    /// Убирает плитку, не дожидаясь, пока игрок уйдёт.
    pub fn remove(&mut self, site: &mut Site<'_>, job: TileJob) {
        self.shelf(site).remove(job);
    }

    /// Держит столько строителей, сколько нужно готовому городу.
    pub fn tend_builders(&self, builder: &mut dyn TileBuilder, machine: &Machine, graphics: &Graphics, is_building_landmarks: bool) {
        let (size, steady) = (builder.size(), machine.steady_builders(graphics));
        let is_quiet = || self.streaming.missing() == 0 && self.arrived.is_empty() && builder.idle() > 1;
        if size > steady && builder.idle() > 0 && (steady > 1 || is_quiet()) {
            builder.set_size(size - 1);
        } else if size < steady && !is_building_landmarks {
            builder.set_size(size + 1);
        }
    }

    /// Прячет и упрощает сетки плиток. true: видимость пересчитана, пора пересмотреть и памятники.
    pub fn see(&mut self, scene: &mut Scene, view: &FrameView, now: f64) -> bool {
        set_wet_look(scene, view);
        if self.visibility.switch_lean(scene.graphics.is_lean) {
            scene.graphics.far_walls = if scene.graphics.is_lean { -1.0 } else { 260.0 };
            self.tiles.values_mut().for_each(|tile| tile.look.props.forget());
            self.streets.values_mut().for_each(|street| street.look.props.forget());
            self.version += 1;
        }
        let version = self.version + u64::from(scene.tiles.version);
        let Some(sight) = self.visibility.look(scene, view, version, now) else { return false };
        for tile in self.tiles.values_mut() {
            let street = scene.tiles.detail.get(&(tile.index as i32));
            let has_street = street.is_some_and(|street| street.is_ready && !street.meshes.is_empty());
            sight.show_tile(scene, &mut self.kit, tile, has_street, self.walls.is_full());
        }
        for street in self.streets.values_mut() {
            sight.show_street(scene, &mut self.kit, street);
        }
        true
    }

    /// Пересчитать видимость при следующем взгляде.
    pub fn refresh(&mut self) {
        self.visibility.forget();
    }

    /// На какое расстояние вокруг игрока город уже без дыр.
    pub fn loaded_distance(&self, graphics: &Graphics, moment: &StreamMoment<'_>) -> f64 {
        loaded_distance(&moment.scene(graphics), &|job| self.has(job))
    }

    /// Все ли плитки вокруг точки собраны.
    pub fn is_ready_around(&self, x: f64, y: f64, [far, near]: [f64; 2]) -> bool {
        are_tiles_ready(&|job| self.has(job), x, y, far, near)
    }
}

/// Полный шейдер стен и земли вместо лёгкого.
impl Town {
    fn full_walls(graphics: &Graphics) -> &'static str {
        if graphics.level() > 0 { "" } else { FAST_WALLS }
    }

    /// Стены уже рисуются тем шейдером, который нужен этому уровню качества.
    pub fn has_right_walls(&self, graphics: &Graphics) -> bool {
        self.walls == WallShader(Some(Self::full_walls(graphics)))
    }

    /// Полный материал стен: пусть соберётся заранее. Лишний надо отдать через `Materials::release`.
    pub fn full_wall_material(&self, scene: &mut Scene) -> MaterialKey {
        let options = MaterialOptions::with_defines(Self::full_walls(&scene.graphics));
        scene.materials.acquire(&mut scene.store, WALL_VERT, WALL_FRAG, &Uniforms::new(), &options)
    }

    /// Переводит стены на полный шейдер. Прежний остаётся для дали.
    pub fn upgrade_walls(&mut self, scene: &mut Scene) {
        self.walls = WallShader(Some(Self::full_walls(&scene.graphics)));
        for wall in self.tiles.values().filter_map(|tile| tile.look.wall) {
            let main = self.full_wall_material(scene);
            let mesh = &mut scene.meshes[wall];
            let old = mesh.alternate.replace(std::mem::replace(&mut mesh.main, main));
            mesh.is_swapped = false;
            if let Some(old) = old {
                scene.materials.release(&mut scene.store, old);
            }
        }
        self.version += 1;
    }

    /// Земля с подробным покрытием. Зовут один раз, когда город открылся.
    pub fn upgrade_ground(scene: &mut Scene) {
        scene.materials.swap_defines(&mut scene.store, GENERIC_VERT, GENERIC_FRAG, WET_GROUND_DEFINE, "#define WETR\n");
    }
}
