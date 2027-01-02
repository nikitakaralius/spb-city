//! Рисует сцену: собирает, что видно, готовит материалы и складывает команды.

use super::buffers::{self, LayoutBook};
use super::draws::{Known, Pair, Prepared, Use, UseState, Values};
use super::eye_clip::{eye_clip_of, from_farthest};
use super::images::{StoredTarget, sampling_of};
use super::items::{Item, OpaqueSort, collect_items};
use super::numbers::{describe_value, write_value};
use super::programs::Programs;
use super::recorder::{Recorder, whole};
use super::slicing::{Place, Slicing};
use super::states::describe_state;
#[cfg(not(target_arch = "wasm32"))]
use crate::device::Window;
use crate::device::{
    Class, Command, Draw, Gpu, GpuBuffer, Image, OpenError, Opened, Picture, PipelineId, ProgramId, Question, Rect, State, open,
};
use crate::scene::{
    Blending, Body, Geometry, GeometryKey, Material, MaterialKey, NodeKey, Sight, Store, TargetKey, TextureKey, Uniform, UniformValue,
    Uniforms, View, WHOLE,
};
use crate::wgsl::{Field, ImageKind, place_shared, size_of};
use shared::math::{Color, Mat4, Vec2, Vec4};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use wgpu::{SurfaceTarget, TextureFormat};

/// Сколько нарисовано с начала работы.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counters {
    pub calls: u32,
    pub triangles: f64,
    pub points: f64,
}

/// Сколько всего собрано и загружено.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub programs: usize,
    pub pipelines: usize,
    pub uploads: u32,
}

/// Прочитанная из видеокарты картинка. Строки идут сверху вниз у кадра и снизу вверх у остальных.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub bytes: Vec<u8>,
}

/// Рисование, готовое уйти в проход.
struct Ready {
    item: Item,
    used: Use,
    prepared: Rc<Prepared>,
    first: usize,
    count: usize,
    instances: usize,
    /// участки индексов или экземпляров, которые видит камера; None: рисовать целиком
    ranges: Option<Vec<[usize; 2]>>,
    is_instanced: bool,
}

/// Места общих чисел, которые рендер пишет сам.
struct PassFields {
    projection: Field,
    view: Field,
    eye: Field,
    viewport: Field,
    eye_clip: Field,
    depth_turn: Field,
    /// её даёт игра, но и у сцены без неё всё должно рисоваться
    view_projection: Option<Field>,
}

impl PassFields {
    fn find(fields: &[Field]) -> Self {
        let find = |name| fields.iter().find(|field| field.name == name).cloned().expect("значения прохода есть всегда");
        Self {
            projection: find("projectionMatrix"),
            view: find("viewMatrix"),
            eye: find("cameraPosition"),
            viewport: find("viewportSize"),
            eye_clip: find("eyeClip"),
            depth_turn: find("depthTurn"),
            view_projection: fields.iter().find(|field| field.name == VIEW_PROJECTION).cloned(),
        }
    }
}

const VIEW_PROJECTION: &str = "uVP";
const EYE: &str = "uCam";

/// Рисует сцены из [`Store`]. Одно хранилище рисует один рендер.
pub struct Renderer {
    pub(super) recorder: Recorder,
    programs: Programs,
    layouts: LayoutBook,
    slicing: Slicing,
    shared: Uniforms,
    game_fields: Vec<(Field, Uniform)>,
    pass_fields: PassFields,
    shared_size: usize,
    /// чем читается столбец, которого у сетки нет
    zero: Rc<GpuBuffer>,
    pass: u32,
    clear_color: Color,
    clear_alpha: f64,
    counters: Counters,
    /// Сортировать ли сцену. Без сортировки узлы идут как лежат, а чего ещё не собрано, то пропускается и собирается в фоне.
    pub sort_objects: bool,
    /// Свой порядок непрозрачных.
    pub opaque_sort: Option<OpaqueSort>,
}

/// Во сколько байт запаса обходится картинка: её делят только целиком.
const TEXTURE_BYTES: usize = 1 << 19;

/// Один непрозрачный треугольник во весь экран: так рисуются все проходы обработки.
fn is_cover(geometry: &Geometry, material: &Material) -> bool {
    !material.depth_test
        && !material.is_transparent
        && !matches!(material.blending, Blending::Custom(_) | Blending::Additive)
        && geometry.get("position").is_some_and(|position| position.count() == 3)
}

