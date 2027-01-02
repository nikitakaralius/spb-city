//! Видеокарта целиком: создаёт вещи и выполняет накопленные команды.

use super::carrier::Carrier;
use super::pipelines::{Layouts, Pipelines};
use super::resources::Trash;
use super::tools::Tools;
use super::*;
use crate::scene::{MagFilter, MinFilter, Sampling, Wrap};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use wgpu::{Buffer, *};

const NUMBERS: u64 = 1 << 20;

fn numbers_buffer(device: &Device, size: u64) -> Buffer {
    let usage = BufferUsages::UNIFORM | BufferUsages::COPY_DST;
    device.create_buffer(&BufferDescriptor { label: Some("numbers"), size, usage, mapped_at_creation: false })
}

fn numbers_group(device: &Device, layout: &BindGroupLayout, buffer: &Buffer, size: u64) -> BindGroup {
    let resource = BindingResource::Buffer(BufferBinding { buffer, offset: 0, size: BufferSize::new(size) });
    device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &[BindGroupEntry { binding: 0, resource }] })
}

fn address(wrap: Wrap) -> AddressMode {
    match wrap {
        Wrap::Clamp => AddressMode::ClampToEdge,
        Wrap::Repeat => AddressMode::Repeat,
        Wrap::Mirror => AddressMode::MirrorRepeat,
    }
}

fn describe_sampling(sampling: &Sampling, class: Class) -> SamplerDescriptor<'static> {
    use FilterMode::{Linear, Nearest};
    let is_exact = class == Class::Exact;
    let (min, mip) = match sampling.min {
        _ if is_exact => (Nearest, MipmapFilterMode::Nearest),
        MinFilter::Nearest => (Nearest, MipmapFilterMode::Nearest),
        MinFilter::Linear | MinFilter::LinearMipNearest => (Linear, MipmapFilterMode::Nearest),
        MinFilter::NearestMipLinear => (Nearest, MipmapFilterMode::Linear),
        MinFilter::LinearMipLinear => (Linear, MipmapFilterMode::Linear),
    };
    let mag = if !is_exact && sampling.mag == MagFilter::Linear { Linear } else { Nearest };
    let is_smooth = mag == Linear && min == Linear && mip == MipmapFilterMode::Linear;
    SamplerDescriptor {
        address_mode_u: address(sampling.wrap_x),
        address_mode_v: address(sampling.wrap_y),
        address_mode_w: address(sampling.wrap_z),
        mag_filter: mag,
        min_filter: min,
        mipmap_filter: mip,
        lod_max_clamp: if sampling.min.uses_mips() { 32. } else { 0. },
        anisotropy_clamp: if is_smooth { sampling.anisotropy.clamp(1, 16) } else { 1 },
        compare: (class == Class::Compare).then_some(CompareFunction::LessEqual),
        ..Default::default()
    }
}

/// Номер картинки, правила её чтения и способ.
pub type Picture = (u32, Sampling, Class);

pub struct Gpu {
    pub device: Device,
    queue: Queue,
    carrier: Carrier,
    pub window: Window,
    pub name: String,
    pub complaints: Arc<Complaints>,
    pub pipelines: Pipelines,
    pub questions: Questions,
    layouts: Layouts,
    tools: Tools,
    samplers: HashMap<(Sampling, Class), Sampler>,
    last: u32,
    /// размер общих значений в байтах
    shared: u64,
    /// числа шейдеров всех проходов одной отправки
    numbers: Buffer,
    shared_group: BindGroup,
    own_groups: HashMap<u32, BindGroup>,
    trash: Trash,
    /// удалённые буферы: память уже отдана, осталось выбросить сами объекты
    spent: Vec<Buffer>,
    /// сколько раз что-то загружали
    pub uploads: u32,
}

