use super::Uniforms;
use crate::draw::Use;
use std::rc::Rc;
use wgpu::{BlendFactor, BlendOperation, CompareFunction};

/// Своё смешивание: множители новой и старой краски и что делать с ними.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blend {
    pub source: BlendFactor,
    pub target: BlendFactor,
    pub operation: BlendOperation,
    /// то же для прозрачности; None: как у цвета
    pub alpha: Option<(BlendFactor, BlendFactor, BlendOperation)>,
}

/// Как новая краска ложится на старую.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Blending {
    None,
    /// по прозрачности, если материал прозрачный
    #[default]
    Normal,
    Additive,
    Custom(Blend),
}

/// Какой стороной треугольник виден.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Front,
    Back,
    Double,
}

/// Материал: пара шейдеров игры, их `#define`, значения и то, как краска ложится на картинку.
#[derive(Debug)]
pub struct Material {
    vertex: Rc<str>,
    fragment: Rc<str>,
    pub uniforms: Uniforms,
    pub blending: Blending,
    /// рисуется после непрозрачных, от дальних к ближним
    pub is_transparent: bool,
    /// цвет уже умножен на прозрачность
    pub is_premultiplied: bool,
    pub depth_test: bool,
    pub depth_write: bool,
    /// как для обычной глубины; там, где она хранится наоборот, рендер перевернёт сам
    pub depth_compare: CompareFunction,
    pub color_write: bool,
    /// прозрачность решает, сколько точек сглаживания закрыть
    pub alpha_to_coverage: bool,
    pub side: Side,
    /// наклон и сдвиг глубины: поверхность чуть дальше или ближе, чем есть
    pub polygon_offset: Option<(f32, f32)>,
    pub is_visible: bool,
    /// номер по порядку появления в хранилище: по нему сортируются непрозрачные
    pub(crate) id: u32,
    /// меняется вместе с текстами шейдеров
    pub(crate) version: u32,
    /// этот материал, приготовленный к разным сеткам
    pub(crate) uses: Vec<Use>,
}

impl Material {
    pub fn new(vertex: impl Into<Rc<str>>, fragment: impl Into<Rc<str>>) -> Self {
        Self {
            vertex: vertex.into(),
            fragment: fragment.into(),
            uniforms: Uniforms::new(),
            blending: Blending::Normal,
            is_transparent: false,
            is_premultiplied: false,
            depth_test: true,
            depth_write: true,
            depth_compare: CompareFunction::LessEqual,
            color_write: true,
            alpha_to_coverage: false,
            side: Side::Front,
            polygon_offset: None,
            is_visible: true,
            id: 0,
            version: 0,
            uses: Vec::new(),
        }
    }

    /// Настройка на месте: `Material::new(..).with(|material| material.side = Side::Double)`.
    pub fn with(mut self, change: impl FnOnce(&mut Self)) -> Self {
        change(&mut self);
        self
    }

    /// Ставит `#define` перед обоими шейдерами.
    pub fn with_defines(mut self, defines: &str) -> Self {
        if !defines.is_empty() {
            self.vertex = format!("{defines}{}", self.vertex).into();
            self.fragment = format!("{defines}{}", self.fragment).into();
            self.version += 1;
        }
        self
    }

    pub fn with_uniforms(mut self, uniforms: Uniforms) -> Self {
        self.uniforms = uniforms;
        self
    }

    /// Для проходов обработки: без смешивания и без глубины.
    pub fn flat(mut self) -> Self {
        self.blending = Blending::None;
        self.depth_test = false;
        self.depth_write = false;
        self
    }

    pub fn vertex(&self) -> &Rc<str> {
        &self.vertex
    }

    pub fn fragment(&self) -> &Rc<str> {
        &self.fragment
    }

    /// Меняет шейдеры у живого материала.
    pub fn set_shaders(&mut self, vertex: impl Into<Rc<str>>, fragment: impl Into<Rc<str>>) {
        self.vertex = vertex.into();
        self.fragment = fragment.into();
        self.version += 1;
        self.uses.clear();
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// Видеокарта забывает всё, что приготовила для материала.
    pub fn dispose(&mut self) {
        self.uses.clear();
    }
}
