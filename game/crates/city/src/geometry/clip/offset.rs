use shared::js::{acos, atan2, clamp, cos, max, sin, tan};

use super::sweep::{FillRule, Operation, run};
use super::{CLIP_SCALE, Path, Point, area_of, round_away};

/// Что с концами линии.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    /// Концов нет, это замкнутый контур.
    Closed,
    Round,
    /// Обрезаны прямо по крайней точке.
    Flat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinStyle {
    Round,
    Sharp,
}

/// Раздувает или сужает контуры со скруглёнными углами. Расстояние в метрах.
pub fn offset_paths(paths: &[Path], distance: f64, ends: Ends) -> Vec<Path> {
    offset_paths_with(paths, distance, ends, JoinStyle::Round)
}

pub fn offset_paths_with(paths: &[Path], distance: f64, ends: Ends, joins: JoinStyle) -> Vec<Path> {
    let sources = clean_sources(paths, ends);
    let delta = distance * CLIP_SCALE;
    let mut drawn = Outliner::draw(&sources, delta, ends, joins);
    if delta > 0.0 {
        return run(Operation::Union, FillRule::Positive, false, &drawn, &[]);
    }
    let mut points = drawn.iter().flatten();
    let first = points.next().copied().unwrap_or_default();
    let (low, high) = points.fold((first, first), |(low, high), point| {
        (Point::new(low.x.min(point.x), low.y.min(point.y)), Point::new(high.x.max(point.x), high.y.max(point.y)))
    });
    drawn.push(vec![
        Point::new(low.x - 10, high.y + 10),
        Point::new(high.x + 10, high.y + 10),
        Point::new(high.x + 10, low.y - 10),
        Point::new(low.x - 10, low.y - 10),
    ]);
    let mut shrunk = run(Operation::Union, FillRule::Negative, true, &drawn, &[]);
    if !shrunk.is_empty() {
        shrunk.remove(0);
    }
    shrunk
}

/// Убирает повторы точек и разворачивает замкнутые контуры, если самый нижний обходится не в ту сторону.
fn clean_sources(paths: &[Path], ends: Ends) -> Vec<Path> {
    let is_closed = ends == Ends::Closed;
    let mut sources: Vec<Path> = Vec::new();
    let mut lowest: Option<(usize, Point)> = None;
    for path in paths {
        let Some(&first) = path.first() else { continue };
        let mut end = path.len();
        while is_closed && end > 1 && path[end - 1] == first {
            end -= 1;
        }
        let mut source = path[..end].to_vec();
        source.dedup();
        if is_closed && source.len() < 3 {
            continue;
        }
        let bottom = source[1..].iter().fold(first, |bottom, &point| if is_lower(point, bottom) { point } else { bottom });
        if lowest.is_none_or(|(_, lowest)| is_lower(bottom, lowest)) {
            lowest = Some((sources.len(), bottom));
        }
        sources.push(source);
    }
    if is_closed && lowest.is_some_and(|(number, _)| area_of(&sources[number]) < 0.0) {
        sources.iter_mut().for_each(|source| source.reverse());
    }
    sources
}

fn is_lower(a: Point, b: Point) -> bool {
    a.y > b.y || (a.y == b.y && a.x < b.x)
}

fn unit_normal(a: Point, b: Point) -> [f64; 2] {
    let (dx, dy) = ((b.x - a.x) as f64, (b.y - a.y) as f64);
    if dx == 0.0 && dy == 0.0 {
        return [0.0, 0.0];
    }
    let f = 1.0 / (dx * dx + dy * dy).sqrt();
    [dy * f, -(dx * f)]
}

/// Обводит один путь. Имена `j` и `k`: номер угла и номер угла перед ним.
struct Outliner<'a> {
    source: &'a [Point],
    normals: Vec<[f64; 2]>,
    drawn: Path,
    delta: f64,
    step_sin: f64,
    step_cos: f64,
    steps_per_radian: f64,
    joins: JoinStyle,
}