fn cut(Vec4 { x, y, z, w }: Vec4, to: &StoredTarget) -> Rect {
    let (left, top) = (x.floor().clamp(0., to.width.into()) as u32, y.floor().clamp(0., to.height.into()) as u32);
    Rect { x: left, y: top, width: (to.width - left).min(z.floor() as u32), height: (to.height - top).min(w.floor() as u32) }
}

/// Место на экране шейдеры считают от камеры, а глубину от дальней границы.
fn write_eye_clip(words: &mut [u32], start: usize, fields: &PassFields, view_projection: Option<&Uniform>, eye: Option<&Uniform>) {
    let (Some(to_screen), Some(field), Some(eye)) = (view_projection, &fields.view_projection, eye) else { return };
    let (UniformValue::Mat4(to_screen), UniformValue::Vec3(eye)) = (&*to_screen.read(), &*eye.read()) else { return };
    let to_clip = from_farthest(to_screen);
    write_value(words, start, field, &to_clip.into());
    write_value(words, start, &fields.eye_clip, &eye_clip_of(&to_clip, *eye).into());
}

impl Renderer {
    /// Открывает видеокарту и показывает кадры в окне программы или на холсте страницы.
    ///
    /// shared: значения, общие для всех шейдеров игры. Их набор и виды потом не меняются, сами значения можно.
    pub async fn open(target: impl Into<SurfaceTarget<'static>>, width: u32, height: u32, shared: &Uniforms) -> Result<Self, OpenError> {
        let size = (width.max(1), height.max(1));
        Ok(Self::new(open(Some(target.into()), size).await?, size, shared))
    }

    /// Без окна: кадр читают через `read_frame`.
    pub async fn headless(width: u32, height: u32, shared: &Uniforms) -> Result<Self, OpenError> {
        Ok(Self::new(open(None, (width, height)).await?, (width, height), shared))
    }

    fn new(opened: Opened, (width, height): (u32, u32), shared: &Uniforms) -> Self {
        let fields = place_shared(shared.iter().filter_map(|(name, value)| describe_value(name, value)));
        let shared_size = size_of(&fields);
        let mut gpu = Gpu::new(opened, (width, height), shared_size);
        let (id, raw, trash) = gpu.buffer(16, false);
        gpu.write_buffer(&raw, 0, bytemuck::cast_slice(&[0f32, 0., 0., 1.]));
        let (version, used_in) = (Cell::new(0), Cell::new(u32::MAX));
        let zero = Rc::new(GpuBuffer { id, raw, version, bytes: 16, used_in, size: 4, places: 4, is_normalized: false, trash });
        let of_game = |field: &Field| Some((field.clone(), shared.get(&field.name)?.clone()));
        Self {
            recorder: Recorder::new(gpu, width, height),
            layouts: LayoutBook::default(),
            slicing: Slicing::default(),
            shared: shared.clone(),
            game_fields: fields.iter().filter_map(of_game).collect(),
            pass_fields: PassFields::find(&fields),
            programs: Programs::new(fields),
            shared_size,
            zero,
            pass: 0,
            clear_color: Color::new(0., 0., 0.),
            clear_alpha: 0.,
            counters: Counters::default(),
            sort_objects: true,
            opaque_sort: None,
        }
    }

    /// Имя видеокарты.
    pub fn gpu_name(&self) -> &str {
        &self.recorder.gpu.name
    }

    pub fn counters(&self) -> Counters {
        self.counters
    }

    pub fn stats(&self) -> Stats {
        let gpu = &self.recorder.gpu;
        Stats { programs: self.programs.count(), pipelines: gpu.pipelines.count(), uploads: gpu.uploads }
    }

    /// Что видеокарта и сборщик шейдеров успели наговорить; список при этом очищается.
    pub fn take_errors(&self) -> Vec<String> {
        self.recorder.gpu.complaints.take()
    }

    /// Почему видеокарта отвалилась; None: работает.
    pub fn lost(&self) -> Option<String> {
        self.recorder.gpu.complaints.lost()
    }

    /// Что-то ещё собирается в фоне.
    pub fn is_busy(&mut self) -> bool {
        self.recorder.gpu.pipelines.collect();
        self.recorder.gpu.pipelines.pending > 0
    }

    /// Ждёт всё, что собирается в фоне.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wait_pipelines(&mut self) {
        while self.is_busy() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// Размер картинки, в которую рисуется кадр.
    pub fn size(&self) -> (u32, u32) {
        (self.recorder.screen.width, self.recorder.screen.height)
    }

