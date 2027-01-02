pub mod ice_fishers;
pub mod stair_sitters;
pub mod tile_sitters;

use std::collections::HashMap;
use std::f64::consts::PI;

use render::instances::DynamicInstances;
use render::scene::Scene;
use render::water::Sea;
use shared::city::TILE_SIZE;
use shared::js::{cos, sin};
use shared::math::Vec3;

use super::crowd::person::{People, Person, PersonId};
use super::street::StreetWorld;
use crate::water::NORMAL_WATER_LEVEL;
use ice_fishers::{ice_fisher_gear, ice_fishers_near};
use stair_sitters::stair_sitters_near;
use tile_sitters::{SittingTile, TileSitters};

/// Больше сидящих сразу не показываем.
const SITTER_LIMIT: usize = 24;

/// Стул, который можно опрокинуть: плитка и номер вещи в ней.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chair {
    pub tile: usize,
    pub index: usize,
}

/// Ребёнок, который бегает по площадке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Child {
    pub center: [f64; 2],
    pub index: usize,
}

/// Человек на своём месте: сидящий, рыбак на льду или ребёнок на площадке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sitter {
    pub id: PersonId,
    /// Показывать, когда доля людей на улице выше: от 0 до 1.
    pub threshold: f64,
    pub is_in_cafe: bool,
    pub chair: Option<Chair>,
    pub child: Option<Child>,
}

impl Sitter {
    fn new(people: &mut People, person: Person, threshold: f64) -> Self {
        Self { id: people.add(person), threshold, is_in_cafe: false, chair: None, child: None }
    }
}

/// Погода глазами сидящих, каждая часть от 0 до 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SittingWeather {
    pub winter: f64,
    pub wetness: f64,
    pub night: f64,
}

impl SittingWeather {
    fn is_winter(&self) -> bool {
        self.winter > 0.4
    }

    fn is_bad(&self) -> bool {
        self.is_winter() || self.wetness > 0.25
    }
}

/// Кадр глазами сидящих.
pub struct SittersMoment<'a> {
    pub world: &'a dyn StreetWorld,
    pub sea: &'a Sea,
    /// Подробные плитки вокруг игрока.
    pub tiles: &'a [SittingTile<'a>],
    /// Меняется, когда плитки загрузились или ушли.
    pub tiles_version: u64,
    /// Спуски к воде у плитки с этой точкой: по четыре числа, место и направление.
    pub water_stairs: &'a dyn Fn(f64, f64) -> Option<&'a [f32]>,
    /// Стул стоит на месте, а не опрокинут.
    pub is_chair_home: &'a dyn Fn(Chair) -> bool,
    pub weather: SittingWeather,
    pub water_level: f64,
    pub player: [f64; 2],
    pub now: f64,
    /// Время с запуска, мс.
    pub clock: f64,
}

/// Столы, лавки и стулья вокруг: пешеходы их обходят.
#[derive(Clone, Debug, Default)]
pub struct Obstacles {
    list: Vec<[f64; 3]>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl Obstacles {
    fn cell(x: f64, y: f64) -> (i32, i32) {
        ((x / 1.5).floor() as i32, (y / 1.5).floor() as i32)
    }

    fn set(&mut self, list: Vec<[f64; 3]>) {
        self.cells.clear();
        for (i, &[x, y, _]) in list.iter().enumerate() {
            self.cells.entry(Self::cell(x, y)).or_default().push(i);
        }
        self.list = list;
    }

    /// Центр и радиус каждого.
    pub fn list(&self) -> &[[f64; 3]] {
        &self.list
    }

    pub fn is_free(&self, x: f64, y: f64) -> bool {
        let (cell_x, cell_y) = Self::cell(x, y);
        let near = (-1..2).flat_map(|dx| (-1..2).map(move |dy| (cell_x + dx, cell_y + dy)));
        !near.filter_map(|cell| self.cells.get(&cell)).flatten().any(|&i| {
            let [center_x, center_y, radius] = self.list[i];
            (center_x - x).abs() < radius + 0.35 && (center_y - y).abs() < radius + 0.35
        })
    }
}

/// Где и при какой погоде искали сидящих на лестницах.
#[derive(Clone, Copy, Debug, PartialEq)]
struct StairsSearch {
    player: [f64; 2],
    version: u64,
    is_winter: bool,
}

/// Сидящие вокруг игрока.
#[derive(Clone, Debug, Default)]
pub struct Sitters {
    tiles: HashMap<usize, TileSitters>,
    /// Плитки, по которым собирали: версия и зима ли была.
    collected: Option<(u64, bool)>,
    collected_at: f64,
    all: Vec<Sitter>,
    on_stairs: Vec<Sitter>,
    on_ice: Vec<Sitter>,
    search: Option<StairsSearch>,
    picked_at: f64,
    shown: Vec<Sitter>,
    pub obstacles: Obstacles,
}

fn forget(people: &mut People, sitters: impl IntoIterator<Item = Sitter>) {
    for sitter in sitters {
        people.remove(sitter.id);
    }
}

impl Sitters {
    /// Кого показать в этом кадре, от ближних к дальним.
    pub fn shown(&self) -> &[Sitter] {
        &self.shown
    }

