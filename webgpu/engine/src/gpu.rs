//! Всё, что лежит в видеокарте, по номерам, и выполнение команд.

use crate::commands::{Command, Commands, Draw, Id, Pass};
use crate::pipelines::{About, Layouts, Program, State};
use crate::questions::{Answer, Questions};
use crate::textures::{Image, Sampling, Shape};
use crate::tools::Tools;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use wgpu::*;

/// Номера движок раздаёт сам и подряд, поэтому хватает одного умножения: защита от подобранных ключей тут не нужна.
#[derive(Default)]
struct IdHasher(u64);

impl Hasher for IdHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, _: &[u8]) {
        unreachable!("ключ это всегда номер")
    }

    fn write_u32(&mut self, id: u32) {
        self.0 = u64::from(id).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

type ById<T> = HashMap<Id, T, BuildHasherDefault<IdHasher>>;

/// Вещи под номерами: номер не используется второй раз.
struct Shelf<T>(ById<T>);

impl<T> Shelf<T> {
    fn get(&self, id: Id) -> &T {
        self.0.get(&id).unwrap_or_else(|| panic!("нет {} под номером {id}", std::any::type_name::<T>()))
    }
}

struct Bindings {
    group: BindGroup,
    textures: Vec<Id>,
}

/// Холст, на котором показывают готовый кадр.
pub struct Screen {
    pub surface: Surface<'static>,
    pub config: SurfaceConfiguration,
}

pub struct Gpu {
    pub device: Device,
    pub queue: Queue,
    screens: Vec<Screen>,
    /// размер общих значений в байтах
    shared: u64,
    layouts: Layouts,
    tools: Tools,
    last: Id,
    programs: Shelf<Program>,
    pipelines: Shelf<(RenderPipeline, u32)>,
    buffers: Shelf<Buffer>,
    /// удалённые буферы: память уже отдана, осталось выбросить сами объекты
    spent: Vec<Buffer>,
    images: Shelf<Image>,
    samplers: Shelf<Sampler>,
    bindings: Shelf<Bindings>,
    /// числа шейдеров всех проходов одной отправки
    numbers: Buffer,
    shared_group: BindGroup,
    own_groups: ById<BindGroup>,
    questions: Questions,
}

/// wgpu на каждый выброшенный буфер перебирает все живые, поэтому за отправку выбрасываем немного
const DROPS: usize = 6;
const NUMBERS: u64 = 1 << 20;
/// пока игра не назвала размер общих значений
const SHARED: u64 = 16;

fn numbers_buffer(device: &Device, size: u64) -> Buffer {
    let usage = BufferUsages::UNIFORM | BufferUsages::COPY_DST;
    device.create_buffer(&BufferDescriptor { label: Some("numbers"), size, usage, mapped_at_creation: false })
}

fn numbers_group(device: &Device, layout: &BindGroupLayout, buffer: &Buffer, size: u64) -> BindGroup {
    let resource = BindingResource::Buffer(BufferBinding { buffer, offset: 0, size: BufferSize::new(size) });
    device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &[BindGroupEntry { binding: 0, resource }] })
}

impl Gpu {
    pub fn new(device: Device, queue: Queue, screen: Screen) -> Self {
        let layouts = Layouts::new(&device);
        let numbers = numbers_buffer(&device, NUMBERS);
        let shared_group = numbers_group(&device, &layouts.shared, &numbers, SHARED);
        Self {
            tools: Tools::new(&device),
            screens: vec![screen],
            shared: SHARED,
            layouts,
            last: 0,
            programs: Shelf(ById::default()),
            pipelines: Shelf(ById::default()),
            buffers: Shelf(ById::default()),
            spent: Vec::new(),
            images: Shelf(ById::default()),
            samplers: Shelf(ById::default()),
            bindings: Shelf(ById::default()),
            numbers,
            shared_group,
            own_groups: ById::default(),
            questions: Questions::new(&device, &queue),
            device,
            queue,
        }
    }

    fn next(&mut self) -> Id {
        self.last += 1;
        self.last
    }

    /// Договаривается о размере общих значений, до первой программы.
    pub fn share(&mut self, size: u32) {
        self.shared = u64::from(size) * 4;
        self.shared_group = numbers_group(&self.device, &self.layouts.shared, &self.numbers, self.shared);
    }

