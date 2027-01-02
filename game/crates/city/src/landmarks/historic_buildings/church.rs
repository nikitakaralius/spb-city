use std::f64::consts::PI;

use shared::geometry::{LatheOptions, MeshBuilder, OnionOptions, Rgb};
use shared::js;

use super::kit::{CHURCH_GOLD, GREEN_ROOF, PLINTH_GRANITE, WHITE_STONE, add_church_window, add_windowed_drum};

/// Какие у храма купола.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DomeStyle {
    #[default]
    Classical,
    Byzantine,
    Onion,
}

/// Чем кончается колокольня.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TowerTop {
    /// Тем же куполом, что и храм.
    #[default]
    Dome,
    Spire,
    Tent,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChurchTower {
    pub height: f64,
    pub size: f64,
    pub top: TowerTop,
}

/// Параметры храма.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChurchSpec {
    pub style: DomeStyle,
    pub wall_color: Rgb,
    pub roof_color: Rgb,
    /// Цвет полос кладки.
    pub band: Option<Rgb>,
    pub wall_height: f64,
    /// Материал и цвет купола.
    pub dome: (f64, Rgb),
    pub drum_radius: f64,
    pub drum_height: f64,
    pub nave_width_ratio: f64,
    /// По каким сторонам стоят портики.
    pub portico_sides: &'static [f64],
    pub has_five_domes: bool,
    /// Насколько малые купола отстоят от большого, без числа по ширине храма.
    pub dome_spread: Option<f64>,
    pub small_dome_ratio: f64,
    pub bell_tower: Option<ChurchTower>,
    /// Цвет шатра колокольни.
    pub tent: Rgb,
}

impl ChurchSpec {
    /// Что не задано у храма отдельно.
    pub const PLAIN: Self = {
        Self {
            style: DomeStyle::Classical,
            wall_color: WHITE_STONE,
            roof_color: GREEN_ROOF,
            band: None,
            wall_height: 0.0,
            dome: (3.0, GREEN_ROOF),
            drum_radius: 0.0,
            drum_height: 0.0,
            nave_width_ratio: 0.62,
            portico_sides: &[],
            has_five_domes: false,
            dome_spread: None,
            small_dome_ratio: 0.5,
            bell_tower: None,
            tent: GREEN_ROOF,
        }
    };
}

/// Место храма, поворот, размеры и вид.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChurchPlace {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub body_length: f64,
    pub width: f64,
    pub church: ChurchSpec,
}

/// Купол по стилю: классический, византийский или луковичный
fn add_church_dome(mesh: &mut MeshBuilder, [x, y, z]: [f64; 3], radius: f64, church: &ChurchSpec) {
    let (dome_material, dome_color) = church.dome;
    if church.style == DomeStyle::Classical {
        mesh.dome(x, y, z, radius * 1.08, radius * 1.02, dome_material, dome_color, LatheOptions::segments(28))
            .lathe(
                x,
                y + radius * 0.98,
                z,
                &[[radius * 0.24, 0.0], [radius * 0.24, radius * 0.42], [radius * 0.3, radius * 0.46]],
                15.0,
                church.wall_color,
                LatheOptions::segments(10),
            )
            .onion(x, y + radius * 1.42, z, radius * 0.24, radius * 0.62, 11.0, CHURCH_GOLD, OnionOptions::default())
            .cross(x, y + radius * 2.0, z, radius * 0.32);
    } else if church.style == DomeStyle::Byzantine {
        mesh.dome(x, y, z, radius * 1.1, radius * 0.95, dome_material, dome_color, LatheOptions::segments(30))
            .lathe(x, y + radius * 0.93, z, &[[0.35, 0.0], [0.25, 0.8]], 11.0, CHURCH_GOLD, LatheOptions::segments(8))
            .cross(x, y + radius * 0.93 + 0.9, z, radius * 0.34);
    } else {
        mesh.onion(x, y, z, radius * 1.12, radius * 2.5, dome_material, dome_color, OnionOptions::default()).cross(
            x,
            y + radius * 2.45,
            z,
            radius * 0.26,
        );
    }
}

