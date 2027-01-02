use super::materials::WaterMaterials;
use super::panorama::{FACE_HEIGHT, FACE_WIDTH, FACES, Panorama, PanoramaFrame, PanoramaShot};
use super::sea_mesh::sea_mesh;
use super::shaders::{water_fragment, water_vertex};
use super::ship_wakes::ShipWakes;
use super::shore_map::{PierWake, ShoreMap, WaterBoxes};
use super::uniforms::WaterUniforms;
use super::{Sea, WaterViewer};
use crate::materials::MaterialOptions;
use crate::meshes::MeshKey;
use crate::scene::Scene;
use crate::shared_uniforms::SharedUniforms;
use crate::workshop::Workshop;
use gpu::scene::{DepthKind, Geometry, NodeKey, PixelFormat, Sampling, Store, TargetKey, TargetOptions};
use gpu::shaders::engine::page::shaders::lite::LITE_WATER_FRAG;
use shared::city::City;
use shared::js;
use shared::math::Vec3;
use std::f64::consts::PI;

const HALF_FLOAT: TargetOptions = TargetOptions {
    format: PixelFormat::Rgba16F,
    sampling: Sampling::LINEAR,
    depth: DepthKind::None,
    is_smooth: false,
    has_mips: false,
    shape: gpu::scene::Shape::Flat,
};

/// Чем вода рисует и что о городе знает.
pub struct WaterStage<'a> {
    pub workshop: &'a mut dyn Workshop,
    pub store: &'a mut Store,
    pub sea: &'a Sea,
    pub city: &'a City,
    pub boxes: &'a dyn WaterBoxes,
}

/// Кадр глазами воды.
#[derive(Clone, Copy, Debug)]
pub struct WaterFrame {
    pub viewer: WaterViewer,
    /// настройка «Волны»: 0, 1 или 2
    pub detail: usize,
    /// угол обзора по высоте в градусах
    pub fov: f64,
    /// высота картинки в точках
    pub picture_height: f64,
}

/// Поверхность воды: сетка вокруг игрока, рябь, берега, следы и отражения.
#[derive(Debug)]
pub struct WaterSurface {
    pub uniforms: WaterUniforms,
    pub wakes: ShipWakes,
    panorama: Panorama,
    materials: WaterMaterials,
    shore: ShoreMap,
    is_ready: bool,
    ripples: Option<TargetKey>,
    detail: usize,
    segments: [usize; 3],
    /// круговая картинка берега и она же размытая
    faces: Option<[TargetKey; 2]>,
    blurred_mirror: Option<TargetKey>,
}

impl WaterSurface {
    /// has_oblique_cut: отражение снизу режет косая плоскость, а не шейдер.
    pub fn new(store: &mut Store, shared: &SharedUniforms, is_mobile: bool, has_oblique_cut: bool) -> Self {
        let uniforms = WaterUniforms::new(store, shared);
        let materials = WaterMaterials::new(store, shared, &uniforms);
        Self {
            wakes: ShipWakes::new(store, materials.wakes, is_mobile),
            shore: ShoreMap::new(store, materials.shore),
            panorama: Panorama::new(is_mobile, has_oblique_cut),
            uniforms,
            materials,
            is_ready: false,
            ripples: None,
            detail: 0,
            segments: [if is_mobile { 52 } else { 72 }, 128, 220],
            faces: None,
            blurred_mirror: None,
        }
    }

    /// Сетка воды для нынешней подробности.
    pub fn mesh(&self) -> Geometry {
        sea_mesh(self.segments[self.detail])
    }

    /// Добавляет воду в сцену: после города, но до неба.
    pub fn add_mesh(&self, scene: &mut Scene) -> MeshKey {
        let geometry = scene.store.add_geometry(self.mesh());
        scene.materials.add_lite(water_fragment(), LITE_WATER_FRAG);
        let options = MaterialOptions { casts_shadow: false, render_order: 0.5, ..MaterialOptions::default() };
        let water = scene.add_mesh(geometry, (water_vertex(), water_fragment()), self.uniforms.all(), &options);
        scene.water = Some(water);
        water
    }

    /// Следы течения за опорами мостов рядом с игроком.
    pub fn pier_wakes(&self) -> &[PierWake] {
        &self.shore.pier_wakes
    }

    /// Круги на воде и то, за какими опорами бурлит.
    pub fn split(&mut self) -> (&mut ShipWakes, &[PierWake]) {
        (&mut self.wakes, &self.shore.pier_wakes)
    }

    /// Шейдеры собраны, вода рисует свои картинки.
    pub fn is_ready(&self) -> bool {
        self.is_ready
    }

    fn check_ready(&mut self, stage: &mut WaterStage) -> bool {
        self.is_ready = self.is_ready || self.materials.are_ready(stage.workshop, stage.store);
        self.is_ready
    }

