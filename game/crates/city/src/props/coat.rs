//! Покраска предметов и вершины в координатах карты.

use shared::geometry::Rgb;

/// Покраска: цвет и номер материала в шейдере.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    pub color: Rgb,
    pub material: i16,
}

/// Обычная краска.
pub const MATTE: i16 = 9;
/// Мелочь, которая вдали растворяется.
pub const FINE: i16 = 29;
pub const SNOW: i16 = 30;
/// Плакат: цвет это случайное число для рисунка.
pub const POSTER: i16 = 33;
/// Светится ночью.
pub const GLOWING: i16 = 34;

pub const fn matte(red: f64, green: f64, blue: f64) -> Coat {
    Coat { color: [red, green, blue], material: MATTE }
}

pub const fn fine(red: f64, green: f64, blue: f64) -> Coat {
    Coat { color: [red, green, blue], material: FINE }
}

impl Coat {
    pub const fn with_material(self, material: i16) -> Self {
        Self { material, ..self }
    }

    pub fn shaded(self, shade: f64) -> Self {
        Self { color: self.color.map(|channel| channel * shade), ..self }
    }

    pub fn brightened(self, shade: f64) -> Self {
        Self { color: self.color.map(|channel| (channel * shade).min(255.0)), ..self }
    }

    /// Рекламный плакат: рисунок выбирает шейдер по случайному числу.
    pub fn poster(seed: f64) -> Self {
        let color = [seed * 255.0, seed * 907.0 % 255.0, seed * 3301.0 % 255.0].map(f64::trunc);
        Self { color, material: POSTER }
    }
}

/// Вершина в метрах от угла плитки. Вторая ось вверх, третья на юг.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub position: [f64; 3],
    pub normal: [f64; 3],
    pub coat: Coat,
    pub uv: [f64; 2],
    pub alpha: f64,
}

impl Vertex {
    /// Точка на карте (восток, север) и высота над землёй.
    pub fn new([x, y]: [f64; 2], height: f64, normal: [f64; 3], coat: Coat) -> Self {
        Self { position: [x, height, -y], normal, coat, uv: [0.0; 2], alpha: 255.0 }
    }

    pub fn with_uv(self, u: f64, v: f64) -> Self {
        Self { uv: [u, v], ..self }
    }
}
