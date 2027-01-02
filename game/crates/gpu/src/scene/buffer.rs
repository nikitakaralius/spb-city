use crate::device::GpuBuffer;
use std::cell::{Ref, RefCell};
use std::ops::Range;
use std::rc::Rc;

/// Числа сетки в том виде, в каком они уйдут в видеокарту.
#[derive(Clone, Debug, PartialEq)]
pub enum Numbers {
    F32(Vec<f32>),
    I8(Vec<i8>),
    U8(Vec<u8>),
    I16(Vec<i16>),
    U16(Vec<u16>),
    I32(Vec<i32>),
    U32(Vec<u32>),
}

/// Число, из которого бывает сделан буфер.
pub trait Element: Copy + 'static {
    fn of(numbers: &Numbers) -> Option<&Vec<Self>>;
    fn of_mut(numbers: &mut Numbers) -> Option<&mut Vec<Self>>;
}

macro_rules! each {
    ($numbers:expr, $list:ident => $value:expr) => {
        match $numbers {
            Numbers::F32($list) => $value,
            Numbers::I8($list) => $value,
            Numbers::U8($list) => $value,
            Numbers::I16($list) => $value,
            Numbers::U16($list) => $value,
            Numbers::I32($list) => $value,
            Numbers::U32($list) => $value,
        }
    };
}

macro_rules! elements {
    ($($number:ty, $name:ident;)*) => {$(
        impl Element for $number {
            fn of(numbers: &Numbers) -> Option<&Vec<Self>> {
                if let Numbers::$name(list) = numbers { Some(list) } else { None }
            }

            fn of_mut(numbers: &mut Numbers) -> Option<&mut Vec<Self>> {
                if let Numbers::$name(list) = numbers { Some(list) } else { None }
            }
        }

        impl From<Vec<$number>> for Numbers {
            fn from(list: Vec<$number>) -> Self {
                Numbers::$name(list)
            }
        }
    )*};
}

elements! { f32, F32; i8, I8; u8, U8; i16, I16; u16, U16; i32, I32; u32, U32; }