impl Gpu {
    /// shared: размер общих значений в числах.
    pub fn new(opened: Opened, (width, height): (u32, u32), shared: usize) -> Self {
        let Opened { device, queue, surface, name, complaints } = opened;
        let trash = Trash::default();
        let window = match surface {
            Some((surface, config)) => Window::Surface { surface, config },
            None => Window::hidden(&device, width, height, trash.clone()),
        };
        let layouts = Layouts::new(&device);
        let numbers = numbers_buffer(&device, NUMBERS);
        let shared = shared as u64 * 4;
        Self {
            carrier: Carrier::new(),
            tools: Tools::new(&device),
            questions: Questions::new(&device, &queue),
            shared_group: numbers_group(&device, &layouts.shared, &numbers, shared),
            pipelines: Pipelines::new(Arc::clone(&complaints)),
            samplers: HashMap::new(),
            own_groups: HashMap::new(),
            spent: Vec::new(),
            last: 0,
            uploads: 0,
            layouts,
            shared,
            numbers,
            window,
            name,
            complaints,
            trash,
            device,
            queue,
        }
    }

    pub fn has(&self, feature: Features) -> bool {
        self.device.features().contains(feature)
    }

    fn next(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    /// Размер в байтах дополняется до четырёх.
    pub fn buffer(&mut self, size: usize, is_index: bool) -> (u32, Buffer, Trash) {
        let usage = if is_index { BufferUsages::INDEX } else { BufferUsages::VERTEX } | BufferUsages::COPY_DST;
        #[cfg(test)]
        let usage = usage | BufferUsages::COPY_SRC;
        let size = (size.max(4) as u64).next_multiple_of(4);
        let raw = self.device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
        (self.next(), raw, self.trash.clone())
    }

    /// Запись в буфер идёт кусками по четыре байта: хвост дополняется нулями.
    pub fn write_buffer(&mut self, buffer: &Buffer, offset: usize, data: &[u8]) {
        self.uploads += 1;
        let whole = data.len() & !3;
        self.carrier.write(&self.device, &self.queue, buffer, offset as u64, &data[..whole]);
        if whole < data.len() {
            let mut tail = [0; 4];
            tail[..data.len() - whole].copy_from_slice(&data[whole..]);
            self.carrier.write(&self.device, &self.queue, buffer, (offset + whole) as u64, &tail);
        }
    }

    pub fn image(&mut self, shape: &ImageShape) -> Rc<Image> {
        let id = self.next();
        Rc::new(Image::new(&self.device, id, shape, self.trash.clone()))
    }

    pub fn write_image(&mut self, image: &Image, layer: u32, data: &[u8]) {
        self.uploads += 1;
        image.write(&self.queue, layer, data);
    }

    /// Картинки программы с правилами чтения, по порядку её списка.
    pub fn bindings(&mut self, program: ProgramId, images: &[Rc<Image>], pictures: &[Picture]) -> Bindings {
        for &(_, sampling, class) in pictures {
            let create = || self.device.create_sampler(&describe_sampling(&sampling, class));
            self.samplers.entry((sampling, class)).or_insert_with(create);
        }
        let classes: Vec<Class> = pictures.iter().map(|picture| picture.2).collect();
        let program = &self.pipelines.programs[program];
        let layout = self.layouts.textures(&self.device, program, &classes);
        let entries: Vec<BindGroupEntry> = program
            .textures
            .iter()
            .zip(images.iter().zip(pictures))
            .flat_map(|(texture, (image, &(_, sampling, class)))| {
                [
                    BindGroupEntry { binding: texture.binding, resource: BindingResource::TextureView(&image.view) },
                    BindGroupEntry { binding: texture.binding + 1, resource: BindingResource::Sampler(&self.samplers[&(sampling, class)]) },
                ]
            })
            .collect();
        let group = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries });
        Bindings { id: self.next(), group, images: images.iter().map(Rc::downgrade).collect() }
    }

    pub fn pipeline(&mut self, program: ProgramId, classes: &[Class], state: &State, can_wait: bool) -> PipelineId {
        self.pipelines.find(&self.device, &mut self.layouts, program, classes, state, can_wait)
    }

    pub fn resize_window(&mut self, width: u32, height: u32) {
        self.window.resize(&self.device, width, height, self.trash.clone());
    }

    /// Показывать кадр сразу, не дожидаясь экрана.
    pub fn show_at_once(&mut self, is_at_once: bool) {
        self.window.show_at_once(&self.device, is_at_once);
    }

    /// Отдаёт память всего, что больше не нужно. Зовут после отправки.
    pub fn sweep(&mut self) {
        self.trash.sweep(&mut self.spent);
    }

    fn upload_numbers(&mut self, numbers: &[u32]) {
        let bytes: &[u8] = bytemuck::cast_slice(numbers);
        if self.numbers.size() < bytes.len() as u64 {
            self.numbers = numbers_buffer(&self.device, (bytes.len() as u64 * 2).next_multiple_of(256));
            self.shared_group = numbers_group(&self.device, &self.layouts.shared, &self.numbers, self.shared);
            self.own_groups.clear();
        }
        self.carrier.write(&self.device, &self.queue, &self.numbers, 0, bytes);
    }

    /// Просит у видеокарты время законченных отправок.
    pub fn read_clocks(&self) {
        self.questions.read_clocks(&self.device, &self.queue);
    }

    /// Выполняет команды; числа шейдеров лежат одним куском, команды знают места в нём.
    /// turn: номер отправки, под ним придут ответы о её времени и видимости.
    pub fn run(&mut self, commands: &Commands, numbers: &[u32], turn: u32, is_timed: bool) {
        self.upload_numbers(numbers);
        let (mut passes, mut is_probed) = (0, false);
        for command in &commands.list {
            match command {
                Command::Draw(draw) => {
                    let own = self.pipelines.get(draw.pipeline).1;
                    let (device, layout, numbers) = (&self.device, &self.layouts.own, &self.numbers);
                    self.own_groups.entry(own).or_insert_with(|| numbers_group(device, layout, numbers, own.into()));
                }
                Command::Pass(_) => passes += 1,
                Command::ProbeBegin => is_probed = true,
                _ => {}
            }
        }
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor::default());
        let mut shown = Vec::new();
        let mut list = commands.list.iter().peekable();
        let timer = if is_timed && passes > 0 { self.questions.start_clock(turn) } else { None };
        let mut started = 0;
        while let Some(command) = list.next() {
            match command {
                Command::Pass(pass) => {
                    started += 1;
                    let clock = timer.and_then(|timer| self.questions.marks(timer, started == 1, started == passes));
                    let mut drawing = self.begin(&mut encoder, pass, clock);
                    let mut bound = Bound::default();
                    while let Some(next) = list.next_if(|next| matches!(next, Command::Draw(_) | Command::ProbeBegin | Command::ProbeEnd)) {
                        match next {
                            Command::Draw(draw) => self.draw(&mut drawing, &mut bound, commands, draw),
                            Command::ProbeBegin => drawing.begin_occlusion_query(0),
                            _ => drawing.end_occlusion_query(),
                        }
                    }
                }
                Command::Draw(_) | Command::ProbeBegin | Command::ProbeEnd => panic!("рисовать можно только внутри прохода"),
                Command::Copy { from, to } => {
                    encoder.copy_texture_to_texture(from.raw.as_image_copy(), to.raw.as_image_copy(), to.raw.size());
                }
                Command::Mipmaps { image, layer } => self.tools.shrink(&self.device, &mut encoder, image, *layer),
                Command::ResolveDepth { from, to } => self.tools.resolve_depth(&self.device, &mut encoder, from, to),
                Command::Fill { color, layer, depth, background, rect } => {
                    self.tools.fill(&self.device, &mut encoder, color, *layer, depth.as_deref(), *background, *rect);
                }
                Command::Present { image, over } => shown.extend(self.present(&mut encoder, image, over.as_deref())),
            }
        }
        let seen = is_probed.then(|| self.questions.gather_seen(&self.device, &mut encoder));
        self.carrier.send(&self.queue, Some(encoder.finish()));
        match timer {
            Some(timer) => self.questions.clock_sent(&self.queue, timer),
            None if is_timed => self.questions.leave_untimed(turn),
            None => {}
        }
        if let Some(seen) = seen {
            self.questions.wait_seen(seen, turn);
        }
        for frame in shown {
            self.queue.present(frame);
        }
    }

    fn present(&mut self, encoder: &mut CommandEncoder, image: &Image, over: Option<&Image>) -> Option<SurfaceTexture> {
        let (frame, view, size, format) = match &self.window {
            Window::Hidden(to) => (None, to.view.clone(), (to.raw.width(), to.raw.height()), to.format),
            Window::Surface { surface, config } => {
                let frame = match surface.get_current_texture() {
                    CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    CurrentSurfaceTexture::Outdated | CurrentSurfaceTexture::Lost => {
                        surface.configure(&self.device, config);
                        return None;
                    }
                    _ => return None,
                };
                let view = frame.texture.create_view(&TextureViewDescriptor::default());
                let size = (frame.texture.width(), frame.texture.height());
                (Some(frame), view, size, config.format)
            }
        };
        self.tools.present(&self.device, encoder, image, &view, size, format);
        if let Some(over) = over {
            self.tools.lay_over(&self.device, encoder, over, &view, format);
        }
        frame
    }

    fn begin(&self, encoder: &mut CommandEncoder, pass: &Pass, timestamp_writes: Option<RenderPassTimestampWrites>) -> RenderPass<'static> {
        let view = pass.color.target(pass.layer, 0);
        let resolve = pass.resolve.as_ref().map(|image| image.target(0, 0));
        let farthest = pass.depth.as_ref().map_or(1., |depth| depth.farthest());
        let depth = pass.depth.as_ref().map(|depth| depth.target(0, 0));
        let [r, g, b, a] = pass.background;
        let keep = |is_dropped| if is_dropped { StoreOp::Discard } else { StoreOp::Store };
        let color = RenderPassColorAttachment {
            view: &view,
            depth_slice: pass.color.slice(pass.layer),
            resolve_target: resolve.as_ref(),
            ops: Operations {
                load: if pass.clears_color { LoadOp::Clear(Color { r, g, b, a }) } else { LoadOp::Load },
                store: keep(pass.drops_color),
            },
        };
        let depth = depth.as_ref().map(|view| RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(Operations {
                load: if pass.clears_depth { LoadOp::Clear(farthest) } else { LoadOp::Load },
                store: keep(pass.drops_depth),
            }),
            stencil_ops: None,
        });
        let description = RenderPassDescriptor {
            color_attachments: &[Some(color)],
            depth_stencil_attachment: depth,
            timestamp_writes,
            occlusion_query_set: Some(self.questions.seen()),
            ..Default::default()
        };
        let mut drawing = encoder.begin_render_pass(&description).forget_lifetime();
        let (view, cut) = (pass.viewport, pass.scissor);
        drawing.set_viewport(view.x as f32, view.y as f32, view.width as f32, view.height as f32, 0., 1.);
        drawing.set_scissor_rect(cut.x, cut.y, cut.width, cut.height);
        drawing
    }

    fn draw(&self, pass: &mut RenderPass, bound: &mut Bound, commands: &Commands, draw: &Draw) {
        let (pipeline, own) = self.pipelines.get(draw.pipeline);
        if bound.pipeline != Some(draw.pipeline) {
            bound.pipeline = Some(draw.pipeline);
            pass.set_pipeline(pipeline);
        }
        if bound.shared != Some(draw.shared) {
            bound.shared = Some(draw.shared);
            pass.set_bind_group(0, &self.shared_group, &[draw.shared]);
        }
        if bound.own != Some((own, draw.own)) {
            bound.own = Some((own, draw.own));
            pass.set_bind_group(1, &self.own_groups[&own], &[draw.own]);
        }
        if bound.bindings != draw.bindings.id {
            bound.bindings = draw.bindings.id;
            pass.set_bind_group(2, &draw.bindings.group, &[]);
        }
        let offsets = &commands.offsets[draw.offsets.clone()];
        for (slot, buffer) in draw.buffers.rows.iter().enumerate() {
            let offset = offsets.get(slot).copied().unwrap_or(0);
            if bound.buffer(slot, [buffer.id, offset]) {
                pass.set_vertex_buffer(slot as u32, buffer.raw.slice(u64::from(offset)..));
            }
        }
        let calls = &commands.calls[draw.calls.clone()];
        let Some(index) = &draw.buffers.index else {
            for &[first, count, instance, instances] in calls {
                pass.draw(first..first + count, instance..instance + instances);
            }
            return;
        };
        if bound.index != index.id {
            bound.index = index.id;
            let format = if draw.buffers.is_wide_index { IndexFormat::Uint32 } else { IndexFormat::Uint16 };
            pass.set_index_buffer(index.raw.slice(..), format);
        }
        for &[first, count, instance, instances] in calls {
            pass.draw_indexed(first..first + count, 0, instance..instance + instances);
        }
    }

    /// Ждёт видеокарту и читает один слой картинки, без выравнивания строк.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read(&self, image: &Texture, layer: u32) -> Vec<u8> {
        let (width, height) = (image.width(), image.height());
        let row = width * image.format().block_copy_size(None).expect("картинку такого вида не прочитать");
        let stride = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let size = u64::from(stride) * u64::from(height);
        let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
        let copy = self.device.create_buffer(&BufferDescriptor { label: Some("read"), size, usage, mapped_at_creation: false });
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo { texture: image, mip_level: 0, origin: Origin3d { x: 0, y: 0, z: layer }, aspect: TextureAspect::All },
            TexelCopyBufferInfo {
                buffer: &copy,
                layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(stride), rows_per_image: Some(height) },
            },
            Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        copy.slice(..).map_async(MapMode::Read, |_| {});
        self.device.poll(PollType::wait_indefinitely()).expect("видеокарта отвечает");
        let view = copy.slice(..).get_mapped_range().expect("буфер открыт на чтение");
        let mut bytes = Vec::with_capacity((row * height) as usize);
        view.chunks(stride as usize).for_each(|line| bytes.extend_from_slice(&line[..row as usize]));
        bytes
    }
}

