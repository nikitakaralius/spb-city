use super::super::kit::{ORNAMENT_WHITE, add_mosaic_icon};
use shared::geometry::{MeshBuilder, Polygon, Rgb, add_flat_polygon};
use shared::js::{self, cos, max, pow, sin};
use shared::math::length2;
use std::f64::consts::PI;

pub const RED_BRICK: Rgb = [142.0, 96.0, 82.0];
pub const DOME_GOLD: Rgb = [255.0, 190.0, 70.0];
pub const MOSAIC_BLUE: Rgb = [64.0, 128.0, 172.0];
pub const ROOF_TEAL: Rgb = [86.0, 142.0, 112.0];
pub const WINDOW_NAVY: Rgb = [40.0, 44.0, 52.0];
/// Ставит сетку в точку собора с поворотом вокруг неё.
pub fn place_at(builder: &mut MeshBuilder, dx: f64, dz: f64, turn: f64) {
    builder.at(728.2, 112.0, -11.8);
    let origin = builder.to_scene(dx, dz);
    builder.at(origin[0], -origin[1], -11.8 + turn);
}

/// Цветной изразец.
#[allow(clippy::too_many_arguments)]
pub fn add_enamel_tile(builder: &mut MeshBuilder, x: f64, y: f64, tile_width: f64, tile_height: f64, z: f64, color: Rgb, seed: u32) {
    add_flat_polygon(
        builder,
        Polygon {
            alpha: 15.0 + (f64::from(seed % 6)) * 30.0,
            ..Polygon::new(
                &[
                    [x - tile_width / 2.0, y],
                    [x + tile_width / 2.0, y],
                    [x + tile_width / 2.0, y + tile_height],
                    [x - tile_width / 2.0, y + tile_height],
                ],
                z,
                color,
            )
            .of(41.0)
            .tiled([1.0, 1.0])
        },
    );
}

/// Контур кокошника: полукруг с острой макушкой.
pub fn kokoshnik_outline(x: f64, y: f64, arch_width: f64, arch_height: f64, segments: u32) -> Vec<[f64; 2]> {
    let mut points = Vec::new();
    for i in 0..=segments {
        let angle = (f64::from(i) / f64::from(segments)) * PI;
        let cos_a = cos(angle);
        points.push([
            x + (cos_a * arch_width) / 2.0,
            y + arch_height * (0.8 * sin(angle) + 0.2 * pow(max(0.0, 1.0 - cos_a.abs() * 2.4), 1.6)),
        ]);
    }
    points
}

/// Вид кокошника.
#[derive(Clone, Copy, Debug)]
pub struct Kokoshnik {
    pub rim: Rgb,
    pub fill: Rgb,
    pub inner: Option<Rgb>,
    pub segments: u32,
    /// Цвет торца.
    pub side: Rgb,
    pub has_mosaic: bool,
    /// Икона вместо внутреннего поля: размер и цвет.
    pub icon: Option<(f64, Rgb)>,
}

impl Default for Kokoshnik {
    fn default() -> Self {
        Self {
            rim: ORNAMENT_WHITE,
            fill: MOSAIC_BLUE,
            inner: Some([214.0, 176.0, 92.0]),
            segments: 12,
            side: ROOF_TEAL,
            has_mosaic: false,
            icon: None,
        }
    }
}

impl Kokoshnik {
    /// Кокошник в кольце: мозаичный и погрубее.
    pub fn in_ring() -> Self {
        Self { has_mosaic: true, segments: 8, ..Self::default() }
    }
}

/// Кокошник с каймой, заполнением и торцом.
#[allow(clippy::too_many_arguments)]
pub fn add_kokoshnik(builder: &mut MeshBuilder, x: f64, y: f64, arch_width: f64, arch_height: f64, z: f64, depth: f64, options: Kokoshnik) {
    let segments = options.segments;
    let outline = kokoshnik_outline(x, y, arch_width, arch_height, segments);
    add_flat_polygon(builder, Polygon::new(&outline, z + depth, options.rim));
    let material = if options.has_mosaic && arch_width > 2.4 { 36.0 } else { 15.0 };
    add_flat_polygon(
        builder,
        Polygon::new(&kokoshnik_outline(x, y + 0.02, arch_width * 0.8, arch_height * 0.78, segments), z + depth + 0.05, options.fill)
            .of(material),
    );
    if let Some((icon_scale, icon_color)) = options.icon {
        add_mosaic_icon(
            builder,
            x,
            y + 0.05,
            arch_height * 0.36 * icon_scale,
            arch_height * 0.72,
            z + depth + 0.1,
            icon_color,
            ORNAMENT_WHITE,
        );
    } else if let Some(inner_color) = options.inner {
        add_flat_polygon(
            builder,
            Polygon::new(&kokoshnik_outline(x, y + 0.03, arch_width * 0.5, arch_height * 0.48, segments), z + depth + 0.1, inner_color)
                .of(material),
        );
    }
    for i in 0..(outline.len() - 1) {
        let [x0, y0] = outline[i];
        let [x1, y1] = outline[i + 1];
        let edge_length = js::or(length2(x1 - x0, y1 - y0), 1.0);
        let normal_x = (y1 - y0) / edge_length;
        let normal_y = -(x1 - x0) / edge_length;
        let vertex = |builder: &mut MeshBuilder, px: f64, py: f64, pz: f64| {
            builder.add_vertex([px, py, pz], [normal_x, normal_y, 0.0], 15.0, options.side, [px, pz])
        };
        let corners = [
            vertex(builder, x0, y0, z + depth),
            vertex(builder, x0, y0, z - 0.1),
            vertex(builder, x1, y1, z - 0.1),
            vertex(builder, x1, y1, z + depth),
        ];
        builder.add_quad(corners);
    }
}

/// Кольцо кокошников вокруг барабана или башни.
#[allow(clippy::too_many_arguments)]
pub fn add_kokoshnik_ring(
    builder: &mut MeshBuilder,
    x: f64,
    z: f64,
    back_z: f64,
    y: f64,
    arch_width: f64,
    arch_height: f64,
    count: u32,
    options: Kokoshnik,
    phase: f64,
) {
    for i in 0..count {
        place_at(builder, x, z, ((f64::from(i) + phase) * 360.0) / f64::from(count));
        add_kokoshnik(builder, 0.0, y, arch_width, arch_height, back_z, 0.25, options);
    }
    place_at(builder, 0.0, 0.0, 0.0);
}
