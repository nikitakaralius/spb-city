//! Вершины и индексы: загружает новое, обновляет изменённое и описывает раскладку столбцов.

use super::recorder::Recorder;
use crate::device::{Gpu, GpuBuffer};
use crate::scene::{Arriving, Attribute, Buffer, BufferData, Geometry, Numbers};
use crate::wgsl::Integer;
use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use wgpu::VertexFormat;

/// Вид столбца и число мест. Один и три коротких числа видеокарта не читает: места дополняются до двух и четырёх.
fn vertex_format(numbers: &Numbers, size: usize, is_normalized: bool) -> (VertexFormat, usize) {
    use VertexFormat::*;
    let places = match numbers.width() {
        4 => size,
        2 => {
            if size > 2 {
                4
            } else {
                2
            }
        }
        _ => 4,
    };
    let pick = |formats: &[VertexFormat]| formats[places - 1];
    let format = match (numbers, is_normalized) {
        (Numbers::F32(_), _) => pick(&[Float32, Float32x2, Float32x3, Float32x4]),
        (Numbers::I32(_), _) => pick(&[Sint32, Sint32x2, Sint32x3, Sint32x4]),
        (Numbers::U32(_), _) => pick(&[Uint32, Uint32x2, Uint32x3, Uint32x4]),
        (Numbers::I16(_), true) => pick(&[Snorm16, Snorm16x2, Snorm16x4, Snorm16x4]),
        (Numbers::I16(_), false) => pick(&[Sint16, Sint16x2, Sint16x4, Sint16x4]),
        (Numbers::U16(_), true) => pick(&[Unorm16, Unorm16x2, Unorm16x4, Unorm16x4]),
        (Numbers::U16(_), false) => pick(&[Uint16, Uint16x2, Uint16x4, Uint16x4]),
        (Numbers::I8(_), true) => Snorm8x4,
        (Numbers::I8(_), false) => Sint8x4,
        (Numbers::U8(_), true) => Unorm8x4,
        (Numbers::U8(_), false) => Uint8x4,
    };
    (format, places)
}

/// Дополняет строки до нужного числа мест: недостающее ноль, четвёртое единица. part: какие байты чисел.
fn widen(numbers: &Numbers, part: Range<usize>, size: usize, places: usize, is_normalized: bool) -> Vec<u8> {
    let width = numbers.width();
    let bits = width * 8 - usize::from(numbers.is_signed());
    let one = if is_normalized { (1u64 << bits) - 1 } else { 1 };
    let mut wide = Vec::with_capacity(part.len() / size * places);
    for row in numbers.bytes()[part].chunks_exact(size * width) {
        let start = wide.len();
        wide.extend_from_slice(row);
        wide.resize(start + places * width, 0);
        if places == 4 {
            wide[start + 3 * width..].copy_from_slice(&one.to_le_bytes()[..width]);
        }
    }
    wide
}

/// Столбец вершин: как его прочтёт видеокарта.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Column {
    pub name: String,
    pub format: VertexFormat,
    /// в байтах
    pub offset: u64,
    pub stride: u64,
    pub is_instanced: bool,
    /// номер буфера: столбцы одного буфера подключаются вместе
    pub source: usize,
    /// в памяти целое, а шейдер ждёт дробное
    pub integer: Option<Integer>,
}

/// Как лежат вершины сетки: у одинаковых раскладок один номер.
#[derive(Debug)]
pub struct Layout {
    pub id: u32,
    pub columns: Vec<Column>,
}

impl Layout {
    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.name == name)
    }
}

/// Помнит все раскладки.
#[derive(Default)]
pub struct LayoutBook(HashMap<Vec<Column>, Rc<Layout>>);

