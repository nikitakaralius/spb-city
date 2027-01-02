use super::{Outline, Step};
use crate::matrix::{Matrix, Point};

impl Outline {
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
