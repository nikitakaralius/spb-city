//! Читает значки игры: контуры, круги и группы со сдвигом. Больше в них ничего не встречается.

use canvas::{Canvas, LineCap, LineJoin};
use shared::js::{acos, cos, sin, tan};
use std::f64::consts::{PI, TAU};

/// Отрезок контура в координатах значка.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Move([f64; 2]),
    Line([f64; 2]),
    Curve([f64; 2], [f64; 2], [f64; 2]),
    Close,
}

#[derive(Clone, Debug, PartialEq)]
struct Mark {
    steps: Vec<Step>,
    is_even_odd: bool,
    /// `None`: контур не закрашен.
    fill: Option<Paint>,
    /// Толщина линии; `None`: линии нет.
    stroke: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
enum Paint {
    Current,
    Own(String),
}

/// Значок из SVG: одним цветом, какого попросят.
#[derive(Clone, Debug, PartialEq)]
pub struct Icon {
    pub size: [f64; 2],
    corner: [f64; 2],
    marks: Vec<Mark>,
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[start..start + tag[start..].find('"')?])
}

fn number(tag: &str, name: &str) -> f64 {
    attribute(tag, name).and_then(|value| value.parse().ok()).unwrap_or(0.0)
}

fn numbers(text: &str) -> Vec<f64> {
    text.split([' ', ',', '(', ')']).filter_map(|part| part.parse().ok()).collect()
}

impl Icon {
    /// Страница SVG целиком: контуры закрашены.
    pub fn parse(svg: &str) -> Self {
        Self::read(svg, Some(Paint::Current), None)
    }

    /// Начинка значка 24 на 24 из линий: так нарисованы значки меню.
    pub fn outlined(body: &str) -> Self {
        Self::read(body, None, Some(1.6))
    }

    /// Один закрашенный контур в квадрате 24 на 24.
    pub fn path(d: &str) -> Self {
        Self::parse(&format!("<path d=\"{d}\"/>"))
    }

    fn read(svg: &str, fill: Option<Paint>, stroke: Option<f64>) -> Self {
        let (mut size, mut corner) = ([24.0, 24.0], [0.0, 0.0]);
        let (mut marks, mut shifts) = (Vec::new(), vec![[0.0, 0.0]]);
        for tag in svg.split('<').skip(1) {
            let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
            let shift = shifts[shifts.len() - 1];
            if tag.starts_with("svg") {
                if let Some(&[x, y, width, height]) = attribute(tag, "viewBox").map(numbers).as_deref() {
                    (corner, size) = ([x, y], [width, height]);
                }
            } else if tag.starts_with("/g") {
                shifts.pop();
            } else if tag.starts_with("g ") {
                let own = attribute(tag, "transform").map(|text| numbers(&text.replace("translate", ""))).unwrap_or_default();
                shifts.push([shift[0] + own.first().unwrap_or(&0.0), shift[1] + own.get(1).unwrap_or(&0.0)]);
            } else {
                let steps = if tag.starts_with("path") {
                    path_steps(attribute(tag, "d").unwrap_or_default())
                } else if tag.starts_with("circle") {
                    circle_steps([number(tag, "cx"), number(tag, "cy")], number(tag, "r"))
                } else {
                    continue;
                };
                let own_fill = match attribute(tag, "fill") {
                    None | Some("currentColor") => fill.clone(),
                    Some("none") => None,
                    Some("#000") => Some(Paint::Current),
                    Some(color) => Some(Paint::Own(color.to_owned())),
                };
                let own_stroke = match attribute(tag, "stroke") {
                    Some("none") => None,
                    _ => attribute(tag, "stroke-width").and_then(|width| width.parse().ok()).or(stroke),
                };
                marks.push(Mark {
                    steps: steps.into_iter().map(|step| step.moved(shift)).collect(),
                    is_even_odd: attribute(tag, "fill-rule") == Some("evenodd"),
                    fill: own_fill,
                    stroke: own_stroke,
                });
            }
        }
        Self { size, corner, marks }
    }

    /// Рисует значок высотой `height` так, чтобы его угол лёг в точку `at`. Чужие цвета из значка остаются.
    pub fn paint(&self, canvas: &mut Canvas, [x, y]: [f64; 2], height: f64, color: &str) {
        let scale = height / self.size[1];
        canvas.save();
        canvas.translate(x, y);
        canvas.scale(scale, scale);
        canvas.translate(-self.corner[0], -self.corner[1]);
        canvas.set_line_cap(LineCap::Round);
        canvas.set_line_join(LineJoin::Round);
        for mark in &self.marks {
            trace(canvas, &mark.steps);
            if let Some(fill) = &mark.fill {
                canvas.set_fill_style(match fill {
                    Paint::Current => color,
                    Paint::Own(own) => own.as_str(),
                });
                if mark.is_even_odd { canvas.fill_even_odd() } else { canvas.fill() }
            }
            if let Some(width) = mark.stroke {
                canvas.set_stroke_style(color);
                canvas.set_line_width(width);
                canvas.stroke();
            }
        }
        canvas.restore();
    }
}

