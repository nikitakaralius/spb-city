use std::f64::consts::PI;

use canvas::{Canvas, LineJoin};
use shared::city::{TILE_SIZE, hash01};
use shared::js::{atan2, cos, max, min, sin};
use shared::math::length2;

/// Площадка двора.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct YardPlot {
    pub at: [f64; 2],
    pub yaw: f64,
    /// Половины длины и ширины.
    pub half: [f64; 2],
    pub seed: f64,
}

impl YardPlot {
    pub(super) fn point(&self, along: f64, across: f64) -> [f64; 2] {
        let (c, s) = (cos(self.yaw), sin(self.yaw));
        [self.at[0] + c * along - s * across, self.at[1] + s * along + c * across]
    }

    /// Точки по четырём сторонам, `steps` отрезков на сторону.
    fn rim(&self, steps: u32) -> impl Iterator<Item = [f64; 2]> + '_ {
        let [length, width] = self.half;
        (0..=steps).flat_map(move |i| {
            let step = -1.0 + 2.0 * f64::from(i) / f64::from(steps);
            [[step * length, -width], [step * length, width], [-length, step * width], [length, step * width]]
                .map(|[along, across]| self.point(along, across))
        })
    }

    /// Ближе 3,6 метра к другой площадке.
    fn is_near(&self, other: &Self) -> bool {
        if length2(other.at[0] - self.at[0], other.at[1] - self.at[1]) > other.half[0] + self.half[0] + 12.0 {
            return false;
        }
        let (c, s) = (cos(other.yaw), sin(other.yaw));
        self.rim(4).chain([self.point(0.0, 0.0)]).any(|[x, y]| {
            let (dx, dy) = (x - other.at[0], y - other.at[1]);
            (dx * c + dy * s).abs() < other.half[0] + 3.6 && (dy * c - dx * s).abs() < other.half[1] + 3.6
        })
    }
}

/// Что поиск площадок спрашивает о земле плитки. Точки в координатах города.
pub trait YardGround {
    fn is_near_road(&self, at: [f64; 2], gap: f64) -> bool;

    /// Парковка, дорожка, арка, памятник или газон ближе `radius`.
    fn is_taken(&self, at: [f64; 2], radius: f64) -> bool;

    /// Дом или вода в квадрате с половиной стороны `half`.
    fn hits_building(&self, at: [f64; 2], half: f64) -> bool;

    fn is_in_water(&self, at: [f64; 2]) -> bool;

    /// Сколько до дома выше `min_height` по лучу, но не больше `reach`.
    fn wall_distance(&self, from: [f64; 2], direction: [f64; 2], reach: f64, min_height: f64) -> f64;
}

/// Ищет во дворах плитки свободные прямоугольные площадки. Они есть только в поясе от полутора до 4,6 километра от центра.
pub fn find_yards(origin: [f64; 2], ground: &impl YardGround) -> Vec<YardPlot> {
    const CELL: f64 = 13.0;
    let [left, bottom] = origin;
    let mut yards: Vec<YardPlot> = vec![];
    if !(1500.0..=4600.0).contains(&length2(left + 250.0, bottom + 250.0)) {
        return yards;
    }
    let cells = (TILE_SIZE / CELL).ceil() as u32;
    for (row, column) in (0..cells).flat_map(|row| (0..cells).map(move |column| (f64::from(row), f64::from(column)))) {
        let seed = hash01(left + column * 7.0, bottom + row * 5.0);
        let x = left + 10.0 + column * CELL + seed * 8.0;
        let y = bottom + 10.0 + row * CELL + hash01(left + column * 3.0, bottom - row * 7.0) * 8.0;
        let at = [x, y];
        if seed > 0.94
            || ground.is_near_road(at, 6.5)
            || ground.is_taken(at, 5.0)
            || ground.hits_building(at, 4.0)
            || ground.is_in_water(at)
        {
            continue;
        }
        let Some(yard) = measure_plot(at, seed, ground).and_then(|plot| fit_plot(plot, origin, ground)) else { continue };
        if !yards.iter().any(|other| yard.is_near(other)) {
            yards.push(yard);
        }
    }
    yards
}