    fn collect(&mut self, people: &mut People, moment: &SittersMoment<'_>) {
        let is_winter = moment.weather.is_winter();
        let state = (moment.tiles_version, is_winter);
        if self.collected == Some(state) || (moment.clock - self.collected_at).abs() < 500.0 {
            return;
        }
        self.collected_at = moment.clock;
        self.collected = Some(state);
        let mut known = std::mem::take(&mut self.tiles);
        let mut obstacles = Vec::new();
        self.all.clear();
        for tile in moment.tiles {
            let sitters = match known.remove(&tile.index) {
                Some(sitters) if sitters.fits(tile, is_winter) => sitters,
                outdated => {
                    forget(people, outdated.into_iter().flat_map(|tile| tile.sitters));
                    TileSitters::collect(people, tile, is_winter)
                }
            };
            self.all.extend(&sitters.sitters);
            obstacles.extend(&sitters.obstacles);
            self.tiles.insert(tile.index, sitters);
        }
        forget(people, known.into_values().flat_map(|tile| tile.sitters));
        self.obstacles.set(obstacles);
        self.picked_at = 0.0;
    }

    /// Ищет места на лестницах и на льду, когда игрок отошёл или сменилась погода.
    fn search_stairs(&mut self, people: &mut People, moment: &SittersMoment<'_>) {
        let [x, y] = moment.player;
        let is_winter = moment.weather.is_winter();
        let version = self.collected.map_or(0, |(version, _)| version);
        let is_fresh = self.search.is_some_and(|search| {
            let [last_x, last_y] = search.player;
            (x - last_x).abs() + (y - last_y).abs() <= 25.0 && (search.version, search.is_winter) == (version, is_winter)
        });
        if is_fresh {
            return;
        }
        self.search = Some(StairsSearch { player: moment.player, version, is_winter });
        let around = (-1..2).flat_map(|row| (-1..2).map(move |column| [f64::from(column), f64::from(row)]));
        let stairs = around.filter_map(|[column, row]| (moment.water_stairs)(x + column * TILE_SIZE, y + row * TILE_SIZE));
        let stairs: Vec<&[f32]> = stairs.collect();
        forget(people, self.on_stairs.drain(..));
        forget(people, self.on_ice.drain(..));
        self.on_stairs = stair_sitters_near(people, moment.player, &stairs);
        if is_winter {
            self.on_ice = ice_fishers_near(people, moment.player, NORMAL_WATER_LEVEL, moment.world, moment.sea);
        }
    }

