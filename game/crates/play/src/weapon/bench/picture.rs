use std::cmp::Ordering;

use canvas::Canvas;
use shared::js;

use crate::weapon::projection::Size;

/// Деталь для значка. `tip`: взять только то, что впереди этой точки, `above`: что выше.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub mesh: &'a [[f64; 9]],
    pub tip: Option<f64>,
    pub above: Option<f64>,
    /// Вид сзади.
    pub is_behind: bool,
}

/// Грань значка: углы в точках холста и оттенок серого.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub corners: [[f64; 2]; 3],
    pub tone: f64,
}

/// Значок детали: грани от дальних к ближним.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: f64,
    pub height: f64,
    pub faces: Vec<Face>,
}

struct Triangle {
    points: [[f64; 2]; 3],
    depth: f64,
    light: f64,
}

struct Bounds {
    middle: [f64; 2],
    size: [f64; 2],
}

pub const ICON: Size = Size { width: 116.0, height: 46.0 };
const SCALE: f64 = 2.0;
const FILL: f64 = 0.88;
const SMALLER: f64 = 0.75;
const DARKEST: f64 = 120.0;
const LIGHTEST: f64 = 255.0;

/// Треугольники детали: точки, глубина и насколько грань повёрнута к зрителю. Сбоку ствол смотрит влево.
fn see(Shown { mesh, tip, above, is_behind }: &Shown) -> Vec<Triangle> {
    let (across, near, sign) = if *is_behind { (0, 2, 1.0) } else { (2, 0, -1.0) };
    let (tip, above) = (tip.unwrap_or(f64::INFINITY), above.unwrap_or(f64::NEG_INFINITY));
    let triangle = |corners: &[[f64; 9]; 3]| {
        if corners.iter().all(|corner| corner[2] >= tip) || corners.iter().any(|corner| corner[1] < above) {
            return None;
        }
        let points = corners.map(|corner| [if *is_behind { corner[across] } else { js::min(corner[across], tip) }, -corner[1]]);
        let (facing, up) = (corners[0][3 + near] * sign, corners[0][4]);
        let depth = corners.iter().map(|corner| -sign * corner[near]).fold(f64::NEG_INFINITY, js::max);
        Some(Triangle { points, depth, light: js::min(1.0, js::max(0.0, facing) * 0.75 + js::max(0.0, up) * 0.6) })
    };
    let mut seen: Vec<Triangle> = mesh.as_chunks::<3>().0.iter().filter_map(triangle).collect();
    seen.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(Ordering::Equal));
    seen
}

fn bounds_of(triangles: &[Triangle]) -> Option<Bounds> {
    if triangles.is_empty() {
        return None;
    }
    let points = || triangles.iter().flat_map(|triangle| triangle.points);
    let low: [f64; 2] = std::array::from_fn(|axis| points().map(|point| point[axis]).fold(f64::INFINITY, js::min));
    let high: [f64; 2] = std::array::from_fn(|axis| points().map(|point| point[axis]).fold(f64::NEG_INFINITY, js::max));
    Some(Bounds { middle: std::array::from_fn(|i| (low[i] + high[i]) / 2.0), size: std::array::from_fn(|i| high[i] - low[i]) })
}

fn paint(triangles: &[Triangle], middle: [f64; 2], zoom: f64, screen: Size) -> Picture {
    let canvas = [screen.width * SCALE, screen.height * SCALE];
    let place = |point: [f64; 2]| std::array::from_fn(|axis| canvas[axis] / 2.0 + (point[axis] - middle[axis]) * zoom);
    let faces = triangles
        .iter()
        .map(|triangle| Face { corners: triangle.points.map(place), tone: js::round(DARKEST + (LIGHTEST - DARKEST) * triangle.light) })
        .collect();
    Picture { width: canvas[0], height: canvas[1], faces }
}

/// Детали одного ряда в одном масштабе: видно, какая длиннее. Вид сзади крупнее, он мелкий.
pub fn draw_parts(parts: &[Shown], size: Size) -> Vec<Option<Picture>> {
    let seen: Vec<Vec<Triangle>> = parts.iter().map(see).collect();
    let bounds: Vec<Option<Bounds>> = seen.iter().map(|triangles| bounds_of(triangles)).collect();
    let room = [size.width * SCALE * FILL, size.height * SCALE * FILL];
    let zoom_of = |bound: &Bounds| js::min(room[0] / bound.size[0], room[1] / bound.size[1]);
    let sides = bounds.iter().zip(parts).filter(|(_, part)| !part.is_behind).filter_map(|(bound, _)| bound.as_ref());
    let zoom = sides.map(zoom_of).fold(f64::INFINITY, js::min);
    let picture = |((triangles, bound), part): ((&Vec<Triangle>, &Option<Bounds>), &Shown)| {
        let bound = bound.as_ref()?;
        Some(paint(triangles, bound.middle, if part.is_behind { zoom_of(bound) * SMALLER } else { zoom }, size))
    };
    seen.iter().zip(&bounds).zip(parts).map(picture).collect()
}

impl Picture {
    /// Рисует значок на холсте размером `width` на `height`.
    pub fn paint(&self, canvas: &mut Canvas) {
        for Face { corners, tone } in &self.faces {
            let color = format!("rgb({tone},{tone},{tone})");
            canvas.set_fill_style(color.as_str());
            canvas.set_stroke_style(color.as_str());
            canvas.begin_path();
            canvas.move_to(corners[0][0], corners[0][1]);
            canvas.line_to(corners[1][0], corners[1][1]);
            canvas.line_to(corners[2][0], corners[2][1]);
            canvas.close_path();
            canvas.fill();
            canvas.stroke();
        }
    }
}
