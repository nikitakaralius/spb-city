//! Конвейеры: программа, раскладка вершин, смешивание и глубина. Собираются сразу или в фоне.

use super::Complaints;
use crate::wgsl::{Field, ImageKind, Picture, Shaders};
use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll, Waker};
use wgpu::*;

pub type ProgramId = usize;
pub type PipelineId = usize;

/// Как шейдер читает картинку.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    /// соседние точки смешиваются
    Smooth,
    /// не смешиваются
    Exact,
    /// глубина сравнивается
    Compare,
}

/// Тексты шейдеров; модули из них делаются при первой сборке, в том потоке, где она идёт.
struct Modules {
    texts: [String; 2],
    made: OnceLock<[ShaderModule; 2]>,
}

impl Modules {
    fn get(&self, device: &Device, complaints: &Complaints) -> &[ShaderModule; 2] {
        let create = |text: &String| {
            let module =
                device.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(text.as_str().into()) });
            explain(&module, complaints);
            module
        };
        self.made.get_or_init(|| self.texts.each_ref().map(create))
    }
}

/// Пишет, на какой строке ошибка. В программе ответ готов сразу, браузер пишет ошибки в консоль сам.
fn explain(module: &ShaderModule, complaints: &Complaints) {
    let info = pin!(module.get_compilation_info());
    let Poll::Ready(info) = info.poll(&mut Context::from_waker(Waker::noop())) else { return };
    for CompilationMessage { message, message_type, location } in info.messages {
        if message_type == CompilationMessageType::Error {
            let line = location.map_or(0, |location| location.line_number);
            complaints.add(format!("Шейдер, строка {line}: {message}"));
        }
    }
}

/// Собранная пара шейдеров и данные, которые им нужны.
pub struct Program {
    modules: Arc<Modules>,
    /// свои числа материала и сетки
    pub own: Vec<Field>,
    pub own_size: usize,
    pub textures: Vec<Picture>,
    /// рисует точки: каждая точка это квадрат из четырёх вершин
    pub is_points: bool,
    /// в каком порядке подключать буферы: столбец, по которому буфер найти, или None у постоянного нуля
    pub row_names: Vec<Option<String>>,
    rows: Arc<[Row]>,
}

impl Program {
    pub fn new(shaders: Shaders, rows: Vec<Row>, row_names: Vec<Option<String>>) -> Self {
        let Shaders { vertex, fragment, own, own_size, textures, is_points, .. } = shaders;
        let modules = Arc::new(Modules { texts: [vertex, fragment], made: OnceLock::new() });
        Self { modules, own, own_size, textures, is_points, row_names, rows: rows.into() }
    }
}

/// Один буфер вершин: шаг и столбцы.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub stride: u64,
    pub step: VertexStepMode,
    pub attributes: Vec<VertexAttribute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DepthState {
    pub format: TextureFormat,
    pub write: bool,
    pub compare: CompareFunction,
    pub bias: i32,
    /// биты дробного числа: так состояние можно сравнивать
    pub slope: u32,
}

/// Всё, что отличает один конвейер программы от другого.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct State {
    pub color: TextureFormat,
    pub blend: Option<BlendState>,
    pub writes_color: bool,
    pub depth: Option<DepthState>,
    pub samples: u32,
    pub cull: Option<Face>,
    /// сетка вывернута матрицей наизнанку
    pub is_mirrored: bool,
}

fn numbers(device: &Device, label: &str) -> BindGroupLayout {
    let ty = BindingType::Buffer { ty: BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: None };
    let entries = [BindGroupLayoutEntry { binding: 0, visibility: ShaderStages::VERTEX_FRAGMENT, ty, count: None }];
    device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
}

fn image(kind: ImageKind, class: Class) -> BindingType {
    BindingType::Texture {
        sample_type: match class {
            Class::Compare => TextureSampleType::Depth,
            Class::Exact => TextureSampleType::Float { filterable: false },
            Class::Smooth => TextureSampleType::Float { filterable: true },
        },
        view_dimension: match kind {
            ImageKind::Layers => TextureViewDimension::D2Array,
            ImageKind::Volume => TextureViewDimension::D3,
            ImageKind::Flat | ImageKind::Shadow => TextureViewDimension::D2,
        },
        multisampled: false,
    }
}

fn sampler(class: Class) -> BindingType {
    BindingType::Sampler(match class {
        Class::Compare => SamplerBindingType::Comparison,
        Class::Exact => SamplerBindingType::NonFiltering,
        Class::Smooth => SamplerBindingType::Filtering,
    })
}

