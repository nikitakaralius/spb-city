//! Сетка, нарезанная по порядку на куски с коробками: камере показывают только видимые.

use shared::js;
use shared::math::Mat4;

/// У каждого куска своя коробка: середина и половины сторон.
#[derive(Debug)]
pub struct Chunks {
    /// строк (индексов или экземпляров) в куске
    size: usize,
    /// всего строк
    rows: usize,
    /// по шесть чисел на кусок: x, y, z середины и половины сторон; последняя коробка общая
    boxes: Vec<[f32; 6]>,
}

/// Меньше стольких строк резать незачем.
const SMALLEST: usize = 2;

#[derive(Clone, Copy)]
struct Bounds {
    low: [f64; 3],
    high: [f64; 3],
}

impl Bounds {
    const EMPTY: Self = Self { low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3] };

    fn add(&mut self, place: [f64; 3], reach: f64) {
        for (axis, at) in place.into_iter().enumerate() {
            if at - reach < self.low[axis] {
                self.low[axis] = at - reach;
            }
            if at + reach > self.high[axis] {
                self.high[axis] = at + reach;
            }
        }
    }

    fn join(&mut self, other: &Self) {
        for axis in 0..3 {
            self.low[axis] = js::min(self.low[axis], other.low[axis]);
            self.high[axis] = js::max(self.high[axis], other.high[axis]);
        }
    }

    fn pack(&self) -> [f32; 6] {
        let Self { low, high } = self;
        std::array::from_fn(|i| if i < 3 { ((low[i] + high[i]) / 2.) as f32 } else { ((high[i - 3] - low[i - 3]) / 2.) as f32 })
    }
}

fn slice(rows: usize, size: usize, mut measure: impl FnMut(&mut Bounds, usize)) -> Option<Chunks> {
    let count = rows.div_ceil(size);
    if count < SMALLEST {
        return None;
    }
    let mut whole = Bounds::EMPTY;
    let mut boxes = Vec::with_capacity(count + 1);
    for chunk in 0..count {
        let mut bounds = Bounds::EMPTY;
        for row in chunk * size..rows.min((chunk + 1) * size) {
            measure(&mut bounds, row);
        }
        boxes.push(bounds.pack());
        whole.join(&bounds);
    }
    boxes.push(whole.pack());
    Some(Chunks { size, rows, boxes })
}

fn triple(at: usize, read: impl Fn(usize) -> f64) -> [f64; 3] {
    [read(at), read(at + 1), read(at + 2)]
}

/// Треугольники сетки: по индексам, место вершины в первых трёх числах строки.
pub fn slice_triangles(
    index: impl Fn(usize) -> usize,
    rows: usize,
    places: impl Fn(usize) -> f64,
    width: usize,
    size: usize,
) -> Option<Chunks> {
    slice(rows, size, |bounds, row| bounds.add(triple(index(row) * width, &places), 0.))
}

/// Предметы: место в iA, размер по осям в iB, reach это радиус самой сетки.
pub fn slice_things(places: impl Fn(usize) -> f64, sizes: impl Fn(usize) -> f64, rows: usize, reach: f64, size: usize) -> Option<Chunks> {
    slice(rows, size, |bounds, row| {
        let [x, y, z] = triple(row * 4, &sizes).map(f64::abs);
        bounds.add(triple(row * 4, &places), reach * js::max(js::max(x, y), z));
    })
}

/// Трава: пучок не выше и не шире reach.
pub fn slice_tufts(places: impl Fn(usize) -> f64, rows: usize, reach: f64, size: usize) -> Option<Chunks> {
    slice(rows, size, |bounds, row| bounds.add(triple(row * 4, &places), reach))
}

const WALL_UNIT: f64 = 0.05;
/// карниз выступает над стеной и вперёд
const WALL_REACH: f64 = 1.2;

/// Стены: aE это концы x, z, x, z, aY низ и верх; единица двадцатая метра.
pub fn slice_walls(ends: impl Fn(usize) -> f64, heights: impl Fn(usize) -> f64, rows: usize, size: usize) -> Option<Chunks> {
    slice(rows, size, |bounds, row| {
        let at = row * 4;
        bounds.add([ends(at), heights(at), ends(at + 1)].map(|value| value * WALL_UNIT), WALL_REACH);
        bounds.add([ends(at + 2), heights(at + 1), ends(at + 3)].map(|value| value * WALL_UNIT), WALL_REACH);
    })
}

/// Плоскость обзора в мерках сетки: сама плоскость, её наклоны без знака и запас.
#[derive(Clone, Copy, Debug, Default)]
struct Side {
    plane: [f64; 4],
    slopes: [f64; 3],
    margin: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sides([Side; 6]);

impl Sides {
    /// to_screen: из мира на экран; place: где стоит сетка; margin: на сколько её вершины может сдвинуть шейдер.
    pub fn new(to_screen: &Mat4, place: &Mat4, margin: f64) -> Self {
        let (s, p) = (&to_screen.elements, &place.elements);
        let product: [f64; 16] = std::array::from_fn(|cell| {
            let (column, row) = (cell / 4, cell % 4);
            (0..4).fold(0., |sum, i| sum + s[i * 4 + row] * p[column * 4 + i])
        });
        Self(std::array::from_fn(|side| {
            let (axis, sign) = (side >> 1, if side & 1 == 1 { -1. } else { 1. });
            let plane: [f64; 4] = std::array::from_fn(|i| js::fround(product[i * 4 + 3] + sign * product[i * 4 + axis]));
            let slopes = [plane[0].abs(), plane[1].abs(), plane[2].abs()];
            Side { plane, slopes, margin: (slopes[0] + slopes[1] + slopes[2]) * margin }
        }))
    }

