use std::f64::consts::{FRAC_PI_4, TAU};

use crate::matrix::{Matrix, Point};

#[derive(Clone, Copy, Debug)]
enum Step {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

/// Контур в точках картинки: холст переводит точки своей матрицей в миг вызова, а не при заливке.
#[derive(Clone, Debug, Default)]
pub struct Outline {
    steps: Vec<Step>,
    start: Option<Point>,
}

impl Outline {
    pub fn clear(&mut self) {
        self.steps.clear();
        self.start = None;
    }

    pub fn move_to(&mut self, at: Point) {
        self.start = Some(at);
        self.steps.push(Step::Move(at));
    }

    pub fn line_to(&mut self, to: Point) {
        match self.start {
            Some(_) => self.steps.push(Step::Line(to)),
            None => self.move_to(to),
        }
    }

    pub fn quad_to(&mut self, control: Point, to: Point) {
        if self.start.is_none() {
            self.move_to(control);
        }
        self.steps.push(Step::Quad(control, to));
    }

    pub fn cubic_to(&mut self, first: Point, second: Point, to: Point) {
        if self.start.is_none() {
            self.move_to(first);
        }
        self.steps.push(Step::Cubic(first, second, to));
    }

    /// Дальше контур продолжается из своей первой точки.
    pub fn close(&mut self) {
        if self.start.is_some() && !matches!(self.steps.last(), Some(Step::Close)) {
            self.steps.push(Step::Close);
        }
    }

    pub fn rect(&mut self, matrix: &Matrix, [x, y, width, height]: [f64; 4]) {
        self.move_to(matrix.apply([x, y]));
        self.line_to(matrix.apply([x + width, y]));
        self.line_to(matrix.apply([x + width, y + height]));
        self.line_to(matrix.apply([x, y + height]));
        self.close();
        self.move_to(matrix.apply([x, y]));
    }

    pub fn round_rect(&mut self, matrix: &Matrix, [x, y, width, height]: [f64; 4], radius: f64) {
        let radius = radius.min(width.abs() / 2.0).min(height.abs() / 2.0);
        let (across, down) = (radius.copysign(width), radius.copysign(height));
        let quarter = TAU / 4.0;
        let corner = |outline: &mut Self, center: Point, step: f64| {
            let frame = matrix.times(&Matrix::shift(center[0], center[1])).times(&Matrix::stretch(across, down));
            outline.arc(&frame, step * quarter, quarter);
        };
        self.move_to(matrix.apply([x + across, y]));
        corner(self, [x + width - across, y + down], -1.0);
        corner(self, [x + width - across, y + height - down], 0.0);
        corner(self, [x + across, y + height - down], 1.0);
        corner(self, [x + across, y + down], 2.0);
        self.close();
        self.move_to(matrix.apply([x, y]));
    }

    /// Дуга единичного круга под матрицей `frame`, от прежней точки к её началу идёт прямая.
    pub fn arc(&mut self, frame: &Matrix, from: f64, sweep: f64) {
        let at = |angle: f64| (libm::cos(angle), libm::sin(angle));
        let (cos, sin) = at(from);
        self.line_to(frame.apply([cos, sin]));
        let count = (sweep.abs() / FRAC_PI_4 - 1e-9).ceil().max(0.0);
        let step = if count > 0.0 { sweep / count } else { return };
        let pull = 4.0 / 3.0 * libm::tan(step / 4.0);
        for i in 0..count as usize {
            let (cos, sin) = at(from + step * i as f64);
            let (next_cos, next_sin) = at(from + step * (i + 1) as f64);
            self.cubic_to(
                frame.apply([cos - sin * pull, sin + cos * pull]),
                frame.apply([next_cos + next_sin * pull, next_sin - next_cos * pull]),
                frame.apply([next_cos, next_sin]),
            );
        }
    }

    pub fn append(&mut self, other: &Self, matrix: &Matrix) {
        self.steps.extend(other.steps.iter().map(|step| step.map(matrix)));
        self.start = other.start.map(|start| matrix.apply(start)).or(self.start);
    }

