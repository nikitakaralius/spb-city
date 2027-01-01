//! Отсечение на видеокарте: готовит работу, собирает уцелевшее в один буфер.

use crate::choose::{Draw, Material};
use crate::clusters::Clusters;
use crate::geometry::{PLACE_STRIDE, WALL_STRIDE};
use crate::signal::signal;
use glam::Mat4;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::*;

/// Размер пирамиды глубины: степени двойки, чтобы уровни делились ровно.
const PYRAMID: (u32, u32) = (512, 256);
const PYRAMID_LEVELS: u32 = 10;
const MAX_TASKS: usize = 65536;
const MAX_CALLS: usize = 2048;
/// Сколько слов уцелевшего помещается за кадр.
const ROOM: u32 = 6 << 20;
const PASSES: u64 = 4;
const VIEW_SIZE: u64 = 80;

/// Вызов, аргументы которого заполняет видеокарта.
#[derive(Clone, Copy)]
pub struct Packed {
    pub material: Material,
    pub group: u32,
    /// где аргументы, в байтах
    pub arguments: u64,
    /// где предметы, в байтах; None: поверхность, в общем буфере её индексы
    pub places: Option<u64>,
}

/// Работа одного прохода: что проверить и что потом рисовать.
pub struct Batch {
    view: u32,
    tasks: u32,
    pub calls: Vec<Packed>,
}

/// Что набрали за кадр, прежде чем отправить видеокарте.
#[derive(Default)]
struct Frame {
    views: Vec<u8>,
    tasks: Vec<[u32; 2]>,
    calls: Vec<[u32; 4]>,
    arguments: Vec<[u32; 5]>,
    room: u32,
}

pub struct Culling {
    clusters: Clusters,
    stride: usize,
    views: Buffer,
    tasks: Buffer,
    calls: Buffer,
    pub arguments: Buffer,
    pub packed: Buffer,
    cull: ComputePipeline,
    pyramid: Pyramid,
    group: BindGroup,
    frame: Frame,
}

impl Culling {
    pub fn new(device: &Device, clusters: Clusters, depth: &TextureView) -> Self {
        let filled = |label, contents: &[u8]| {
            device.create_buffer_init(&BufferInitDescriptor { label: Some(label), contents, usage: BufferUsages::STORAGE })
        };
        let empty = |label, size, usage| {
            let usage = usage | BufferUsages::COPY_DST;
            device.create_buffer(&BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false })
        };
        let stride = VIEW_SIZE.next_multiple_of(device.limits().min_uniform_buffer_offset_alignment.into());
        let boxes = filled("clusters", bytemuck::cast_slice(&clusters.all));
        let source = filled("source", bytemuck::cast_slice(&clusters.words));
        let views = empty("views", stride * PASSES, BufferUsages::UNIFORM);
        let tasks = empty("tasks", MAX_TASKS as u64 * 8, BufferUsages::STORAGE);
        let calls = empty("calls", MAX_CALLS as u64 * 16, BufferUsages::STORAGE);
        let packed = empty("packed", u64::from(ROOM) * 4, BufferUsages::STORAGE | BufferUsages::INDEX | BufferUsages::VERTEX);
        let usage = BufferUsages::STORAGE | BufferUsages::INDIRECT | BufferUsages::COPY_SRC;
        let arguments = empty("arguments", MAX_CALLS as u64 * 20, usage);

