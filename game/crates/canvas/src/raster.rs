use std::sync::{Arc, OnceLock};

use tiny_skia::{
    BlendMode, FillRule, FilterQuality, GradientStop, LinearGradient, Mask, Paint, Pattern, Pixmap, PixmapPaint, PixmapRef,
    PremultipliedColorU8, Rect, Shader, SpreadMode, Stroke, StrokeDash, Transform,
};

use crate::font_spec::FontSpec;
use crate::fonts::Fonts;
use crate::letters;
use crate::matrix::{Matrix, Point};
use crate::outline::{Outline, arc_sweep};
use crate::style::{Blend, Gradient, LineCap, LineJoin, Rgba, Smoothing, Style, TextAlign, TextBaseline};

/// Всё, что помнят `save` и `restore`.
#[derive(Clone)]
struct State {
    matrix: Matrix,
    clip: Option<Arc<Mask>>,
    fill: Style,
    stroke: Style,
    line_width: f64,
    line_cap: LineCap,
    line_join: LineJoin,
    dash: Vec<f64>,
    alpha: f64,
    blend: Blend,
    smoothing: Smoothing,
    font: Arc<FontSpec>,
    align: TextAlign,
    baseline: TextBaseline,
}

impl Default for State {
    fn default() -> Self {
        Self {
            matrix: Matrix::IDENTITY,
            clip: None,
            fill: Style::Color(Rgba::BLACK),
            stroke: Style::Color(Rgba::BLACK),
            line_width: 1.0,
            line_cap: LineCap::default(),
            line_join: LineJoin::default(),
            dash: Vec::new(),
            alpha: 1.0,
            blend: Blend::default(),
            smoothing: Smoothing::default(),
            font: Arc::default(),
            align: TextAlign::default(),
            baseline: TextBaseline::default(),
        }
    }
}

/// Холст с пикселями.
pub struct Raster {
    pixels: Pixmap,
    state: State,
    saved: Vec<State>,
    outline: Outline,
    fonts: Arc<Fonts>,
    /// уменьшенные вдвое копии для `drawImage`, пока картинка не менялась
    halves: OnceLock<Vec<Pixmap>>,
}

const MITER_LIMIT: f32 = 10.0;

impl Raster {
    pub fn new(width: u32, height: u32, fonts: Arc<Fonts>) -> Self {
        let pixels = Pixmap::new(width.max(1), height.max(1)).expect("холст не больше памяти");
        Self { pixels, state: State::default(), saved: Vec::new(), outline: Outline::default(), fonts, halves: OnceLock::new() }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        *self = Self::new(width, height, self.fonts.clone());
    }

    pub fn save(&mut self) {
        self.saved.push(self.state.clone());
    }

    pub fn restore(&mut self) {
        if let Some(state) = self.saved.pop() {
            self.state = state;
        }
    }

    pub fn translate(&mut self, x: f64, y: f64) {
        self.state.matrix = self.state.matrix.times(&Matrix::shift(x, y));
    }

    pub fn rotate(&mut self, angle: f64) {
        self.state.matrix = self.state.matrix.times(&Matrix::turn(angle));
    }

    pub fn scale(&mut self, x: f64, y: f64) {
        self.state.matrix = self.state.matrix.times(&Matrix::stretch(x, y));
    }

    pub fn set_transform(&mut self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.state.matrix = Matrix { a, b, c, d, e, f };
    }

    pub fn set_fill_style(&mut self, style: Style) {
        if !matches!(style, Style::Unknown) {
            self.state.fill = style;
        }
    }

    pub fn set_stroke_style(&mut self, style: Style) {
        if !matches!(style, Style::Unknown) {
            self.state.stroke = style;
        }
    }

    pub fn set_line_width(&mut self, width: f64) {
        if width.is_finite() && width > 0.0 {
            self.state.line_width = width;
        }
    }

    pub fn set_line_cap(&mut self, cap: LineCap) {
        self.state.line_cap = cap;
    }

    pub fn set_line_join(&mut self, join: LineJoin) {
        self.state.line_join = join;
    }

    pub fn set_line_dash(&mut self, dash: &[f64]) {
        if dash.iter().all(|length| length.is_finite() && *length >= 0.0) {
            self.state.dash = if dash.len() % 2 == 0 { dash.to_vec() } else { [dash, dash].concat() };
        }
    }

    pub fn set_global_alpha(&mut self, alpha: f64) {
        if (0.0..=1.0).contains(&alpha) {
            self.state.alpha = alpha;
        }
    }

