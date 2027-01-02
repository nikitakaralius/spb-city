use std::f64::consts::PI;

use shared::js::{cos, max, min, pow, sign, sin};

use super::shape::{Look, Point, Shape, Tube, wing_section};

/// Что это за кусок параплана.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Cloth,
    Line,
    Strap,
    Seat,
    Pilot,
}

/// Стропа: откуда, куда и какая доля пути от подвески к куполу у её концов.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    from: Point,
    to: Point,
    low: f64,
    high: f64,
}

pub const CELLS: usize = 19;
const SLICES: usize = 4;
const ARC: f64 = 1.06;
const RADIUS: f64 = 5.0;
const CHORD: f64 = 2.9;
const BULGE: f64 = 0.075;
/// Подвеска: место плеч человека, от него считается всё остальное.
const HANG: f64 = 6.6;
const RISER: Point = [0.24, 0.12, -0.04];
const HAND: Point = [0.33, 0.42, -0.2];
const FORK: f64 = 0.68;

fn chord_at(span: f64) -> f64 {
    CHORD * max(0.08, 1.0 - pow(0.94 * span, 2.0)).sqrt()
}

/// Точка крыла. `span`: от -1 слева до 1 справа, `along`: по хорде от 0 спереди до 1, `up`: над хордой в метрах.
fn wing_point(span: f64, along: f64, up: f64) -> Point {
    let angle = span * ARC;
    let chord = chord_at(span);
    [sin(angle) * (RADIUS + up), HANG - RADIUS + cos(angle) * (RADIUS + up), -0.95 + (CHORD - chord) * 0.42 + along * chord]
}

/// Ряд строп: куда цепляется по хорде, откуда идёт, где раздваивается и насколько расходится.
struct LineRow {
    along: f64,
    low: Point,
    forks: &'static [f64],
    fan: [f64; 3],
}

const fn riser(along: f64) -> LineRow {
    LineRow { along, low: RISER, forks: &[0.16, 0.48, 0.8], fan: [-0.11, 0.0, 0.11] }
}

/// Последний ряд тормозной, он идёт к рукам.
const LINE_ROWS: [LineRow; 4] =
    [riser(0.12), riser(0.42), riser(0.72), LineRow { along: 0.99, low: HAND, forks: &[0.4, 0.76], fan: [-0.14, 0.0, 0.14] }];

fn lines() -> Vec<Line> {
    let mut lines = Vec::new();
    for side in [1.0, -1.0] {
        for LineRow { along, low, forks, fan } in LINE_ROWS {
            for &span in forks {
                let start = [side * low[0], low[1], low[2]];
                let top = wing_point(side * span, along, 0.0);
                let knot = std::array::from_fn(|i| start[i] + (top[i] - start[i]) * FORK);
                lines.push(Line { from: start, to: knot, low: 0.0, high: FORK });
                let fork = |step: f64| wing_point(side * min(0.97, span + step), along, 0.0);
                lines.extend(fan.map(|step| Line { from: knot, to: fork(step), low: FORK, high: 1.0 }));
            }
        }
    }
    lines
}

fn kind(piece: Piece) -> f64 {
    f64::from(piece as u8)
}

fn ribbon(shape: &mut Shape, Line { from, to, low, high }: Line, piece: Piece) {
    let along: Point = std::array::from_fn(|i| to[i] - from[i]);
    let corners = [(from, -1.0, low), (from, 1.0, low), (to, 1.0, high), (to, -1.0, high)];
    let ids = corners.map(|(point, side, share)| shape.vertex(point, along, [kind(piece), side, 0.0, share]));
    shape.quad(ids);
}

fn cloth(shape: &mut Shape) {
    let profile = wing_section(0.17, 9);
    let steps = CELLS * SLICES;
    let row = |i: usize| -> Vec<Point> {
        let span = -1.0 + 2.0 * i as f64 / steps as f64;
        let full = BULGE * sin((i % SLICES) as f64 / SLICES as f64 * PI) * max(0.0, 1.0 - span * span * 0.8).sqrt();
        let point = |&[along, up]: &[f64; 2]| {
            let swell = sign(up) * full * min(1.0, along * 6.0) * (1.0 - pow(along, 4.0));
            wing_point(span, along, up * chord_at(span) + swell)
        };
        profile.iter().map(point).collect()
    };
    let rows: Vec<Vec<Point>> = (0..=steps).map(row).collect();
    for cell in 0..CELLS {
        let look = |step: usize, i: usize| {
            let [along, up] = profile[i];
            let across = cell as f64 + 0.001 + 0.998 * step as f64 / SLICES as f64;
            [kind(Piece::Cloth), across, if up < 0.0 { -along } else { along }, 1.0]
        };
        shape.surface(&rows[cell * SLICES..=(cell + 1) * SLICES], look, true);
    }
    for end in [&rows[0], &rows[steps]] {
        shape.face(end, [kind(Piece::Cloth), 0.5, 0.5, 1.0]);
    }
}

fn pilot(shape: &mut Shape) {
    let look = |part: f64| -> Look { [kind(Piece::Pilot), part, 0.0, 0.0] };
    shape.cuboid([0.0, -0.28, 0.08], [0.4, 0.58, 0.22], look(0.0));
    shape.cuboid([0.0, 0.16, 0.02], [0.17, 0.24, 0.2], look(1.0));
    for side in [1.0, -1.0] {
        let knee = [side * 0.13, -0.46, -0.48];
        shape.tube(Tube::new([side * 0.24, -0.04, 0.05], [side * HAND[0], HAND[1], HAND[2]], 0.055).sides(5), look(0.0));
        shape.tube(Tube::new([side * 0.11, -0.52, 0.0], knee, 0.085).sides(5), look(2.0));
        shape.tube(Tube::new(knee, [side * 0.13, -0.86, -0.66], 0.065).sides(5), look(2.0));
    }
}

/// Купол, стропы, подвеска и простая фигурка на случай, когда настоящую не рисуют, одной сеткой.
/// У вершины записаны вид поверхности, секция с долей внутри неё (у строп край ленты), место по хорде, доля пути от подвески к куполу.
pub fn canopy_shape() -> Shape {
    let mut shape = Shape::default();
    cloth(&mut shape);
    for line in lines() {
        ribbon(&mut shape, line, Piece::Line);
    }
    for side in [1.0, -1.0] {
        let strap = Line { from: [side * 0.19, -0.42, 0.02], to: [side * RISER[0], RISER[1], RISER[2]], low: 0.0, high: 0.0 };
        ribbon(&mut shape, strap, Piece::Strap);
    }
    let seat = [kind(Piece::Seat), 0.0, 0.0, 0.0];
    shape.cuboid([0.0, -0.4, 0.27], [0.4, 0.62, 0.2], seat);
    shape.cuboid([0.0, -0.68, 0.02], [0.4, 0.12, 0.5], seat);
    pilot(&mut shape);
    shape
}