fn stages(picture: &Picture) -> ShaderStages {
    let mut stages = ShaderStages::empty();
    stages.set(ShaderStages::VERTEX, picture.in_vertex);
    stages.set(ShaderStages::FRAGMENT, picture.in_fragment);
    stages
}

pub struct Layouts {
    pub shared: BindGroupLayout,
    pub own: BindGroupLayout,
    textures: HashMap<Vec<(ImageKind, Class, ShaderStages)>, BindGroupLayout>,
}

impl Layouts {
    pub fn new(device: &Device) -> Self {
        Self { shared: numbers(device, "shared"), own: numbers(device, "own"), textures: HashMap::new() }
    }

    pub fn textures(&mut self, device: &Device, program: &Program, classes: &[Class]) -> &BindGroupLayout {
        let parts = program.textures.iter().zip(classes);
        let key = parts.clone().map(|(picture, class)| (picture.kind, *class, stages(picture))).collect();
        self.textures.entry(key).or_insert_with(|| {
            let entries: Vec<BindGroupLayoutEntry> = parts
                .flat_map(|(picture, &class)| {
                    [(picture.binding, image(picture.kind, class)), (picture.binding + 1, sampler(class))]
                        .map(|(binding, ty)| BindGroupLayoutEntry { binding, visibility: stages(picture), ty, count: None })
                })
                .collect();
            device.create_bind_group_layout(&BindGroupLayoutDescriptor { label: Some("textures"), entries: &entries })
        })
    }
}

/// Заказ на конвейер: в нём всё своё, поэтому собирать его может и другой поток.
struct Order {
    device: Device,
    complaints: Arc<Complaints>,
    layout: PipelineLayout,
    modules: Arc<Modules>,
    rows: Arc<[Row]>,
    is_points: bool,
    state: State,
}

impl Order {
    fn build(&self) -> RenderPipeline {
        let State { color, blend, writes_color, depth, samples, cull, is_mirrored } = self.state;
        let [vertex, fragment] = self.modules.get(&self.device, &self.complaints);
        let buffers: Vec<Option<VertexBufferLayout>> = self
            .rows
            .iter()
            .map(|row| Some(VertexBufferLayout { array_stride: row.stride, step_mode: row.step, attributes: &row.attributes }))
            .collect();
        let write_mask = if writes_color { ColorWrites::ALL } else { ColorWrites::empty() };
        self.device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&self.layout),
            vertex: VertexState { module: vertex, entry_point: None, compilation_options: Default::default(), buffers: &buffers },
            // картинка в памяти перевёрнута, поэтому лицом к нам обход по часовой стрелке
            primitive: PrimitiveState {
                topology: if self.is_points { PrimitiveTopology::TriangleStrip } else { PrimitiveTopology::TriangleList },
                front_face: if is_mirrored { FrontFace::Ccw } else { FrontFace::Cw },
                cull_mode: cull,
                ..Default::default()
            },
            depth_stencil: depth.map(|depth| DepthStencilState {
                format: depth.format,
                depth_write_enabled: Some(depth.write),
                depth_compare: Some(depth.compare),
                stencil: StencilState::default(),
                bias: DepthBiasState { constant: depth.bias, slope_scale: f32::from_bits(depth.slope), clamp: 0. },
            }),
            multisample: MultisampleState { count: samples, ..Default::default() },
            fragment: Some(FragmentState {
                module: fragment,
                entry_point: None,
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState { format: color, blend, write_mask })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}

/// Сборка в фоне: в программе отдельные потоки, в вебе сам браузер.
#[cfg(not(target_arch = "wasm32"))]
mod background {
    use super::{Order, PipelineId, RenderPipeline};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::sync::{Arc, Mutex, PoisonError};

    /// Поток почти всё время ждёт, пока шейдер соберёт сама система, а она собирает по нескольку сразу.
    const THREADS: usize = 4;

    pub struct Builder {
        orders: Sender<(PipelineId, Order)>,
        ready: Receiver<(PipelineId, RenderPipeline)>,
    }

    impl Builder {
        pub fn new() -> Self {
            let (orders, work) = channel::<(PipelineId, Order)>();
            let (done, ready) = channel();
            let work = Arc::new(Mutex::new(work));
            for _ in 0..THREADS {
                let (work, done) = (Arc::clone(&work), done.clone());
                let next = move || work.lock().unwrap_or_else(PoisonError::into_inner).recv();
                std::thread::spawn(move || {
                    while let Ok((id, order)) = next() {
                        if done.send((id, order.build())).is_err() {
                            break;
                        }
                    }
                });
            }
            Self { orders, ready }
        }