    /// Меняет размер картинки кадра. Окно растянет её до своего размера.
    pub fn set_size(&mut self, width: u32, height: u32) {
        if self.size() != (width, height) {
            self.recorder.resize_screen(width, height);
        }
    }

    /// Меняет размер самого окна или холста, в точках экрана.
    pub fn set_window_size(&mut self, width: u32, height: u32) {
        self.recorder.gpu.resize_window(width.max(1), height.max(1));
    }

    /// Показывать кадр сразу, не дожидаясь экрана: на мышь игра отвечает раньше.
    pub fn show_at_once(&mut self, is_at_once: bool) {
        self.recorder.gpu.show_at_once(is_at_once);
    }

    /// Картинка, в которую сейчас рисуют; None: экран.
    pub fn target(&self) -> Option<TargetKey> {
        self.recorder.at.target
    }

    /// Дальше рисовать сюда. layer: слой стопки или объёма.
    pub fn set_target(&mut self, store: &mut Store, target: Option<TargetKey>, layer: u32) {
        let recorder = &mut self.recorder;
        let to = match target {
            Some(key) => recorder.target_of(store, key),
            None => Rc::clone(&recorder.screen),
        };
        if !Rc::ptr_eq(&to, &recorder.at.to) || layer != recorder.at.layer {
            recorder.leave(true);
            recorder.at.to = Rc::clone(&to);
            recorder.at.layer = layer;
        }
        recorder.at.target = target;
        let target = target.map(|key| &store[key]);
        recorder.at.viewport = target.map_or_else(|| whole(&to), |target| cut(target.viewport, &to));
        recorder.at.scissor = target.filter(|target| target.is_scissored).map_or_else(|| whole(&to), |target| cut(target.scissor, &to));
    }

    pub fn set_clear_color(&mut self, color: Color, alpha: f64) {
        (self.clear_color, self.clear_alpha) = (color, alpha);
    }

    pub fn clear_color(&self) -> (Color, f64) {
        (self.clear_color, self.clear_alpha)
    }

    /// Заливает цвет и делает глубину самой дальней.
    pub fn clear(&mut self) {
        self.clear_parts(true, true);
    }

    pub fn clear_parts(&mut self, is_color: bool, is_depth: bool) {
        let color = if self.target().is_some() { self.clear_color } else { self.clear_color.to_srgb() };
        let alpha = self.clear_alpha;
        self.recorder.clear(is_color, is_depth, [color.r * alpha, color.g * alpha, color.b * alpha, alpha]);
    }

    /// Старый цвет картинки, в которую рисуют, не нужен.
    pub fn forget_color(&mut self) {
        self.recorder.at.is_forgotten = true;
    }

    /// Глубина картинки, в которую рисуют, больше не нужна.
    pub fn forget_depth(&mut self) {
        self.recorder.forget_depth();
    }

    /// Рисует сцену: места узлов пересчитываются, если сцена этого хочет.
    pub fn render(&mut self, store: &mut Store, scene: NodeKey, view: &View) {
        if store[scene].is_world_auto {
            store.update_world(scene, false);
        }
        self.render_list(store, &[scene], view);
    }

    /// Рисует узлы со всем, что внутри. Их места должны быть уже посчитаны.
    pub fn render_list(&mut self, store: &mut Store, nodes: &[NodeKey], view: &View) {
        self.recorder.gpu.pipelines.collect();
        self.pass += 1;
        let to_screen = view.to_screen();
        let items = collect_items(store, nodes, view, self.sort_objects, self.opaque_sort);
        let needs_depth = |item: &Item| store[item.material].depth_test || store[item.material].depth_write;
        let at = &mut self.recorder.at;
        let is_flat = !at.clears_depth && at.to.depth.is_some() && !items.iter().any(needs_depth);
        at.ignores_depth = is_flat;
        self.recorder.is_preparing = true;
        let ready: Vec<Ready> = items.into_iter().filter_map(|item| self.prepare(store, item, &to_screen)).collect();
        self.recorder.is_preparing = false;
        if let Some(Ready { item, .. }) = ready.first() {
            let at = &self.recorder.at;
            let is_whole = at.viewport == whole(&at.to) && at.scissor == whole(&at.to);
            let covers = is_whole && is_cover(&store[item.geometry], &store[item.material]);
            self.recorder.open(is_flat, covers);
            let mut shared_at = None;
            for one in &ready {
                self.emit(store, one, view, &mut shared_at);
            }
        }
        self.recorder.at.ignores_depth = false;
    }

