use std::sync::Arc;

use tiny_skia::FillRule;

use crate::fingerprint::{Argument, Fingerprint};
use crate::fonts::Fonts;
use crate::raster::Raster;
use crate::style::{Blend, Gradient, LineCap, LineJoin, Smoothing, Style, TextAlign, TextBaseline};

/// Холст вместе со своим `getContext('2d')`. Имена методов и порядок аргументов те же, что в браузере.
///
/// Вызовы с необязательным аргументом разведены по разным методам: в отпечатке холста для сверки видно, передали его или нет.
pub struct Canvas {
    width: u32,
    height: u32,
    surface: Surface,
}

enum Surface {
    Raster(Box<Raster>),
    Fingerprint(Fingerprint),
}

/// Пиксели RGBA, строка за строкой сверху вниз, цвет не умножен на прозрачность.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// Методы, у которых все аргументы числа.
macro_rules! number_calls {
    ($($name:ident = $js:literal ($($argument:ident),*);)*) => {
        $(
            #[doc = concat!("`ctx.", $js, "`")]
            pub fn $name(&mut self $(, $argument: f64)*) {
                match &mut self.surface {
                    Surface::Raster(raster) => raster.$name($($argument),*),
                    Surface::Fingerprint(print) => print.note($js, &[$(Argument::Number($argument)),*]),
                }
            }
        )*
    };
}

/// Свойства, которые в отпечатке видны только словом `string`.
macro_rules! word_settings {
    ($($name:ident = $js:literal ($kind:ty);)*) => {
        $(
            #[doc = concat!("`ctx.", $js, " = …`")]
            pub fn $name(&mut self, value: $kind) {
                match &mut self.surface {
                    Surface::Raster(raster) => raster.$name(value),
                    Surface::Fingerprint(print) => print.note($js, &[Argument::Text]),
                }
            }
        )*
    };
}

impl Canvas {
    pub(crate) fn painting(width: u32, height: u32, fonts: Arc<Fonts>) -> Self {
        Self { width, height, surface: Surface::Raster(Box::new(Raster::new(width, height, fonts))) }
    }

