/// Чем заливать и обводить: цвет строкой CSS или градиент.
///
/// Строку, которую браузер не понял бы, холст пропускает, и остаётся прежний цвет.
#[derive(Clone, Debug)]
pub enum Style {
    Color(Rgba),
    Gradient(Gradient),
    Unknown,
}

/// Цвет из CSS, каналы от 0 до 1, не умножены на прозрачность.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub(crate) const BLACK: Self = Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };

    pub(crate) fn parse(text: &str) -> Option<Self> {
        let color = csscolorparser::parse(text).ok()?;
        let whole = |channel: f32| (channel.clamp(0.0, 1.0) * 255.0).round() / 255.0;
        Some(Self { r: whole(color.r), g: whole(color.g), b: whole(color.b), a: color.a.clamp(0.0, 1.0) })
    }
}

impl From<&str> for Style {
    fn from(text: &str) -> Self {
        Rgba::parse(text).map_or(Self::Unknown, Self::Color)
    }
}

impl From<String> for Style {
    fn from(text: String) -> Self {
        text.as_str().into()
    }
}

impl From<&String> for Style {
    fn from(text: &String) -> Self {
        text.as_str().into()
    }
}

impl From<Gradient> for Style {
    fn from(gradient: Gradient) -> Self {
        Self::Gradient(gradient)
    }
}

impl From<&Gradient> for Style {
    fn from(gradient: &Gradient) -> Self {
        Self::Gradient(gradient.clone())
    }
}

/// Линейный градиент из `create_linear_gradient`.
#[derive(Clone, Debug)]
pub struct Gradient {
    pub(crate) from: [f64; 2],
    pub(crate) to: [f64; 2],
    pub(crate) stops: Vec<(f64, Rgba)>,
}

impl Gradient {
    pub(crate) fn new(from: [f64; 2], to: [f64; 2]) -> Self {
        Self { from, to, stops: Vec::new() }
    }

    /// Ставить точки до того, как градиент станет `fill_style`: холст берёт его копию.
    pub fn add_color_stop(&mut self, offset: f64, color: impl AsRef<str>) {
        if let Some(color) = Rgba::parse(color.as_ref()) {
            let after = self.stops.partition_point(|&(place, _)| place <= offset);
            self.stops.insert(after, (offset, color));
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineCap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextBaseline {
    #[default]
    Alphabetic,
    Middle,
}

/// `globalCompositeOperation`: те режимы, которые не трогают холст вне фигуры.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Blend {
    #[default]
    SourceOver,
    SourceAtop,
    DestinationOver,
    DestinationOut,
    Lighter,
    Xor,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
}

/// `imageSmoothingQuality`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Smoothing {
    #[default]
    Low,
    Medium,
    High,
}