    fn depth_format(&self) -> Option<TextureFormat> {
        let at = &self.recorder.at;
        at.to.depth.as_ref().filter(|_| !at.ignores_depth).map(|depth| depth.format)
    }

    /// Находит значения материала по именам из программы.
    fn read_values(&self, program: ProgramId, material: &Material) -> Values {
        let about = &self.recorder.gpu.pipelines.programs[program];
        let uniforms = &material.uniforms;
        let own = || about.own.iter().filter(|field| field.name != "modelMatrix");
        let replaced = |(field, shared): &(Field, Uniform)| {
            let mine = uniforms.get(&field.name).filter(|mine| !mine.is_same(shared))?;
            (!about.own.iter().any(|own| own.name == field.name)).then(|| (field.clone(), mine.clone()))
        };
        Values {
            turn: uniforms.turn,
            own: own().map(|field| (field.clone(), uniforms.get(&field.name).cloned())).collect(),
            textures: about.textures.iter().map(|picture| uniforms.get(&picture.name).cloned()).collect(),
            overrides: self.game_fields.iter().filter_map(replaced).collect(),
            matrix: about.own.iter().find(|field| field.name == "modelMatrix").map(|field| field.offset),
            place: Place::find(uniforms),
        }
    }

    fn find_use(&mut self, store: &mut Store, key: MaterialKey, known: &Known, is_soft: bool) -> Option<Use> {
        let material = &store[key];
        let is_same = |used: &&Use| {
            let used = used.0.borrow();
            used.layout == known.layout.id && used.is_soft == is_soft
        };
        if let Some(used) = material.uses.iter().find(is_same) {
            return Some(used.clone());
        }
        let program = self.programs.program_for(&mut self.recorder.gpu, material, &known.layout, is_soft)?;
        let used = Use(Rc::new(RefCell::new(UseState {
            program,
            layout: known.layout.id,
            is_soft,
            kind: self.slicing.kind_of(material.vertex()),
            pass: 0,
            turn: None,
            state: None,
            pipeline: None,
            mirrored: None,
            classes: Vec::new(),
            pictures: Vec::new(),
            groups: HashMap::new(),
            bindings: None,
            own: None,
            shared: 0,
            values: self.read_values(program, material),
        })));
        store[key].uses.push(used.clone());
        Some(used)
    }

    /// Картинка шейдера, как её прочесть и каким способом.
    fn picture(&mut self, store: &mut Store, used: &UseState, index: usize, kind: ImageKind) -> (Rc<Image>, Picture) {
        let key = used.values.texture(index);
        let image = self.recorder.store_image(store, key, kind);
        let class = self.recorder.class_of(&image, kind);
        let picture = (image.id, sampling_of(store, key), class);
        (image, picture)
    }

    /// Подключает картинки, если хоть одна сменилась.
    fn bind(&mut self, store: &mut Store, used: &mut UseState) {
        let program = Rc::clone(&self.recorder.gpu.pipelines.programs[used.program]);
        let kinds = || program.textures.iter().map(|texture| texture.kind).enumerate();
        // готовим все до конца: новая картинка могла ещё не загрузиться
        let changed = kinds().filter(|&(i, kind)| used.pictures.get(i) != Some(&self.picture(store, used, i, kind).1)).count();
        if used.bindings.is_some() && changed == 0 {
            return;
        }
        let (images, pictures): (Vec<_>, Vec<_>) = kinds().map(|(i, kind)| self.picture(store, used, i, kind)).unzip();
        used.groups.retain(|_, bindings| bindings.is_alive());
        let bindings = match used.groups.get(&pictures) {
            Some(known) => Rc::clone(known),
            None => {
                let made = Rc::new(self.recorder.gpu.bindings(used.program, &images, &pictures));
                used.groups.insert(pictures.clone(), Rc::clone(&made));
                made
            }
        };
        used.bindings = Some(bindings);
        let classes: Vec<Class> = pictures.iter().map(|picture| picture.2).collect();
        used.pictures = pictures;
        if used.classes != classes {
            used.classes = classes;
            used.state = None;
        }
    }

    fn refresh_use(&mut self, store: &mut Store, used: &mut UseState, key: MaterialKey) {
        used.pass = self.pass;
        used.own = None;
        if used.values.turn != store[key].uniforms.turn {
            used.values = self.read_values(used.program, &store[key]);
        }
        self.bind(store, used);
        let to = &self.recorder.at.to;
        let state = describe_state(&store[key], to.color.format, self.depth_format(), to.samples);
        let can_wait = !self.sort_objects;
        let is_ready = |id: PipelineId| can_wait || self.recorder.gpu.pipelines.is_ready(id);
        if used.state == Some(state) && used.pipeline.is_some_and(is_ready) {
            return;
        }
        used.pipeline = Some(self.recorder.gpu.pipeline(used.program, &used.classes, &state, can_wait));
        used.mirrored = None;
        used.state = Some(state);
    }

