use super::{Buffer, Numbers};
use crate::draw::Known;
use indexmap::IndexMap;
use shared::math::{Sphere, Vec3};

/// Число строк «до конца».
pub const WHOLE: usize = usize::MAX;

/// Именованный столбец сетки: из какого буфера, сколько чисел и с какого места строки.
#[derive(Clone, Debug)]
pub struct Attribute {
    pub buffer: Buffer,
    pub size: usize,
    /// сдвиг внутри строки, в числах
    pub offset: usize,
    /// целые читаются дробью от нуля (или минус единицы) до единицы
    pub is_normalized: bool,
}

impl Attribute {
    /// Единственный столбец своего буфера.
    pub fn new(buffer: Buffer) -> Self {
        let size = buffer.stride();
        Self { buffer, size, offset: 0, is_normalized: false }
    }

    pub fn vertices(numbers: impl Into<Numbers>, size: usize) -> Self {
        Self::new(Buffer::vertices(numbers, size))
    }

    pub fn instances(numbers: impl Into<Numbers>, size: usize) -> Self {
        Self::new(Buffer::instances(numbers, size))
    }

    /// Часть строки общего буфера.
    pub fn part(buffer: &Buffer, offset: usize, size: usize) -> Self {
        Self { buffer: buffer.clone(), size, offset, is_normalized: false }
    }

    pub fn normalized(mut self) -> Self {
        self.is_normalized = true;
        self
    }

    /// Строк: вершин или экземпляров.
    pub fn count(&self) -> usize {
        self.buffer.rows()
    }
}

/// Какие вершины (или индексы) рисовать.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawRange {
    pub start: usize,
    /// [`WHOLE`]: до конца
    pub count: usize,
}

/// Часть сетки со своим материалом.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    pub start: usize,
    pub count: usize,
    /// номер в списке материалов узла
    pub material: usize,
}

/// Сетка: столбцы, индексы, экземпляры и участок рисования.
#[derive(Debug)]
pub struct Geometry {
    attributes: IndexMap<String, Attribute>,
    index: Option<Buffer>,
    pub groups: Vec<Group>,
    pub draw_range: DrawRange,
    /// None: обычная сетка; [`WHOLE`]: столько экземпляров, на сколько хватает столбцов
    pub instances: Option<usize>,
    /// шар вокруг сетки; нужен узлам, которые отбирает камера
    pub sphere: Option<Sphere>,
    /// меняется вместе с набором столбцов
    pub(crate) shape: u32,
    /// что о сетке помнит рисование
    pub(crate) known: Option<Box<Known>>,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            attributes: IndexMap::new(),
            index: None,
            groups: Vec::new(),
            draw_range: DrawRange { start: 0, count: WHOLE },
            instances: None,
            sphere: None,
            shape: 0,
            known: None,
        }
    }
}

impl Geometry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Сетка, которую рисуют много раз: столбцы из [`Buffer::instances`] идут по экземплярам.
    pub fn instanced() -> Self {
        Self { instances: Some(WHOLE), ..Self::default() }
    }

    pub fn with(mut self, name: &str, attribute: Attribute) -> Self {
        self.set(name, attribute);
        self
    }

    pub fn with_index(mut self, numbers: impl Into<Numbers>) -> Self {
        self.set_index(Some(Buffer::index(numbers)));
        self
    }

    pub fn set(&mut self, name: &str, attribute: Attribute) {
        self.attributes.insert(name.to_owned(), attribute);
        self.shape += 1;
    }

    pub fn remove(&mut self, name: &str) {
        self.attributes.shift_remove(name);
        self.shape += 1;
    }

    pub fn get(&self, name: &str) -> Option<&Attribute> {
        self.attributes.get(name)
    }

    pub fn attributes(&self) -> impl Iterator<Item = (&str, &Attribute)> {
        self.attributes.iter().map(|(name, attribute)| (name.as_str(), attribute))
    }

    /// Все числа сетки уже в видеокарте.
    pub fn is_uploaded(&self) -> bool {
        self.attributes.values().map(|attribute| &attribute.buffer).chain(&self.index).all(Buffer::is_uploaded)
    }

    pub fn index(&self) -> Option<&Buffer> {
        self.index.as_ref()
    }

    pub fn set_index(&mut self, index: Option<Buffer>) {
        self.index = index;
    }

    pub fn set_draw_range(&mut self, start: usize, count: usize) {
        self.draw_range = DrawRange { start, count };
    }

    /// Всё, что лежит в видеокарте, освобождается; нарисуют снова, загрузится заново. Числа в памяти остаются.
    pub fn dispose(&mut self) {
        self.known = None;
        for attribute in self.attributes.values() {
            attribute.buffer.data_mut().stored = None;
        }
        if let Some(index) = &self.index {
            index.data_mut().stored = None;
        }
    }

    /// Шар вокруг вершин столбца position, как его считает three.
    pub fn compute_sphere(&mut self) {
        let Some(attribute) = self.attributes.get("position") else {
            self.sphere = Some(Sphere::EMPTY);
            return;
        };
        let numbers = attribute.buffer.numbers();
        let stride = attribute.buffer.stride();
        let places = (0..numbers.len() / stride).map(|row| {
            let at = row * stride + attribute.offset;
            Vec3::new(numbers.get(at), numbers.get(at + 1), numbers.get(at + 2))
        });
        self.sphere = Some(Sphere::around(places));
    }
}