    pub fn set_global_composite_operation(&mut self, blend: Blend) {
        self.state.blend = blend;
    }

    pub fn set_image_smoothing_quality(&mut self, smoothing: Smoothing) {
        self.state.smoothing = smoothing;
    }

    pub fn set_font(&mut self, font: &str) {
        if let Some(font) = FontSpec::parse(font) {
            self.state.font = Arc::new(font);
        }
    }

    pub fn set_text_align(&mut self, align: TextAlign) {
        self.state.align = align;
    }

    pub fn set_text_baseline(&mut self, baseline: TextBaseline) {
        self.state.baseline = baseline;
    }

    pub fn begin_path(&mut self) {
        self.outline.clear();
    }

    pub fn close_path(&mut self) {
        self.outline.close();
    }

    pub fn move_to(&mut self, x: f64, y: f64) {
        self.outline.move_to(self.state.matrix.apply([x, y]));
    }

    pub fn line_to(&mut self, x: f64, y: f64) {
        self.outline.line_to(self.state.matrix.apply([x, y]));
    }

    pub fn quadratic_curve_to(&mut self, cx: f64, cy: f64, x: f64, y: f64) {
        let matrix = self.state.matrix;
        self.outline.quad_to(matrix.apply([cx, cy]), matrix.apply([x, y]));
    }

    pub fn bezier_curve_to(&mut self, cx1: f64, cy1: f64, cx2: f64, cy2: f64, x: f64, y: f64) {
        let matrix = self.state.matrix;
        self.outline.cubic_to(matrix.apply([cx1, cy1]), matrix.apply([cx2, cy2]), matrix.apply([x, y]));
    }