    /// Место пары сетки с материалом в её списке. None: шейдеры не собрались.
    fn pair_of(&mut self, store: &mut Store, known: &mut Known, key: MaterialKey) -> Option<usize> {
        let material = store.material(key)?;
        let is_soft = material.alpha_to_coverage && self.recorder.at.to.samples > 1;
        let version = material.version;
        let is_same = |pair: &Pair| pair.material == key && pair.version == version && pair.used.0.borrow().is_soft == is_soft;
        let at = match known.pairs.iter().position(is_same) {
            Some(at) => at,
            None => {
                let used = self.find_use(store, key, known, is_soft)?;
                known.add(Pair { material: key, used, version, prepared: None })
            }
        };
        let used = known.pairs[at].used.clone();
        let mut used = used.0.borrow_mut();
        if used.pass != self.pass {
            self.refresh_use(store, &mut used, key);
        }
        Some(at)
    }

    fn is_drawable(&self, used: &Use) -> bool {
        used.0.borrow().pipeline.is_some_and(|id| self.recorder.gpu.pipelines.is_ready(id))
    }

    /// Сетка с раскладкой, верной сейчас.
    fn known_of(&mut self, geometry: &mut Geometry) -> Box<Known> {
        let sliced = match geometry.known.take() {
            Some(known) if known.shape == geometry.shape => return known,
            Some(known) => known.sliced,
            None => None,
        };
        Box::new(Known { shape: geometry.shape, layout: self.layouts.read(geometry), sliced, pairs: Vec::new() })
    }

    /// Всё, что может отправить накопленное раньше времени, делается до первой команды прохода.
    fn prepare(&mut self, store: &mut Store, item: Item, to_screen: &Mat4) -> Option<Ready> {
        let geometry = store.geometry_mut(item.geometry)?;
        if geometry.instances == Some(0) {
            return None;
        }
        let mut known = self.known_of(geometry);
        let ready = self.prepare_known(store, item, &mut known, to_screen);
        store[item.geometry].known = Some(known);
        ready
    }

    fn prepare_known(&mut self, store: &mut Store, mut item: Item, known: &mut Known, to_screen: &Mat4) -> Option<Ready> {
        let mut pair = self.pair_of(store, known, item.material).filter(|&at| self.is_drawable(&known.pairs[at].used));
        if pair.is_none() {
            // полный материал ещё собирается: пока показываем упрощённый
            let stand_in = store[item.node].stand_in.filter(|stand_in| stand_in.main == item.material)?;
            item.material = stand_in.lite;
            pair = self.pair_of(store, known, item.material).filter(|&at| self.is_drawable(&known.pairs[at].used));
        }
        let pair = pair?;
        let used = known.pairs[pair].used.clone();
        let geometry = &store[item.geometry];
        let range = geometry.draw_range;
        let group = item.group.map_or([0, WHOLE], |group| [group.start, group.start.saturating_add(group.count)]);
        let first = range.start.max(group[0]);
        let wanted = range.start.saturating_add(range.count).min(group[1]);
        let is_instanced = geometry.instances.is_some();
        // нарезать надо до загрузки: после неё игра выбрасывает массивы
        let mut ranges = None;
        if let Some(kind) = used.0.borrow().kind {
            Slicing::slice(kind, geometry, &mut known.sliced, self.pass);
            let rows = geometry.index().map_or(0, |index| index.rows());
            let part = if is_instanced { [0, geometry.instances.unwrap_or(1)] } else { [first, wanted.min(rows)] };
            let used = used.0.borrow();
            let place = used.values.place.as_ref().filter(|_| kind == super::slicing::Kind::Mesh);
            ranges = self.slicing.seen(&known.sliced, place, &store[item.node].matrix_world, to_screen, self.pass, part);
        }
        if ranges.as_ref().is_some_and(Vec::is_empty) {
            return None;
        }
        let prepared = match &known.pairs[pair].prepared {
            Some(prepared) if prepared.is_fresh(geometry) => Rc::clone(prepared),
            _ => {
                let program = used.0.borrow().program;
                let made = Rc::new(Prepared::make(&mut self.recorder, program, &known.layout, geometry, &self.zero));
                known.pairs[pair].prepared = Some(Rc::clone(&made));
                made
            }
        };
        let instances = geometry.instances.unwrap_or(1).min(prepared.instances);
        let limit = match geometry.index() {
            Some(index) => index.rows(),
            None => geometry.get("position").map_or(WHOLE, |position| position.count()).min(prepared.vertices),
        };
        let end = wanted.min(limit);
        if end <= first || end == WHOLE || instances == 0 || instances == WHOLE {
            return None;
        }
        Some(Ready { item, used, prepared, first, count: end - first, instances, ranges, is_instanced })
    }

