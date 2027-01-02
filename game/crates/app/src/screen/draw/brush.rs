use canvas::{Canvas, Studio, TextAlign, TextBaseline};

use super::svg::Icon;

pub const WHITE: &str = "#fff";
pub const YELLOW: &str = "#ffce54";
pub const DARK: &str = "#14171a";

/// Каким шрифтом и цветом писать.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ink {
    pub size: f64,
    pub weight: u32,
    pub color: &'static str,
    pub align: TextAlign,
    /// Сколько добавлять после каждой буквы, в долях размера.
    pub spacing: f64,
    /// Все цифры одной ширины: строка не дрожит, когда число меняется.
    pub has_even_digits: bool,
}

impl Ink {
    pub const fn new(size: f64, weight: u32, color: &'static str) -> Self {
        Self { size, weight, color, align: TextAlign::Left, spacing: 0.0, has_even_digits: false }
    }

    pub const fn spaced(self, spacing: f64) -> Self {
        Self { spacing, ..self }
    }

    pub const fn with_even_digits(self) -> Self {
        Self { has_even_digits: true, ..self }
    }

    pub const fn centered(self) -> Self {
        Self { align: TextAlign::Center, ..self }
    }

    pub const fn right(self) -> Self {
        Self { align: TextAlign::Right, ..self }
    }

    pub const fn colored(self, color: &'static str) -> Self {
        Self { color, ..self }
    }
}

/// Прямоугольник в точках страницы.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    pub fn has(&self, [x, y]: [f64; 2]) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }

    pub const fn moved(self, x: f64, y: f64) -> Self {
        Self { x: self.x + x, y: self.y + y, ..self }
    }

    pub const fn center(&self) -> [f64; 2] {
        [self.x + self.width / 2.0, self.y + self.height / 2.0]
    }

    pub const fn right(&self) -> f64 {
        self.x + self.width
    }

    pub const fn bottom(&self) -> f64 {
        self.y + self.height
    }

    pub const fn shrunk(self, by: f64) -> Self {
        Self { x: self.x + by, y: self.y + by, width: self.width - by * 2.0, height: self.height - by * 2.0 }
    }
}

/// Холст одной панели: размеры в точках страницы, а точек картинки столько, сколько у экрана.
pub struct Brush {
    pub canvas: Canvas,
}

impl Brush {
    /// `margin`: поля вокруг панели, в них ложится тень.
    pub fn new(studio: &Studio, [width, height]: [f64; 2], margin: f64, ratio: f64) -> Self {
        let side = |length: f64| (((length + margin * 2.0) * ratio).ceil()).max(1.0) as u32;
        let mut canvas = studio.canvas(side(width), side(height));
        canvas.scale(ratio, ratio);
        canvas.translate(margin, margin);
        canvas.set_text_baseline(TextBaseline::Middle);
        Self { canvas }
    }

    fn take(&mut self, ink: &Ink) {
        self.canvas.set_font(&format!("{} {}px system-ui", ink.weight, ink.size));
        self.canvas.set_text_align(ink.align);
        self.canvas.set_fill_style(ink.color);
    }

    /// Место каждой буквы от начала строки и ширина всей строки.
    fn letters(&self, text: &str, ink: &Ink) -> (Vec<(String, f64)>, f64) {
        let step = ink.spacing * ink.size;
        let digit = if ink.has_even_digits {
            ('0'..='9').map(|digit| self.canvas.measure_text(&digit.to_string())).fold(0.0, f64::max)
        } else {
            0.0
        };
        let (mut places, mut at, mut run) = (Vec::new(), 0.0, String::new());
        for letter in text.chars() {
            if ink.has_even_digits && letter.is_ascii_digit() {
                let own = self.canvas.measure_text(&letter.to_string());
                places.push((letter.to_string(), at + (digit - own) / 2.0));
                at += digit + step;
                run.clear();
                continue;
            }
            let before = self.canvas.measure_text(&run);
            run.push(letter);
            places.push((letter.to_string(), at));
            at += self.canvas.measure_text(&run) - before + step;
        }
        (places, at)
    }

    pub fn width_of(&mut self, text: &str, ink: &Ink) -> f64 {
        self.take(ink);
        if ink.spacing == 0.0 && !ink.has_even_digits { self.canvas.measure_text(text) } else { self.letters(text, ink).1 }
    }

    /// Строка, середина которой на высоте `y`. Возвращает ширину.
    pub fn text(&mut self, text: &str, x: f64, y: f64, ink: &Ink) -> f64 {
        self.take(ink);
        if ink.spacing == 0.0 && !ink.has_even_digits {
            self.canvas.fill_text(text, x, y);
            return self.canvas.measure_text(text);
        }
        let (letters, width) = self.letters(text, ink);
        let start = match ink.align {
            TextAlign::Center => x - width / 2.0,
            TextAlign::Right => x - width,
            TextAlign::Left => x,
        };
        self.canvas.set_text_align(TextAlign::Left);
        for (letter, at) in letters {
            self.canvas.fill_text(&letter, start + at, y);
        }
        width
    }