    fn pick(&mut self, people: &mut People, moment: &SittersMoment<'_>) {
        if (moment.now - self.picked_at).abs() < 0.6 {
            return;
        }
        self.picked_at = moment.now;
        self.search_stairs(people, moment);
        let is_bad = moment.weather.is_bad();
        let weather_share = if is_bad { 0.15 } else { 1.0 };
        let night_share = if moment.weather.night > 0.5 { 0.3 } else { 1.0 };
        let is_flooded = moment.water_level > -0.2;
        let on_stairs: &[Sitter] = if is_flooded || is_bad { &[] } else { &self.on_stairs };
        let on_ice: &[Sitter] = if is_flooded { &[] } else { &self.on_ice };
        let [player_x, player_y] = moment.player;
        let offset = |sitter: &Sitter| {
            people.get(sitter.id).map_or([f64::INFINITY; 2], |person| {
                let (dx, dy) = (person.x - player_x, person.y - player_y);
                [dx * dx, dy * dy]
            })
        };
        let all = self.all.iter().chain(on_stairs).chain(on_ice).filter(|sitter| {
            let is_on_ice = people.get(sitter.id).is_some_and(|person| person.is_ice_fisher);
            let [dx_sq, dy_sq] = offset(sitter);
            sitter.threshold < if is_on_ice { 1.0 } else { weather_share } * night_share
                && sitter.chair.is_none_or(|chair| (moment.is_chair_home)(chair))
                && !(sitter.is_in_cafe && is_bad)
                && dx_sq + dy_sq < if is_on_ice { 30000.0 } else { 12000.0 }
        });
        let mut shown: Vec<(f64, usize, Sitter)> = all
            .enumerate()
            .map(|(order, sitter)| {
                let [dx_sq, dy_sq] = offset(sitter);
                // дети, вставшие в одну точку, из-за округления шли то по порядку, то наоборот
                let is_backwards = dx_sq + dy_sq - dx_sq - dy_sq < 0.0;
                (dx_sq + dy_sq, if is_backwards { usize::MAX - order } else { order }, *sitter)
            })
            .collect();
        shown.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        shown.truncate(SITTER_LIMIT);
        self.shown = shown.into_iter().map(|(.., sitter)| sitter).collect();
    }

    /// Собирает и выбирает видимых сидящих, рыбаков и детей, двигает детей.
    pub fn step(&mut self, people: &mut People, moment: &SittersMoment<'_>) {
        self.collect(people, moment);
        self.pick(people, moment);
        for sitter in &self.shown {
            let (Some(child), Some(person)) = (sitter.child, people.get_mut(sitter.id)) else { continue };
            let index = child.index as f64;
            let turn = if child.index % 2 == 1 { -1.0 } else { 1.0 };
            let angle = moment.now * (turn * 0.34) + index * 2.1 + person.seed * 6.0;
            let radius = 5.4 + index * 0.7 + 0.5 * sin(moment.now * 0.7 + index * 3.0);
            person.x = child.center[0] + sin(angle) * radius;
            person.y = child.center[1] + cos(angle) * radius;
            person.yaw = Some(angle + (turn * PI) / 2.0);
        }
    }

    /// Снасти показанных рыбаков: место в сцене и поворот.
    pub fn gear_places(&self, people: &People, origin: [f64; 2]) -> Vec<[f64; 4]> {
        let fishers = self.shown.iter().filter_map(|sitter| people.get(sitter.id)).filter(|person| person.is_ice_fisher);
        fishers.map(|person| [person.x - origin[0], person.z + 0.31, -(person.y - origin[1]), PI - person.heading()]).collect()
    }
}

/// Снасти рыбаков в сцене.
#[derive(Debug, Default)]
pub struct IceGearScreen {
    instances: Option<DynamicInstances>,
}

impl IceGearScreen {
    pub fn show(&mut self, scene: &mut Scene, sitters: &Sitters, people: &People, origin: [f64; 2]) {
        let places = sitters.gear_places(people, origin);
        if places.is_empty() && self.instances.is_none() {
            return;
        }
        let instances = self.instances.get_or_insert_with(|| DynamicInstances::of_prop(scene, &ice_fisher_gear(), SITTER_LIMIT));
        scene.meshes[instances.mesh].is_on = !places.is_empty();
        instances.set_count(scene, places.len());
        if !places.is_empty() {
            let numbers: Vec<f32> = places.as_flattened().iter().map(|&number| number as f32).collect();
            instances.places.write(0, &numbers);
            instances.params.write(0, &[1f32, 1.0, 1.0, 0.5].repeat(places.len()));
            instances.origin.set(Vec3::new(origin[0], 0.0, -origin[1]));
        }
    }
}