    /// Раздвигает замкнутые контуры буквы на `reach` в каждую сторону, дырки при этом сужаются.
    pub fn swell(&mut self, reach: f64) {
        let mut contours: Vec<Vec<Point>> = Vec::new();
        for step in &self.steps {
            if let Step::Move(_) = step {
                contours.push(Vec::new());
            }
            if let Some(contour) = contours.last_mut() {
                contour.extend(step.points());
            }
        }
        let area: f64 = contours.iter().map(|contour| twice_area(contour)).sum();
        let mut moved = contours.iter().flat_map(|contour| swell_contour(contour, reach.copysign(area)));
        for step in &mut self.steps {
            for point in step.points_mut() {
                *point = moved.next().unwrap_or(*point);
            }
        }
    }

    pub fn to_skia(&self, matrix: &Matrix) -> Option<tiny_skia::Path> {
        let mut path = tiny_skia::PathBuilder::with_capacity(self.steps.len(), self.steps.len() * 2);
        let to = |[x, y]: Point| (x as f32, y as f32);
        for step in &self.steps {
            match step.map(matrix) {
                Step::Move(at) => {
                    let (x, y) = to(at);
                    path.move_to(x, y);
                }
                Step::Line(at) => {
                    let (x, y) = to(at);
                    path.line_to(x, y);
                }
                Step::Quad(control, at) => {
                    let ((cx, cy), (x, y)) = (to(control), to(at));
                    path.quad_to(cx, cy, x, y);
                }
                Step::Cubic(first, second, at) => {
                    let ((x1, y1), (x2, y2), (x, y)) = (to(first), to(second), to(at));
                    path.cubic_to(x1, y1, x2, y2, x, y);
                }
                Step::Close => path.close(),
            }
        }
        path.finish()
    }
}

impl Step {
    fn points(&self) -> impl Iterator<Item = Point> {
        let mut copy = *self;
        let points: Vec<Point> = copy.points_mut().into_iter().map(|point| *point).collect();
        points.into_iter()
    }

    fn points_mut(&mut self) -> Vec<&mut Point> {
        match self {
            Self::Move(at) | Self::Line(at) => vec![at],
            Self::Quad(control, at) => vec![control, at],
            Self::Cubic(first, second, at) => vec![first, second, at],
            Self::Close => Vec::new(),
        }
    }

    fn map(self, matrix: &Matrix) -> Self {
        match self {
            Self::Move(at) => Self::Move(matrix.apply(at)),
            Self::Line(at) => Self::Line(matrix.apply(at)),
            Self::Quad(control, at) => Self::Quad(matrix.apply(control), matrix.apply(at)),
            Self::Cubic(first, second, at) => Self::Cubic(matrix.apply(first), matrix.apply(second), matrix.apply(at)),
            Self::Close => Self::Close,
        }
    }
}

fn twice_area(contour: &[Point]) -> f64 {
    let next = contour.iter().cycle().skip(1);
    contour.iter().zip(next).map(|(from, to)| from[0] * to[1] - to[0] * from[1]).sum()
}

/// Каждая точка уходит наружу по биссектрисе соседних сторон, в узких местах не дальше короткой стороны.
fn swell_contour(contour: &[Point], reach: f64) -> Vec<Point> {
    let toward = |from: Point, to: Point| {
        let (x, y) = (to[0] - from[0], to[1] - from[1]);
        let length = (x * x + y * y).sqrt();
        (length > 1e-9).then_some(([x / length, y / length], length))
    };
    let count = contour.len();
    let side = |at: usize, step: usize| {
        let point = contour[at];
        (1..count).find_map(|far| toward(point, contour[(at + far * step) % count]))
    };
    (0..count)
        .map(|at| {
            let [x, y] = contour[at];
            let (Some((next, next_length)), Some((back, back_length))) = (side(at, 1), side(at, count - 1)) else { return [x, y] };
            let along = [-back[0], -back[1]];
            let straight = along[0] * next[0] + along[1] * next[1];
            if straight < -0.9375 {
                return [x, y];
            }
            let limit = back_length.min(next_length);
            let reach = (reach / (1.0 + straight)).clamp(-limit, limit);
            [x + (along[1] + next[1]) * reach, y - (along[0] + next[0]) * reach]
        })
        .collect()
}

/// Сколько пройти от `start` до `end`, по правилам `ctx.arc`: если концы совпали, а углы разные, это целый круг.
pub fn arc_sweep(start: f64, end: f64, counterclockwise: bool) -> f64 {
    let way = if counterclockwise { start - end } else { end - start };
    let sweep = if way >= TAU {
        TAU
    } else if way < 0.0 {
        TAU - -way % TAU
    } else {
        way
    };
    if counterclockwise { -sweep } else { sweep }
}
