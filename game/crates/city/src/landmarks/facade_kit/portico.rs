use shared::geometry::{Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::js;

use super::parts::{Capital, ColumnStyle, STATUE_PATINA, TRIM_WHITE, add_column, add_pediment};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PorticoStyle {
    /// Глубина стены.
    pub wall: f64,
    /// Вынос колонн от стены.
    pub projection: f64,
    pub trim: Rgb,
    /// Поле фронтона, без него в цвет камня.
    pub tympanum: Option<Rgb>,
    pub entablature_height: f64,
    /// Подъём фронтона, без него 0,13 ширины. Ноль: фронтона нет.
    pub pediment_rise: Option<f64>,
    pub has_relief: bool,
    pub relief: Rgb,
    pub has_plinth: bool,
    pub capital: Capital,
    /// Насколько крыша фронтона уходит за стену.
    pub roof_depth: f64,
}

impl Default for PorticoStyle {
    fn default() -> Self {
        Self {
            wall: 0.0,
            projection: 1.6,
            trim: TRIM_WHITE,
            tympanum: None,
            entablature_height: 2.2,
            pediment_rise: None,
            has_relief: true,
            relief: STATUE_PATINA,
            has_plinth: true,
            capital: Capital::Plain,
            roof_depth: 0.0,
        }
    }
}

/// Портик: колонны, антаблемент и фронтон с рельефом.
#[allow(clippy::too_many_arguments)]
pub fn add_portico(
    builder: &mut MeshBuilder,
    x: f64,
    width: f64,
    columns: u32,
    y: f64,
    column_height: f64,
    radius: f64,
    style: PorticoStyle,
) {
    let PorticoStyle { wall, projection, trim, entablature_height, .. } = style;
    let front = wall + projection;
    let rise = style.pediment_rise.unwrap_or(width * 0.13);
    if style.has_plinth {
        builder.block(x, 0.0, wall + projection / 2.0 + 0.4, width + 2.0, y, projection + 1.8, 2.0, [158.0, 150.0, 142.0]);
    }
    for i in 0..columns {
        let column_x = x - width / 2.0 + radius + (width - 2.0 * radius) * f64::from(i) / f64::from(columns - 1);
        add_column(builder, column_x, y, front, radius, column_height, ColumnStyle { color: trim, capital: style.capital, sides: 8 });
    }
    let front = front + radius * 1.1;
    let beam = WallSlab::new(x, y + column_height, width + 0.6, entablature_height * 0.62, wall, front, trim);
    add_wall_slab(builder, beam.showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
    let cornice_y = y + column_height + entablature_height * 0.62;
    add_wall_slab(builder, WallSlab::new(x, cornice_y, width + 1.5, entablature_height * 0.38, wall, front + 0.55, trim));
    if rise == 0.0 {
        return;
    }
    let top = y + column_height + entablature_height;
    add_pediment(builder, x, top, width + 1.6, rise + 0.35, wall - style.roof_depth, front + 0.6, trim, false);
    let inner = width - 1.6;
    let tympanum = [[x - inner / 2.0, top + 0.35], [x + inner / 2.0, top + 0.35], [x, top + rise - 0.25]];
    add_flat_polygon(builder, Polygon::new(&tympanum, front + 0.63, style.tympanum.unwrap_or(trim)));
    if !style.has_relief {
        return;
    }
    for k in -3..=3 {
        let k = f64::from(k);
        let height = rise * (0.5 - k.abs() * 0.11);
        if height > 0.35 {
            let center = [x + k * width * 0.085, top + 0.35 + height * 0.72, front + 0.62];
            let radii = [js::min(width * 0.035, height * 0.6), height * 0.7];
            add_medallion(builder, center, radii, Medallion::Oval(style.relief), 0.3, 7);
        }
    }
}