        let layout = layout(device);
        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(include_wgsl!("../shaders/cull.wgsl"));
        let cull = pipeline(device, &module, "cull", Some(&pipeline_layout));
        let pyramid = Pyramid::new(device, depth);
        let view = BufferBinding { buffer: &views, offset: 0, size: BufferSize::new(VIEW_SIZE) };
        let entry = |binding, resource| BindGroupEntry { binding, resource };
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("cull"),
            layout: &layout,
            entries: &[
                entry(0, BindingResource::Buffer(view)),
                entry(1, boxes.as_entire_binding()),
                entry(2, tasks.as_entire_binding()),
                entry(3, calls.as_entire_binding()),
                entry(4, source.as_entire_binding()),
                entry(5, packed.as_entire_binding()),
                entry(6, arguments.as_entire_binding()),
                entry(7, BindingResource::TextureView(&pyramid.whole)),
            ],
        });
        Self { clusters, stride: stride as usize, views, tasks, calls, arguments, packed, cull, pyramid, group, frame: Frame::default() }
    }

    pub fn resize(&mut self, device: &Device, depth: &TextureView) {
        self.pyramid.watch(device, depth);
    }

    pub fn begin(&mut self) {
        self.frame = Frame::default();
    }

    /// Ставит проход в очередь. `is_covered`: ближние стены уже нарисованы, за ними можно не рисовать.
    pub fn add(&mut self, draws: &[Draw], matrix: Mat4, is_covered: bool) -> Batch {
        let Frame { views, tasks, calls, arguments, room } = &mut self.frame;
        let (first_task, view) = (tasks.len() as u32, views.len() as u32);
        views.extend_from_slice(bytemuck::cast_slice(&matrix.to_cols_array()));
        views.extend_from_slice(bytemuck::cast_slice(&[u32::from(is_covered), first_task, 0, 0]));
        views.resize(view as usize + self.stride, 0);
        let mut batch = Batch { view, tasks: 0, calls: Vec::new() };
        let mut previous = None;
        for draw in draws {
            let words = match draw.material {
                Material::Wall | Material::WallFar => Some(WALL_STRIDE as u32 / 4),
                Material::Instanced => Some(PLACE_STRIDE as u32 / 4),
                _ => None,
            };
            let range = if words.is_some() { &draw.instances } else { &draw.indices };
            let clusters = self.clusters.spans[draw.part].within(range);
            let length = (range.end - range.start) * words.unwrap_or(1);
            if calls.len() == MAX_CALLS || *room + length > ROOM || tasks.len() + clusters.len() > MAX_TASKS {
                break;
            }
            if previous != Some((draw.part, draw.material)) {
                previous = Some((draw.part, draw.material));
                let call = calls.len() as u32;
                let count = draw.indices.end - draw.indices.start;
                arguments.push(match words {
                    Some(_) => [count, 0, draw.indices.start, draw.base_vertex as u32, 0],
                    None => [0, 1, *room, draw.base_vertex as u32, 0],
                });
                calls.push([*room, call * 5 + u32::from(words.is_some()), words.unwrap_or(1), 0]);
                batch.calls.push(Packed {
                    material: draw.material,
                    group: draw.group,
                    arguments: u64::from(call) * 20,
                    places: words.map(|_| u64::from(*room) * 4),
                });
            }
            let call = calls.len() as u32 - 1;
            tasks.extend(clusters.map(|cluster| [cluster, call]));
            *room += length;
        }
        batch.tasks = tasks.len() as u32 - first_task;
        batch
    }

    pub fn send(&self, queue: &Queue) {
        queue.write_buffer(&self.views, 0, &self.frame.views);
        queue.write_buffer(&self.tasks, 0, bytemuck::cast_slice(&self.frame.tasks));
        queue.write_buffer(&self.calls, 0, bytemuck::cast_slice(&self.frame.calls));
        queue.write_buffer(&self.arguments, 0, bytemuck::cast_slice(&self.frame.arguments));
    }

    /// Сколько треугольников уцелело в последнем кадре.
    pub async fn survivors(&self, device: &Device, queue: &Queue) -> u32 {
        let size = self.frame.arguments.len() as u64 * 20;
        let usage = BufferUsages::MAP_READ | BufferUsages::COPY_DST;
        let copy = device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&self.arguments, 0, &copy, 0, size);
        queue.submit([encoder.finish()]);
        let (send, mapped) = signal();
        copy.map_async(MapMode::Read, .., move |result| send(result.is_ok()));
        if !mapped.await {
            return 0;
        }
        let bytes = copy.get_mapped_range(..).expect("буфер открыт");
        bytemuck::cast_slice::<u8, [u32; 5]>(&bytes).iter().map(|call| call[0] / 3 * call[1]).sum()
    }

    pub fn run(&self, encoder: &mut CommandEncoder, batches: &[Batch], with_pyramid: bool) {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor { label: Some("cull"), timestamp_writes: None });
        if with_pyramid {
            self.pyramid.build(&mut pass);
        }
        pass.set_pipeline(&self.cull);
        for batch in batches {
            pass.set_bind_group(0, &self.group, &[batch.view]);
            pass.dispatch_workgroups(batch.tasks, 1, 1);
        }
    }
}