impl LayoutBook {
    pub fn read(&mut self, geometry: &Geometry) -> Rc<Layout> {
        let mut sources: Vec<&Buffer> = Vec::new();
        let describe = |name: &str, Attribute { buffer, size, offset, is_normalized }: &Attribute, source: usize| {
            let data = buffer.data();
            let width = data.numbers.width() as u64;
            let (format, places) = vertex_format(&data.numbers, *size, *is_normalized);
            let stride = if *size == data.stride { places } else { data.stride };
            let is_whole = !is_normalized && !matches!(data.numbers, Numbers::F32(_));
            let integer = if data.numbers.is_signed() { Integer::Signed } else { Integer::Unsigned };
            Column {
                name: name.to_owned(),
                format,
                offset: *offset as u64 * width,
                stride: stride as u64 * width,
                is_instanced: data.is_instanced,
                source,
                integer: is_whole.then_some(integer),
            }
        };
        let mut columns = Vec::new();
        for (name, attribute) in geometry.attributes() {
            let source = sources.iter().position(|known| **known == attribute.buffer).unwrap_or_else(|| {
                sources.push(&attribute.buffer);
                sources.len() - 1
            });
            columns.push(describe(name, attribute, source));
        }
        if let Some(known) = self.0.get(&columns) {
            return Rc::clone(known);
        }
        let layout = Rc::new(Layout { id: self.0.len() as u32 + 1, columns: columns.clone() });
        self.0.insert(columns, Rc::clone(&layout));
        layout
    }
}

/// Сколько байт отправлять за раз, чтобы между частями можно было посмотреть на часы. Строка любой ширины укладывается в них целиком.
const PART: usize = 3 << 16;

/// Отправляет числа, которым в видеокарте уже есть место.
fn refresh(gpu: &mut Gpu, data: &mut BufferData, stored: &GpuBuffer) {
    let BufferData { numbers, changes, .. } = data;
    let bytes = numbers.bytes();
    if stored.places != stored.size {
        let wide = widen(numbers, 0..bytes.len(), stored.size, stored.places, stored.is_normalized);
        gpu.write_buffer(&stored.raw, 0, &wide);
    } else if changes.is_empty() {
        gpu.write_buffer(&stored.raw, 0, bytes);
    } else {
        let width = numbers.width();
        for change in changes.iter() {
            let from = (change.start * width) & !3;
            let to = bytes.len().min((change.end * width).next_multiple_of(4));
            if to > from {
                gpu.write_buffer(&stored.raw, from, &bytes[from..to]);
            }
        }
    }
    stored.version.set(data.version);
    data.finish_upload();
}

/// Отправляет следующую часть нового буфера. Ответ: сколько байт; ноль, когда отправлять больше нечего.
fn send_part(gpu: &mut Gpu, numbers: &Numbers, Arriving { buffer, sent }: &mut Arriving) -> usize {
    let bytes = numbers.bytes();
    let part = *sent..bytes.len().min(*sent + PART);
    if part.is_empty() {
        return 0;
    }
    if buffer.places == buffer.size {
        gpu.write_buffer(&buffer.raw, part.start, &bytes[part.clone()]);
    } else {
        let wide = widen(numbers, part.clone(), buffer.size, buffer.places, buffer.is_normalized);
        gpu.write_buffer(&buffer.raw, part.start / buffer.size * buffer.places, &wide);
    }
    *sent = part.end;
    part.len()
}

fn create(recorder: &mut Recorder, data: &BufferData, is_index: bool, size: usize, is_normalized: bool) -> Rc<GpuBuffer> {
    let bytes = data.numbers.bytes().len();
    let places = if is_index || size != data.stride { size } else { vertex_format(&data.numbers, size, is_normalized).1 };
    let (id, raw, trash) = recorder.gpu.buffer(bytes / size * places, is_index);
    let (version, used_in) = (Cell::new(data.version), Cell::new(u32::MAX));
    Rc::new(GpuBuffer { id, raw, version, bytes, used_in, size, places, is_normalized, trash })
}

/// Как сетка читает буфер.
#[derive(Clone, Copy)]
struct Reading {
    is_index: bool,
    size: usize,
    is_normalized: bool,
}