    pub fn program(&mut self, about: About) -> Id {
        let program = Program::new(&self.device, about);
        let id = self.next();
        self.programs.0.insert(id, program);
        id
    }

    pub fn pipeline(&mut self, state: &State) -> Id {
        let program = self.programs.get(state.program);
        let pipeline = self.layouts.pipeline(&self.device, program, state);
        let own = program.own_size * 4;
        let id = self.next();
        self.pipelines.0.insert(id, (pipeline, own));
        id
    }

    pub fn free_pipeline(&mut self, id: Id) {
        self.pipelines.0.remove(&id);
    }

    /// Размер в байтах кратен четырём.
    pub fn buffer(&mut self, size: u32, is_index: bool) -> Id {
        let usage = if is_index { BufferUsages::INDEX } else { BufferUsages::VERTEX } | BufferUsages::COPY_DST;
        let size = u64::from(size.max(4)).next_multiple_of(4);
        let buffer = self.device.create_buffer(&BufferDescriptor { label: None, size, usage, mapped_at_creation: false });
        let id = self.next();
        self.buffers.0.insert(id, buffer);
        id
    }

    pub fn write_buffer(&self, id: Id, offset: u32, data: &[u8]) {
        self.queue.write_buffer(self.buffers.get(id), offset.into(), data);
    }

    pub fn free_buffer(&mut self, id: Id) {
        if let Some(buffer) = self.buffers.0.remove(&id) {
            buffer.destroy();
            self.spent.push(buffer);
        }
    }

    pub fn image(&mut self, shape: &Shape) -> Id {
        let image = Image::new(&self.device, shape);
        let id = self.next();
        self.images.0.insert(id, image);
        id
    }

    /// Заливает один слой одного уровня целиком.
    pub fn write_image(&self, id: Id, layer: u32, mip: u32, data: &[u8]) {
        let texture = &self.images.get(id).texture;
        let (width, height) = ((texture.width() >> mip).max(1), (texture.height() >> mip).max(1));
        let bytes_per_row = width * texture.format().block_copy_size(None).expect("картинку такого вида не залить");
        self.queue.write_texture(
            TexelCopyTextureInfo { texture, mip_level: mip, origin: Origin3d { x: 0, y: 0, z: layer }, aspect: TextureAspect::All },
            data,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: Some(height) },
            Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }

    pub fn free_image(&mut self, id: Id) {
        if let Some(image) = self.images.0.remove(&id) {
            image.texture.destroy();
            self.bindings.0.retain(|_, bindings| !bindings.textures.contains(&id));
        }
    }

    pub fn sampler(&mut self, sampling: &Sampling) -> Id {
        let sampler = sampling.sampler(&self.device);
        let id = self.next();
        self.samplers.0.insert(id, sampler);
        id
    }

