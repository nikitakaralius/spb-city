//! Вся зелень в сцене: плоские деревья вдали, объёмные вокруг игрока, кусты, цветы и листопад.

use city::tiles::Plant;
use gpu::scene::{PixelFormat, Pixels, Sampling, TargetKey, Texture, Uniform, Uniforms};
use indexmap::IndexMap;
use render::frame_view::{FrameView, PlayerMode};
use render::meshes::MeshKey;
use render::new_year::{Branch, TreeTile};
use render::scene::Scene;
use render::settings::Setting;
use render::stage::Stage;
use shared::js;
use shared::math::{Sphere, Vec2, Vec3, Vec4};

use super::atlas::ImpostorAtlas;
use super::culling::{PlantCulling, PlantModel};
use super::impostors::{add_tile_impostors, plant_trees};
use super::layout::{GreenLand, GreenTile, LayoutView, PlantLayout, tile_distance};
use super::leaves::add_falling_leaves;
use super::plants::PlantKind;
use super::trees::{TREE_SPECIES, build_tree};
use crate::town::{TileGuest, TownTile};

/// Общие значения шейдеров деревьев.
#[derive(Debug)]
struct TreeUniforms {
    shadow_quality: Uniform,
    /// середина круга подробных деревьев и доля его переезда
    center: Uniform,
    previous_center: Uniform,
    leaves: Uniform,
    distances: Uniform,
    is_smooth: Uniform,
}

impl TreeUniforms {
    fn new() -> Self {
        Self {
            shadow_quality: Uniform::new(1.0),
            center: Uniform::new(Vec4::new(0.0, 0.0, 0.0, 1.0)),
            previous_center: Uniform::new(Vec3::ZERO),
            leaves: Uniform::new(None),
            distances: Uniform::new(Vec3::new(30.0, 70.0, 1500.0)),
            is_smooth: Uniform::new(0.0),
        }
    }

    /// Всё, кроме картинки листьев: плоским деревьям она не нужна.
    fn common(&self) -> Uniforms {
        Uniforms::new()
            .with_shared("uLr", &self.distances)
            .with_shared("uShm", &self.shadow_quality)
            .with_shared("uAn", &self.center)
            .with_shared("uAp", &self.previous_center)
            .with_shared("uMs", &self.is_smooth)
    }
}

/// Один шаг зелени.
pub struct GreenMoment<'a> {
    pub view: &'a FrameView,
    pub land: &'a dyn GreenLand,
    /// Миллисекунды от начала игры.
    pub now: f64,
    /// Картинка кадра сглаживается четырьмя точками.
    pub is_smooth: bool,
}

impl TileGuest for Greenery {
    fn settle(&mut self, scene: &mut Scene, tile: &TownTile) {
        self.add_tile(scene, tile.index, tile.origin, &tile.plants);
    }

    fn leave(&mut self, tile: usize) {
        self.remove_tile(tile);
    }
}

/// Деревья, кусты, изгороди, плющ, клумбы и листопад.
pub struct Greenery {
    models: Vec<PlantModel>,
    /// середина и радиус кроны каждой породы
    spheres: Vec<[f64; 2]>,
    branches: Vec<Vec<Branch>>,
    uniforms: TreeUniforms,
    /// начало координат объёмных растений
    origin: Uniform,
    plant_uniforms: Uniforms,
    impostor_uniforms: Uniforms,
    atlas: ImpostorAtlas,
    tiles: IndexMap<usize, GreenTile>,
    layout: PlantLayout,
    culling: PlantCulling,
    leaves: Option<MeshKey>,
}

impl Greenery {
    /// is_narrow: окно уже 900 точек.
    pub fn new(scene: &mut Scene, is_narrow: bool) -> Self {
        let trees: Vec<_> = (0..TREE_SPECIES).map(build_tree).collect();
        let spheres: Vec<_> = trees.iter().map(|tree| tree.sphere).collect();
        let (meshes, branches): (Vec<_>, Vec<_>) = trees.into_iter().map(|tree| (tree.mesh, tree.branches)).unzip();
        let models: Vec<_> = meshes.into_iter().chain(PlantKind::ALL.map(PlantKind::build)).map(PlantModel::new).collect();
        let uniforms = TreeUniforms::new();
        let tree_uniforms = uniforms.common().with_shared("uTa", &uniforms.leaves);
        let is_small = scene.graphics.device.is_mobile || (scene.graphics.level() < 1 && is_narrow);
        let atlas = ImpostorAtlas::new(scene, &models, &tree_uniforms, is_small);
        let origin = Uniform::new(Vec3::ZERO);
        let crowns: Vec<Vec2> = spheres.iter().map(|&[center, radius]| Vec2::new(center, radius)).collect();
        Self {
            models,
            spheres,
            branches,
            plant_uniforms: tree_uniforms.with_shared("uO", &origin),
            impostor_uniforms: uniforms.common().with_shared("uTi", &atlas.picture).with("uSp", crowns),
            uniforms,
            origin,
            atlas,
            tiles: IndexMap::new(),
            layout: PlantLayout::new(),
            culling: PlantCulling::new(),
            leaves: None,
        }
    }

    /// Ставит деревья плитки. Сетка плоских деревьев достаётся плитке: убирает её тоже плитка.
    pub fn add_tile(&mut self, scene: &mut Scene, tile: usize, origin: [f64; 2], plants: &[Plant]) -> Option<MeshKey> {
        if plants.is_empty() {
            return None;
        }
        let (places, params) = plant_trees(plants, origin);
        let impostor = add_tile_impostors(scene, &places, &params, origin, &self.impostor_uniforms);
        self.tiles.insert(tile, GreenTile { origin, places, params, plants: None, impostor });
        Some(impostor)
    }