        pub fn start(&mut self, id: PipelineId, order: Order) {
            // потоки живут, пока жив отправитель
            self.orders.send((id, order)).expect("потоки сборки конвейеров остановились");
        }

        pub fn take(&mut self) -> Option<(PipelineId, RenderPipeline)> {
            self.ready.try_recv().ok()
        }
    }
}

/// wgpu умеет собирать конвейер только сразу, и кадр на это время встаёт. Браузер умеет и в фоне: первый раз
/// заказ собирается вхолостую, чтобы узнать описание, второй раз wgpu получает уже готовый конвейер.
#[cfg(target_arch = "wasm32")]
mod background {
    use super::super::hooks;
    use super::{Order, PipelineId, RenderPipeline};
    use std::collections::HashMap;

    pub struct Builder {
        orders: HashMap<PipelineId, Order>,
    }

    impl Builder {
        pub fn new() -> Self {
            Self { orders: HashMap::new() }
        }

        pub fn start(&mut self, id: PipelineId, order: Order) {
            hooks::record();
            drop(order.build());
            hooks::start(id as u32);
            self.orders.insert(id, order);
        }

        pub fn take(&mut self) -> Option<(PipelineId, RenderPipeline)> {
            let id = usize::try_from(hooks::next_ready()).ok()?;
            let pipeline = self.orders.remove(&id).map(|order| order.build());
            hooks::stop_replay();
            Some((id, pipeline?))
        }
    }
}

struct Made {
    /// None: ещё собирается
    raw: Option<RenderPipeline>,
    /// сколько байт своих чисел читает программа, не меньше 16
    own_bytes: u32,
}

/// Программы и конвейеры: один раз собранное больше не собирается.
pub struct Pipelines {
    pub programs: Vec<Rc<Program>>,
    made: Vec<Made>,
    known: HashMap<(ProgramId, Box<[Class]>, State), PipelineId>,
    builder: background::Builder,
    complaints: Arc<Complaints>,
    pub pending: usize,
}

impl Pipelines {
    pub fn new(complaints: Arc<Complaints>) -> Self {
        Self { complaints, programs: Vec::new(), made: Vec::new(), known: HashMap::new(), builder: background::Builder::new(), pending: 0 }
    }

    pub fn add_program(&mut self, program: Program) -> ProgramId {
        self.programs.push(Rc::new(program));
        self.programs.len() - 1
    }

    /// Забирает то, что собралось в фоне.
    pub fn collect(&mut self) {
        while let Some((id, pipeline)) = self.builder.take() {
            self.pending -= 1;
            self.made[id].raw.get_or_insert(pipeline);
        }
    }

    pub fn count(&self) -> usize {
        self.made.len()
    }

    pub fn is_ready(&self, id: PipelineId) -> bool {
        self.made[id].raw.is_some()
    }

    pub fn get(&self, id: PipelineId) -> (&RenderPipeline, u32) {
        let made = &self.made[id];
        (made.raw.as_ref().expect("этим конвейером рисуют, только когда он собран"), made.own_bytes)
    }

    /// Номер конвейера. can_wait: можно собрать в фоне; иначе он готов сразу.
    pub fn find(
        &mut self,
        device: &Device,
        layouts: &mut Layouts,
        program: ProgramId,
        classes: &[Class],
        state: &State,
        can_wait: bool,
    ) -> PipelineId {
        let key = (program, Box::from(classes), *state);
        let known = self.known.get(&key).copied();
        if let Some(id) = known.filter(|&id| can_wait || self.is_ready(id)) {
            return id;
        }
        let about = Rc::clone(&self.programs[program]);
        let textures = layouts.textures(device, &about, classes).clone();
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layouts.shared), Some(&layouts.own), Some(&textures)],
            immediate_size: 0,
        });
        let order = Order {
            device: device.clone(),
            complaints: Arc::clone(&self.complaints),
            layout,
            modules: Arc::clone(&about.modules),
            rows: Arc::clone(&about.rows),
            is_points: about.is_points,
            state: *state,
        };
        let id = known.unwrap_or_else(|| {
            self.made.push(Made { raw: None, own_bytes: (about.own_size as u32 * 4).max(16) });
            self.known.insert(key, self.made.len() - 1);
            self.made.len() - 1
        });
        if can_wait {
            self.pending += 1;
            self.builder.start(id, order);
        } else {
            self.made[id].raw = Some(order.build());
        }
        id
    }
}
