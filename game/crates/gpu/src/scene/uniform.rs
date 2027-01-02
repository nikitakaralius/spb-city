use super::TextureKey;
use indexmap::IndexMap;
use shared::math::{Color, Mat3, Mat4, Vec2, Vec3, Vec4};
use std::cell::{Ref, RefCell};
use std::rc::Rc;

/// Значение, которое игра передаёт шейдеру.
#[derive(Clone, Debug, PartialEq)]
pub enum UniformValue {
    Number(f64),
    Vec2(Vec2),
    Vec3(Vec3),
    Vec4(Vec4),
    Mat3(Mat3),
    Mat4(Mat4),
    /// плоский список: вектор, матрица или массив векторов подряд
    Numbers(Vec<f32>),
    Vecs2(Vec<Vec2>),
    Vecs3(Vec<Vec3>),
    Vecs4(Vec<Vec4>),
    Mats4(Vec<Mat4>),
    /// картинка; None: ещё нет, шейдер увидит пустую точку
    Texture(Option<TextureKey>),
}

macro_rules! from {
    ($($from:ty => $name:ident;)*) => {$(
        impl From<$from> for UniformValue {
            fn from(value: $from) -> Self {
                UniformValue::$name(value)
            }
        }
    )*};
}

from! {
    f64 => Number;
    Vec2 => Vec2;
    Vec3 => Vec3;
    Vec4 => Vec4;
    Mat3 => Mat3;
    Mat4 => Mat4;
    Vec<f32> => Numbers;
    Vec<Vec2> => Vecs2;
    Vec<Vec3> => Vecs3;
    Vec<Vec4> => Vecs4;
    Vec<Mat4> => Mats4;
    Option<TextureKey> => Texture;
}

impl From<Color> for UniformValue {
    fn from(color: Color) -> Self {
        UniformValue::Vec3(color.to_array().into())
    }
}

impl From<i32> for UniformValue {
    fn from(value: i32) -> Self {
        UniformValue::Number(value.into())
    }
}

impl From<bool> for UniformValue {
    fn from(value: bool) -> Self {
        UniformValue::Number(f64::from(u8::from(value)))
    }
}

impl From<TextureKey> for UniformValue {
    fn from(key: TextureKey) -> Self {
        UniformValue::Texture(Some(key))
    }
}

/// Значение для шейдера. Копия это то же самое значение: поменял в одном месте, увидели все материалы, которым его дали.
#[derive(Clone, Debug)]
pub struct Uniform(Rc<RefCell<UniformValue>>);

impl Uniform {
    pub fn new(value: impl Into<UniformValue>) -> Self {
        Self(Rc::new(RefCell::new(value.into())))
    }

    pub fn set(&self, value: impl Into<UniformValue>) {
        *self.0.borrow_mut() = value.into();
    }

    pub fn get(&self) -> UniformValue {
        self.0.borrow().clone()
    }

    pub fn read(&self) -> Ref<'_, UniformValue> {
        self.0.borrow()
    }

    /// Правит на месте: удобно спискам и матрицам.
    pub fn edit<R>(&self, change: impl FnOnce(&mut UniformValue) -> R) -> R {
        change(&mut self.0.borrow_mut())
    }

    /// Это одно и то же значение, а не просто равные.
    pub fn is_same(&self, other: &Uniform) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

macro_rules! read_as {
    ($($method:ident -> $ty:ty, $name:ident;)*) => {
        /// Чтение с известным видом. Паникуют, если значение другого вида: это ошибка в самом коде.
        impl Uniform {$(
            pub fn $method(&self) -> $ty {
                match &*self.0.borrow() {
                    UniformValue::$name(value) => value.clone(),
                    other => panic!("значение другого вида: {other:?}"),
                }
            }
        )*}
    };
}

read_as! {
    number -> f64, Number;
    vec2 -> Vec2, Vec2;
    vec3 -> Vec3, Vec3;
    vec4 -> Vec4, Vec4;
    mat4 -> Mat4, Mat4;
    texture -> Option<TextureKey>, Texture;
}

/// Набор значений по именам, как они названы в шейдере.
#[derive(Clone, Debug, Default)]
pub struct Uniforms {
    values: IndexMap<String, Uniform>,
    /// меняется вместе с набором
    pub(crate) turn: u32,
}

impl Uniforms {
    pub fn new() -> Self {
        Self::default()
    }

    /// Добавляет новое, своё значение.
    pub fn with(self, name: &str, value: impl Into<UniformValue>) -> Self {
        self.with_shared(name, &Uniform::new(value))
    }

    /// Добавляет значение, которым пользуются и другие.
    pub fn with_shared(mut self, name: &str, uniform: &Uniform) -> Self {
        self.insert(name, uniform.clone());
        self
    }

    pub fn insert(&mut self, name: &str, uniform: Uniform) {
        self.values.insert(name.to_owned(), uniform);
        self.turn += 1;
    }

    /// Все значения другого набора поверх своих.
    pub fn extend(&mut self, other: &Uniforms) {
        self.values.extend(other.values.iter().map(|(name, uniform)| (name.clone(), uniform.clone())));
        self.turn += 1;
    }

    pub fn get(&self, name: &str) -> Option<&Uniform> {
        self.values.get(name)
    }

    /// Меняет значение под этим именем.
    ///
    /// # Panics
    /// Если такого имени нет.
    pub fn set(&self, name: &str, value: impl Into<UniformValue>) {
        self.values.get(name).unwrap_or_else(|| panic!("нет значения {name}")).set(value);
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Uniform)> {
        self.values.iter().map(|(name, uniform)| (name.as_str(), uniform))
    }
}