#[cfg(test)]
impl Gpu {
    /// Ждёт видеокарту и читает буфер сетки.
    pub fn read_buffer(&self, buffer: &Buffer) -> Vec<u8> {
        let usage = BufferUsages::COPY_DST | BufferUsages::MAP_READ;
        let copy = self.device.create_buffer(&BufferDescriptor { label: None, size: buffer.size(), usage, mapped_at_creation: false });
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.copy_buffer_to_buffer(buffer, 0, &copy, 0, buffer.size());
        self.queue.submit([encoder.finish()]);
        copy.slice(..).map_async(MapMode::Read, |_| {});
        self.device.poll(PollType::wait_indefinitely()).expect("видеокарта отвечает");
        copy.slice(..).get_mapped_range().expect("буфер открыт на чтение").to_vec()
    }
}

/// Что уже подключено в этом проходе: одно и то же второй раз не подключаем.
#[derive(Default)]
struct Bound {
    pipeline: Option<PipelineId>,
    shared: Option<u32>,
    own: Option<(u32, u32)>,
    bindings: u32,
    buffers: Vec<[u32; 2]>,
    index: u32,
}

impl Bound {
    /// Надо ли подключить буфер на это место. Остальные места остаются как были.
    fn buffer(&mut self, slot: usize, wanted: [u32; 2]) -> bool {
        if self.buffers.len() <= slot {
            self.buffers.resize(slot + 1, [0, 0]);
        }
        std::mem::replace(&mut self.buffers[slot], wanted) != wanted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_changed_in_one_slot_keeps_the_others() {
        // Arrange
        let mut bound = Bound::default();
        for slot in 0..3 {
            bound.buffer(slot, [7 + slot as u32, 0]);
        }

        // Act
        let connects = [bound.buffer(0, [20, 0]), bound.buffer(1, [8, 0]), bound.buffer(2, [9, 16])];

        // Assert
        assert_eq!(connects, [true, false, true]);
    }

    #[test]
    fn describe_sampling_smooth_exact_class_drops_filters() {
        // Arrange
        let sampling = Sampling::SMOOTH.with_anisotropy(16);

        // Act
        let [smooth, exact] = [Class::Smooth, Class::Exact].map(|class| describe_sampling(&sampling, class));

        // Assert
        assert_eq!((smooth.min_filter, smooth.anisotropy_clamp, smooth.lod_max_clamp), (FilterMode::Linear, 16, 32.));
        assert_eq!((exact.min_filter, exact.anisotropy_clamp, exact.lod_max_clamp), (FilterMode::Nearest, 1, 32.));
    }
}
