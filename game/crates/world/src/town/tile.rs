use city::landmarks::outer_landmarks::moscow_square::Plant;
use city::tiles::{Instance, StreetModel};
use gpu::scene::{TextureKey, Uniform};
use render::meshes::MeshKey;
use render::scene::Scene;
use render::tiles::{DrawnTile, TileLayer};
use shared::city::TILE_SIZE;
use shared::math::Vec3;
use std::cell::OnceCell;
use std::sync::Arc;

use super::kit::TownKit;
use super::levels::{LevelGroup, LevelSight};
use super::near_cornices::NearCornices;
use crate::people::crowd::person::YardPath;
use crate::physics::loose::PropTile;
use crate::player::TileShape;

const HALF: f64 = TILE_SIZE / 2.0;
/// Ниже этого плитку не считаем, даже если она пустая.
const LOWEST_TOP: f64 = 90.0;

/// Препятствие на крыше: труба, антенна, слуховое окно. Место от угла плитки на восток и на юг.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofObstacle {
    pub at: [f64; 2],
    pub angle: f64,
    pub half: [f64; 2],
    pub top: f64,
}

/// Крыши плитки, по которым ходят. Числа сетки: шаг 5 см от угла плитки.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoofMesh {
    pub positions: Vec<i16>,
    pub normals: Vec<i8>,
    pub indices: Vec<u32>,
}

/// Дома, крыши, земля, фонари. Сетки рисует сцена, здесь то, что о плитке знает игра.
#[derive(Debug)]
pub struct TownTile {
    pub index: usize,
    /// Своё число у каждой приехавшей плитки.
    pub arrival: u64,
    pub origin: [f64; 2],
    pub top: f64,
    /// По пять чисел: место, угол вместе с шириной дороги, вид.
    pub lamps: Vec<f32>,
    /// По четыре числа: место на карте и куда от спуска вода.
    pub water_stairs: Vec<f32>,
    pub plants: Vec<Plant>,
    pub obstacles: Vec<RoofObstacle>,
    pub roofs: Option<RoofMesh>,
    /// Плитка глазами игрока: разбирается, когда к ней подошли.
    pub(super) shape: OnceCell<TileShape>,
    pub(super) look: TileLook,
}

/// Какие сетки плитки прячутся по расстоянию.
#[derive(Debug, Default)]
pub(super) struct TileLook {
    pub wall: Option<MeshKey>,
    pub cornice: Option<MeshKey>,
    pub near_cornices: Option<NearCornices>,
    pub roof: Option<MeshKey>,
    pub land: Option<MeshKey>,
    pub chimneys: Option<MeshKey>,
    pub short_range: Vec<MeshKey>,
    pub props: TileProps,
}

/// Общее у обоих слоёв: предметы с уровнями подробности и рисунки.
#[derive(Debug, Default)]
pub(super) struct TileProps {
    pub groups: Vec<LevelGroup>,
    pub pictures: Vec<TextureKey>,
}

/// Дворы, вывески и предметы плитки рядом с игроком.
#[derive(Debug)]
pub struct TownStreet {
    pub index: usize,
    pub arrival: u64,
    pub origin: [f64; 2],
    /// Клетки 20 на 20 см, занятые на высоте пешехода; нечётные зимой не мешают.
    pub solid_cells: Option<Vec<u32>>,
    /// Вазоны: точка, высота, размер, случайное число.
    pub vases: Vec<[f64; 5]>,
    /// Газоны: бит на точку, 1024 на 1024, строки с севера на юг.
    pub lawns: Vec<u8>,
    /// Предметы, которые можно сдвинуть, и стоящие машины.
    pub props: PropTile,
    /// Те же предметы числами: вид, место, поворот, жребий.
    pub loose: Vec<f32>,
    /// Стулья кафе: место, высота, поворот.
    pub seats: Vec<f32>,
    /// По семь чисел на огонь стены.
    pub lights: Vec<f32>,
    /// Готовые модели улицы: по восемь чисел, место, поворот, размеры, жребий.
    pub models: Vec<(StreetModel, Vec<f32>)>,
    pub yards: Vec<Arc<YardPath>>,
    pub(super) look: StreetLook,
}

#[derive(Debug, Default)]
pub(super) struct StreetLook {
    /// Сетки со своей дальностью.
    pub limited: Vec<LimitedMesh>,
    pub props: TileProps,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct LimitedMesh {
    pub key: MeshKey,
    pub reach: f64,
    pub is_snow: bool,
}

impl TownStreet {
    /// Предметы одной модели, по восемь чисел.
    pub fn models_of(&self, model: StreetModel) -> &[f32] {
        self.models.iter().find(|(known, _)| *known == model).map_or(&[], |(_, items)| items)
    }
}

pub(super) fn pack_instance(Instance { at, angle, scale, extra }: &Instance) -> [f32; 8] {
    [at[0], at[1], at[2], *angle, scale[0], scale[1], scale[2], *extra].map(|number| number as f32)
}

pub(super) fn tile_origin([x, y]: [f64; 2]) -> Uniform {
    Uniform::new(Vec3::new(x, 0.0, -y))
}

/// Отдаёт готовые сетки сцене. Плитка видна, когда они доедут до видеокарты.
pub(super) fn show_tile(scene: &mut Scene, layer: TileLayer, tile: usize, drawn: DrawnTile, has_groups: bool) {
    let half = drawn.top.max(LOWEST_TOP) / 2.0 + 10.0;
    let [x, y] = drawn.origin;
    let cull_box = (!drawn.meshes.is_empty() || has_groups).then_some([x + HALF, half - 15.0, -y - HALF, half + 15.0]);
    let number = tile as i32;
    scene.tiles.layer(layer).insert(number, DrawnTile { cull_box, ..drawn });
    scene.tiles.await_upload(layer, number);
}

impl TileProps {
    pub fn update(&mut self, scene: &mut Scene, kit: &mut TownKit, layer: TileLayer, tile: usize, sight: &LevelSight) {
        if self.groups.is_empty() {
            return;
        }
        let number = tile as i32;
        let Some(drawn) = scene.tiles.layer(layer).get_mut(&number) else { return };
        let mut meshes = std::mem::take(&mut drawn.meshes);
        for group in &mut self.groups {
            group.update(scene, kit, &mut meshes, sight);
        }
        if let Some(drawn) = scene.tiles.layer(layer).get_mut(&number) {
            drawn.meshes = meshes;
        }
    }

    pub fn forget(&mut self) {
        self.groups.iter_mut().for_each(LevelGroup::forget);
    }

    fn free(self, scene: &mut Scene) {
        for picture in self.pictures {
            scene.store.remove_texture(picture);
        }
    }
}

/// Убирает плитку со всеми её сетками и рисунками.
pub(super) fn drop_tile(scene: &mut Scene, layer: TileLayer, tile: usize, props: TileProps) {
    let Some(drawn) = scene.tiles.layer(layer).shift_remove(&(tile as i32)) else { return };
    for mesh in drawn.meshes {
        scene.drop_mesh(mesh);
    }
    props.free(scene);
}