    /// Текстуры и сэмплеры программы по порядку её списка.
    pub fn bindings(&mut self, program: Id, classes: &str, textures: &[Id], samplers: &[Id]) -> Id {
        let program = self.programs.get(program);
        let layout = self.layouts.textures(&self.device, program, classes);
        let entries: Vec<BindGroupEntry> = program
            .textures
            .iter()
            .zip(textures.iter().zip(samplers))
            .flat_map(|(texture, (&image, &sampler))| {
                [
                    BindGroupEntry { binding: texture.binding, resource: BindingResource::TextureView(&self.images.get(image).view) },
                    BindGroupEntry { binding: texture.binding + 1, resource: BindingResource::Sampler(self.samplers.get(sampler)) },
                ]
            })
            .collect();
        let group = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout, entries: &entries });
        let id = self.next();
        self.bindings.0.insert(id, Bindings { group, textures: textures.to_vec() });
        id
    }

    /// Ещё один холст; отдаёт его номер, у самого первого ноль.
    pub fn add_screen(&mut self, screen: Screen) -> u32 {
        self.screens.push(screen);
        self.screens.len() as u32 - 1
    }

    pub fn resize(&mut self, screen: u32, width: u32, height: u32) {
        let screen = &mut self.screens[screen as usize];
        (screen.config.width, screen.config.height) = (width, height);
        screen.surface.configure(&self.device, &screen.config);
    }

    fn upload_numbers(&mut self, numbers: &[u8]) {
        if self.numbers.size() < numbers.len() as u64 {
            self.numbers = numbers_buffer(&self.device, (numbers.len() as u64 * 2).next_multiple_of(256));
            self.shared_group = numbers_group(&self.device, &self.layouts.shared, &self.numbers, self.shared);
            self.own_groups.clear();
        }
        self.queue.write_buffer(&self.numbers, 0, numbers);
    }

    pub fn answers(&self) -> Vec<Answer> {
        self.questions.take()
    }

    /// Выполняет команды; числа шейдеров лежат одним куском, команды знают места в нём.
    /// turn: номер отправки, под ним придут ответы о её времени и видимости.
    pub fn run(&mut self, commands: &[u32], numbers: &[u8], turn: u32, is_timed: bool) {
        self.spent.truncate(self.spent.len().saturating_sub(DROPS));
        self.upload_numbers(numbers);
        let (mut passes, mut is_probed) = (0, false);
        for command in Commands(commands) {
            let draw = match command {
                Command::Draw(draw) => draw,
                Command::Pass(_) => {
                    passes += 1;
                    continue;
                }
                Command::ProbeBegin => {
                    is_probed = true;
                    continue;
                }
                _ => continue,
            };
            let own = self.pipelines.get(draw.pipeline).1.max(16);
            if !self.own_groups.contains_key(&own) {
                self.own_groups.insert(own, numbers_group(&self.device, &self.layouts.own, &self.numbers, own.into()));
            }
        }
        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor::default());
        let mut shown = Vec::new();
        let mut list = Commands(commands).peekable();
        let is_timed = is_timed && passes > 0;
        let mut started = 0;
        while let Some(command) = list.next() {
            match command {
                Command::Pass(pass) => {
                    started += 1;
                    let clock = if is_timed { self.questions.clock(started == 1, started == passes) } else { None };
                    let mut drawing = self.begin(&mut encoder, &pass, clock);
                    let mut bound = Bound::default();
                    while let Some(next) = list.next_if(|next| matches!(next, Command::Draw(_) | Command::ProbeBegin | Command::ProbeEnd)) {
                        match next {
                            Command::Draw(draw) => self.draw(&mut drawing, &mut bound, &draw),
                            Command::ProbeBegin => drawing.begin_occlusion_query(0),
                            _ => drawing.end_occlusion_query(),
                        }
                    }
                }
                Command::Draw(_) | Command::ProbeBegin | Command::ProbeEnd => panic!("рисовать можно только внутри прохода"),
                Command::Copy { from, to } => {
                    let (from, to) = (&self.images.get(from).texture, &self.images.get(to).texture);
                    encoder.copy_texture_to_texture(from.as_image_copy(), to.as_image_copy(), to.size());
                }
                Command::Mipmaps { texture } => self.tools.shrink(&self.device, &mut encoder, self.images.get(texture)),
                Command::ResolveDepth { from, to } => {
                    self.tools.resolve_depth(&self.device, &mut encoder, self.images.get(from), self.images.get(to));
                }
                Command::Fill { color, layer, depth, background, rect } => {
                    let depth = (depth != 0).then(|| self.images.get(depth));
                    self.tools.fill(&self.device, &mut encoder, self.images.get(color), layer, depth, background, rect);
                }
                Command::Present { texture, screen } => {
                    let screen = &self.screens[screen as usize];
                    let (CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame)) =
                        screen.surface.get_current_texture()
                    else {
                        continue;
                    };
                    let view = frame.texture.create_view(&TextureViewDescriptor::default());
                    self.tools.present(&self.device, &mut encoder, self.images.get(texture), &view, &screen.config);
                    shown.push(frame);
                }
            }
        }
        let copy = (is_timed || is_probed).then(|| self.questions.gather(&self.device, &mut encoder, is_timed, is_probed));
        self.queue.submit([encoder.finish()]);
        if let Some(copy) = copy {
            self.questions.wait(copy, turn, is_timed, is_probed);
        }
        for frame in shown {
            self.queue.present(frame);
        }
    }

    fn begin(&self, encoder: &mut CommandEncoder, pass: &Pass, timestamp_writes: Option<RenderPassTimestampWrites>) -> RenderPass<'static> {
        let color = (pass.color != 0).then(|| self.images.get(pass.color).target(pass.layer, 0));
        let resolve = (pass.resolve != 0).then(|| self.images.get(pass.resolve).target(0, 0));
        let depth = (pass.depth != 0).then(|| self.images.get(pass.depth));
        let farthest = depth.map_or(1., Image::farthest);
        let depth = depth.map(|depth| depth.target(0, 0));
        let [r, g, b, a] = pass.background.map(f64::from);
        let depth_slice = if pass.color != 0 { self.images.get(pass.color).slice(pass.layer) } else { None };
        let color = color.as_ref().map(|view| RenderPassColorAttachment {
            view,
            depth_slice,
            resolve_target: resolve.as_ref(),
            ops: Operations {
                load: if pass.clears_color { LoadOp::Clear(Color { r, g, b, a }) } else { LoadOp::Load },
                store: if pass.drops_color { StoreOp::Discard } else { StoreOp::Store },
            },
        });
        let mut drawing = encoder
            .begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[color][..usize::from(pass.color != 0)],
                depth_stencil_attachment: depth.as_ref().map(|view| RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(Operations {
                        load: if pass.clears_depth { LoadOp::Clear(farthest) } else { LoadOp::Load },
                        store: if pass.drops_depth { StoreOp::Discard } else { StoreOp::Store },
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes,
                occlusion_query_set: Some(self.questions.seen()),
                ..Default::default()
            })
            .forget_lifetime();
        let (view, cut) = (pass.viewport, pass.scissor);
        drawing.set_viewport(view.x as f32, view.y as f32, view.width as f32, view.height as f32, 0., 1.);
        drawing.set_scissor_rect(cut.x, cut.y, cut.width, cut.height);
        drawing
    }

    fn draw(&self, pass: &mut RenderPass, bound: &mut Bound, draw: &Draw) {
        let (pipeline, own) = self.pipelines.get(draw.pipeline);
        if bound.pipeline != draw.pipeline {
            bound.pipeline = draw.pipeline;
            pass.set_pipeline(pipeline);
        }
        if bound.shared != Some(draw.shared) {
            bound.shared = Some(draw.shared);
            pass.set_bind_group(0, &self.shared_group, &[draw.shared]);
        }
        if bound.own != Some((*own, draw.own)) {
            bound.own = Some((*own, draw.own));
            pass.set_bind_group(1, &self.own_groups[&(*own).max(16)], &[draw.own]);
        }
        if bound.bindings != draw.bindings {
            bound.bindings = draw.bindings;
            pass.set_bind_group(2, &self.bindings.get(draw.bindings).group, &[]);
        }
        for (slot, &[buffer, offset]) in draw.buffers.iter().enumerate() {
            if bound.buffer(slot, [buffer, offset]) {
                pass.set_vertex_buffer(slot as u32, self.buffers.get(buffer).slice(u64::from(offset)..));
            }
        }
        if draw.index == 0 {
            for &[first, count, instance, instances] in draw.calls {
                pass.draw(first..first + count, instance..instance + instances);
            }
            return;
        }
        if bound.index != draw.index {
            bound.index = draw.index;
            let format = if draw.index_size == 4 { IndexFormat::Uint32 } else { IndexFormat::Uint16 };
            pass.set_index_buffer(self.buffers.get(draw.index).slice(..), format);
        }
        for &[first, count, instance, instances] in draw.calls {
            pass.draw_indexed(first..first + count, 0, instance..instance + instances);
        }
    }
}

/// Что уже подключено в этом проходе: одно и то же второй раз не подключаем.
#[derive(Default)]
struct Bound {
    pipeline: Id,
    shared: Option<u32>,
    own: Option<(u32, u32)>,
    bindings: Id,
    buffers: Vec<[u32; 2]>,
    index: Id,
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
        let mut bound = Bound::default();
        for slot in 0..3 {
            bound.buffer(slot, [7 + slot as u32, 0]);
        }

        let connects = [bound.buffer(0, [20, 0]), bound.buffer(1, [8, 0]), bound.buffer(2, [9, 16])];

        assert_eq!(connects, [true, false, true]);
    }

    #[test]
    fn shelf_finds_things_by_their_ids() {
        let mut shelf = Shelf(ById::default());
        for id in 1..2000 {
            shelf.0.insert(id, id * 3);
        }

        let found = [*shelf.get(1), *shelf.get(1999)];

        assert_eq!(found, [3, 5997]);
    }
}
