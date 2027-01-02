use crate::camera::Camera;
use crate::frame_view::FrameView;
use crate::pass::{Casters, Pass, PassKind};
use crate::scene::Scene;
use crate::shadows::{ShadowCanvas, ShadowSplit};
use gpu::draw::{OpaqueSort, Renderer};
use gpu::scene::{DepthKind, NodeKey, PixelFormat, Sampling, TargetKey, TargetOptions, View};
use shared::math::{Color, Mat4};

/// Сцена вместе с видеокартой.
pub struct Stage {
    pub renderer: Renderer,
    pub scene: Scene,
}

/// Непрозрачное без своего порядка: ближнее раньше, дальше по материалам.
const NEAR_FIRST: OpaqueSort =
    |a, b| a.render_order.total_cmp(&b.render_order).then(a.distance.total_cmp(&b.distance)).then(a.material_id.cmp(&b.material_id));

/// Сколько грузить за кадр: миллисекунды и байты.
struct Load {
    time: f64,
    bytes: usize,
}

const LOAD: Load = Load { time: 1.5, bytes: 1_200_000 };
/// Город закрыт заставкой или игрок ждёт переноса.
const URGENT_LOAD: Load = Load { time: 12., bytes: 64_000_000 };
/// После стольких байт смотрим на часы.
const PART_BYTES: usize = 3 << 16;

impl Stage {
    pub fn new(mut renderer: Renderer, scene: Scene) -> Self {
        renderer.opaque_sort = Some(NEAR_FIRST);
        Self { renderer, scene }
    }

    /// Отбирает и рисует сетки прохода в уже выбранную картинку. Матрица прохода берётся из `shared.to_screen`.
    pub fn draw_pass(&mut self, mut pass: Pass<'_>, view: &FrameView) {
        let drawn = self.scene.select(&mut pass, view);
        let mut nodes = if pass.kind == PassKind::Main { self.scene.prepass_nodes() } else { vec![] };
        nodes.extend(drawn.iter().map(|&key| self.scene.meshes[key].node));
        if pass.kind != PassKind::Shadow {
            nodes.extend(self.scene.extra_nodes());
        }
        self.render_nodes(&nodes, pass.view);
    }

    /// Рисует узлы в данном порядке.
    pub fn render_nodes(&mut self, nodes: &[NodeKey], view: &View) {
        let was_sorted = std::mem::replace(&mut self.renderer.sort_objects, false);
        self.renderer.render_list(&mut self.scene.store, nodes, view);
        self.renderer.sort_objects = was_sorted;
    }

    /// Отражение для лёгкого качества: памятники в нём грубее.
    pub fn draw_panorama(&mut self, pass: Pass<'_>, view: &FrameView) {
        let Scene { landmarks, store, meshes, .. } = &mut self.scene;
        for landmark in landmarks.iter() {
            if !landmark.show(store, meshes, landmark.level.max(2)) {
                landmark.show(store, meshes, landmark.level);
            }
        }
        self.draw_pass(pass, view);
        let Scene { landmarks, store, meshes, .. } = &mut self.scene;
        for landmark in landmarks.iter() {
            landmark.show(store, meshes, landmark.level);
        }
    }

    /// Отправляет в видеокарту новые сетки, пока не кончится время. now: миллисекунды.
    ///
    /// До этого сетку не рисуют: иначе она целиком загрузилась бы в кадре, где впервые попалась на глаза.
    /// is_urgent: место уже ждут, рисуем всё, что есть.
    pub fn send_meshes(&mut self, is_urgent: bool, mut now: impl FnMut() -> f64) {
        let Load { time, bytes } = if is_urgent { URGENT_LOAD } else { LOAD };
        let deadline = now() + time;
        let mut left = bytes;
        self.scene.is_hurried = is_urgent;
        if is_urgent {
            self.scene.meshes.hurry();
        }
        while left > 0 {
            let Some(next) = self.scene.next_to_send() else { return };
            let mut part = left.min(PART_BYTES);
            let whole = part;
            let is_sent = self.renderer.send_mesh(&mut self.scene.store, next.geometry, next.material, &mut part);
            left -= whole - part;
            if is_sent {
                self.scene.finish_sending();
            }
            if now() >= deadline {
                return;
            }
        }
    }

    /// Подгоняет картинку под окно. Возвращает её новый размер.
    pub fn resize(&mut self, width: f64, height: f64) -> (u32, u32) {
        let size = self.scene.graphics.frame_size(width, height);
        self.scene.size = size;
        self.renderer.set_size(size.0, size.1);
        size
    }

    /// Тени для этого кадра.
    pub fn shadow_canvas<'a>(&'a mut self, view: &'a FrameView) -> StageShadows<'a> {
        StageShadows { stage: self, view }
    }
}

/// Рисует тени настоящей сцены.
pub struct StageShadows<'a> {
    stage: &'a mut Stage,
    view: &'a FrameView,
}

impl ShadowCanvas for StageShadows<'_> {
    fn create_map(&mut self, size: u32, is_precise: bool) -> TargetKey {
        let store = &mut self.stage.scene.store;
        let format = if is_precise { PixelFormat::Depth24 } else { PixelFormat::Depth16 };
        let options = TargetOptions { format: PixelFormat::R8, depth: DepthKind::Texture(format), ..TargetOptions::default() };
        let map = store.add_target(size, size, options);
        if let Some(depth) = store[map].depth {
            store[depth].sampling = Sampling::LINEAR;
        }
        map
    }

    fn remove_map(&mut self, map: TargetKey) {
        self.stage.scene.store.remove_target(map);
    }

    fn clear(&mut self, map: TargetKey) {
        let Stage { renderer, scene } = &mut *self.stage;
        renderer.set_clear_color(Color::WHITE, 1.);
        renderer.set_target(&mut scene.store, Some(map), 0);
        renderer.clear();
    }

    fn copy(&mut self, from: TargetKey, to: TargetKey) {
        let Stage { renderer, scene } = &mut *self.stage;
        renderer.prepare_target(&mut scene.store, to);
        if let (Some(from), Some(to)) = (scene.store[from].depth, scene.store[to].depth) {
            renderer.copy_texture(&mut scene.store, from, to);
        }
    }

    fn draw(&mut self, map: TargetKey, camera: &Camera, cascade: usize, casters: Casters, split: Option<&mut ShadowSplit>) {
        let scene = &mut self.stage.scene;
        scene.shared.to_screen.set(camera.to_screen());
        self.stage.renderer.set_target(&mut scene.store, Some(map), 0);
        self.stage.draw_pass(Pass { casters, split, ..Pass::shadow(&camera.view(), cascade) }, self.view);
        self.stage.renderer.forget_color();
    }

    fn limit_landmarks(&mut self, level: Option<usize>) {
        self.stage.scene.limit_landmarks(level);
    }

    fn unhide_landmarks(&mut self) {
        let Scene { landmarks, meshes, .. } = &mut self.stage.scene;
        landmarks.iter().for_each(|landmark| meshes[landmark.mesh].is_hidden = false);
    }

    fn show_map(&mut self, cascade: usize, map: TargetKey) {
        let scene = &self.stage.scene;
        scene.shared.shadow_map(cascade).set(scene.store[map].depth);
    }

    fn show_matrix(&mut self, cascade: usize, matrix: Mat4) {
        self.stage.scene.shared.shadow_matrix(cascade).set(matrix);
    }
}