impl Numbers {
    pub fn len(&self) -> usize {
        each!(self, list => list.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Байт на число.
    pub fn width(&self) -> usize {
        match self {
            Numbers::I8(_) | Numbers::U8(_) => 1,
            Numbers::I16(_) | Numbers::U16(_) => 2,
            Numbers::F32(_) | Numbers::I32(_) | Numbers::U32(_) => 4,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        each!(self, list => bytemuck::cast_slice(list))
    }

    pub fn get(&self, at: usize) -> f64 {
        each!(self, list => f64::from(list[at]))
    }

    pub(crate) fn is_signed(&self) -> bool {
        matches!(self, Numbers::I8(_) | Numbers::I16(_) | Numbers::I32(_))
    }

    /// Выбрасывает числа, вид остаётся.
    fn clear(&mut self) {
        each!(self, list => *list = Vec::new());
    }
}

/// Буфер сетки: числа, сколько их в строке и что в них поменялось.
#[derive(Debug)]
pub(crate) struct BufferData {
    pub numbers: Numbers,
    /// чисел в строке
    pub stride: usize,
    /// строк; остаются известны и после того, как числа выброшены
    pub rows: usize,
    pub is_instanced: bool,
    pub version: u32,
    /// изменённые участки, в числах; пусто: поменялось всё
    pub changes: Vec<Range<usize>>,
    frees: bool,
    pub stored: Option<Rc<GpuBuffer>>,
    /// новый буфер, в который доехала только часть чисел
    pub arriving: Option<Arriving>,
}

/// Буфер, который загружают по частям.
#[derive(Debug)]
pub(crate) struct Arriving {
    pub buffer: Rc<GpuBuffer>,
    /// байт чисел игры уже отправлено
    pub sent: usize,
}

impl BufferData {
    /// Числа ушли в видеокарту.
    pub fn finish_upload(&mut self) {
        self.changes.clear();
        if self.frees {
            self.numbers.clear();
        }
    }
}

/// Буфер вершин, экземпляров или индексов. Копия это тот же буфер: несколько сеток могут читать один.
#[derive(Clone, Debug)]
pub struct Buffer(Rc<RefCell<BufferData>>);

impl PartialEq for Buffer {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Buffer {
    fn new(numbers: Numbers, stride: usize, is_instanced: bool) -> Self {
        let rows = numbers.len() / stride;
        Self(Rc::new(RefCell::new(BufferData {
            numbers,
            stride,
            rows,
            is_instanced,
            version: 1,
            changes: Vec::new(),
            frees: false,
            stored: None,
            arriving: None,
        })))
    }

    /// Строка на каждую вершину, по stride чисел.
    pub fn vertices(numbers: impl Into<Numbers>, stride: usize) -> Self {
        Self::new(numbers.into(), stride, false)
    }

    /// Строка на каждый экземпляр.
    pub fn instances(numbers: impl Into<Numbers>, stride: usize) -> Self {
        Self::new(numbers.into(), stride, true)
    }

    /// Индексы: u16 или u32.
    pub fn index(numbers: impl Into<Numbers>) -> Self {
        let numbers = numbers.into();
        assert!(matches!(numbers, Numbers::U16(_) | Numbers::U32(_)), "индексы бывают только u16 и u32");
        Self::new(numbers, 1, false)
    }

    /// После загрузки в видеокарту числа из памяти выбрасываются.
    pub fn freed_after_upload(self) -> Self {
        self.0.borrow_mut().frees = true;
        self
    }

    pub fn rows(&self) -> usize {
        self.0.borrow().rows
    }

    pub fn stride(&self) -> usize {
        self.0.borrow().stride
    }

    pub fn is_instanced(&self) -> bool {
        self.0.borrow().is_instanced
    }

    /// Байт в памяти; ноль, когда числа уже выброшены.
    pub fn byte_length(&self) -> usize {
        self.0.borrow().numbers.bytes().len()
    }

    /// Последнее изменение уже в видеокарте.
    pub fn is_uploaded(&self) -> bool {
        let data = self.0.borrow();
        data.stored.as_ref().is_some_and(|stored| stored.version.get() == data.version)
    }

    pub fn numbers(&self) -> Ref<'_, Numbers> {
        Ref::map(self.0.borrow(), |data| &data.numbers)
    }

    /// Правит числа. Чтобы правка дошла до видеокарты, нужен [`Buffer::mark`] или [`Buffer::mark_all`].
    ///
    /// # Panics
    /// Если в буфере числа другого вида.
    pub fn edit<T: Element, R>(&self, change: impl FnOnce(&mut [T]) -> R) -> R {
        let mut data = self.0.borrow_mut();
        change(T::of_mut(&mut data.numbers).expect("в буфере числа другого вида"))
    }

    /// Кладёт числа с места from и отмечает их изменёнными.
    pub fn write<T: Element>(&self, from: usize, numbers: &[T]) {
        self.edit(|list: &mut [T]| list[from..from + numbers.len()].copy_from_slice(numbers));
        self.mark(from..from + numbers.len());
    }

    /// Меняет числа целиком; строк может стать больше или меньше.
    pub fn replace(&self, numbers: impl Into<Numbers>) {
        let mut data = self.0.borrow_mut();
        data.numbers = numbers.into();
        data.rows = data.numbers.len() / data.stride;
        drop(data);
        self.mark_all();
    }

    /// Загрузить заново только эти числа. Участки копятся до загрузки.
    pub fn mark(&self, range: Range<usize>) {
        let mut data = self.0.borrow_mut();
        let has_whole = data.stored.as_ref().is_none_or(|stored| stored.version.get() != data.version) && data.changes.is_empty();
        if !has_whole {
            data.changes.push(range);
        }
        data.version += 1;
    }

    /// Загрузить заново всё.
    pub fn mark_all(&self) {
        let mut data = self.0.borrow_mut();
        data.changes.clear();
        data.version += 1;
    }

    pub(crate) fn data(&self) -> Ref<'_, BufferData> {
        self.0.borrow()
    }

    pub(crate) fn data_mut(&self) -> std::cell::RefMut<'_, BufferData> {
        self.0.borrow_mut()
    }
}