    pub fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.outline.rect(&self.state.matrix, [x, y, width, height]);
    }

    pub fn round_rect(&mut self, x: f64, y: f64, width: f64, height: f64, radius: f64) {
        self.outline.round_rect(&self.state.matrix, [x, y, width, height], radius);
    }

    pub fn arc(&mut self, center: Point, radius: f64, start: f64, end: f64, counterclockwise: bool) {
        self.ellipse(center, [radius, radius], 0.0, start, end, counterclockwise);
    }

    pub fn ellipse(&mut self, [x, y]: Point, [across, down]: [f64; 2], rotation: f64, start: f64, end: f64, counterclockwise: bool) {
        let round = self.state.matrix.times(&Matrix::shift(x, y));
        let turned = if rotation == 0.0 { round } else { round.times(&Matrix::turn(rotation)) };
        self.outline.arc(&turned.times(&Matrix::stretch(across, down)), start, arc_sweep(start, end, counterclockwise));
    }

    pub fn fill(&mut self, rule: FillRule) {
        let Some(path) = self.outline.to_skia(&Matrix::IDENTITY) else { return };
        self.halves.take();
        fill_path(&mut self.pixels, &self.state, &path, rule);
    }

    pub fn stroke(&mut self) {
        self.halves.take();
        stroke_outline(&mut self.pixels, &self.state, &self.outline);
    }

    pub fn clip(&mut self, rule: FillRule) {
        let size = (self.pixels.width(), self.pixels.height());
        let path = self.outline.to_skia(&Matrix::IDENTITY);
        let clip = match (path, &self.state.clip) {
            (Some(path), Some(clip)) => {
                let mut clip = Mask::clone(clip);
                clip.intersect_path(&path, rule, true, Transform::identity());
                Some(clip)
            }
            (path, _) => {
                let mut clip = Mask::new(size.0, size.1);
                if let (Some(path), Some(clip)) = (path, &mut clip) {
                    clip.fill_path(&path, rule, true, Transform::identity());
                }
                clip
            }
        };
        self.state.clip = clip.map(Arc::new);
    }

    pub fn fill_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        let Some(paint) = paint(&self.state, &self.state.fill, &Matrix::IDENTITY) else { return };
        self.paint_rect([x, y, width, height], &paint);
    }

    pub fn clear_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        self.paint_rect([x, y, width, height], &Paint { blend_mode: BlendMode::Clear, ..Paint::default() });
    }

    pub fn stroke_rect(&mut self, x: f64, y: f64, width: f64, height: f64) {
        let mut outline = Outline::default();
        outline.rect(&self.state.matrix, [x, y, width, height]);
        self.halves.take();
        stroke_outline(&mut self.pixels, &self.state, &outline);
    }

    pub fn fill_text(&mut self, text: &str, at: Point, max_width: Option<f64>) {
        let Some(path) = self.text(text, at, max_width, true).and_then(|outline| outline.to_skia(&Matrix::IDENTITY)) else { return };
        self.halves.take();
        match &self.state.fill {
            Style::Color(color) => {
                letters::fill(&mut self.pixels, &path, *color, &letters_paint(&self.state), self.state.clip.as_deref());
            }
            _ => fill_path(&mut self.pixels, &self.state, &path, FillRule::Winding),
        }
    }

    pub fn stroke_text(&mut self, text: &str, at: Point) {
        let Some(outline) = self.text(text, at, None, false) else { return };
        self.halves.take();
        stroke_outline(&mut self.pixels, &self.state, &outline);
    }

    pub fn measure_text(&self, text: &str) -> f64 {
        self.fonts.measure(&self.state.font, text)
    }

    pub fn draw_image(&mut self, image: &Self, [sx, sy, swidth, sheight]: [f64; 4], [x, y, width, height]: [f64; 4]) {
        let fit = Matrix::shift(x, y).times(&Matrix::stretch(width / swidth, height / sheight)).times(&Matrix::shift(-sx, -sy));
        let matrix = self.state.matrix.times(&fit);
        let shrink = (matrix.a * matrix.d - matrix.b * matrix.c).abs().sqrt();
        if !shrink.is_finite() || shrink == 0.0 {
            return;
        }
        let (image_width, image_height) = (f64::from(image.pixels.width()), f64::from(image.pixels.height()));
        // часть куска за краем картинки браузер не рисует
        let (left, top) = (sx.min(sx + swidth).max(0.0), sy.min(sy + sheight).max(0.0));
        let (right, bottom) = (sx.max(sx + swidth).min(image_width), sy.max(sy + sheight).min(image_height));
        if left >= right || top >= bottom {
            return;
        }
        // соседние с куском точки не должны подмешиваться в его края
        let (first, above) = (left.floor(), top.floor());
        let (columns, rows) = (right.ceil() - first, bottom.ceil() - above);
        if (columns, rows) != (image_width, image_height) {
            let mut piece = Self::new(columns as u32, rows as u32, self.fonts.clone());
            piece.pixels.draw_pixmap(
                -(first as i32),
                -(above as i32),
                image.pixels.as_ref(),
                &PixmapPaint { blend_mode: BlendMode::Source, ..PixmapPaint::default() },
                Transform::identity(),
                None,
            );
            return self.draw_image(&piece, [sx - first, sy - above, swidth, sheight], [x, y, width, height]);
        }
        let level = if self.state.smoothing == Smoothing::Low { 0 } else { image.level_for(shrink) };
        let source = image.half(level);
        let quality =
            if self.state.smoothing == Smoothing::High && shrink > 1.0 { FilterQuality::Bicubic } else { FilterQuality::Bilinear };
        let step = Matrix::stretch(image_width / f64::from(source.width()), image_height / f64::from(source.height()));
        let paint = Paint {
            shader: Pattern::new(source, SpreadMode::Pad, quality, self.state.alpha as f32, matrix.times(&step).to_skia()),
            blend_mode: blend_mode(self.state.blend),
            ..Paint::default()
        };
        self.paint_device_rect(&matrix, [left, top, right - left, bottom - top], &paint);
    }

    pub fn image_data(&self, x: i32, y: i32, width: u32, height: u32) -> Vec<u8> {
        let mut data = vec![0; width as usize * height as usize * 4];
        for (row, line) in data.chunks_exact_mut((width as usize * 4).max(1)).enumerate() {
            let Ok(from_y) = u32::try_from(i64::from(y) + row as i64) else { continue };
            for (column, to) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let Ok(from_x) = u32::try_from(i64::from(x) + column as i64) else { continue };
                if let Some(pixel) = self.pixels.pixel(from_x, from_y) {
                    let pixel = pixel.demultiply();
                    *to = [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()];
                }
            }
        }
        data
    }

    /// Кладёт пиксели как есть, мимо матрицы, обрезки и прозрачности.
    pub fn put_image_data(&mut self, data: &[u8], width: u32, x: i32, y: i32) {
        self.halves.take();
        let (canvas_width, canvas_height) = (i64::from(self.pixels.width()), i64::from(self.pixels.height()));
        let pixels = self.pixels.pixels_mut();
        for (i, &[red, green, blue, alpha]) in data.as_chunks::<4>().0.iter().enumerate() {
            let (column, row) = (i64::from(x) + i as i64 % i64::from(width), i64::from(y) + i as i64 / i64::from(width));
            if (0..canvas_width).contains(&column) && (0..canvas_height).contains(&row) {
                pixels[(row * canvas_width + column) as usize] = tiny_skia::ColorU8::from_rgba(red, green, blue, alpha).premultiply();
            }
        }
    }

    pub fn to_png(&self) -> Vec<u8> {
        self.pixels.encode_png().expect("PNG пишется в память")
    }

    fn text(&self, text: &str, [x, y]: Point, max_width: Option<f64>, is_filled: bool) -> Option<Outline> {
        let line = self.fonts.line(&self.state.font, text);
        let squeeze = match max_width {
            Some(limit) if limit.is_nan() || limit <= 0.0 => return None,
            Some(limit) if line.width > limit => limit / line.width,
            _ => 1.0,
        };
        let back = match self.state.align {
            TextAlign::Left => 0.0,
            TextAlign::Center => line.width * squeeze / 2.0,
            TextAlign::Right => line.width * squeeze,
        };
        let down = if self.state.baseline == TextBaseline::Middle { line.middle } else { 0.0 };
        let matrix = self.state.matrix.times(&Matrix { a: squeeze, e: x - back, f: y + down, ..Matrix::IDENTITY });
        let size =
            self.state.font.size * (self.state.matrix.a * self.state.matrix.d - self.state.matrix.b * self.state.matrix.c).abs().sqrt();
        let swell = if is_filled { letters::swell(size) } else { 0.0 };
        let mut outline = Outline::default();
        for letter in &line.letters {
            let [x, y] = matrix.apply(letter.at);
            // строка вдоль осей стоит на целой точке, а буквы на четвертях
            let [x, y] = if matrix.keeps_axes() { [(x * 4.0).round() / 4.0, (y + 0.5).floor()] } else { [x, y] };
            let mut shape = Outline::default();
            shape.append(&letter.outline, &Matrix { e: x, f: y, ..matrix });
            if swell > 0.0 {
                shape.swell(swell);
            }
            // утолщение растёт вверх: низ букв остаётся на базовой линии
            outline.append(&shape, &Matrix::shift(0.0, -swell));
        }
        Some(outline)
    }

    fn paint_rect(&mut self, rect: [f64; 4], paint: &Paint) {
        let matrix = self.state.matrix;
        self.paint_device_rect(&matrix, rect, paint);
    }

    fn paint_device_rect(&mut self, matrix: &Matrix, rect: [f64; 4], paint: &Paint) {
        self.halves.take();
        let clip = self.state.clip.as_deref();
        if matrix.keeps_axes() {
            let [x1, y1] = matrix.apply([rect[0], rect[1]]);
            let [x2, y2] = matrix.apply([rect[0] + rect[2], rect[1] + rect[3]]);
            let (width, height) = (f64::from(self.pixels.width()), f64::from(self.pixels.height()));
            let inside = |value: f64, limit: f64| value.clamp(-1.0, limit + 1.0) as f32;
            if let Some(rect) = Rect::from_ltrb(
                inside(x1.min(x2), width),
                inside(y1.min(y2), height),
                inside(x1.max(x2), width),
                inside(y1.max(y2), height),
            ) {
                self.pixels.fill_rect(rect, paint, Transform::identity(), clip);
            }
        } else {
            let mut outline = Outline::default();
            outline.rect(matrix, rect);
            if let Some(path) = outline.to_skia(&Matrix::IDENTITY) {
                self.pixels.fill_path(&path, paint, FillRule::Winding, Transform::identity(), clip);
            }
        }
    }

    fn level_for(&self, shrink: f64) -> usize {
        let deepest = self.pixels.width().min(self.pixels.height()).ilog2() as usize;
        ((1.0 / shrink).log2().floor().max(0.0) as usize).min(deepest)
    }

    fn half(&self, level: usize) -> PixmapRef<'_> {
        if level == 0 {
            return self.pixels.as_ref();
        }
        let halves = self.halves.get_or_init(|| {
            let mut halves: Vec<Pixmap> = Vec::new();
            while let Some(next) = halve(halves.last().unwrap_or(&self.pixels)) {
                halves.push(next);
            }
            halves
        });
        halves[level - 1].as_ref()
    }
}

