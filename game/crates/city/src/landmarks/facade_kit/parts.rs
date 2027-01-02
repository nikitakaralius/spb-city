use std::f64::consts::PI;

use shared::geometry::{GILT_COLOR, LatheOptions, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js::{self, cos, round, sin};
use shared::landmarks::statues::add_capital;

pub const TRIM_WHITE: Rgb = [216.0, 213.0, 202.0];
pub const STATUE_PATINA: Rgb = [158.0, 156.0, 142.0];
const WINDOW_DARK: Rgb = [40.0, 46.0, 54.0];
const GLASS_MATERIAL: f64 = 18.0;

/// Контур проёма. `rise` это высота арки сверху, без неё прямоугольник. Обычно шесть отрезков.
pub fn arch_outline(x: f64, bottom: f64, width: f64, height: f64, rise: f64, segments: u32) -> Vec<[f64; 2]> {
    let (left, right) = (x - width / 2.0, x + width / 2.0);
    let mut points = vec![[left, bottom], [right, bottom]];
    if rise == 0.0 {
        points.extend([[right, bottom + height], [left, bottom + height]]);
        return points;
    }
    points.extend((0..=segments).map(|i| {
        let angle = f64::from(i) / f64::from(segments) * PI;
        [x + cos(angle) * width / 2.0, bottom + height - rise + sin(angle) * rise]
    }));
    points
}

/// Треугольный или лучковый фронтон.
#[allow(clippy::too_many_arguments)]
pub fn add_pediment(builder: &mut MeshBuilder, x: f64, y: f64, width: f64, rise: f64, back: f64, front: f64, color: Rgb, is_rounded: bool) {
    if builder.draws_far() && !builder.is_out_of_range && width < 4.0 {
        builder.mute(|builder| add_pediment(builder, x, y, width, rise, back, front, color, is_rounded));
        return;
    }
    let outline: Vec<[f64; 2]> = if is_rounded {
        let point = |i| {
            let s = 1.0 - f64::from(i) / 3.0;
            [x + s * width / 2.0, y + (1.0 - s * s) * rise]
        };
        (0..=6).map(point).collect()
    } else {
        vec![[x + width / 2.0, y], [x, y + rise], [x - width / 2.0, y]]
    };
    add_flat_polygon(builder, Polygon::new(&outline, front, color));
    for pair in outline.windows(2) {
        let ([x0, y0], [x1, y1]) = (pair[0], pair[1]);
        let normal = [js::or(y1 - y0, 0.0), x0 - x1, 0.0];
        let quad = [(x0, y0, front), (x0, y0, back), (x1, y1, back), (x1, y1, front)]
            .map(|(x, y, z)| builder.add_vertex([x, y, z], normal, 15.0, color, [x, z]));
        builder.add_quad(quad);
    }
    let (left, right) = (x - width / 2.0, x + width / 2.0);
    let soffit = [(left, back), (right, back), (right, front), (left, front)]
        .map(|(x, z)| builder.add_vertex([x, y, z], [0.0, -1.0, 0.0], 15.0, color, [x, z]));
    builder.add_quad(soffit);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowStyle {
    /// Высота арки, 0 у прямого окна.
    pub arch_rise: f64,
    /// Клетки переплёта по ширине и высоте.
    pub panes: [f64; 2],
    pub frame_width: f64,
    pub frame_color: Rgb,
    pub depth: f64,
    pub segments: u32,
    pub has_sill: bool,
}

impl Default for WindowStyle {
    fn default() -> Self {
        Self { arch_rise: 0.0, panes: [2.0, 4.0], frame_width: 0.3, frame_color: TRIM_WHITE, depth: 0.14, segments: 4, has_sill: false }
    }
}

/// Окно с наличником, стеклом и подоконником. `wall` это глубина стены.
pub fn add_window(builder: &mut MeshBuilder, x: f64, bottom: f64, width: f64, height: f64, wall: f64, style: WindowStyle) {
    let WindowStyle { arch_rise, panes, frame_width, frame_color, depth, segments, has_sill } = style;
    let outer = [bottom - frame_width * 0.6, width + frame_width * 2.0, height + frame_width * 1.6];
    if arch_rise != 0.0 {
        let outline = arch_outline(x, outer[0], outer[1], outer[2], arch_rise + frame_width, segments);
        add_flat_polygon(builder, Polygon::new(&outline, wall + depth, frame_color));
    } else {
        let frame = WallSlab::new(x, outer[0], outer[1], outer[2], wall, wall + depth, frame_color);
        add_wall_slab(builder, frame.showing(SlabFaces::SIDES));
    }
    let glass = arch_outline(x, bottom, width, height, arch_rise, segments);
    add_flat_polygon(builder, Polygon::new(&glass, wall + depth + 0.03, WINDOW_DARK).of(GLASS_MATERIAL).tiled(panes));
    if has_sill {
        let (y, width) = (bottom - frame_width - 0.12, width + frame_width * 2.0 + 0.3);
        add_wall_slab(builder, WallSlab::new(x, y, width, 0.24, wall, wall + depth + 0.22, frame_color));
    }
}

/// Чем покрыта капитель.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Capital {
    /// Золотом, у неё и блеск золота.
    Gilt,
    /// Как ствол.
    Plain,
    Painted(Rgb),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnStyle {
    pub color: Rgb,
    pub capital: Capital,
    pub sides: u32,
}

impl Default for ColumnStyle {
    fn default() -> Self {
        Self { color: TRIM_WHITE, capital: Capital::Gilt, sides: 6 }
    }
}

impl ColumnStyle {
    /// Вся одного цвета.
    pub const fn plain(color: Rgb, sides: u32) -> Self {
        Self { color, capital: Capital::Plain, sides }
    }
}

/// Колонна у стены с базой и капителью, сзади её нет. `height` вместе с ними.
pub fn add_column(builder: &mut MeshBuilder, x: f64, y: f64, z: f64, radius: f64, height: f64, style: ColumnStyle) {
    let ColumnStyle { color, capital, sides } = style;
    let options = LatheOptions { start_angle: -0.35, arc: Some(PI + 0.7), ..LatheOptions::segments(sides) };
    let base = WallSlab::new(x, y, radius * 2.7, radius * 0.55, z - radius, z + radius * 1.35, color);
    add_wall_slab(builder, base.showing(SlabFaces::SIDES | SlabFaces::TOP));
    let shaft = [[radius * 1.18, 0.0], [radius, radius * 0.35], [radius * 0.86, height - radius * 2.9]];
    builder.lathe(x, y + radius * 0.55, z, &shaft, 15.0, color, options);
    let (material, capital_color) = match capital {
        Capital::Gilt => (11.0, GILT_COLOR),
        Capital::Plain => (15.0, color),
        Capital::Painted(color) => (15.0, color),
    };
    if capital != Capital::Plain {
        let ring = [[radius * 1.06, 0.0], [radius * 1.06, radius * 0.42]];
        builder.lathe(x, y + radius * 0.9, z, &ring, 15.0, capital_color, options);
    }
    add_capital(builder, [x, y + height - radius * 2.5, z], radius * 0.88, radius * 2.5, material, capital_color, true);
}

/// Балюстрада с балясинами и перилами. В игре обычно высота 1,1 и шаг 0,55.
#[allow(clippy::too_many_arguments)]
pub fn add_balustrade(builder: &mut MeshBuilder, from_x: f64, to_x: f64, y: f64, z: f64, color: Rgb, rail_height: f64, spacing: f64) {
    let span = to_x - from_x;
    if span < 0.6 {
        return;
    }
    let middle = (from_x + to_x) / 2.0;
    builder.block(middle, y + rail_height - 0.2, z, span, 0.2, 0.42, 15.0, color);
    add_wall_slab(builder, WallSlab::new(middle, y, span, 0.2, z - 0.2, z + 0.2, color).showing(SlabFaces::TOP));
    let count = js::max(1.0, round(span / spacing));
    for i in 0..count as u32 {
        let x = from_x + (f64::from(i) + 0.5) * span / count;
        for face in [1.0, -1.0] {
            let (left, right) = if face > 0.0 { (x - 0.13, x + 0.13) } else { (x + 0.13, x - 0.13) };
            let (bottom, top) = (y + 0.2, y + rail_height - 0.2);
            let quad = [[left, bottom], [right, bottom], [right, top], [left, top]]
                .map(|[x, y]| builder.add_vertex([x, y, z + face * 0.09], [0.0, 0.0, face], 15.0, color, [x, y]));
            builder.add_quad(quad);
        }
    }
}
