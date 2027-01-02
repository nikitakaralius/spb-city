use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use wgpu::*;

enum Garbage {
    Buffer(Buffer),
    Texture(Texture),
}

/// Сюда попадает ненужное: удалить его можно только после отправки, в которой оно ещё могло рисоваться.
#[derive(Clone, Default)]
pub struct Trash(Rc<RefCell<Vec<Garbage>>>);

/// wgpu на каждый выброшенный буфер перебирает все живые, поэтому за отправку выбрасываем немного
const DROPS: usize = 6;

impl Trash {
    /// Отдаёт память выброшенного; сами объекты уходят в spent и исчезают понемногу.
    pub fn sweep(&self, spent: &mut Vec<Buffer>) {
        for thing in self.0.borrow_mut().drain(..) {
            match thing {
                Garbage::Buffer(buffer) => {
                    buffer.destroy();
                    spent.push(buffer);
                }
                Garbage::Texture(texture) => texture.destroy(),
            }
        }
        spent.truncate(spent.len().saturating_sub(DROPS));
    }
}

/// Буфер сетки в видеокарте.
pub struct GpuBuffer {
    pub id: u32,
    pub raw: Buffer,
    /// какие числа в нём лежат
    pub version: Cell<u32>,
    /// байт было в памяти игры
    pub bytes: usize,
    /// в какой отправке его уже читают
    pub used_in: Cell<u32>,
    /// чисел в строке было и стало: видеокарта не читает один и три коротких числа
    pub size: usize,
    pub places: usize,
    pub is_normalized: bool,
    pub trash: Trash,
}

impl std::fmt::Debug for GpuBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "GpuBuffer({})", self.id)
    }
}

impl Drop for GpuBuffer {
    fn drop(&mut self) {
        self.trash.0.borrow_mut().push(Garbage::Buffer(self.raw.clone()));
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImageShape {
    pub width: u32,
    pub height: u32,
    /// слои или глубина
    pub layers: u32,
    pub mips: u32,
    pub samples: u32,
    pub format: TextureFormat,
    pub view: TextureViewDimension,
    /// в картинку рисуют
    pub is_target: bool,
}

/// Картинка в видеокарте.
pub struct Image {
    pub id: u32,
    pub raw: Texture,
    /// вся картинка: для чтения в шейдере
    pub view: TextureView,
    pub format: TextureFormat,
    pub has_mips: bool,
    /// в какой отправке её уже читают
    pub used_in: Cell<u32>,
    trash: Trash,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Image({}, {:?})", self.id, self.format)
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        self.trash.0.borrow_mut().push(Garbage::Texture(self.raw.clone()));
    }
}

impl Image {
    pub fn new(device: &Device, id: u32, shape: &ImageShape, trash: Trash) -> Self {
        let has_mips = shape.mips > 1;
        let mut usage = TextureUsages::TEXTURE_BINDING;
        if shape.samples == 1 {
            usage |= TextureUsages::COPY_DST | TextureUsages::COPY_SRC;
        }
        if shape.is_target || has_mips {
            usage |= TextureUsages::RENDER_ATTACHMENT;
        }
        let raw = device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d { width: shape.width, height: shape.height, depth_or_array_layers: shape.layers },
            mip_level_count: shape.mips,
            sample_count: shape.samples,
            dimension: if shape.view == TextureViewDimension::D3 { TextureDimension::D3 } else { TextureDimension::D2 },
            format: shape.format,
            usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = raw.create_view(&TextureViewDescriptor { dimension: Some(shape.view), ..Default::default() });
        Self { id, raw, view, format: shape.format, has_mips, used_in: Cell::new(u32::MAX), trash }
    }

    /// Дальняя граница глубины: вид кадра хранит её наоборот, единица у глаз.
    pub fn farthest(&self) -> f32 {
        if self.format == TextureFormat::Depth32Float { 0. } else { 1. }
    }

    /// Слой объёмной картинки выбирает сам проход, у остальных он уже выбран в виде.
    pub fn slice(&self, layer: u32) -> Option<u32> {
        (self.raw.dimension() == TextureDimension::D3).then_some(layer)
    }

    /// Один слой одного уровня: в него рисуют.
    pub fn target(&self, layer: u32, mip: u32) -> TextureView {
        let whole = TextureViewDescriptor { base_mip_level: mip, mip_level_count: Some(1), ..Default::default() };
        if self.raw.dimension() == TextureDimension::D3 {
            return self.raw.create_view(&whole);
        }
        self.raw.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..whole
        })
    }

    /// Заливает один слой верхнего уровня целиком.
    pub fn write(&self, queue: &Queue, layer: u32, data: &[u8]) {
        let (width, height) = (self.raw.width(), self.raw.height());
        let bytes_per_row = width * self.format.block_copy_size(None).expect("картинку такого вида не залить");
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &self.raw,
                mip_level: 0,
                origin: Origin3d { x: 0, y: 0, z: layer },
                aspect: TextureAspect::All,
            },
            data,
            TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: Some(height) },
            Extent3d { width, height, depth_or_array_layers: 1 },
        );
    }
}

/// Картинки и правила чтения одного материала. Сами картинки не держит: удалили их, и привязка больше не годится.
pub struct Bindings {
    pub id: u32,
    pub group: BindGroup,
    pub images: Vec<Weak<Image>>,
}

impl Bindings {
    pub fn is_alive(&self) -> bool {
        self.images.iter().all(|image| image.strong_count() > 0)
    }
}