    fn write_shared(&mut self, view: &View) -> usize {
        let depth = self.depth_format();
        let Recorder { list, at, .. } = &mut self.recorder;
        let start = list.take(self.shared_size);
        let words = &mut list.words;
        let fields = &self.pass_fields;
        for (field, uniform) in &self.game_fields {
            write_value(words, start, field, &uniform.read());
        }
        write_eye_clip(words, start, fields, self.shared.get(VIEW_PROJECTION), self.shared.get(EYE));
        write_value(words, start, &fields.projection, &view.projection.into());
        write_value(words, start, &fields.view, &view.world_inverse.into());
        write_value(words, start, &fields.eye, &view.world.position().into());
        write_value(words, start, &fields.viewport, &Vec2::new(at.viewport.width.into(), at.viewport.height.into()).into());
        let is_turned = depth.is_none_or(|format| format == TextureFormat::Depth32Float);
        write_value(words, start, &fields.depth_turn, &if is_turned { Vec2::new(-0.5, 0.) } else { Vec2::new(0.5, 1.) }.into());
        start
    }

    /// Общие числа; если материал подменил часть из них своими, у него будет своя копия.
    fn shared_for(&mut self, overrides: &[(Field, Uniform)], view: &View, shared_at: &mut Option<usize>) -> usize {
        let from = *shared_at.get_or_insert_with(|| self.write_shared(view));
        if overrides.is_empty() {
            return from;
        }
        let list = &mut self.recorder.list;
        let start = list.copy(from, self.shared_size);
        for (field, uniform) in overrides {
            write_value(&mut list.words, start, field, &uniform.read());
        }
        let mine = |name| overrides.iter().find(|(field, _)| field.name == name).map(|(_, uniform)| uniform);
        if mine(VIEW_PROJECTION).is_some() || mine(EYE).is_some() {
            let view_projection = mine(VIEW_PROJECTION).or(self.shared.get(VIEW_PROJECTION));
            write_eye_clip(&mut list.words, start, &self.pass_fields, view_projection, mine(EYE).or(self.shared.get(EYE)));
        }
        start
    }

    /// Свои числа материала; у каждой сетки своя копия, если шейдер читает её место.
    fn own_for(&mut self, used: &mut UseState, size: usize, world: &Mat4) -> usize {
        if size == 0 {
            return 0;
        }
        let list = &mut self.recorder.list;
        let start = match (used.own, used.values.matrix) {
            (Some(own), None) => own,
            (Some(own), Some(_)) => list.copy(own, size),
            (None, _) => {
                let start = list.take(size);
                used.own = Some(start);
                for (field, uniform) in &used.values.own {
                    if let Some(uniform) = uniform {
                        write_value(&mut list.words, start, field, &uniform.read());
                    }
                }
                start
            }
        };
        if let Some(matrix) = used.values.matrix {
            for (to, &value) in list.words[start + matrix..].iter_mut().zip(&world.elements) {
                *to = (value as f32).to_bits();
            }
        }
        start
    }

    fn push_draw(&mut self, prepared: &Prepared, draw: Draw) {
        let turn = self.recorder.turn;
        for buffer in prepared.buffers.rows.iter().chain(&prepared.buffers.index) {
            buffer.used_in.set(turn);
        }
        self.recorder.commands.push(Command::Draw(draw));
    }