impl Outliner<'_> {
    fn draw(sources: &[Path], delta: f64, ends: Ends, joins: JoinStyle) -> Vec<Path> {
        #[expect(clippy::approx_constant, reason = "так записано в clipper-lib")]
        const TWO_PI: f64 = 6.28318530717959;
        const ARC_TOLERANCE: f64 = 12.0;
        if delta.abs() < 1e-20 {
            return if ends == Ends::Closed { sources.to_vec() } else { vec![] };
        }
        let sagitta = if ARC_TOLERANCE > delta.abs() * 0.25 { delta.abs() * 0.25 } else { ARC_TOLERANCE };
        #[expect(clippy::approx_constant, reason = "так записано в clipper-lib")]
        const HALF_TURN: f64 = 3.14159265358979;
        let steps = HALF_TURN / acos(1.0 - sagitta / delta.abs());
        let step_sin = sin(TWO_PI / steps);
        let mut paths = Vec::new();
        for source in sources {
            if delta <= 0.0 && (source.len() < 3 || ends != Ends::Closed) {
                continue;
            }
            let mut outliner = Outliner {
                source,
                normals: Vec::new(),
                drawn: Vec::new(),
                delta,
                step_sin: if delta < 0.0 { -step_sin } else { step_sin },
                step_cos: cos(TWO_PI / steps),
                steps_per_radian: steps / TWO_PI,
                joins,
            };
            if source.len() == 1 {
                outliner.draw_dot(steps);
            } else if ends == Ends::Closed {
                outliner.draw_ring();
            } else {
                outliner.draw_line(ends);
            }
            paths.push(outliner.drawn);
        }
        paths
    }

    fn put(&mut self, j: usize, [x, y]: [f64; 2]) {
        let at = self.source[j];
        self.drawn.push(Point::new(round_away(at.x as f64 + x), round_away(at.y as f64 + y)));
    }

    fn put_along(&mut self, j: usize, [nx, ny]: [f64; 2], delta: f64) {
        self.put(j, [nx * delta, ny * delta]);
    }

    fn turn(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x * self.step_cos - self.step_sin * y, x * self.step_sin + y * self.step_cos]
    }

    fn draw_dot(&mut self, steps: f64) {
        if self.joins == JoinStyle::Round {
            let mut direction = [1.0, 0.0];
            let mut step = 1.0;
            while step <= steps {
                self.put_along(0, direction, self.delta);
                direction = self.turn(direction);
                step += 1.0;
            }
        } else {
            for corner in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
                self.put_along(0, corner, self.delta);
            }
        }
    }

    fn measure_normals(&mut self) {
        self.normals = self.source.windows(2).map(|pair| unit_normal(pair[0], pair[1])).collect();
    }

    fn draw_ring(&mut self) {
        let last = self.source.len() - 1;
        self.measure_normals();
        self.normals.push(unit_normal(self.source[last], self.source[0]));
        let mut k = last;
        for j in 0..=last {
            k = self.draw_corner(j, k);
        }
    }

    fn draw_line(&mut self, ends: Ends) {
        let last = self.source.len() - 1;
        self.measure_normals();
        self.normals.push(self.normals[last - 1]);
        let mut k = 0;
        for j in 1..last {
            k = self.draw_corner(j, k);
        }
        if ends == Ends::Flat {
            self.put_along(last, self.normals[last], self.delta);
            self.put_along(last, self.normals[last].map(|v| -v), self.delta);
        } else {
            self.normals[last] = self.normals[last].map(|v| -v);
            self.draw_round(last, last - 1, 0.0);
        }
        for j in (1..=last).rev() {
            self.normals[j] = self.normals[j - 1].map(|v| -v);
        }
        self.normals[0] = self.normals[1].map(|v| -v);
        k = last;
        for j in (1..last).rev() {
            k = self.draw_corner(j, k);
        }
        if ends == Ends::Flat {
            self.put_along(0, self.normals[0].map(|v| -v), self.delta);
            self.put_along(0, self.normals[0], self.delta);
        } else {
            self.draw_round(0, 1, 0.0);
        }
    }

    /// Возвращает, от какой нормали считать следующий угол.
    fn draw_corner(&mut self, j: usize, k: usize) -> usize {
        let (from, to) = (self.normals[k], self.normals[j]);
        let mut sin_a = from[0] * to[1] - to[0] * from[1];
        if (sin_a * self.delta).abs() < 1.0 {
            if from[0] * to[0] + to[1] * from[1] > 0.0 {
                self.put_along(j, from, self.delta);
                return k;
            }
        } else {
            sin_a = clamp(sin_a, -1.0, 1.0);
        }
        if sin_a * self.delta < 0.0 {
            self.put_along(j, from, self.delta);
            self.drawn.push(self.source[j]);
            self.put_along(j, to, self.delta);
        } else if self.joins == JoinStyle::Round {
            self.draw_round(j, k, sin_a);
        } else {
            let r = 1.0 + (to[0] * from[0] + to[1] * from[1]);
            if r >= 0.5 {
                let q = self.delta / r;
                self.put(j, [(from[0] + to[0]) * q, (from[1] + to[1]) * q]);
            } else {
                self.draw_bevel(j, k, sin_a);
            }
        }
        j
    }

    fn draw_bevel(&mut self, j: usize, k: usize, sin_a: f64) {
        let (from, to) = (self.normals[k], self.normals[j]);
        let dx = tan(atan2(sin_a, from[0] * to[0] + from[1] * to[1]) / 4.0);
        self.put(j, [self.delta * (from[0] - from[1] * dx), self.delta * (from[1] + from[0] * dx)]);
        self.put(j, [self.delta * (to[0] + to[1] * dx), self.delta * (to[1] - to[0] * dx)]);
    }

    fn draw_round(&mut self, j: usize, k: usize, sin_a: f64) {
        let (from, to) = (self.normals[k], self.normals[j]);
        let angle = atan2(sin_a, from[0] * to[0] + from[1] * to[1]);
        let steps = max(round_away(self.steps_per_radian * angle.abs()) as f64, 1.0) as usize;
        let mut direction = from;
        for _ in 0..steps {
            self.put_along(j, direction, self.delta);
            direction = self.turn(direction);
        }
        self.put_along(j, to, self.delta);
    }
}