    /// Строка не шире `room`: лишнее отрезается многоточием.
    pub fn text_in(&mut self, text: &str, x: f64, y: f64, room: f64, ink: &Ink) -> f64 {
        let shown = self.cut(text, room, ink);
        self.text(&shown, x, y, ink)
    }

    fn cut(&mut self, text: &str, room: f64, ink: &Ink) -> String {
        if self.width_of(text, ink) <= room {
            return text.to_owned();
        }
        let mut letters: Vec<char> = text.chars().collect();
        while letters.pop().is_some() {
            let shown = letters.iter().collect::<String>().trim_end().to_owned() + "…";
            if self.width_of(&shown, ink) <= room {
                return shown;
            }
        }
        String::new()
    }

    /// Делит текст на строки не шире `room`.
    pub fn wrap(&mut self, text: &str, room: f64, ink: &Ink) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split(' ') {
            let last = lines.last_mut().expect("первая строка уже есть");
            let longer = if last.is_empty() { word.to_owned() } else { format!("{last} {word}") };
            if last.is_empty() || self.width_of(&longer, ink) <= room {
                *last = longer;
            } else {
                lines.push(word.to_owned());
            }
        }
        lines
    }

    /// Делит текст на строки почти равной длины, их не больше, чем нужно.
    pub fn balance(&mut self, text: &str, room: f64, ink: &Ink) -> Vec<String> {
        let usual = self.wrap(text, room, ink);
        let (mut narrow, mut wide) = (0.0, room);
        while usual.len() > 1 && wide - narrow > 1.0 {
            let middle = f64::midpoint(narrow, wide);
            let lines = self.wrap(text, middle, ink);
            if lines.len() <= usual.len() && lines.iter().all(|line| self.width_of(line, ink) <= middle) {
                wide = middle;
            } else {
                narrow = middle;
            }
        }
        self.wrap(text, wide, ink)
    }

    pub fn fill(&mut self, frame: Frame, radius: f64, color: &str) {
        self.canvas.set_fill_style(color);
        self.outline(frame, radius);
        self.canvas.fill();
    }

    /// Рамка внутри прямоугольника.
    pub fn border(&mut self, frame: Frame, radius: f64, width: f64, color: &str) {
        self.canvas.set_stroke_style(color);
        self.canvas.set_line_width(width);
        self.outline(frame.shrunk(width / 2.0), (radius - width / 2.0).max(0.0));
        self.canvas.stroke();
    }

    fn outline(&mut self, frame: Frame, radius: f64) {
        self.canvas.begin_path();
        let radius = radius.min(frame.width / 2.0).min(frame.height / 2.0);
        if radius > 0.0 {
            self.canvas.round_rect(frame.x, frame.y, frame.width, frame.height, radius);
        } else {
            self.canvas.rect(frame.x, frame.y, frame.width, frame.height);
        }
    }

    /// Дальше рисуется только внутри прямоугольника, пока не позовут `canvas.restore()`.
    pub fn clip(&mut self, frame: Frame, radius: f64) {
        self.canvas.save();
        self.outline(frame, radius);
        self.canvas.clip();
    }

    pub fn disc(&mut self, [x, y]: [f64; 2], radius: f64, color: &str) {
        self.canvas.set_fill_style(color);
        self.canvas.begin_path();
        self.canvas.arc(x, y, radius, 0.0, 7.0);
        self.canvas.fill();
    }

    pub fn icon(&mut self, icon: &Icon, at: [f64; 2], height: f64, color: &str) {
        icon.paint(&mut self.canvas, at, height, color);
    }

    /// Клавиша: светлая плашка с буквой. Возвращает ширину.
    pub fn key(&mut self, label: &str, x: f64, middle: f64, look: &KeyLook) -> f64 {
        let width = look.width(self.width_of(label, &look.ink));
        self.fill(Frame::new(x, middle - look.height / 2.0, width, look.height), look.radius, look.ground);
        self.text(label, x + width / 2.0, middle, &look.ink.centered());
        width
    }

    pub fn key_width(&mut self, label: &str, look: &KeyLook) -> f64 {
        let text = self.width_of(label, &look.ink);
        look.width(text)
    }
}

/// Как выглядит клавиша в подсказке.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyLook {
    pub ink: Ink,
    pub ground: &'static str,
    pub height: f64,
    pub padding: f64,
    pub radius: f64,
}

impl KeyLook {
    /// Жёлтая клавиша действия.
    pub const ACTION: Self = Self { ink: Ink::new(13.0, 700, DARK), ground: YELLOW, height: 22.0, padding: 7.0, radius: 6.0 };
    /// Серая клавиша в строке подсказок.
    pub const HINT: Self =
        Self { ink: Ink::new(12.0, 500, WHITE), ground: "rgba(255,255,255,.16)", height: 20.0, padding: 5.0, radius: 5.0 };

    pub const fn on(self, ground: &'static str) -> Self {
        Self { ground, ..self }
    }

    fn width(&self, text: f64) -> f64 {
        (text + self.padding * 2.0).max(self.height)
    }
}