    fn emit(&mut self, store: &mut Store, ready: &Ready, view: &View, shared_at: &mut Option<usize>) {
        let Ready { item, prepared, first, count, instances, ranges, .. } = ready;
        let mut used = ready.used.0.borrow_mut();
        let used = &mut *used;
        let turn = self.recorder.turn;
        if used.turn != Some(turn) || used.own.is_none() {
            used.turn = Some(turn);
            used.own = None;
            used.shared = self.shared_for(&used.values.overrides, view, shared_at);
            for image in used.bindings.iter().flat_map(|bindings| &bindings.images).filter_map(|image| image.upgrade()) {
                image.used_in.set(turn);
            }
        }
        let node = &store[item.node];
        let world = node.matrix_world;
        let Some(mut pipeline) = used.pipeline else { return };
        if matches!(node.body, Body::Mesh { .. }) && world.determinant() < 0. {
            pipeline = match (used.mirrored, used.state) {
                (Some(mirrored), _) => mirrored,
                (None, Some(state)) => {
                    let state = State { is_mirrored: true, ..state };
                    self.recorder.gpu.pipeline(used.program, &used.classes, &state, !self.sort_objects)
                }
                (None, None) => return,
            };
            used.mirrored = Some(pipeline);
            if !self.recorder.gpu.pipelines.is_ready(pipeline) {
                return;
            }
        }
        let is_probed = matches!(node.sight, Sight::Ask);
        if is_probed {
            self.recorder.commands.push(Command::ProbeBegin);
            store[item.node].sight = Sight::Asked(self.recorder.answers.ask_visible(turn));
        }
        let program = Rc::clone(&self.recorder.gpu.pipelines.programs[used.program]);
        let own = self.own_for(used, program.own_size, &world) as u32 * 4;
        let Some(bindings) = used.bindings.clone() else { return };
        let draw = |offsets, calls| Draw {
            pipeline,
            bindings: Rc::clone(&bindings),
            shared: used.shared as u32 * 4,
            own,
            buffers: Rc::clone(&prepared.buffers),
            offsets,
            calls,
        };
        let commands = &mut self.recorder.commands;
        let (start, count_u32) = (commands.calls.len(), *count as u32);
        if program.is_points {
            // точки рисуются квадратами, поэтому каждому экземпляру свой вызов со сдвинутыми строками
            commands.calls.push([0, 4, 0, count_u32]);
            for copy in 0..*instances {
                let commands = &mut self.recorder.commands;
                let from = commands.offsets.len();
                let shift = |&(stride, is_instanced): &(u32, bool)| (if is_instanced { copy } else { *first }) as u32 * stride;
                commands.offsets.extend(prepared.strides.iter().map(shift));
                let offsets = from..commands.offsets.len();
                self.push_draw(prepared, draw(offsets, start..start + 1));
            }
            self.counters.points += (count * instances) as f64;
        } else {
            match ranges {
                None => commands.calls.push([*first as u32, count_u32, 0, *instances as u32]),
                Some(ranges) if ready.is_instanced => {
                    commands.calls.extend(ranges.iter().map(|&[from, length]| [*first as u32, count_u32, from as u32, length as u32]));
                }
                Some(ranges) => {
                    commands.calls.extend(ranges.iter().map(|&[from, length]| [from as u32, length as u32, 0, *instances as u32]))
                }
            }
            let calls = start..commands.calls.len();
            self.push_draw(prepared, draw(0..0, calls));
            self.counters.triangles += *count as f64 / 3. * *instances as f64;
        }
        if is_probed {
            self.recorder.commands.push(Command::ProbeEnd);
        }
        self.counters.calls += 1;
    }

    /// Разбирает шейдеры всего, что внутри узла: потом первый кадр соберётся быстрее.
    pub fn warm(&mut self, store: &Store, node: NodeKey) {
        for &key in store[node].materials() {
            if let Some(material) = store.material(key)
                && let Err(error) = self.programs.warm(material)
            {
                self.recorder.gpu.complaints.add(format!("Шейдер не разобрался: {error}"));
            }
        }
        for &child in store[node].children() {
            self.warm(store, child);
        }
    }

    /// Режет и загружает сетку с картинками материала заранее, чтобы кадр, где она появится, её не ждал.
    pub fn prepare_mesh(&mut self, store: &mut Store, geometry: GeometryKey, material: MaterialKey) {
        let mut everything = usize::MAX;
        self.send_mesh(store, geometry, material, &mut everything);
    }

