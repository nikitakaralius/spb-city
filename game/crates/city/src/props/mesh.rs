//! Куда рисуют предметы: сетка плитки, как её видят предметы улиц.

pub type Color = [f64; 3];

/// Покраска: цвет и номер материала в шейдере.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    pub color: Color,
    pub material: f64,
}

/// Обычная краска.
pub const MATTE: f64 = 9.0;
/// Мелочь, которая вдали растворяется.
pub const FINE: f64 = 29.0;
pub const SNOW: f64 = 30.0;
/// Плакат: цвет это случайное число для рисунка.
pub const POSTER: f64 = 33.0;
/// Светится ночью.
pub const GLOWING: f64 = 34.0;

pub const fn matte(red: f64, green: f64, blue: f64) -> Coat {
    Coat { color: [red, green, blue], material: MATTE }
}

pub const fn fine(red: f64, green: f64, blue: f64) -> Coat {
    Coat { color: [red, green, blue], material: FINE }
}

impl Coat {
    pub const fn with_material(self, material: f64) -> Self {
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

    pub fn with_alpha(self, alpha: f64) -> Self {
        Self { alpha, ..self }
    }
}

/// Сетка плитки.
pub trait Mesh {
    /// Номер новой вершины.
    fn add_vertex(&mut self, vertex: Vertex) -> u32;

    fn add_triangle(&mut self, corners: [u32; 3]);

    /// Четырёхугольник против часовой стрелки.
    fn add_quad(&mut self, [a, b, c, d]: [u32; 4]) {
        self.add_triangle([a, b, c]);
        self.add_triangle([a, c, d]);
    }

    fn add_face(&mut self, corners: [Vertex; 4]) {
        let corners = corners.map(|corner| self.add_vertex(corner));
        self.add_quad(corners);
    }
}

/// Сетка твёрдых предметов: у неё есть слой мелочей, которые вдали не рисуются.
pub trait DetailedMesh: Mesh {
    /// Отметка, до которой сетку можно откатить.
    type Mark: Copy;

    /// Всё до `end_details` уходит в слой мелочей.
    fn start_details(&mut self);

    fn end_details(&mut self);

    fn mark(&self) -> Self::Mark;

    /// Выбрасывает всё, что нарисовано после отметки.
    fn rewind(&mut self, mark: Self::Mark);

    fn add_details(&mut self, draw: impl FnOnce(&mut Self))
    where
        Self: Sized,
    {
        self.start_details();
        draw(self);
        self.end_details();
    }
}
