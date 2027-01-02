//! Буквы рисует браузер на своём черновом холсте: шрифты системы те же, что у остальных страниц, и возить свои не надо.

use std::cell::RefCell;

use js_sys::{Array, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasGradient, OffscreenCanvas, OffscreenCanvasRenderingContext2d as Context};

use crate::font_spec::FontSpec;
use crate::matrix::{Matrix, Point};
use crate::style::{Gradient, LineCap, LineJoin, Rgba, Style, TextAlign, TextBaseline};

/// Надпись со всеми настройками холста.
pub struct Lettering<'a> {
    pub text: &'a str,
    pub at: Point,
    pub max_width: Option<f64>,
    pub font: &'a FontSpec,
    pub align: TextAlign,
    pub baseline: TextBaseline,
    pub style: &'a Style,
    /// толщина обводки, `None`: залить
    pub pen: Option<f64>,
    pub cap: LineCap,
    pub join: LineJoin,
    pub dash: &'a [f64],
    pub matrix: &'a Matrix,
    /// размер холста: за краем рисовать незачем
    pub canvas: [u32; 2],
}

/// Нарисованная надпись и её место на холсте. Цвет не умножен на прозрачность.
pub struct Ink {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Черновой холст.
struct Draft {
    canvas: OffscreenCanvas,
    context: Context,
    size: [u32; 2],
    /// шрифт, который стоит на холсте: менять его дорого
    font: Option<FontSpec>,
}

/// Шрифты браузера.
#[derive(Default)]
pub struct Fonts(RefCell<Option<Draft>>);

const FIRST_SIDE: u32 = 256;

fn css_of(font: &FontSpec) -> String {
    let names: Vec<String> = font
        .families
        .iter()
        .map(|family| match family.as_str() {
            name @ ("serif" | "sans-serif" | "cursive" | "monospace" | "system-ui" | "ui-monospace") => name.to_owned(),
            name => format!("\"{name}\""),
        })
        .collect();
    format!("{} {} {}px {}", if font.is_italic { "italic" } else { "normal" }, font.weight, font.size, names.join(","))
}

fn css_color(Rgba { r, g, b, a }: Rgba) -> String {
    let whole = |channel: f32| (channel * 255.0).round() as u8;
    format!("rgba({},{},{},{a})", whole(r), whole(g), whole(b))
}

impl Draft {
    fn new() -> Option<Self> {
        let canvas = OffscreenCanvas::new(FIRST_SIDE, FIRST_SIDE).ok()?;
        let options = Object::new();
        // пиксели тут же читаются обратно: видеокарте холст не отдавать
        Reflect::set(&options, &"willReadFrequently".into(), &JsValue::TRUE).ok()?;
        let context = canvas.get_context_with_context_options("2d", &options).ok()??.dyn_into().ok()?;
        Some(Self { canvas, context, size: [FIRST_SIDE; 2], font: None })
    }

    fn take_font(&mut self, font: &FontSpec) {
        if self.font.as_ref() != Some(font) {
            self.context.set_font(&css_of(font));
            self.font = Some(font.clone());
        }
    }

    /// Расширяет холст, если надпись в него не влезает. Настройки холста при этом сбрасываются.
    fn fit(&mut self, size: [u32; 2]) {
        for axis in 0..2 {
            if self.size[axis] < size[axis] {
                self.size[axis] = size[axis].next_power_of_two();
                match axis {
                    0 => self.canvas.set_width(self.size[0]),
                    _ => self.canvas.set_height(self.size[1]),
                }
                self.font = None;
            }
        }
    }

    fn gradient(&self, Gradient { from: [x0, y0], to: [x1, y1], stops }: &Gradient) -> Option<CanvasGradient> {
        let shade = self.context.create_linear_gradient(*x0, *y0, *x1, *y1);
        for &(offset, color) in stops {
            shade.add_color_stop(offset as f32, &css_color(color)).ok()?;
        }
        Some(shade)
    }

    /// Одна краска и на заливку, и на обводку: за раз нужно что-то одно.
    fn take_style(&self, style: &Style) -> Option<()> {
        match style {
            Style::Color(color) => {
                let color = css_color(*color);
                self.context.set_fill_style_str(&color);
                self.context.set_stroke_style_str(&color);
            }
            Style::Gradient(gradient) => {
                let shade = self.gradient(gradient)?;
                self.context.set_fill_style_canvas_gradient(&shade);
                self.context.set_stroke_style_canvas_gradient(&shade);
            }
            Style::Unknown => return None,
        }
        Some(())
    }