    fn is_outside(&self, bounds: &[f32; 6]) -> bool {
        let [x, y, z, width, height, depth] = bounds.map(f64::from);
        self.0.iter().any(|Side { plane: [a, b, c, d], slopes, margin }| {
            let middle = a * x + b * y + c * z + d;
            middle + slopes[0] * width + slopes[1] * height + slopes[2] * depth + margin < 0.
        })
    }

    /// Коробка целиком внутри обзора.
    fn is_inside(&self, bounds: &[f32; 6]) -> bool {
        let [x, y, z, width, height, depth] = bounds.map(f64::from);
        !self.0.iter().any(|Side { plane: [a, b, c, d], slopes, margin }| {
            let middle = a * x + b * y + c * z + d;
            middle - slopes[0] * width - slopes[1] * height - slopes[2] * depth - margin < 0.
        })
    }
}

/// Лишний вызов дороже одного невидимого куска, поэтому через такой промежуток куски тоже склеиваются.
const BRIDGE: usize = 1;

/// Видимые участки строк от first до end, парами начало и длина. Соседние видимые куски склеены.
pub fn find_seen(Chunks { size, rows, boxes }: &Chunks, sides: &Sides, first: usize, end: usize) -> Vec<[usize; 2]> {
    let last = end.min(*rows);
    let (whole, parts) = boxes.split_last().expect("общая коробка есть всегда");
    if last <= first || sides.is_outside(whole) {
        return Vec::new();
    }
    if sides.is_inside(whole) {
        return vec![[first, last - first]];
    }
    let mut ranges = Vec::new();
    let mut open: Option<[usize; 2]> = None;
    for (chunk, bounds) in parts.iter().enumerate().skip(first / size).take_while(|(chunk, _)| chunk * size < last) {
        if sides.is_outside(bounds) {
            continue;
        }
        let start = first.max(chunk * size);
        let from = match open {
            Some([from, to]) if start <= to + BRIDGE * size => from,
            Some([from, to]) => {
                ranges.push([from, to - from]);
                start
            }
            None => start,
        };
        open = Some([from, last.min((chunk + 1) * size)]);
    }
    ranges.extend(open.map(|[from, to]| [from, to - from]));
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::View;

    fn sides_for(place: Mat4) -> Sides {
        Sides::new(&View::perspective(60., 1., 0.1, 1000., Mat4::IDENTITY).to_screen(), &place, 0.)
    }

    /// предметы в ряд: минус это перед камерой, плюс за спиной
    fn things(z: &[f64], size: usize) -> Option<Chunks> {
        slice_things(|i| if i % 4 == 2 { z[i / 4] } else { 0. }, |_| 1., z.len(), 0.5, size)
    }

    #[test]
    fn find_seen_things_around_camera_keeps_only_ones_ahead() {
        // Arrange
        let chunks = things(&[-10., -12., 10., 12., 14., 16., -20., -22.], 2).unwrap();

        // Act
        let ranges = find_seen(&chunks, &sides_for(Mat4::IDENTITY), 0, 8);

        // Assert
        assert_eq!(ranges, [[0, 2], [6, 2]]);
    }

    #[test]
    fn find_seen_neighbours_seen_are_glued() {
        // Arrange
        let chunks = things(&[-10., -12., -14., -16., 20., 22.], 2).unwrap();

        // Act
        let ranges = find_seen(&chunks, &sides_for(Mat4::IDENTITY), 1, 6);

        // Assert
        assert_eq!(ranges, [[1, 3]]);
    }

    #[test]
    fn find_seen_small_gap_is_bridged() {
        // Arrange: за спиной всего один кусок из трёх
        let chunks = things(&[-10., -12., 10., 12., -20., -22.], 2).unwrap();

        // Act
        let ranges = find_seen(&chunks, &sides_for(Mat4::IDENTITY), 0, 6);

        // Assert
        assert_eq!(ranges, [[0, 6]]);
    }

    #[test]
    fn find_seen_moved_mesh_uses_its_place() {
        // Arrange: сетка за спиной, но стоит на 40 м впереди
        let places = [0., 0., 10., 1., 0., 10., 0., 1., 10.];
        let chunks = slice_triangles(|i| [0, 1, 2, 0, 1, 2][i], 6, |i| places[i], 3, 3).unwrap();

        // Act
        let still = find_seen(&chunks, &sides_for(Mat4::IDENTITY), 0, 6);
        let moved = find_seen(&chunks, &sides_for(Mat4::translation(0., 0., -40.)), 0, 6);

        // Assert
        assert_eq!((still, moved), (vec![], vec![[0, 6]]));
    }

    #[test]
    fn slice_walls_twentieths_of_meter_box_covers_wall_in_meters() {
        // Arrange: стена от (0, 0) до (10, 0) высотой 20 м, вторая такая же
        let ends = [0., 0., 200., 0., 0., 0., 200., 0.];
        let heights = [0., 400., 0., 0., 0., 400., 0., 0.];

        // Act
        let Chunks { boxes, .. } = slice_walls(|i| ends[i], |i| heights[i], 2, 1).unwrap();

        // Assert
        let [x, y, _, width, height, depth] = boxes[0];
        assert!((x - 5.).abs() < 1e-3 && (y - 10.).abs() < 1e-3);
        assert!(width >= 5. && height >= 10. && depth >= 1.);
    }

    #[test]
    fn slice_things_one_chunk_is_not_sliced() {
        // Arrange: резать такую мелочь незачем
        let z = [-10., -12.];

        // Act
        let chunks = things(&z, 16);

        // Assert
        assert!(chunks.is_none());
    }
}