/// Картинка вдвое меньше: каждая точка это среднее четырёх.
fn halve(from: &Pixmap) -> Option<Pixmap> {
    if from.width() < 2 || from.height() < 2 {
        return None;
    }
    let mut to = Pixmap::new(from.width() / 2, from.height() / 2)?;
    let wide = from.width() as usize;
    let width = to.width() as usize;
    for (i, pixel) in to.pixels_mut().iter_mut().enumerate() {
        let at = i / width * 2 * wide + i % width * 2;
        let four = [at, at + 1, at + wide, at + wide + 1].map(|at| from.pixels()[at]);
        let mean =
            |channel: fn(PremultipliedColorU8) -> u8| ((four.iter().map(|&pixel| u32::from(channel(pixel))).sum::<u32>() + 2) / 4) as u8;
        let (red, green, blue) = (mean(PremultipliedColorU8::red), mean(PremultipliedColorU8::green), mean(PremultipliedColorU8::blue));
        *pixel = PremultipliedColorU8::from_rgba(red, green, blue, mean(PremultipliedColorU8::alpha))?;
    }
    Some(to)
}

fn fill_path(pixels: &mut Pixmap, state: &State, path: &tiny_skia::Path, rule: FillRule) {
    if let Some(paint) = paint(state, &state.fill, &Matrix::IDENTITY) {
        pixels.fill_path(path, &paint, rule, Transform::identity(), state.clip.as_deref());
    }
}