    /// Рисует карту берегов, пока экран закрыт. false: шейдеры ещё не собрались.
    pub fn prepare_shore(&mut self, stage: &mut WaterStage, viewer: &WaterViewer) -> bool {
        if self.check_ready(stage) {
            self.shore.step(stage, &self.uniforms, viewer);
        }
        self.is_ready
    }

    fn set_detail(&mut self, store: &mut Store, mesh: NodeKey, detail: usize) {
        if self.detail == detail {
            return;
        }
        self.detail = detail;
        let old = store[mesh].geometry();
        let geometry = store.add_geometry(self.mesh());
        store[mesh].set_geometry(geometry);
        old.map(|old| store.remove_geometry(old));
    }

    /// Обновляет картинки воды. mesh: узел её сетки.
    pub fn step(&mut self, stage: &mut WaterStage, mesh: NodeKey, frame: &WaterFrame) {
        if !self.check_ready(stage) {
            return;
        }
        self.set_detail(stage.store, mesh, frame.detail);
        self.uniforms.pixel_size.set(2.0 * js::tan(frame.fov * PI / 360.0) / frame.picture_height);
        if self.ripples.is_none() {
            let sampling = Sampling::SMOOTH.repeated().with_anisotropy(4);
            let target = stage.store.add_target(512, 512, TargetOptions { sampling, has_mips: true, ..TargetOptions::default() });
            stage.workshop.paint(stage.store, Some(self.materials.ripples), target, 0);
            self.uniforms.ripples.set(Some(stage.store[target].color));
            self.ripples = Some(target);
            return;
        }
        self.shore.step(stage, &self.uniforms, &frame.viewer);
        self.wakes.step(stage, &self.uniforms, &frame.viewer);
    }

    fn blur(&self, workshop: &mut dyn Workshop, store: &mut Store, from: TargetKey, to: TargetKey) {
        self.materials.blur_source.set(Some(store[from].color));
        workshop.paint(store, Some(self.materials.blur), to, 0);
    }

    /// Забирает свежее отражение и размывает его.
    pub fn take_mirror(&mut self, workshop: &mut dyn Workshop, store: &mut Store, picture: TargetKey) {
        if !self.is_ready {
            return;
        }
        let [width, height] = [store[picture].width(), store[picture].height()].map(|side| (side / 2).max(2));
        let blurred = *self.blurred_mirror.get_or_insert_with(|| store.add_target(width, height, HALF_FLOAT));
        if (store[blurred].width(), store[blurred].height()) != (width, height) {
            store.resize_target(blurred, width, height);
        }
        self.blur(workshop, store, picture, blurred);
        self.uniforms.mirror.set(Some(store[picture].color));
        self.uniforms.blurred_mirror.set(Some(store[blurred].color));
    }

    /// Решает, пора ли снять сторону света, и готовит под неё картинку и взгляд шейдеров. Саму сцену рисует вызывающий.
    pub fn aim_panorama(
        &mut self,
        store: &mut Store,
        shared: &SharedUniforms,
        frame: &PanoramaFrame,
        sea: &Sea,
        is_water: &dyn Fn(f64, f64) -> bool,
    ) -> Option<(PanoramaShot, TargetKey)> {
        let mut shot = self.panorama.choose(frame, sea, is_water)?;
        let with_depth = TargetOptions { depth: DepthKind::Buffer, ..HALF_FLOAT };
        let [target, _] = *self.faces.get_or_insert_with(|| {
            let width = FACE_WIDTH * FACES as u32;
            [store.add_target(width, FACE_HEIGHT, with_depth), store.add_target(width / 2, FACE_HEIGHT / 2, HALF_FLOAT)]
        });
        shot.load(shared);
        let picture = &mut store[target];
        (picture.viewport, picture.scissor, picture.is_scissored) = (shot.area(), shot.area(), true);
        Some((shot, target))
    }

    /// Сторона снята: возвращает взгляд игрока и размывает картинку.
    pub fn finish_panorama(&self, workshop: &mut dyn Workshop, store: &mut Store, shared: &SharedUniforms, shot: &PanoramaShot, eye: Vec3) {
        shot.unload(shared, eye);
        if let Some([sharp, blurred]) = self.faces {
            self.blur(workshop, store, sharp, blurred);
        }
    }

    /// Показывает круговую картинку в воде, если она уже есть, и гасит стороны, снятые далеко отсюда.
    pub fn show_panorama(&mut self, store: &Store, frame: &PanoramaFrame) {
        self.panorama.blend(frame, &self.uniforms);
        if let Some([sharp, blurred]) = self.faces {
            self.uniforms.mirror.set(Some(store[sharp].color));
            self.uniforms.blurred_mirror.set(Some(store[blurred].color));
        }
    }
}