fn trace(canvas: &mut Canvas, steps: &[Step]) {
    canvas.begin_path();
    for step in steps {
        match *step {
            Step::Move([x, y]) => canvas.move_to(x, y),
            Step::Line([x, y]) => canvas.line_to(x, y),
            Step::Curve([x1, y1], [x2, y2], [x, y]) => canvas.bezier_curve_to(x1, y1, x2, y2, x, y),
            Step::Close => canvas.close_path(),
        }
    }
}

impl Step {
    fn moved(self, [dx, dy]: [f64; 2]) -> Self {
        let add = |[x, y]: [f64; 2]| [x + dx, y + dy];
        match self {
            Self::Move(to) => Self::Move(add(to)),
            Self::Line(to) => Self::Line(add(to)),
            Self::Curve(one, two, to) => Self::Curve(add(one), add(two), add(to)),
            Self::Close => Self::Close,
        }
    }
}

fn circle_steps([x, y]: [f64; 2], radius: f64) -> Vec<Step> {
    let mut steps = vec![Step::Move([x + radius, y])];
    add_arc(&mut steps, [x, y], [radius, radius], 0.0, [0.0, TAU]);
    steps.push(Step::Close);
    steps
}

/// Дуга кривыми, каждая не длиннее четверти круга.
fn add_arc(steps: &mut Vec<Step>, center: [f64; 2], [rx, ry]: [f64; 2], tilt: f64, [start, sweep]: [f64; 2]) {
    let count = (sweep.abs() / (PI / 2.0) - 1e-9).ceil().max(1.0);
    let part = sweep / count;
    let handle = 4.0 / 3.0 * tan(part / 4.0);
    let place = |x: f64, y: f64| [center[0] + rx * x * cos(tilt) - ry * y * sin(tilt), center[1] + rx * x * sin(tilt) + ry * y * cos(tilt)];
    for index in 0..count as u32 {
        let from = start + part * f64::from(index);
        let to = from + part;
        steps.push(Step::Curve(
            place(cos(from) - handle * sin(from), sin(from) + handle * cos(from)),
            place(cos(to) + handle * sin(to), sin(to) - handle * cos(to)),
            place(cos(to), sin(to)),
        ));
    }
}

/// Дуга, как её записывают в SVG: концы, радиусы и два флага.
fn add_svg_arc(steps: &mut Vec<Step>, from: [f64; 2], radii: [f64; 2], tilt: f64, [is_large, is_clockwise]: [bool; 2], to: [f64; 2]) {
    let [mut rx, mut ry] = radii.map(f64::abs);
    if from == to || rx == 0.0 || ry == 0.0 {
        steps.push(Step::Line(to));
        return;
    }
    let (sine, cosine) = (sin(tilt), cos(tilt));
    let half = [(from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0];
    let x = cosine * half[0] + sine * half[1];
    let y = cosine * half[1] - sine * half[0];
    let stretch = ((x / rx) * (x / rx) + (y / ry) * (y / ry)).sqrt();
    if stretch > 1.0 {
        (rx, ry) = (rx * stretch, ry * stretch);
    }
    let (a, b) = (rx * rx * y * y, ry * ry * x * x);
    let sign = if is_large == is_clockwise { -1.0 } else { 1.0 };
    let reach = sign * ((rx * rx * ry * ry - a - b) / (a + b)).max(0.0).sqrt();
    let (cx, cy) = (reach * rx * y / ry, -reach * ry * x / rx);
    let center = [cosine * cx - sine * cy + (from[0] + to[0]) / 2.0, sine * cx + cosine * cy + (from[1] + to[1]) / 2.0];
    let angle = |[x, y]: [f64; 2]| {
        let turn = acos((x / (x * x + y * y).sqrt()).clamp(-1.0, 1.0));
        if y < 0.0 { -turn } else { turn }
    };
    let start = angle([(x - cx) / rx, (y - cy) / ry]);
    let mut sweep = angle([(-x - cx) / rx, (-y - cy) / ry]) - start;
    if is_clockwise && sweep < 0.0 {
        sweep += TAU;
    } else if !is_clockwise && sweep > 0.0 {
        sweep -= TAU;
    }
    add_arc(steps, center, [rx, ry], tilt, [start, sweep]);
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.text.get(self.at).is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b',') {
            self.at += 1;
        }
    }

    fn command(&mut self) -> Option<u8> {
        self.skip();
        let byte = *self.text.get(self.at)?;
        byte.is_ascii_alphabetic().then(|| self.at += 1).map(|()| byte)
    }

    fn has_number(&mut self) -> bool {
        self.skip();
        self.text.get(self.at).is_some_and(|byte| !byte.is_ascii_alphabetic())
    }

    fn number(&mut self) -> f64 {
        self.skip();
        let start = self.at;
        let mut has_dot = false;
        while let Some(&byte) = self.text.get(self.at) {
            let fits = match byte {
                b'-' | b'+' => self.at == start,
                b'.' => !std::mem::replace(&mut has_dot, true),
                _ => byte.is_ascii_digit(),
            };
            if !fits {
                break;
            }
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at]).ok().and_then(|text| text.parse().ok()).unwrap_or(0.0)
    }

    /// Флаги дуги бывают слитно со следующим числом.
    fn flag(&mut self) -> bool {
        self.skip();
        self.at += 1;
        self.text.get(self.at - 1) == Some(&b'1')
    }
}

