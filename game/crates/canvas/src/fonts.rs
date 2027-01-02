use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use harfrust::font::glyph::outline::{DrawMemory, DrawOptions, PathSink};
use harfrust::{Buffer, Font, GlyphId, ShapeOptions, ShaperFont, shape};
use read_fonts::TableProvider;

use crate::font_spec::FontSpec;
use crate::matrix::{Matrix, Point};
use crate::outline::Outline;

/// Запасные шрифты с кириллицей: Liberation ширинами букв повторяют Arial и Times, DejaVu Sans похож на Verdana.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Builtin {
    Sans,
    SansBold,
    Serif,
    SerifBold,
    Wide,
    WideBold,
}

impl Builtin {
    fn bytes(self) -> &'static [u8] {
        let liberation = |name| pdf_substitute_fonts::face(name).unwrap_or_default();
        match self {
            Self::Sans => liberation("LiberationSans-Regular.ttf"),
            Self::SansBold => liberation("LiberationSans-Bold.ttf"),
            Self::Serif => liberation("LiberationSerif-Regular.ttf"),
            Self::SerifBold => liberation("LiberationSerif-Bold.ttf"),
            Self::Wide => dejavu::sans::regular(),
            Self::WideBold => dejavu::sans::bold(),
        }
    }

    /// Запас для имени из CSS и во сколько раз его растянуть вширь, чтобы надпись заняла привычное место.
    fn for_family(family: &str, is_bold: bool) -> Option<(Self, f64)> {
        let pick = |regular, bold| if is_bold { bold } else { regular };
        let sans = pick(Self::Sans, Self::SansBold);
        let serif = pick(Self::Serif, Self::SerifBold);
        Some(match family {
            "arial" | "helvetica" | "helvetica neue" | "sans-serif" | "system-ui" | "segoe ui" => (sans, 1.0),
            "trebuchet ms" => (sans, 0.96),
            "arial narrow" => (sans, 0.82),
            "arial black" => (Self::SansBold, 1.15),
            "verdana" => (pick(Self::Wide, Self::WideBold), 1.0),
            "georgia" => (serif, 1.2),
            "times" | "times new roman" | "serif" => (serif, 1.0),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Source {
    Builtin(Builtin),
    #[cfg(not(target_arch = "wasm32"))]
    System(fontdb::ID),
}

/// Шрифт, готовый к набору.
#[derive(Clone)]
struct Face {
    font: Font,
    stretch: f64,
    /// наклонить прямые буквы: курсива у шрифта нет
    is_slanted: bool,
}

/// Набранная строка, размеры в точках CSS.
pub struct Line {
    pub width: f64,
    pub letters: Vec<Letter>,
    /// насколько опустить базовую линию, чтобы середина букв попала в заданную высоту
    pub middle: f64,
}

/// Буква: контур от её начала на базовой линии, вниз положительно, и место этого начала в строке.
pub struct Letter {
    pub outline: Outline,
    pub at: Point,
}

/// Шрифты студии. Читаются при первой надписи и остаются в памяти.
pub struct Fonts {
    loaded: Mutex<HashMap<Source, Option<Font>>>,
    #[cfg(not(target_arch = "wasm32"))]
    installed: Option<std::sync::Arc<std::sync::LazyLock<fontdb::Database>>>,
}

impl Fonts {
    pub fn builtin() -> Self {
        Self {
            loaded: Mutex::default(),
            #[cfg(not(target_arch = "wasm32"))]
            installed: None,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn system() -> Self {
        Self::builtin()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn system() -> Self {
        let read: fn() -> fontdb::Database = || {
            let mut fonts = fontdb::Database::new();
            fonts.load_system_fonts();
            fonts
        };
        let installed = std::sync::Arc::new(std::sync::LazyLock::new(read));
        // искать шрифты по всему компьютеру долго: пусть к первой надписи они уже найдутся
        let ahead = std::sync::Arc::clone(&installed);
        std::thread::spawn(move || ahead.faces().count());
        Self { loaded: Mutex::default(), installed: Some(installed) }
    }

    pub fn measure(&self, spec: &FontSpec, text: &str) -> f64 {
        self.runs(spec, text).iter().map(|run| run.width).sum()
    }

    pub fn line(&self, spec: &FontSpec, text: &str) -> Line {
        let mut line = Line { width: 0.0, letters: Vec::new(), middle: self.middle(spec) };
        for run in self.runs(spec, text) {
            let glyphs = run.face.font.outline_glyphs();
            let scale = spec.size / f64::from(run.face.font.units_per_em());
            let lean = if run.face.is_slanted { scale * SLANT } else { 0.0 };
            for (glyph, [x, y]) in run.glyphs {
                let mut pen = Pen(Outline::default());
                if let Some(shape) = glyphs.get(glyph) {
                    let mut memory = vec![0; shape.required_memory_size()];
                    // испорченная буква останется пустым местом, как в браузере
                    let _ = shape.draw(&DrawOptions::new(), DrawMemory::from(memory.as_mut_slice()), &mut pen);
                }
                let mut outline = Outline::default();
                outline.append(&pen.0, &Matrix { a: scale * run.face.stretch, b: 0.0, c: lean, d: -scale, e: 0.0, f: 0.0 });
                line.letters.push(Letter { outline, at: [line.width + x, y] });
            }
            line.width += run.width;
        }
        line
    }

    /// Высота середины `textBaseline = 'middle'`: посередине кегельной площадки.
    fn middle(&self, spec: &FontSpec) -> f64 {
        let Some(face) = self.faces(spec).next() else { return 0.0 };
        let typographic = face.font.tables().os2().ok().map(|os2| (f64::from(os2.s_typo_ascender()), -f64::from(os2.s_typo_descender())));
        let (up, down) = typographic.filter(|&(up, down)| up > 0.0 && down >= 0.0).unwrap_or_else(|| {
            // у Arial Black спуск записан с ошибкой, и Chrome берёт высоту строки в целых точках
            let scale = spec.size / f64::from(face.font.units_per_em());
            let line = face.font.metrics().hhea_line.unwrap_or_default();
            ((line.ascender.to_f64() * scale).round(), (-line.descender.to_f64() * scale).round())
        });
        if up + down > 0.0 { (up - down) / (up + down) / 2.0 * spec.size } else { 0.0 }
    }

    fn runs(&self, spec: &FontSpec, text: &str) -> Vec<Run> {
        let text: String = text.chars().map(|letter| if letter.is_ascii_whitespace() { ' ' } else { letter }).collect();
        let mut waiting = self.faces(spec);
        let mut faces = Vec::new();
        let mut pieces: Vec<(usize, String)> = Vec::new();
        for letter in text.chars() {
            let chosen = if letter == ' ' {
                pieces.last().map_or(0, |&(face, _)| face)
            } else {
                let has = |face: &Face| face.font.charmap().map_unicode(letter).is_some();
                let known = faces.iter().position(has);
                known
                    .or_else(|| {
                        for face in waiting.by_ref() {
                            faces.push(face);
                            if faces.last().is_some_and(has) {
                                return Some(faces.len() - 1);
                            }
                        }
                        None
                    })
                    .unwrap_or(0)
            };
            match pieces.last_mut() {
                Some((face, piece)) if *face == chosen => piece.push(letter),
                _ => pieces.push((chosen, letter.into())),
            }
        }
        if faces.is_empty() {
            faces.extend(waiting.next());
        }
        pieces.iter().filter_map(|(face, piece)| Some(Run::shape(faces.get(*face)?, spec.size, piece))).collect()
    }

    /// Шрифты из строки по порядку, за ними запас для букв, которых в них нет.
    fn faces(&self, spec: &FontSpec) -> impl Iterator<Item = Face> {
        let is_bold = spec.weight >= 600;
        let installed = spec.families.iter().filter_map(move |family| self.installed_face(family, spec));
        let alike = spec.families.iter().filter_map(move |family| {
            let (face, stretch) = Builtin::for_family(family, is_bold)?;
            Some(Face { font: self.font(Source::Builtin(face))?, stretch, is_slanted: spec.is_italic })
        });
        let rest = if is_bold { [Builtin::SansBold, Builtin::WideBold] } else { [Builtin::Sans, Builtin::Wide] };
        let spare = rest.into_iter().filter_map(move |face| {
            let font = self.font(Source::Builtin(face))?;
            Some(Face { font, stretch: 1.0, is_slanted: spec.is_italic })
        });
        installed.chain(alike).chain(spare)
    }

    #[cfg(target_arch = "wasm32")]
    fn installed_face(&self, _: &str, _: &FontSpec) -> Option<Face> {
        None
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn installed_face(&self, family: &str, spec: &FontSpec) -> Option<Face> {
        let installed = self.installed.as_ref()?;
        let wanted = if spec.is_italic { fontdb::Style::Italic } else { fontdb::Style::Normal };
        let find = |name| {
            let families = [fontdb::Family::Name(name)];
            installed.query(&fontdb::Query {
                families: &families,
                weight: fontdb::Weight(spec.weight),
                stretch: fontdb::Stretch::Normal,
                style: wanted,
            })
        };
        let id = installed_names(family).iter().find_map(|name| find(name)).or_else(|| {
            let name = installed.faces().flat_map(|face| &face.families).find(|(name, _)| name.to_lowercase() == family)?;
            find(&name.0)
        })?;
        let font = self.font(Source::System(id))?;
        let axes = [harfrust::Tag::new(b"wght"), harfrust::Tag::new(b"opsz")];
        let fits = axes.into_iter().zip([f32::from(spec.weight), spec.size as f32]);
        let font = font.instance_builder().variations(fits).build();
        Some(Face { font, stretch: 1.0, is_slanted: spec.is_italic && installed.face(id)?.style == fontdb::Style::Normal })
    }

    fn font(&self, source: Source) -> Option<Font> {
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        loaded.entry(source).or_insert_with(|| self.read(source)).clone()
    }

    fn read(&self, source: Source) -> Option<Font> {
        match source {
            Source::Builtin(face) => Font::new(face.bytes(), 0),
            #[cfg(not(target_arch = "wasm32"))]
            Source::System(id) => {
                let (bytes, index) = self.installed.as_ref()?.with_face_data(id, |bytes, index| (bytes.to_vec(), index))?;
                Font::new(bytes, index)
            }
        }
    }
}

/// Наклон прямых букв вместо курсива, как в Skia.
const SLANT: f64 = 0.25;

/// Как зовут в системе общие имена из CSS.
#[cfg(not(target_arch = "wasm32"))]
fn installed_names(family: &str) -> &'static [&'static str] {
    match family {
        "system-ui" => &["System Font", ".SF NS", "Segoe UI"],
        "sans-serif" => &["Helvetica", "Arial"],
        "serif" => &["Times", "Times New Roman"],
        "cursive" => &["Apple Chancery", "Comic Sans MS"],
        _ => &[],
    }
}

/// Кусок строки, набранный одним шрифтом.
struct Run {
    face: Face,
    width: f64,
    glyphs: Vec<(GlyphId, Point)>,
}

impl Run {
    fn shape(face: &Face, size: f64, text: &str) -> Self {
        let scale = size / f64::from(face.font.units_per_em());
        let font = ShaperFont::new(&face.font);
        let mut run = Self { face: face.clone(), width: 0.0, glyphs: Vec::new() };
        // Chrome набирает каждое слово отдельно, поэтому буквы с пробелом не сближаются
        for word in text.split_inclusive(' ').flat_map(split_space) {
            let mut buffer = Buffer::new();
            buffer.push_str(word);
            buffer.guess_segment_properties();
            if shape(&font, &mut buffer, ShapeOptions::new().point_size(Some(size as f32))).is_err() {
                continue;
            }
            for (info, place) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
                let x = run.width + f64::from(place.x_offset) * scale * face.stretch;
                run.glyphs.push((GlyphId::new(info.glyph_id), [x, -f64::from(place.y_offset) * scale]));
                run.width += f64::from(place.x_advance) * scale * face.stretch;
            }
        }
        run
    }
}

fn split_space(word: &str) -> impl Iterator<Item = &str> {
    let end = word.trim_end_matches(' ').len();
    [&word[..end], &word[end..]].into_iter().filter(|part| !part.is_empty())
}

/// Принимает контур буквы в единицах шрифта.
struct Pen(Outline);

impl PathSink for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(point(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(point(x, y));
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        self.0.quad_to(point(cx, cy), point(x, y));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.cubic_to(point(cx0, cy0), point(cx1, cy1), point(x, y));
    }

    fn close(&mut self) {
        self.0.close();
    }
}

fn point(x: f32, y: f32) -> Point {
    [f64::from(x), f64::from(y)]
}