    pub(crate) fn fingerprint(width: u32, height: u32) -> Self {
        Self { width, height, surface: Surface::Fingerprint(Fingerprint::new()) }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// `canvas.width = …; canvas.height = …`: холст становится прозрачным, а все настройки начальными.
    pub fn resize(&mut self, width: u32, height: u32) {
        (self.width, self.height) = (width, height);
        if let Surface::Raster(raster) = &mut self.surface {
            raster.resize(width, height);
        }
    }

    number_calls! {
        save = "save"();
        restore = "restore"();
        translate = "translate"(x, y);
        rotate = "rotate"(angle);
        scale = "scale"(x, y);
        set_transform = "setTransform"(a, b, c, d, e, f);
        set_global_alpha = "globalAlpha"(alpha);
        set_line_width = "lineWidth"(width);
        begin_path = "beginPath"();
        close_path = "closePath"();
        move_to = "moveTo"(x, y);
        line_to = "lineTo"(x, y);
        quadratic_curve_to = "quadraticCurveTo"(cx, cy, x, y);
        bezier_curve_to = "bezierCurveTo"(cx1, cy1, cx2, cy2, x, y);
        rect = "rect"(x, y, width, height);
        round_rect = "roundRect"(x, y, width, height, radius);
        stroke = "stroke"();
        fill_rect = "fillRect"(x, y, width, height);
        stroke_rect = "strokeRect"(x, y, width, height);
        clear_rect = "clearRect"(x, y, width, height);
    }

    word_settings! {
        set_line_cap = "lineCap"(LineCap);
        set_line_join = "lineJoin"(LineJoin);
        set_global_composite_operation = "globalCompositeOperation"(Blend);
        set_image_smoothing_quality = "imageSmoothingQuality"(Smoothing);
        set_font = "font"(&str);
        set_text_align = "textAlign"(TextAlign);
        set_text_baseline = "textBaseline"(TextBaseline);
    }

    /// `ctx.fillStyle = …`
    pub fn set_fill_style(&mut self, style: impl Into<Style>) {
        let style = style.into();
        match &mut self.surface {
            Surface::Raster(raster) => raster.set_fill_style(style),
            Surface::Fingerprint(print) => print.note("fillStyle", &[style_argument(&style)]),
        }
    }

    /// `ctx.strokeStyle = …`
    pub fn set_stroke_style(&mut self, style: impl Into<Style>) {
        let style = style.into();
        match &mut self.surface {
            Surface::Raster(raster) => raster.set_stroke_style(style),
            Surface::Fingerprint(print) => print.note("strokeStyle", &[style_argument(&style)]),
        }
    }

    /// `ctx.createLinearGradient`: точки добавить сразу, потом отдать в `set_fill_style(&gradient)`.
    pub fn create_linear_gradient(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) -> Gradient {
        if let Surface::Fingerprint(print) = &mut self.surface {
            print.note("createLinearGradient", &numbers([x0, y0, x1, y1]));
        }
        Gradient::new([x0, y0], [x1, y1])
    }

    /// `ctx.setLineDash`, пустой список: сплошная линия.
    pub fn set_line_dash(&mut self, dash: &[f64]) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.set_line_dash(dash),
            Surface::Fingerprint(print) => print.note("setLineDash", &[Argument::Object]),
        }
    }

    /// `ctx.arc(x, y, radius, start, end)`
    pub fn arc(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.arc([x, y], radius, start, end, false),
            Surface::Fingerprint(print) => print.note("arc", &numbers([x, y, radius, start, end])),
        }
    }

    /// `ctx.arc(x, y, radius, start, end, true)`
    pub fn arc_counterclockwise(&mut self, x: f64, y: f64, radius: f64, start: f64, end: f64) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.arc([x, y], radius, start, end, true),
            Surface::Fingerprint(print) => {
                let [x, y, radius, start, end] = numbers([x, y, radius, start, end]);
                print.note("arc", &[x, y, radius, start, end, Argument::Flag]);
            }
        }
    }

    /// `ctx.ellipse(x, y, radiusX, radiusY, rotation, start, end)`
    #[expect(clippy::too_many_arguments, reason = "как в браузере")]
    pub fn ellipse(&mut self, x: f64, y: f64, radius_x: f64, radius_y: f64, rotation: f64, start: f64, end: f64) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.ellipse([x, y], [radius_x, radius_y], rotation, start, end, false),
            Surface::Fingerprint(print) => print.note("ellipse", &numbers([x, y, radius_x, radius_y, rotation, start, end])),
        }
    }

    /// `ctx.fill()`
    pub fn fill(&mut self) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.fill(FillRule::Winding),
            Surface::Fingerprint(print) => print.note("fill", &[]),
        }
    }

    /// `ctx.fill('evenodd')`
    pub fn fill_even_odd(&mut self) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.fill(FillRule::EvenOdd),
            Surface::Fingerprint(print) => print.note("fill", &[Argument::Text]),
        }
    }

    /// `ctx.clip()`
    pub fn clip(&mut self) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.clip(FillRule::Winding),
            Surface::Fingerprint(print) => print.note("clip", &[]),
        }
    }

    /// `ctx.clip('evenodd')`
    pub fn clip_even_odd(&mut self) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.clip(FillRule::EvenOdd),
            Surface::Fingerprint(print) => print.note("clip", &[Argument::Text]),
        }
    }

    /// `ctx.measureText(text).width`
    pub fn measure_text(&self, text: &str) -> f64 {
        match &self.surface {
            Surface::Raster(raster) => raster.measure_text(text),
            Surface::Fingerprint(_) => Fingerprint::measure_text(text),
        }
    }

    /// `ctx.fillText(text, x, y)`
    pub fn fill_text(&mut self, text: &str, x: f64, y: f64) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.fill_text(text, [x, y], None),
            Surface::Fingerprint(print) => {
                print.texts.push(text.to_owned());
                print.note("fillText", &text_arguments([x, y]));
            }
        }
    }

    /// `ctx.fillText(text, x, y, maxWidth)`: строка длиннее сжимается вширь.
    pub fn fill_text_within(&mut self, text: &str, x: f64, y: f64, max_width: f64) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.fill_text(text, [x, y], Some(max_width)),
            Surface::Fingerprint(print) => {
                print.texts.push(text.to_owned());
                print.note("fillText", &text_arguments([x, y, max_width]));
            }
        }
    }

    /// Что написано через `fillText`, по порядку. Помнит только холст для сверки.
    pub fn filled_texts(&self) -> &[String] {
        match &self.surface {
            Surface::Raster(_) => &[],
            Surface::Fingerprint(print) => &print.texts,
        }
    }

    /// `ctx.strokeText(text, x, y)`
    pub fn stroke_text(&mut self, text: &str, x: f64, y: f64) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.stroke_text(text, [x, y]),
            Surface::Fingerprint(print) => print.note("strokeText", &text_arguments([x, y])),
        }
    }

    /// `ctx.drawImage(image, x, y)`
    pub fn draw_image(&mut self, image: &Self, x: f64, y: f64) {
        let size = image.size();
        self.place_image(image, [0.0, 0.0, size[0], size[1]], [x, y, size[0], size[1]], &[x, y]);
    }

    /// `ctx.drawImage(image, x, y, width, height)`
    pub fn draw_image_scaled(&mut self, image: &Self, x: f64, y: f64, width: f64, height: f64) {
        let size = image.size();
        self.place_image(image, [0.0, 0.0, size[0], size[1]], [x, y, width, height], &[x, y, width, height]);
    }

    /// `ctx.drawImage(image, ...from, ...to)`: кусок `from` ложится в `to`, оба это лево, верх, ширина, высота.
    pub fn draw_image_part(&mut self, image: &Self, from: [f64; 4], to: [f64; 4]) {
        self.place_image(image, from, to, &[from, to].concat());
    }

    /// `ctx.getImageData(x, y, width, height)`
    pub fn get_image_data(&self, x: i32, y: i32, width: u32, height: u32) -> ImageData {
        let data = match &self.surface {
            Surface::Raster(raster) => raster.image_data(x, y, width, height),
            Surface::Fingerprint(print) => print.image_data(width, height),
        };
        ImageData { width, height, data }
    }

    /// Весь холст целиком.
    pub fn image_data(&self) -> ImageData {
        self.get_image_data(0, 0, self.width, self.height)
    }

    /// `ctx.putImageData(image, x, y)`: так же на холст попадает и раскрытая картинка из файла.
    pub fn put_image_data(&mut self, image: &ImageData, x: i32, y: i32) {
        match &mut self.surface {
            Surface::Raster(raster) => raster.put_image_data(&image.data, image.width, x, y),
            Surface::Fingerprint(print) => {
                print.note("putImageData", &[Argument::Object, Argument::Number(x.into()), Argument::Number(y.into())])
            }
        }
    }

    /// Картинка PNG, чтобы посмотреть глазами. У холста для сверки её нет.
    pub fn to_png(&self) -> Option<Vec<u8>> {
        match &self.surface {
            Surface::Raster(raster) => Some(raster.to_png()),
            Surface::Fingerprint(_) => None,
        }
    }

    fn size(&self) -> [f64; 2] {
        [self.width.into(), self.height.into()]
    }

    fn place_image(&mut self, image: &Self, from: [f64; 4], to: [f64; 4], passed: &[f64]) {
        match (&mut self.surface, &image.surface) {
            (Surface::Raster(raster), Surface::Raster(image)) => raster.draw_image(image, from, to),
            (Surface::Raster(_), Surface::Fingerprint(_)) => {}
            (Surface::Fingerprint(print), _) => {
                let arguments: Vec<_> =
                    std::iter::once(Argument::Object).chain(passed.iter().map(|&value| Argument::Number(value))).collect();
                print.note("drawImage", &arguments);
            }
        }
    }
}

fn numbers<const N: usize>(values: [f64; N]) -> [Argument; N] {
    values.map(Argument::Number)
}

fn text_arguments<const N: usize>(values: [f64; N]) -> Vec<Argument> {
    std::iter::once(Argument::Text).chain(numbers(values)).collect()
}

fn style_argument(style: &Style) -> Argument {
    if matches!(style, Style::Gradient(_)) { Argument::Object } else { Argument::Text }
}