    /// Ставит на холст всё, что меняет форму и место букв.
    fn prepare(&mut self, lettering: &Lettering) {
        self.take_font(lettering.font);
        self.context.set_text_align(match lettering.align {
            TextAlign::Left => "left",
            TextAlign::Center => "center",
            TextAlign::Right => "right",
        });
        self.context.set_text_baseline(match lettering.baseline {
            TextBaseline::Alphabetic => "alphabetic",
            TextBaseline::Middle => "middle",
        });
    }

    /// Прямоугольник надписи на холсте игры: лево, верх, ширина, высота. `None`: она вся за краем.
    fn place_of(&self, Lettering { text, at: [x, y], matrix, pen, canvas, .. }: &Lettering) -> Option<([i32; 2], [u32; 2])> {
        let size = self.context.measure_text(text).ok()?;
        // острый угол обводки уходит дальше её толщины
        let spare = 2.0 + pen.unwrap_or(0.0) * 3.0;
        let (left, right) = (x - size.actual_bounding_box_left() - spare, x + size.actual_bounding_box_right() + spare);
        let (top, bottom) = (y - size.actual_bounding_box_ascent() - spare, y + size.actual_bounding_box_descent() + spare);
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]].map(|corner| matrix.apply(corner));
        let span = |axis: usize| {
            let (low, high) =
                corners.iter().fold((f64::MAX, f64::MIN), |(low, high), corner| (low.min(corner[axis]), high.max(corner[axis])));
            let (low, high) = ((low - 1.0).floor().max(0.0), (high + 1.0).ceil().min(canvas[axis].into()));
            (low < high).then_some((low as i32, (high - low) as u32))
        };
        let ((left, width), (top, height)) = (span(0)?, span(1)?);
        Some(([left, top], [width, height]))
    }

    fn draw(&mut self, lettering: &Lettering) -> Option<Ink> {
        self.prepare(lettering);
        let ([left, top], size) = self.place_of(lettering)?;
        self.fit(size);
        // после расширения настройки надо поставить заново
        self.prepare(lettering);
        let Self { context, .. } = self;
        let [width, height] = size;
        context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok()?;
        context.clear_rect(0.0, 0.0, width.into(), height.into());
        let Matrix { a, b, c, d, e, f } = *lettering.matrix;
        context.set_transform(a, b, c, d, e - f64::from(left), f - f64::from(top)).ok()?;
        self.take_style(lettering.style)?;
        let Self { context, .. } = self;
        let (text, [x, y]) = (lettering.text, lettering.at);
        match (lettering.pen, lettering.max_width) {
            (Some(pen), _) => {
                context.set_line_width(pen);
                context.set_line_cap(match lettering.cap {
                    LineCap::Butt => "butt",
                    LineCap::Round => "round",
                    LineCap::Square => "square",
                });
                context.set_line_join(match lettering.join {
                    LineJoin::Miter => "miter",
                    LineJoin::Round => "round",
                    LineJoin::Bevel => "bevel",
                });
                let dash: Array = lettering.dash.iter().map(|&length| JsValue::from_f64(length)).collect();
                context.set_line_dash(&dash).ok()?;
                context.stroke_text(text, x, y).ok()?;
            }
            (None, limit) => match limit {
                Some(limit) => context.fill_text_with_max_width(text, x, y, limit).ok()?,
                None => context.fill_text(text, x, y).ok()?,
            },
        }
        let pixels = context.get_image_data(0.0, 0.0, width.into(), height.into()).ok()?.data().0;
        Some(Ink { left, top, width, height, pixels })
    }
}

impl Fonts {
    pub fn system() -> Self {
        Self::default()
    }

    /// Своих шрифтов у страницы нет.
    pub fn builtin() -> Self {
        Self::default()
    }

    fn with_draft<T>(&self, work: impl FnOnce(&mut Draft) -> Option<T>) -> Option<T> {
        let mut draft = self.0.borrow_mut();
        if draft.is_none() {
            *draft = Draft::new();
        }
        work(draft.as_mut()?)
    }

    pub fn measure(&self, font: &FontSpec, text: &str) -> f64 {
        let width = self.with_draft(|draft| {
            draft.take_font(font);
            Some(draft.context.measure_text(text).ok()?.width())
        });
        width.unwrap_or(0.0)
    }

    pub fn draw(&self, lettering: &Lettering) -> Option<Ink> {
        self.with_draft(|draft| draft.draw(lettering))
    }
}