/// Отправляет новый буфер, пока есть запас байт. true: он в видеокарте целиком.
fn send(recorder: &mut Recorder, buffer: &Buffer, reading: Reading, budget: &mut usize) -> bool {
    let mut data = buffer.data_mut();
    let data = &mut *data;
    if data.stored.is_some() {
        return true;
    }
    let Reading { is_index, size, is_normalized } = reading;
    let mut arriving = match data.arriving.take().filter(|arriving| arriving.buffer.version.get() == data.version) {
        Some(arriving) => arriving,
        None => Arriving { buffer: create(recorder, data, is_index, size, is_normalized), sent: 0 },
    };
    while arriving.sent < arriving.buffer.bytes {
        if *budget == 0 {
            data.arriving = Some(arriving);
            return false;
        }
        *budget = budget.saturating_sub(send_part(&mut recorder.gpu, &data.numbers, &mut arriving));
    }
    data.stored = Some(arriving.buffer);
    data.finish_upload();
    true
}

/// Буфер в видеокарте, свежий.
pub fn store(recorder: &mut Recorder, buffer: &Buffer, is_index: bool, size: usize, is_normalized: bool) -> Rc<GpuBuffer> {
    {
        let mut data = buffer.data_mut();
        let data = &mut *data;
        let bytes = data.numbers.bytes().len();
        if let Some(stored) = &data.stored {
            if stored.version.get() == data.version {
                return Rc::clone(stored);
            }
            if bytes == 0 || stored.bytes == bytes {
                let stored = Rc::clone(stored);
                if stored.used_in.get() == recorder.turn {
                    recorder.flush_partway();
                }
                refresh(&mut recorder.gpu, data, &stored);
                return stored;
            }
            data.stored = None;
        }
    }
    let mut everything = usize::MAX;
    send(recorder, buffer, Reading { is_index, size, is_normalized }, &mut everything);
    Rc::clone(buffer.data().stored.as_ref().expect("без предела буфер уезжает целиком"))
}

/// Загружает сетку по частям, пока есть запас байт. true: она в видеокарте целиком.
pub fn send_all(recorder: &mut Recorder, geometry: &Geometry, budget: &mut usize) -> bool {
    let columns = geometry.attributes().map(|(_, attribute)| {
        let Attribute { buffer, size, is_normalized, .. } = attribute;
        (buffer, Reading { is_index: false, size: *size, is_normalized: *is_normalized })
    });
    let index = geometry.index().map(|index| (index, Reading { is_index: true, size: 1, is_normalized: false }));
    columns.chain(index).all(|(buffer, reading)| send(recorder, buffer, reading, budget))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widen_three_bytes_gets_one_at_the_end() {
        // Arrange
        let numbers = Numbers::U8(vec![1, 2, 3, 4, 5, 6]);

        // Act
        let wide = [false, true].map(|is_normalized| widen(&numbers, 0..6, 3, 4, is_normalized));

        // Assert
        assert_eq!(wide, [[1, 2, 3, 1, 4, 5, 6, 1], [1, 2, 3, 255, 4, 5, 6, 255]]);
    }

    #[test]
    fn widen_normalized_shorts_keep_sign_bit_free() {
        // Arrange
        let numbers = Numbers::I16(vec![-1, 2, 3]);

        // Act
        let wide = widen(&numbers, 0..6, 3, 4, true);

        // Assert
        assert_eq!(bytemuck::pod_collect_to_vec::<u8, i16>(&wide), [-1, 2, 3, 32767]);
    }

    #[test]
    fn read_same_shape_returns_same_layout() {
        // Arrange
        let mut book = LayoutBook::default();
        let create = |size| Geometry::new().with("position", Attribute::vertices(vec![0f32; 12], size));

        // Act
        let ids = [create(3), create(3), create(2)].map(|geometry| book.read(&geometry).id);

        // Assert
        assert_eq!(ids, [1, 1, 2]);
    }
}