    /// Плитку убрали. Её сетки уже не трогает.
    pub fn remove_tile(&mut self, tile: usize) {
        self.tiles.shift_remove(&tile);
    }

    /// Картинка листьев, которую рисует `city::props::build_foliage_atlas`.
    pub fn set_leaves(&mut self, scene: &mut Scene, side: u32, rgba: Vec<u8>) {
        if let Some(old) = self.uniforms.leaves.texture() {
            scene.store.remove_texture(old);
        }
        let texture = Texture::new(side, side, PixelFormat::Rgba8, Pixels::Bytes(rgba))
            .with_sampling(Sampling::SMOOTH.with_anisotropy(4))
            .with_mips()
            .freed_after_upload();
        self.uniforms.leaves.set(scene.store.add_texture(texture));
    }

    /// Снимает плоские деревья, если ещё не снимал. Зовут под заставкой, после [`Greenery::set_leaves`].
    pub fn warm(&mut self, stage: &mut Stage) {
        self.atlas.warm(&mut stage.renderer, &stage.scene.store);
        if !self.atlas.is_baked() {
            self.bake(stage);
        }
    }

    fn bake(&mut self, stage: &mut Stage) {
        if self.uniforms.leaves.texture().is_none() {
            return;
        }
        let is_winter = stage.scene.shared.winter.number() > 0.5;
        self.atlas.bake(stage, &self.spheres, &self.uniforms.distances, is_winter);
        self.layout.forget();
    }

    /// Шаг до рисования теней: зима на снимках, листопад и раскладка вокруг игрока.
    pub fn step(&mut self, stage: &mut Stage, moment: &GreenMoment) {
        self.step_leaves(&mut stage.scene, moment.view);
        self.uniforms.is_smooth.set(moment.is_smooth);
        self.uniforms.shadow_quality.set(js::min(1.0, stage.scene.shared.shadow_quality.number()));
        if !self.atlas.is_for(stage.scene.shared.winter.number() > 0.5) {
            self.bake(stage);
        }
        self.lay_out(&mut stage.scene, moment);
    }

    fn step_leaves(&mut self, scene: &mut Scene, view: &FrameView) {
        let autumn = scene.shared.autumn.number();
        if self.leaves.is_none() && autumn > 0.02 {
            self.leaves = Some(add_falling_leaves(scene));
        }
        if let Some(leaves) = self.leaves {
            let is_near_ground = !matches!(view.mode, PlayerMode::Metro | PlayerMode::Intro) && view.eye_height < 12.0;
            scene.meshes[leaves].is_on = is_near_ground && autumn > 0.35;
        }
    }

    /// Раскладывает растения вокруг игрока. Видеокарта не нужна.
    pub fn lay_out(&mut self, scene: &mut Scene, moment: &GreenMoment) {
        let GreenMoment { view, land, now, .. } = *moment;
        let quality = if scene.graphics.is_light_desktop() { 0 } else { scene.graphics.settings[Setting::Trees] as usize };
        let place = LayoutView {
            at: [view.x, view.y],
            altitude: js::max(0.0, view.eye_height),
            quality: quality.min(2),
            tiles_version: scene.tiles.version,
            now,
        };
        self.uniforms.distances.set(Vec3::from(place.distances()));
        self.culling.set_eye(Vec3::new(view.x, view.camera_height, -view.y));
        let tiles = &scene.tiles.city;
        let has_changed =
            self.layout.step(&place, &mut self.tiles, land, |tile| tiles.get(&(tile as i32)).is_some_and(|tile| tile.is_ready));
        let center = self.layout.center();
        self.uniforms.center.set(Vec4::new(center.x, center.y, center.z, self.layout.progress));
        self.uniforms.previous_center.set(self.layout.previous);
        if !has_changed {
            return;
        }
        let has_atlas = self.atlas.picture.texture().is_some();
        let [_, far, farthest] = place.distances();
        for tile in self.tiles.values() {
            if let Some(mesh) = scene.meshes.get_mut(tile.impostor) {
                mesh.is_on = has_atlas && tile_distance(tile, &place) < farthest;
            }
        }
        let origin = self.layout.origin;
        self.origin.set(Vec3::new(origin[0], 0.0, -origin[1]));
        let sphere = Sphere { center: Vec3::new(view.x, 6.0, -view.y), radius: far + 24.0 };
        self.culling.show(scene, &self.models, &self.plant_uniforms, origin, &mut self.layout.buckets, sphere);
    }

    /// Деревья всех плиток: для новогодних гирлянд.
    pub fn trees(&self) -> Vec<TreeTile<'_>> {
        let tiles = self.tiles.values();
        tiles.map(|tile| TreeTile { origin: tile.origin, places: tile.places.as_flattened(), looks: tile.params.as_flattened() }).collect()
    }

    /// Ветки породы на дереве высотой 10 м.
    pub fn branches(&self, species: usize) -> &[Branch] {
        &self.branches[species]
    }

    /// Значения шейдеров объёмных растений.
    pub fn plant_uniforms(&self) -> &Uniforms {
        &self.plant_uniforms
    }

    /// Картинка с плоскими деревьями; пусто, пока не снята.
    pub fn impostor_atlas(&self) -> &Uniform {
        &self.atlas.picture
    }

    pub fn atlas_target(&self) -> Option<TargetKey> {
        self.atlas.target
    }
}