fn stroke_outline(pixels: &mut Pixmap, state: &State, outline: &Outline) {
    // перо круглое до матрицы, поэтому контур возвращается из точек картинки обратно, но без сдвига: он съел бы точность
    let pen = state.matrix.linear();
    let Some(back) = pen.inverse() else { return };
    let (Some(path), Some(paint)) = (outline.to_skia(&back), paint(state, &state.stroke, &back)) else { return };
    let stroke = Stroke {
        width: state.line_width as f32,
        miter_limit: MITER_LIMIT,
        line_cap: match state.line_cap {
            LineCap::Butt => tiny_skia::LineCap::Butt,
            LineCap::Round => tiny_skia::LineCap::Round,
            LineCap::Square => tiny_skia::LineCap::Square,
        },
        line_join: match state.line_join {
            LineJoin::Miter => tiny_skia::LineJoin::Miter,
            LineJoin::Round => tiny_skia::LineJoin::Round,
            LineJoin::Bevel => tiny_skia::LineJoin::Bevel,
        },
        dash: StrokeDash::new(state.dash.iter().map(|&length| length as f32).collect(), 0.0),
    };
    pixels.stroke_path(&path, &paint, &stroke, pen.to_skia(), state.clip.as_deref());
}

fn letters_paint(state: &State) -> PixmapPaint {
    PixmapPaint { opacity: state.alpha as f32, blend_mode: blend_mode(state.blend), quality: FilterQuality::Nearest }
}

/// Краска под контур, который ещё предстоит провести обратной к `back` матрицей.
fn paint(state: &State, style: &Style, back: &Matrix) -> Option<Paint<'static>> {
    let shader = match style {
        Style::Color(color) => Shader::SolidColor(to_color(*color, state.alpha)),
        Style::Gradient(gradient) => gradient_shader(gradient, state.alpha, &back.times(&state.matrix))?,
        Style::Unknown => return None,
    };
    Some(Paint { shader, blend_mode: blend_mode(state.blend), ..Paint::default() })
}

fn gradient_shader(gradient: &Gradient, alpha: f64, matrix: &Matrix) -> Option<Shader<'static>> {
    if gradient.from == gradient.to {
        return None;
    }
    let stops = gradient.stops.iter().map(|&(offset, color)| GradientStop::new(offset as f32, to_color(color, alpha))).collect();
    let point = |[x, y]: Point| tiny_skia::Point::from_xy(x as f32, y as f32);
    LinearGradient::new(point(gradient.from), point(gradient.to), stops, SpreadMode::Pad, matrix.to_skia())
}

fn to_color(Rgba { r, g, b, a }: Rgba, alpha: f64) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba(r, g, b, a * alpha as f32).unwrap_or(tiny_skia::Color::TRANSPARENT)
}

fn blend_mode(blend: Blend) -> BlendMode {
    match blend {
        Blend::SourceOver => BlendMode::SourceOver,
        Blend::SourceAtop => BlendMode::SourceAtop,
        Blend::DestinationOver => BlendMode::DestinationOver,
        Blend::DestinationOut => BlendMode::DestinationOut,
        Blend::Lighter => BlendMode::Plus,
        Blend::Xor => BlendMode::Xor,
        Blend::Multiply => BlendMode::Multiply,
        Blend::Screen => BlendMode::Screen,
        Blend::Overlay => BlendMode::Overlay,
        Blend::Darken => BlendMode::Darken,
        Blend::Lighten => BlendMode::Lighten,
    }
}