/// Уменьшенные копии глубины: одна проверка вместо тысяч точек.
struct Pyramid {
    first: ComputePipeline,
    next: ComputePipeline,
    levels: Vec<TextureView>,
    whole: TextureView,
    base: BindGroup,
    steps: Vec<BindGroup>,
}

impl Pyramid {
    fn new(device: &Device, depth: &TextureView) -> Self {
        let module = device.create_shader_module(include_wgsl!("../shaders/depths.wgsl"));
        let (first, next) = (pipeline(device, &module, "first", None), pipeline(device, &module, "next", None));
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("pyramid"),
            size: Extent3d { width: PYRAMID.0, height: PYRAMID.1, depth_or_array_layers: 1 },
            mip_level_count: PYRAMID_LEVELS,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R32Float,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::STORAGE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let level =
            |base_mip_level| texture.create_view(&TextureViewDescriptor { base_mip_level, mip_level_count: Some(1), ..Default::default() });
        let levels: Vec<TextureView> = (0..PYRAMID_LEVELS).map(level).collect();
        let steps = levels.windows(2).map(|pair| {
            let entries = [
                BindGroupEntry { binding: 1, resource: BindingResource::TextureView(&pair[1]) },
                BindGroupEntry { binding: 2, resource: BindingResource::TextureView(&pair[0]) },
            ];
            device.create_bind_group(&BindGroupDescriptor { label: None, layout: &next.get_bind_group_layout(0), entries: &entries })
        });
        let steps = steps.collect();
        let base = Self::base(device, &first, &levels[0], depth);
        Self { whole: texture.create_view(&Default::default()), first, next, levels, base, steps }
    }

    fn base(device: &Device, first: &ComputePipeline, level: &TextureView, depth: &TextureView) -> BindGroup {
        let entries = [
            BindGroupEntry { binding: 0, resource: BindingResource::TextureView(depth) },
            BindGroupEntry { binding: 1, resource: BindingResource::TextureView(level) },
        ];
        device.create_bind_group(&BindGroupDescriptor { label: None, layout: &first.get_bind_group_layout(0), entries: &entries })
    }

    fn watch(&mut self, device: &Device, depth: &TextureView) {
        self.base = Self::base(device, &self.first, &self.levels[0], depth);
    }

    fn build(&self, pass: &mut ComputePass) {
        pass.set_pipeline(&self.first);
        pass.set_bind_group(0, &self.base, &[]);
        pass.dispatch_workgroups(PYRAMID.0 / 8, PYRAMID.1 / 8, 1);
        pass.set_pipeline(&self.next);
        for (i, step) in self.steps.iter().enumerate() {
            let side = |full: u32| (full >> (i + 1)).max(1).div_ceil(8);
            pass.set_bind_group(0, step, &[]);
            pass.dispatch_workgroups(side(PYRAMID.0), side(PYRAMID.1), 1);
        }
    }
}

fn pipeline(device: &Device, module: &ShaderModule, name: &str, layout: Option<&PipelineLayout>) -> ComputePipeline {
    device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: Some(name),
        layout,
        module,
        entry_point: Some(name),
        compilation_options: Default::default(),
        cache: None,
    })
}

fn layout(device: &Device) -> BindGroupLayout {
    let entry = |binding, ty| BindGroupLayoutEntry { binding, visibility: ShaderStages::COMPUTE, ty, count: None };
    let buffer = |ty, has_dynamic_offset| BindingType::Buffer { ty, has_dynamic_offset, min_binding_size: None };
    let (read, write) = (BufferBindingType::Storage { read_only: true }, BufferBindingType::Storage { read_only: false });
    let depths = BindingType::Texture {
        sample_type: TextureSampleType::Float { filterable: false },
        view_dimension: TextureViewDimension::D2,
        multisampled: false,
    };
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some("cull"),
        entries: &[
            entry(0, buffer(BufferBindingType::Uniform, true)),
            entry(1, buffer(read, false)),
            entry(2, buffer(read, false)),
            entry(3, buffer(read, false)),
            entry(4, buffer(read, false)),
            entry(5, buffer(write, false)),
            entry(6, buffer(write, false)),
            entry(7, depths),
        ],
    })
}