    /// То же по частям: отправляет, пока есть запас байт. true: всё уже в видеокарте.
    pub fn send_mesh(&mut self, store: &mut Store, geometry: GeometryKey, material: MaterialKey, budget: &mut usize) -> bool {
        let kind = self.slicing.kind_of(store[material].vertex());
        let shape = &mut store[geometry];
        let mut known = self.known_of(shape);
        if let Some(kind) = kind {
            Slicing::slice(kind, shape, &mut known.sliced, self.pass);
        }
        let is_sent = buffers::send_all(&mut self.recorder, shape, budget);
        shape.known = Some(known);
        if !is_sent {
            return false;
        }
        let texture = |(_, uniform): (&str, &Uniform)| match &*uniform.read() {
            UniformValue::Texture(key) => *key,
            _ => None,
        };
        let is_waiting = |key: &TextureKey| store.texture(*key).is_some_and(|texture| texture.pixels().is_some() && !texture.is_uploaded());
        let textures: Vec<TextureKey> = store[material].uniforms.iter().filter_map(texture).filter(is_waiting).collect();
        for key in textures {
            if *budget == 0 {
                return false;
            }
            self.prepare_texture(store, key);
            *budget = budget.saturating_sub(TEXTURE_BYTES);
        }
        true
    }

    pub fn prepare_texture(&mut self, store: &mut Store, texture: TextureKey) {
        self.recorder.store_image(store, Some(texture), ImageKind::Flat);
    }

    pub fn prepare_target(&mut self, store: &mut Store, target: TargetKey) {
        self.recorder.target_of(store, target);
    }

    /// Копирует картинку в другую такого же вида и размера.
    pub fn copy_texture(&mut self, store: &mut Store, from: TextureKey, to: TextureKey) {
        self.recorder.leave(false);
        let [from, to] = [from, to].map(|key| self.recorder.store_image(store, Some(key), ImageKind::Flat));
        self.recorder.commands.push(Command::Copy { from, to });
    }

    /// Откладывает нарисованный кадр в картинку того же размера и вида, что у экрана.
    pub fn keep_screen(&mut self, store: &mut Store, to: TargetKey) {
        self.recorder.leave(false);
        let to = self.recorder.target_of(store, to);
        self.recorder.commands.push(Command::Copy { from: Rc::clone(&self.recorder.screen.color), to: Rc::clone(&to.color) });
    }

    /// Положить прозрачную картинку поверх кадра. Она остаётся там, пока её не сменят или не уберут.
    pub fn show_over(&mut self, store: &mut Store, target: TargetKey) {
        let to = self.recorder.target_of(store, target);
        self.recorder.over = Some(Rc::clone(&to.color));
        self.recorder.is_shown = true;
    }

    pub fn hide_over(&mut self) {
        self.recorder.is_shown |= self.recorder.over.take().is_some();
    }

    /// Отправляет всё накопленное и показывает кадр. Зовут в конце каждого кадра.
    pub fn finish(&mut self) {
        self.recorder.flush();
    }

    /// Отправляет накопленное, но кадр пока не показывает.
    pub fn submit(&mut self) {
        self.recorder.flush_partway();
    }

    /// Умеет ли видеокарта мерить своё время.
    pub fn has_timer(&self) -> bool {
        self.recorder.gpu.questions.has_clock()
    }

    /// Мерить время видеокарты с этой отправки по ту, где позовут `end_time`.
    pub fn begin_time(&mut self) -> Question {
        self.recorder.answers.begin_time(self.recorder.turn)
    }

    pub fn end_time(&mut self) {
        self.recorder.answers.end_time(self.recorder.turn);
    }

    /// Миллисекунды; None: ответа ещё нет.
    pub fn time(&mut self, question: &Question) -> Option<f64> {
        self.recorder.receive();
        self.recorder.answers.time(question, self.recorder.turn)
    }

    /// Видно ли то, о чём спросили через [`Sight::Ask`]; None: ответа ещё нет.
    pub fn is_seen(&mut self, question: &Question) -> Option<bool> {
        self.recorder.receive();
        self.recorder.answers.is_seen(question, self.recorder.turn)
    }

    /// Последний показанный кадр, если рисуют без окна. Строки сверху вниз, как в файле.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_frame(&mut self) -> Option<Snapshot> {
        self.finish();
        match &self.recorder.gpu.window {
            Window::Hidden(image) => Some(self.read(image, 0)),
            Window::Surface { .. } => None,
        }
    }

    /// Содержимое картинки, в которую рисовали. Строки снизу вверх, как их видят шейдеры.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_target(&mut self, store: &mut Store, target: TargetKey, layer: u32) -> Snapshot {
        let to = self.recorder.target_of(store, target);
        self.submit();
        self.read(&to.color, layer)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn read(&self, image: &Image, layer: u32) -> Snapshot {
        let bytes = self.recorder.gpu.read(&image.raw, layer);
        Snapshot { width: image.raw.width(), height: image.raw.height(), format: image.format, bytes }
    }
}