/// Контур из атрибута `d`.
pub fn path_steps(d: &str) -> Vec<Step> {
    let mut reader = Reader { text: d.as_bytes(), at: 0 };
    let mut steps = Vec::new();
    let (mut at, mut start) = ([0.0, 0.0], [0.0, 0.0]);
    let mut handle = None;
    let mut command = b'M';
    while reader.at < reader.text.len() {
        match reader.command() {
            Some(next) => command = next,
            None if !reader.has_number() => break,
            // число без буквы повторяет прошлую команду, а после сдвига это уже линия
            None => command = if command.eq_ignore_ascii_case(&b'm') { command - 1 } else { command },
        }
        let base = if command.is_ascii_lowercase() { at } else { [0.0, 0.0] };
        let point = |reader: &mut Reader| [base[0] + reader.number(), base[1] + reader.number()];
        let last_handle = handle.take();
        match command.to_ascii_uppercase() {
            b'M' => {
                at = point(&mut reader);
                start = at;
                steps.push(Step::Move(at));
            }
            b'H' | b'V' => {
                let axis = usize::from(command.eq_ignore_ascii_case(&b'v'));
                at[axis] = base[axis] + reader.number();
                steps.push(Step::Line(at));
            }
            b'C' => {
                let (one, two) = (point(&mut reader), point(&mut reader));
                at = point(&mut reader);
                handle = Some(two);
                steps.push(Step::Curve(one, two, at));
            }
            b'S' => {
                let one = last_handle.map_or(at, |last: [f64; 2]| [2.0 * at[0] - last[0], 2.0 * at[1] - last[1]]);
                let two = point(&mut reader);
                at = point(&mut reader);
                handle = Some(two);
                steps.push(Step::Curve(one, two, at));
            }
            b'A' => {
                let radii = [reader.number(), reader.number()];
                let tilt = reader.number().to_radians();
                let flags = [reader.flag(), reader.flag()];
                let to = point(&mut reader);
                add_svg_arc(&mut steps, at, radii, tilt, flags, to);
                at = to;
            }
            b'Z' => {
                at = start;
                steps.push(Step::Close);
            }
            _ => {
                at = point(&mut reader);
                steps.push(Step::Line(at));
            }
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_steps_glued_numbers_are_told_apart() {
        // Arrange
        let d = "M1.5.5-2-3l1 0 0 1z";

        // Act
        let steps = path_steps(d);

        // Assert
        let expected = [Step::Move([1.5, 0.5]), Step::Line([-2.0, -3.0]), Step::Line([-1.0, -3.0]), Step::Line([-1.0, -2.0]), Step::Close];
        assert_eq!(steps, expected);
    }

    #[test]
    fn path_steps_arc_with_glued_flags_ends_where_asked() {
        // Arrange
        let d = "M12 2a10 10 0 0110 10";

        // Act
        let steps = path_steps(d);

        // Assert
        let Some(Step::Curve(_, _, [x, y])) = steps.last() else { panic!("дуга это кривая") };
        assert!((x - 22.0).abs() < 1e-9 && (y - 12.0).abs() < 1e-9);
        assert_eq!(steps.len(), 2);
    }

    #[test]
    fn parse_group_with_shift_moves_its_marks() {
        // Arrange
        let body = r#"<g transform="translate(0 -2)"><path d="M1 5h1"/></g><path d="M1 5h1"/>"#;

        // Act
        let icon = Icon::outlined(body);

        // Assert
        assert_eq!(icon.marks[0].steps[0], Step::Move([1.0, 3.0]));
        assert_eq!(icon.marks[1].steps[0], Step::Move([1.0, 5.0]));
    }
}