/// Площадка вдоль ближайшей стены, насколько хватает места.
fn measure_plot(at: [f64; 2], seed: f64, ground: &impl YardGround) -> Option<YardPlot> {
    let mut nearest = 70.0;
    let mut wall = None;
    for k in 0..8 {
        let angle = f64::from(k) * PI / 4.0 + 0.2;
        let distance = ground.wall_distance(at, [cos(angle), sin(angle)], 70.0, 2.0);
        if distance < nearest {
            nearest = distance;
            wall = Some(angle);
        }
    }
    let wall = wall.filter(|_| nearest >= 6.0)?;
    let [[ax, ay], [bx, by]] = [wall - 0.08, wall + 0.08].map(|angle| {
        let distance = ground.wall_distance(at, [cos(angle), sin(angle)], 90.0, 2.0);
        [cos(angle) * distance, sin(angle) * distance]
    });
    let yaw = atan2(by - ay, bx - ax);
    let (c, s) = (cos(yaw), sin(yaw));
    let room = |direction: [f64; 2], reach: f64| ground.wall_distance(at, direction, reach, 1.0) - 4.0;
    let length = min(min(13.0, room([c, s], 18.0)), room([-c, -s], 18.0));
    let width = min(min(8.0, room([-s, c], 14.0)), room([s, -c], 14.0));
    let half = [min(length, 7.0 + seed * 7.0), min(width, 4.4 + seed * 4.0)];
    (half[1] >= 4.0 && half[0] >= 4.4).then_some(YardPlot { at, yaw, half, seed })
}

/// Проверяет края площадки, а если они заняты, пробует меньшую.
fn fit_plot(plot: YardPlot, [left, bottom]: [f64; 2], ground: &impl YardGround) -> Option<YardPlot> {
    let is_clear = |plot: &YardPlot| {
        plot.rim(8).all(|at| {
            let [x, y] = at;
            x >= left + 1.0
                && y >= bottom + 1.0
                && x <= left + TILE_SIZE - 1.0
                && y <= bottom + TILE_SIZE - 1.0
                && !ground.is_near_road(at, 2.2)
                && !ground.is_taken(at, 1.4)
                && !ground.hits_building(at, 2.0)
                && !ground.is_in_water(at)
        })
    };
    let smaller = YardPlot { half: [max(4.4, plot.half[0] * 0.6), max(4.0, plot.half[1] * 0.7)], ..plot };
    [plot, smaller].into_iter().find(is_clear)
}

/// Рисует площадки дворов и тропинки через них на маске земли.
pub fn draw_yards(canvas: &mut Canvas, yards: &[YardPlot], ground_style: &str, path_style: &str) {
    const CORNER: f64 = 1.6;
    canvas.save();
    canvas.set_line_join(LineJoin::Round);
    for yard in yards {
        let [length, width] = yard.half;
        canvas.set_stroke_style(ground_style);
        canvas.set_fill_style(ground_style);
        canvas.set_line_width(CORNER * 2.0);
        canvas.begin_path();
        for (i, [end, side]) in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].into_iter().enumerate() {
            let [x, y] = yard.point((length - CORNER) * end, (width - CORNER) * side);
            if i == 0 { canvas.move_to(x, y) } else { canvas.line_to(x, y) }
        }
        canvas.close_path();
        canvas.fill();
        canvas.stroke();
        if length > 7.0 && yard.seed * 31.0 % 1.0 < 0.4 {
            canvas.set_stroke_style(path_style);
            canvas.set_line_width(1.3);
            canvas.begin_path();
            let [x, y] = yard.point(-length * 0.7, -width);
            canvas.move_to(x, y);
            let ([cx, cy], [x, y]) = (yard.point(0.0, width * 0.3), yard.point(length * 0.6, width));
            canvas.quadratic_curve_to(cx, cy, x, y);
            canvas.stroke();
        }
    }
    canvas.restore();
}