/// Типовой православный храм по параметрам: купола, колокольня
pub fn add_church(mesh: &mut MeshBuilder, place: &ChurchPlace) {
    let &ChurchPlace { x, y, heading, body_length, width, ref church } = place;
    mesh.at(x, y, heading);
    let wall_color = church.wall_color;
    let wall_height = church.wall_height;
    let nave_width = width * church.nave_width_ratio;
    let center_x = body_length * 0.1;
    let transept_width = js::min(body_length * 0.42, width * 0.8);
    mesh.block(0.0, 0.0, 0.0, body_length * 0.94, wall_height, nave_width, 15.0, wall_color)
        .block(0.0, 0.0, 0.0, body_length * 0.95, 1.2, nave_width + 0.5, 2.0, PLINTH_GRANITE)
        .block(0.0, wall_height, 0.0, body_length * 0.96, 0.8, nave_width + 1.0, 15.0, WHITE_STONE)
        .block(0.0, wall_height + 0.8, 0.0, body_length * 0.93, 0.5, nave_width, 3.0, church.roof_color);
    if width - nave_width > 3.0 {
        mesh.block(center_x, 0.0, 0.0, transept_width, wall_height + 0.6, width, 15.0, wall_color)
            .block(center_x, 0.0, 0.0, transept_width + 0.5, 1.2, width + 0.5, 2.0, PLINTH_GRANITE)
            .block(center_x, wall_height + 0.6, 0.0, transept_width + 1.0, 0.8, width + 1.0, 15.0, WHITE_STONE)
            .block(center_x, wall_height + 1.4, 0.0, transept_width - 1.0, 0.6, width - 1.0, 3.0, church.roof_color);
    }
    mesh.lathe(
        body_length * 0.46,
        0.0,
        0.0,
        &[
            [nave_width * 0.3, 0.0],
            [nave_width * 0.3, wall_height * 0.8],
            [nave_width * 0.33, wall_height * 0.84],
            [nave_width * 0.3, wall_height * 0.86],
            [0.1, wall_height * 1.02],
        ],
        15.0,
        wall_color,
        LatheOptions { start_angle: -PI / 2.0, arc: Some(PI), ..LatheOptions::segments(14) },
    );
    let window_rows: &[[f64; 2]] = if wall_height > 12.0 {
        &[[wall_height * 0.14, wall_height * 0.3], [wall_height * 0.56, wall_height * 0.26]]
    } else {
        &[[wall_height * 0.24, wall_height * 0.44]]
    };
    let bay_count = js::max(3.0, js::round(body_length / 5.4));
    for &[row_y, row_height] in window_rows {
        for i in 0..bay_count as usize {
            let x = -body_length * 0.44 + (i as f64 + 0.5) * body_length * 0.88 / bay_count;
            if width - nave_width <= 3.0 || (x - center_x).abs() >= transept_width / 2.0 + 0.8 {
                for side in [1.0, -1.0] {
                    add_church_window(mesh, [x, row_y, side * (nave_width / 2.0 + 0.02)], 1.5, row_height, false, WHITE_STONE, true);
                }
            }
        }
        if width - nave_width > 3.0 {
            for side in [1.0, -1.0] {
                for &fraction in if !church.portico_sides.is_empty() { &[-0.38, 0.38][..] } else { &[-0.3, 0.0, 0.3][..] } {
                    add_church_window(
                        mesh,
                        [center_x + fraction * transept_width, row_y, side * (width / 2.0 + 0.02)],
                        1.6,
                        row_height,
                        false,
                        WHITE_STONE,
                        true,
                    );
                }
            }
        }
    }
    if let Some(band) = church.band {
        let mut y = wall_height * 0.1;
        while y < wall_height {
            for side in [1.0, -1.0] {
                mesh.block(0.0, y, side * nave_width / 2.0, body_length * 0.945, 0.45, 0.16, 15.0, band);
                if width - nave_width > 3.0 {
                    mesh.block(center_x, y, side * width / 2.0, transept_width + 0.1, 0.45, 0.16, 15.0, band);
                }
            }
            y += wall_height * 0.16;
        }
    }
    {
        for &side in church.portico_sides {
            let portico_width = transept_width * 0.6;
            mesh.columns(
                [center_x - portico_width / 2.0 + 0.6, side * (width / 2.0 + 2.2)],
                [center_x + portico_width / 2.0 - 0.6, side * (width / 2.0 + 2.2)],
                4,
                0.4,
                0.5,
                wall_height - 2.4,
                15.0,
                WHITE_STONE,
            );
            mesh.block(center_x, 0.0, side * (width / 2.0 + 1.3), portico_width + 1.0, 0.4, 3.4, 2.0, PLINTH_GRANITE)
                .block(center_x, wall_height - 2.0, side * (width / 2.0 + 1.2), portico_width, 1.6, 2.8, 15.0, WHITE_STONE)
                .pediment(center_x, wall_height - 0.4, side * (width / 2.0 + 1.2), portico_width + 1.0, 2.8, 3.0, 15.0, WHITE_STONE, 0.0);
        }
    }
    let drum_base = wall_height + 1.6;
    let dome_radius = church.drum_radius;
    mesh.block(center_x, wall_height, 0.0, dome_radius * 2.5, 2.4, dome_radius * 2.5, 15.0, wall_color).block(
        center_x,
        wall_height + 2.4,
        0.0,
        dome_radius * 2.6,
        0.4,
        dome_radius * 2.6,
        15.0,
        WHITE_STONE,
    );
    add_windowed_drum(
        mesh,
        [center_x, drum_base + 1.0, 0.0],
        dome_radius,
        church.drum_height,
        wall_color,
        if church.style == DomeStyle::Onion { 8.0 } else { 12.0 },
    );
    add_church_dome(mesh, [center_x, drum_base + 1.0 + church.drum_height, 0.0], dome_radius, church);
    if church.has_five_domes {
        let spread = church.dome_spread.unwrap_or(width * 0.27);
        let small_radius = dome_radius * church.small_dome_ratio;
        let small_height = church.drum_height * 0.72;
        for side_x in [1.0, -1.0] {
            for side_z in [1.0, -1.0] {
                let x = center_x + side_x * js::min(spread, js::or(transept_width * 0.42, spread));
                let z = side_z * spread;
                mesh.block(x, wall_height, z, small_radius * 2.3, 1.4, small_radius * 2.3, 15.0, wall_color);
                add_windowed_drum(mesh, [x, wall_height + 1.2, z], small_radius, small_height, wall_color, 8.0);
                add_church_dome(mesh, [x, wall_height + 1.2 + small_height, z], small_radius, church);
            }
        }
    }
    if let Some(ChurchTower { height: tower_height, size: tower_width, top }) = church.bell_tower {
        let tower_x = -body_length * 0.47 + tower_width / 2.0;
        let mut y = 0.0;
        let mut size = tower_width;
        let tier_count = 3.0;
        for tier in 0..tier_count as usize {
            let tier_height = tower_height / tier_count
                * (if tier != 0 { 1.0 } else { 1.15 })
                * (if (tier as f64) == tier_count - 1.0 { 0.85 } else { 1.0 });
            let has_cornice = y + tier_height > wall_height + 2.0;
            mesh.block(tower_x, y, 0.0, size, tier_height, size, 15.0, wall_color);
            if has_cornice {
                mesh.block(tower_x, y + tier_height - 0.7, 0.0, size + 1.0, 0.7, size + 1.0, 15.0, WHITE_STONE);
            }
            for side in [1.0, -1.0] {
                add_church_window(
                    mesh,
                    [tower_x, y + tier_height * 0.24, side * (size / 2.0 + 0.03)],
                    size * 0.24,
                    tier_height * 0.46,
                    false,
                    WHITE_STONE,
                    true,
                );
                add_church_window(
                    mesh,
                    [tower_x + side * (size / 2.0 + 0.03), y + tier_height * 0.24, 0.0],
                    size * 0.24,
                    tier_height * 0.46,
                    true,
                    WHITE_STONE,
                    true,
                );
                if has_cornice {
                    for side2 in [1.0, -1.0] {
                        mesh.block(
                            tower_x + side2 * (size / 2.0 - 0.35),
                            y,
                            side * (size / 2.0),
                            0.7,
                            tier_height - 0.7,
                            0.3,
                            15.0,
                            WHITE_STONE,
                        );
                    }
                }
            }
            y += tier_height;
            size *= 0.8;
        }
        if top == TowerTop::Spire {
            mesh.lathe(
                tower_x,
                y,
                0.0,
                &[[size * 0.52, 0.0], [size * 0.36, size * 0.4], [size * 0.2, size * 0.6], [0.06, size * 3.4]],
                church.dome.0,
                church.dome.1,
                LatheOptions { flat: true, ..LatheOptions::segments(8) },
            )
            .cross(tower_x, y + size * 3.4, 0.0, 1.3);
        } else if top == TowerTop::Tent {
            mesh.lathe(
                tower_x,
                y,
                0.0,
                &[[size * 0.55, 0.0], [size * 0.12, size * 2.0]],
                if church.dome.0 == 11.0 { 3.0 } else { church.dome.0 },
                church.tent,
                LatheOptions { flat: true, ..LatheOptions::segments(8) },
            )
            .onion(tower_x, y + size * 1.95, 0.0, size * 0.16, size * 0.5, 11.0, CHURCH_GOLD, OnionOptions::default())
            .cross(tower_x, y + size * 2.4, 0.0, 1.2);
        } else if church.style == DomeStyle::Classical {
            mesh.dome(tower_x, y, 0.0, size * 0.5, size * 0.42, church.dome.0, church.dome.1, LatheOptions::segments(16))
                .lathe(tower_x, y + size * 0.4, 0.0, &[[0.5, 0.0], [0.4, 1.4], [0.06, 4.6]], 11.0, CHURCH_GOLD, LatheOptions::segments(8))
                .cross(tower_x, y + size * 0.4 + 4.4, 0.0, 1.1);
        } else {
            add_church_dome(mesh, [tower_x, y, 0.0], size * 0.42, church);
        }
    }
    mesh.solid(0.0, 0.0, body_length * 0.94, nave_width).solid(center_x, 0.0, transept_width, width);
}
