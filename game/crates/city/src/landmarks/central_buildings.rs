//! Дома и дворцы центра.

mod alexander_column;
mod arcaded_corner_house;
mod circus;
mod colonnaded_building;
mod corner_tower_building;
mod dlt_store;
mod kit;
mod kunstkamera;
mod lion_portico_palace;
mod mariinsky_palace;
mod mikhailovsky_palace;
mod national_library;
mod peter_paul_fortress;
mod senate_and_synod;
mod stroganov_palace;
mod trinity_bridge;
mod vladimir_cathedral;

use self::arcaded_corner_house::add_arcaded_corner_house;
use self::colonnaded_building::add_colonnaded_building;
use self::corner_tower_building::add_corner_tower_building;
use self::dlt_store::add_dlt_store;
use self::kit::{DARK_GLASS_COLOR, GRANITE_RED, STUCCO_WHITE, WROUGHT_IRON_COLOR, add_lamp_candelabrum, add_pilasters, add_railing_panel};
use self::lion_portico_palace::add_lion_portico_palace;
use self::national_library::add_national_library;
use self::senate_and_synod::add_senate_and_synod;
use self::stroganov_palace::add_stroganov_palace;
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    FacadeBelt, FacadeSpec, FloorRow, PorticoStyle, WindowOrnament, WindowStyle, add_balustrade, add_pediment, add_portico, add_window,
    arch_outline, build_facade,
};
pub use alexander_column::add_alexander_column;
pub use circus::add_circus;
pub use kunstkamera::add_kunstkamera;
pub use mariinsky_palace::add_mariinsky_palace;
pub use mikhailovsky_palace::add_mikhailovsky_palace;
pub use peter_paul_fortress::add_peter_paul_fortress;
pub use trinity_bridge::add_trinity_bridge;
pub use vladimir_cathedral::add_vladimir_cathedral;

use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{cos, max, round, sin};
use shared::landmarks::statues::{FigureOptions, HorseOptions, RoofFigure, add_horse, add_roof_figure, add_statue};
use shared::math::length2;
use std::f64::consts::PI;

/// Большой серый ребристый купол с фонарём, здание не ясно.
fn add_grey_dome(mesh: &mut MeshBuilder) {
    const DOME_GREY: Rgb = [104.0, 116.0, 126.0];
    const RIB_DARK: Rgb = [70.0, 78.0, 84.0];
    mesh.at(18.4, -148.4, 0.0).lathe(
        0.0,
        16.6,
        0.0,
        &[[14.1, 0.0], [14.1, 5.6], [14.7, 5.9], [14.7, 6.5], [13.2, 6.7], [12.9, 7.3], [12.6, 7.3]],
        15.0,
        STUCCO_WHITE,
        LatheOptions::segments(32),
    );
    let mut dome_profile = Vec::new();
    for i in 0..=8 {
        let angle = (f64::from(i) / 8.0) * 1.32;
        dome_profile.push([cos(angle) * 12.6, sin(angle) * 9.2]);
    }
    mesh.lathe(0.0, 23.9, 0.0, &dome_profile, 17.0, DOME_GREY, LatheOptions::segments(32));
    for i in 0..16 {
        let angle = (f64::from(i) * PI) / 8.0;
        for j in 0..8 {
            mesh.bar(
                [cos(angle) * (dome_profile[j][0] + 0.05), 23.9 + dome_profile[j][1], sin(angle) * (dome_profile[j][0] + 0.05)],
                [cos(angle) * (dome_profile[j + 1][0] + 0.05), 23.9 + dome_profile[j + 1][1], sin(angle) * (dome_profile[j + 1][0] + 0.05)],
                if i & 1 == 1 { 0.09 } else { 0.2 },
                17.0,
                RIB_DARK,
            );
        }
    }
    mesh.lathe(
        0.0,
        32.8,
        0.0,
        &[[3.3, 0.0], [3.6, 0.2], [3.6, 0.45], [1.1, 0.6], [0.8, 1.6], [0.3, 2.2], [0.1, 2.4], [0.05, 5.2]],
        17.0,
        RIB_DARK,
        LatheOptions::segments(12),
    )
    .lathe(0.0, 34.1, 0.0, &[[3.5, 0.0], [3.5, 0.07]], 23.0, RIB_DARK, LatheOptions { hard: true, ..LatheOptions::segments(16) });
    for i in 0..12 {
        let angle = (f64::from(i) * PI) / 6.0;
        mesh.bar([cos(angle) * 3.5, 33.2, sin(angle) * 3.5], [cos(angle) * 3.5, 34.2, sin(angle) * 3.5], 0.04, 23.0, RIB_DARK);
    }
}

/// Памятник Николаю первому с фонарями и оградой.
fn add_nicholas_monument(mesh: &mut MeshBuilder) {
    const BRONZE: Rgb = [78.0, 82.0, 72.0];
    const PORPHYRY: Rgb = [104.0, 42.0, 34.0];
    mesh.at(-410.5, -774.0, 120.0)
        .lathe(
            0.0,
            0.0,
            0.0,
            &[[5.6, 0.0], [5.6, 0.4], [5.0, 0.4], [5.0, 0.8], [4.5, 0.9]],
            2.0,
            [126.0, 110.0, 104.0],
            LatheOptions::segments(20),
        )
        .lathe(
            0.0,
            0.9,
            0.0,
            &[[4.3, 0.0], [4.3, 0.6], [3.8, 0.9], [3.6, 1.1], [3.6, 3.5], [4.0, 3.8], [4.1, 4.1], [3.6, 4.4]],
            16.0,
            PORPHYRY,
            LatheOptions::segments(20),
        )
        .lathe(
            0.0,
            5.3,
            0.0,
            &[[3.2, 0.0], [2.9, 0.4], [2.75, 0.7], [2.65, 2.9], [3.0, 3.2], [3.2, 3.5], [3.2, 3.8], [0.0, 3.85]],
            15.0,
            [190.0, 184.0, 178.0],
            LatheOptions::segments(20),
        );
    for i in 0..4 {
        let angle = (f64::from(i) * PI) / 2.0;
        let diagonal = angle + PI / 4.0;
        mesh.lathe(
            0.0,
            2.35,
            0.0,
            &[[3.68, 0.0], [3.68, 1.75]],
            23.0,
            BRONZE,
            LatheOptions { start_angle: angle - 0.42, arc: Some(0.84), ..LatheOptions::segments(4) },
        )
        .lathe(
            0.0,
            6.2,
            0.0,
            &[[2.95, 0.0], [3.1, 0.5], [2.95, 1.5], [2.8, 1.6]],
            23.0,
            BRONZE,
            LatheOptions { start_angle: angle - 0.3, arc: Some(0.6), ..LatheOptions::segments(3) },
        );
        add_statue(
            mesh,
            [cos(diagonal) * 3.35, 6.5, sin(diagonal) * 3.35],
            1.45,
            diagonal,
            23.0,
            BRONZE,
            FigureOptions { has_robe: true, is_seated: true, ..FigureOptions::default() },
        );
    }
    add_horse(mesh, [-0.2, 9.15, 0.0], 2.0, 23.0, BRONZE, HorseOptions { rear_angle: 0.55, ..HorseOptions::default() });
    add_statue(mesh, [-0.75, 12.66, 0.0], 1.85, 0.0, 23.0, BRONZE, FigureOptions { is_seated: true, ..FigureOptions::default() });
    for i in 0..4 {
        let angle = (f64::from(i) * PI) / 2.0 + PI / 4.0;
        add_lamp_candelabrum(mesh, cos(angle) * 7.2, sin(angle) * 7.2, 5.1, &[[4.3, 0.75, 4.0, 0.4]], [40.0, 42.0, 42.0], 0.95);
    }
    for i in 0..16 {
        mesh.at(-410.5, -774.0, 120.0 + f64::from(i) * 22.5);
        add_railing_panel(mesh, -1.75, 1.75, 0.1, 8.75, 1.15, WROUGHT_IRON_COLOR);
        mesh.block(1.75, 0.0, 8.75, 0.12, 1.4, 0.12, 17.0, WROUGHT_IRON_COLOR);
    }
    mesh.at(-410.5, -774.0, 120.0).round(0.0, 0.0, 8.9);
}

/// Гостиница «Астория»: тяги, красные козырьки, вывеска.
fn add_astoria_hotel(mesh: &mut MeshBuilder) {
    const TRIM_STONE: Rgb = [150.0, 134.0, 120.0];
    let corners = [[-400.0, -638.2], [-400.6, -699.4], [-393.6, -703.8], [-389.8, -707.2], [-338.4, -684.2]];
    for i in 0..4 {
        let wall_length = align_to_edge(mesh, corners[i], corners[i + 1]);
        let awning_count = max(1.0, round(wall_length / 3.7));
        let awning_step = wall_length / awning_count;
        add_wall_slab(mesh, WallSlab::new(0.0, 5.1, wall_length, 0.5, 0.03, 0.45, TRIM_STONE));
        add_wall_slab(mesh, WallSlab::new(0.0, 20.6, wall_length + 0.6, 0.45, 0.03, 1.0, TRIM_STONE));
        if i != 1 {
            for j in 0..awning_count as u32 {
                mesh.lathe(
                    (f64::from(j) + 0.5) * awning_step - wall_length / 2.0,
                    2.7,
                    0.1,
                    &[[1.36, 0.0], [1.3, 0.5], [1.0, 1.0], [0.5, 1.32], [0.0, 1.42]],
                    15.0,
                    [176.0, 24.0, 32.0],
                    LatheOptions { start_angle: 0.0, arc: Some(PI), ..LatheOptions::segments(7) },
                );
            }
            if wall_length > 20.0 {
                mesh.inscription(
                    "АСТОРИЯ",
                    [if i != 0 { -wall_length / 2.0 + 13.0 } else { wall_length / 2.0 - 13.0 }, 24.9, -1.0],
                    [1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0],
                    1.7,
                    19.0,
                    [232.0, 232.0, 226.0],
                );
            }
        }
    }
}

/// Жёлтое здание с тремя портиками и аркадой.
fn add_triple_portico_building(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [232.0, 204.0, 128.0];
    const TRIM_WHITE: Rgb = [240.0, 236.0, 224.0];
    let portico_start = [738.2, 467.0];
    let portico_end = [685.0, 607.0];
    let facade_style = FacadeSpec {
        wall_height: 14.2,
        depth: 0.35,
        wall_color: FACADE_YELLOW,
        trim: TRIM_WHITE,
        bay_width: 4.1,
        plinth: Some((0.8, GRANITE_RED)),
        floor_rows: &[
            FloorRow::new(1.3, 1.3, 2.2),
            FloorRow::new(5.5, 1.3, 2.8).under(WindowOrnament::Shelf),
            FloorRow::new(10.1, 1.2, 1.5),
        ],
        belts: &[
            FacadeBelt::new(4.5, 0.3, 0.2),
            FacadeBelt::new(12.7, 0.35, 0.3),
            FacadeBelt::new(13.4, 0.35, 0.8),
            FacadeBelt::new(13.75, 0.3, 1.05),
        ],
        ..FacadeSpec::default()
    };
    let portico_style = PorticoStyle {
        wall: 0.35,
        projection: 1.5,
        tympanum: Some(FACADE_YELLOW),
        trim: TRIM_WHITE,
        has_plinth: false,
        roof_depth: 4.0,
        ..PorticoStyle::default()
    };
    build_facade(mesh, &[[676.8, 443.8], portico_start], &facade_style);
    build_facade(mesh, &[portico_start, portico_end], &facade_style);
    align_to_edge(mesh, portico_start, portico_end);
    for [center_x, portico_width, column_count] in [[0.0, 36.0, 12.0], [-55.0, 18.0, 6.0], [55.0, 18.0, 6.0]] {
        add_wall_slab(mesh, WallSlab::new(center_x, 0.0, portico_width + 1.0, 4.6, 0.3, 2.4, FACADE_YELLOW));
        for i in 0..((column_count - 1.0) as u32) {
            add_flat_polygon(
                mesh,
                Polygon::new(
                    &arch_outline(
                        center_x - portico_width / 2.0 + 0.5 + ((portico_width - 1.0) * (f64::from(i) + 0.5)) / (column_count - 1.0),
                        0.9,
                        1.7,
                        3.1,
                        0.85,
                        6,
                    ),
                    2.42,
                    [70.0, 66.0, 60.0],
                ),
            );
        }
        add_portico(
            mesh,
            center_x,
            portico_width,
            column_count as u32,
            4.6,
            7.6,
            0.46,
            if column_count > 6.0 { PorticoStyle { pediment_rise: Some(0.0), ..portico_style } } else { portico_style },
        );
    }
    mesh.block(0.0, 14.4, -1.0, 34.0, 2.8, 5.0, 15.0, FACADE_YELLOW);
    add_wall_slab(mesh, WallSlab::new(0.0, 17.2, 35.0, 0.4, -3.8, 1.9, TRIM_WHITE));
    for i in 0..9 {
        add_medallion(mesh, [-14.0 + f64::from(i) * 3.5, 15.8, 1.1], [0.8, 1.55], Medallion::Oval([196.0, 190.0, 170.0]), 0.2, 7);
    }
}

/// Длинный ряд красных фасадов с белыми пилястрами и фронтонами.
fn add_red_brick_row(mesh: &mut MeshBuilder) {
    const BRICK_RED: Rgb = [178.0, 62.0, 44.0];
    const TRIM_WHITE: Rgb = [238.0, 234.0, 226.0];
    let outline = [
        [-831.8, 115.0],
        [-816.2, 123.8],
        [-823.4, 136.6],
        [-822.0, 137.4],
        [-828.2, 148.6],
        [-829.6, 147.8],
        [-840.4, 166.8],
        [-839.0, 167.6],
        [-845.2, 179.0],
        [-846.8, 178.0],
        [-856.6, 195.6],
        [-855.0, 196.4],
        [-861.2, 207.2],
        [-862.8, 206.4],
        [-872.6, 223.8],
        [-871.0, 224.6],
        [-876.8, 235.0],
        [-878.4, 234.2],
        [-888.6, 252.2],
        [-887.0, 253.0],
        [-892.8, 263.6],
        [-894.4, 262.8],
        [-904.4, 280.4],
        [-902.8, 281.2],
        [-908.8, 292.0],
        [-910.4, 291.2],
        [-920.2, 308.6],
        [-918.6, 309.4],
        [-924.8, 320.6],
        [-926.4, 319.6],
        [-936.0, 336.4],
        [-934.4, 337.4],
        [-940.4, 348.0],
        [-942.0, 347.2],
        [-951.6, 364.4],
        [-950.2, 365.4],
        [-956.2, 376.4],
        [-958.0, 375.6],
        [-967.8, 392.8],
        [-966.0, 393.8],
        [-971.8, 404.0],
        [-973.6, 403.0],
        [-983.6, 420.8],
        [-982.0, 422.0],
        [-988.2, 433.2],
        [-990.0, 432.2],
        [-999.4, 448.8],
        [-997.6, 449.8],
        [-1004.0, 461.2],
        [-1005.8, 460.2],
        [-1010.8, 469.0],
    ];
    for (i, wall) in outline.windows(2).enumerate() {
        let (start, end) = (wall[0], wall[1]);
        let wall_length = length2(end[0] - start[0], end[1] - start[1]);
        if wall_length < 5.0 {
            continue;
        }
        let facade = build_facade(
            mesh,
            &[start, end],
            &FacadeSpec {
                wall_height: 14.0,
                depth: 0.3,
                wall_color: BRICK_RED,
                trim: TRIM_WHITE,
                bay_width: 3.7,
                plinth: Some((0.7, GRANITE_RED)),
                start_margin: 0.7,
                end_margin: 0.7,
                floor_rows: &[FloorRow::new(1.2, 1.3, 2.5).arched(0.65), FloorRow::new(5.6, 1.4, 2.7), FloorRow::new(9.8, 1.4, 2.3)],
                window_frame_width: 0.36,
                panes: Some([4.0, 6.0]),
                belts: &[FacadeBelt::new(4.6, 0.4, 0.25), FacadeBelt::new(13.0, 0.4, 0.35), FacadeBelt::new(13.4, 0.4, 0.7)],
                ..FacadeSpec::default()
            },
        );
        add_pilasters(mesh, &facade, 1.1, 5.0, 8.0, 0.3, TRIM_WHITE, true);
        if wall_length < 14.0 && i > 0 {
            align_to_edge(mesh, start, end);
            add_pediment(mesh, 0.0, 13.8, 9.0, 3.0, -1.5, 0.7, TRIM_WHITE, true);
            const ARC_STEPS: u32 = 8;
            let mut arch = Vec::new();
            for j in 0..=ARC_STEPS {
                let angle = (PI * f64::from(j)) / f64::from(ARC_STEPS);
                arch.push([cos(angle) * 3.5, 14.2 + sin(angle) * 2.1]);
            }
            add_flat_polygon(mesh, Polygon::new(&arch, 0.74, BRICK_RED));
            add_medallion(mesh, [0.0, 15.2, 0.6], [0.6, 0.76], Medallion::Oval(TRIM_WHITE), 0.15, 7);
        }
    }
}

/// Двухъярусная мансардная крыша над прямоугольником.
#[allow(clippy::too_many_arguments)]
fn add_mansard_roof(
    mesh: &mut MeshBuilder,
    roof_width: f64,
    roof_depth: f64,
    eave_y: f64,
    lower_height: f64,
    lower_inset: f64,
    upper_height: f64,
    upper_inset: f64,
    color: Rgb,
) {
    let ring_at = |inset: f64, y: f64| {
        [
            [-roof_width / 2.0 + inset, y, roof_depth / 2.0 - inset],
            [roof_width / 2.0 - inset, y, roof_depth / 2.0 - inset],
            [roof_width / 2.0 - inset, y, -roof_depth / 2.0 + inset],
            [-roof_width / 2.0 + inset, y, -roof_depth / 2.0 + inset],
        ]
    };
    let eave_ring = ring_at(-0.5, eave_y);
    let break_ring = ring_at(lower_inset, eave_y + lower_height);
    let ridge_ring = ring_at(upper_inset, eave_y + lower_height + upper_height);
    let slope_normals = [[0.0, 0.4, 0.9], [0.9, 0.4, 0.0], [0.0, 0.4, -0.9], [-0.9, 0.4, 0.0]];
    for [lower, upper] in [[eave_ring, break_ring], [break_ring, ridge_ring]] {
        for i in 0..4 {
            let next = (i + 1) % 4;
            mesh.face(
                [lower[i as usize], lower[next as usize], upper[next as usize], upper[i as usize]],
                slope_normals[i as usize],
                3.0,
                color,
            );
        }
    }
    mesh.face([ridge_ring[0], ridge_ring[1], ridge_ring[2], ridge_ring[3]], [0.0, 1.0, 0.0], 3.0, color);
}

/// Жёлтый дом с пилястрами, мансардой и портиком.
fn add_yellow_mansard_building(mesh: &mut MeshBuilder) {
    const FACADE_OCHRE: Rgb = [226.0, 166.0, 58.0];
    const TRIM_WHITE: Rgb = [240.0, 234.0, 216.0];
    const ROOF_SLATE: Rgb = [62.0, 74.0, 74.0];
    let outline = [
        [-1152.0, -14.0],
        [-1139.2, -36.8],
        [-1128.0, -30.4],
        [-1119.8, -45.2],
        [-1113.2, -41.6],
        [-1114.6, -39.2],
        [-1093.2, -27.0],
        [-1091.8, -29.4],
        [-1084.8, -25.4],
        [-1092.6, -11.6],
        [-1081.6, -5.4],
        [-1095.0, 19.0],
    ];
    for i in 0..(outline.len() - 1) {
        if length2(outline[i + 1][0] - outline[i][0], outline[i + 1][1] - outline[i][1]) < 4.0 {
            continue;
        }
        let facade = build_facade(
            mesh,
            &[outline[i], outline[i + 1]],
            &FacadeSpec {
                wall_height: 14.6,
                depth: 0.3,
                wall_color: FACADE_OCHRE,
                trim: TRIM_WHITE,
                bay_width: 3.0,
                plinth: Some((0.6, GRANITE_RED)),
                start_margin: 0.7,
                end_margin: 0.7,
                floor_rows: &[
                    FloorRow::new(1.1, 1.3, 2.2),
                    FloorRow::new(5.0, 1.3, 2.3),
                    FloorRow::new(8.8, 1.3, 2.3),
                    FloorRow::new(12.1, 1.2, 1.4),
                ],
                window_frame_width: 0.2,
                panes: Some([4.0, 5.0]),
                belts: &[
                    FacadeBelt::new(4.1, 0.3, 0.25),
                    FacadeBelt::new(7.9, 0.3, 0.25),
                    FacadeBelt::new(11.4, 0.25, 0.2),
                    FacadeBelt::new(14.0, 0.6, 0.6),
                ],
                ..FacadeSpec::default()
            },
        );
        add_pilasters(mesh, &facade, 0.6, 0.6, 13.4, 0.3, TRIM_WHITE, true);
        if i == 3 || i == 7 {
            align_to_edge(mesh, outline[i], outline[i + 1]);
            add_wall_slab(mesh, WallSlab::new(0.0, 14.6, 5.6, 3.4, -1.0, 0.3, FACADE_OCHRE));
            add_pediment(mesh, 0.0, 18.0, 6.4, 1.8, -1.2, 0.6, TRIM_WHITE, true);
            add_medallion(mesh, [0.0, 16.4, 1.1], [1.1, 0.32], Medallion::Oval([70.0, 110.0, 150.0]), 0.15, 9);
            for side in [1.0, -1.0] {
                add_wall_slab(mesh, WallSlab::new(side * 2.5, 14.6, 0.5, 3.4, 0.3, 0.5, TRIM_WHITE));
            }
            mesh.lathe(
                0.0,
                19.7,
                0.0,
                &[[0.5, 0.0], [0.7, 0.5], [0.95, 1.2], [0.6, 1.5], [0.12, 1.9], [0.06, 2.6]],
                23.0,
                [60.0, 56.0, 48.0],
                LatheOptions::segments(8),
            );
        }
    }
    mesh.at(-1106.3, -28.3, 29.5);
    add_mansard_roof(mesh, 40.0, 16.5, 14.6, 4.4, 2.2, 1.6, 6.0, ROOF_SLATE);
    for chimney_x in [-13.0, 0.0, 13.0] {
        mesh.block(chimney_x, 19.0, 0.0, 1.3, 3.0, 1.3, 15.0, FACADE_OCHRE);
    }
    align_to_edge(mesh, outline[5], outline[6]);
    add_portico(
        mesh,
        0.0,
        15.0,
        6,
        0.2,
        3.7,
        0.42,
        PorticoStyle {
            wall: 0.3,
            projection: 2.4,
            pediment_rise: Some(0.0),
            entablature_height: 0.7,
            tympanum: Some(FACADE_OCHRE),
            trim: TRIM_WHITE,
            has_plinth: false,
            ..PorticoStyle::default()
        },
    );
    mesh.block(0.0, 4.6, 1.6, 15.6, 0.25, 3.0, 15.0, TRIM_WHITE);
    add_railing_panel(mesh, -7.6, 7.6, 4.8, 3.0, 1.0, WROUGHT_IRON_COLOR);
}

/// Серое гранитное здание с колонками и балконами.
fn add_granite_building(mesh: &mut MeshBuilder) {
    const GRANITE_GREY: Rgb = [116.0, 116.0, 117.0];
    const GRANITE_LIGHT: Rgb = [134.0, 134.0, 134.0];
    let facade_style = FacadeSpec {
        wall_height: 27.0,
        depth: 0.4,
        wall_color: GRANITE_GREY,
        trim: GRANITE_LIGHT,
        bay_width: 4.05,
        plinth: Some((1.0, [92.0, 92.0, 94.0])),
        window_segments: 5,
        floor_rows: &[
            FloorRow::new(1.1, 2.8, 5.6).arched(1.4),
            FloorRow::new(8.4, 2.3, 3.6).arched(1.15),
            FloorRow::new(13.6, 1.8, 2.9).arched(0.9),
            FloorRow::new(17.9, 1.8, 2.9).arched(0.9),
            FloorRow::new(22.6, 1.5, 2.0),
        ],
        belts: &[
            FacadeBelt::new(7.2, 0.55, 0.35),
            FacadeBelt::new(12.6, 0.4, 0.3),
            FacadeBelt::new(17.0, 0.3, 0.2),
            FacadeBelt::new(21.6, 0.35, 0.35),
            FacadeBelt::new(25.4, 0.5, 0.6),
            FacadeBelt::new(25.9, 0.5, 1.2),
        ],
        ..FacadeSpec::default()
    };
    let portal_start = [-58.2, -287.6];
    let portal_end = [-53.0, -269.4];
    let long_facade = build_facade(mesh, &[portal_end, [-108.8, -256.8]], &facade_style);
    for i in 1..long_facade.bays.len() {
        long_facade.go(mesh, (long_facade.bays[i] + long_facade.bays[i - 1]) / 2.0);
        mesh.lathe(0.0, 1.0, 0.62, &[[0.42, 0.0], [0.3, 0.3], [0.3, 4.0], [0.5, 4.5]], 16.0, GRANITE_LIGHT, LatheOptions::segments(8));
    }
    build_facade(mesh, &[portal_start, portal_end], &FacadeSpec { bay_width: 5.6, ..facade_style });
    align_to_edge(mesh, portal_start, portal_end);
    for i in 0..3 {
        let balcony_x = (f64::from(i) - 1.0) * 5.6;
        mesh.block(balcony_x, 7.9, 1.1, 3.4, 0.3, 1.6, 15.0, GRANITE_LIGHT);
        add_balustrade(mesh, balcony_x - 1.6, balcony_x + 1.6, 8.2, 1.7, GRANITE_LIGHT, 0.9, 0.5);
    }
}

/// Жёлтые корпуса с пилястрами и оранжевый корпус с портиком.
fn add_ochre_row_and_arcade(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [236.0, 200.0, 124.0];
    const TRIM_WHITE: Rgb = [242.0, 238.0, 226.0];
    let facade_style = FacadeSpec {
        wall_height: 17.6,
        depth: 0.35,
        wall_color: FACADE_YELLOW,
        trim: TRIM_WHITE,
        bay_width: 3.9,
        plinth: Some((0.8, GRANITE_RED)),
        floor_rows: &[
            FloorRow::new(1.3, 1.6, 3.0).arched(0.8),
            FloorRow::new(6.3, 1.4, 3.2).under(WindowOrnament::Shelf),
            FloorRow::new(11.0, 1.2, 1.7),
            FloorRow::new(15.2, 1.2, 1.5),
        ],
        belts: &[
            FacadeBelt::new(5.1, 0.4, 0.25),
            FacadeBelt::new(13.4, 0.35, 0.35),
            FacadeBelt::new(13.9, 0.4, 1.0),
            FacadeBelt::new(17.2, 0.4, 0.5),
        ],
        ..FacadeSpec::default()
    };
    for [start, end] in [[[915.0, -287.0], [880.6, -279.0]], [[879.2, -283.4], [873.2, -309.4]], [[873.6, -309.4], [860.0, -365.8]]] {
        let facade = build_facade(mesh, &[start, end], &facade_style);
        add_pilasters(mesh, &facade, 0.75, 5.6, 7.8, 0.35, TRIM_WHITE, true);
    }
    align_to_edge(mesh, [-1462.4, -687.0], [-1488.2, -699.2]);
    const FACADE_ORANGE: Rgb = [232.0, 152.0, 66.0];
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 27.6, 5.0, 0.0, 2.6, FACADE_ORANGE));
    for i in 0..7 {
        add_flat_polygon(mesh, Polygon::new(&arch_outline((f64::from(i) - 3.0) * 3.8, 0.9, 1.6, 3.2, 0.8, 6), 2.63, [70.0, 60.0, 50.0]));
    }
    add_portico(
        mesh,
        0.0,
        27.0,
        12,
        5.0,
        8.6,
        0.44,
        PorticoStyle {
            wall: 0.1,
            projection: 2.0,
            pediment_rise: Some(4.4),
            tympanum: Some(FACADE_ORANGE),
            trim: TRIM_WHITE,
            has_plinth: false,
            roof_depth: 5.0,
            ..PorticoStyle::default()
        },
    );
}

/// Низкое здание с портиком и конными статуями у входа.
fn add_equestrian_portico_hall(mesh: &mut MeshBuilder) {
    const FACADE_CREAM: Rgb = [226.0, 218.0, 194.0];
    const TRIM_WHITE: Rgb = [242.0, 240.0, 230.0];
    let facade_style = FacadeSpec {
        wall_height: 10.6,
        depth: 0.35,
        wall_color: FACADE_CREAM,
        trim: TRIM_WHITE,
        bay_width: 5.6,
        plinth: Some((1.0, GRANITE_RED)),
        floor_rows: &[FloorRow::new(2.3, 2.2, 4.6).arched(1.1)],
        belts: &[FacadeBelt::new(8.4, 0.3, 0.2), FacadeBelt::new(9.4, 0.4, 0.5), FacadeBelt::new(9.8, 0.5, 1.0)],
        ..FacadeSpec::default()
    };
    let portico_start = [-676.4, -542.6];
    let portico_end = [-693.0, -514.8];
    build_facade(mesh, &[[-812.2, -586.4], [-796.2, -613.2], [-742.6, -581.2]], &facade_style);
    build_facade(mesh, &[[-725.8, -575.2], portico_start], &facade_style);
    build_facade(mesh, &[portico_end, [-812.2, -586.4]], &facade_style);
    build_facade(mesh, &[portico_start, portico_end], &FacadeSpec { floor_rows: &[], ..facade_style });
    align_to_edge(mesh, portico_start, portico_end);
    mesh.block(0.0, 0.0, 2.4, 33.0, 1.0, 5.2, 2.0, GRANITE_RED);
    add_portico(
        mesh,
        0.0,
        31.5,
        8,
        1.0,
        7.6,
        0.62,
        PorticoStyle {
            wall: 0.35,
            projection: 4.0,
            pediment_rise: Some(4.4),
            tympanum: Some(FACADE_CREAM),
            trim: TRIM_WHITE,
            has_plinth: false,
            roof_depth: 18.0,
            has_relief: false,
            ..PorticoStyle::default()
        },
    );
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 1.0, 2.6, 4.6, 0.0, 6), 0.42, [90.0, 66.0, 48.0]));
    for [statue_x, statue_y] in [[0.0, 16.0], [-15.0, 11.6], [15.0, 11.6]] {
        mesh.block(statue_x, statue_y - 0.4, 4.2, 1.4, 0.8, 1.4, 15.0, TRIM_WHITE);
        add_roof_figure(
            mesh,
            [statue_x, statue_y + 0.4, 4.2],
            1.25,
            15.0,
            [222.0, 220.0, 210.0],
            RoofFigure { variant: if statue_x != 0.0 { 1 } else { 0 }, ..RoofFigure::default() },
        );
    }
    for side in [1.0, -1.0] {
        mesh.block(side * 12.6, 0.0, 6.6, 2.6, 1.6, 1.8, 2.0, [134.0, 124.0, 118.0]);
        add_horse(mesh, [side * 12.6, 1.6, 6.6], 0.85, 15.0, [226.0, 224.0, 214.0], HorseOptions::default());
        add_statue(mesh, [side * 12.6 + side * 0.9, 1.6, 6.9], 1.1, 0.0, 15.0, [226.0, 224.0, 214.0], FigureOptions::default());
    }
}

/// Далёкая восьмигранная башня с арками, колоннами и шпилем.
fn add_octagon_tower(mesh: &mut MeshBuilder) {
    const TOWER_STONE: Rgb = [128.0, 125.0, 118.0];
    const TRIM_STONE: Rgb = [150.0, 146.0, 138.0];
    const ROOF_DARK: Rgb = [74.0, 78.0, 80.0];
    mesh.at(1494.9, -1407.3, 0.0)
        .lathe(
            0.0,
            21.0,
            0.0,
            &[
                [4.7, 0.0],
                [4.7, 1.2],
                [5.2, 1.4],
                [5.2, 1.9],
                [4.4, 2.1],
                [4.4, 8.0],
                [5.0, 8.4],
                [5.0, 9.0],
                [3.6, 9.6],
                [3.6, 15.0],
                [4.2, 15.4],
                [4.2, 16.0],
                [3.0, 16.4],
                [3.0, 18.4],
                [3.3, 18.6],
                [3.3, 19.0],
            ],
            15.0,
            TOWER_STONE,
            LatheOptions::segments(16),
        )
        .lathe(
            0.0,
            40.0,
            0.0,
            &[[3.2, 0.0], [2.9, 1.2], [2.0, 2.5], [0.8, 3.2], [0.5, 3.4], [0.5, 4.4], [0.2, 4.7], [0.04, 8.0]],
            3.0,
            ROOF_DARK,
            LatheOptions::segments(16),
        );
    for i in 0..8 {
        mesh.at(1494.9, -1407.3, -32.0 + f64::from(i) * 45.0);
        add_window(
            mesh,
            0.0,
            24.0,
            1.5,
            3.8,
            4.4,
            WindowStyle { arch_rise: 0.75, frame_color: TRIM_STONE, frame_width: 0.2, panes: [2.0, 4.0], ..WindowStyle::default() },
        );
        add_window(
            mesh,
            0.0,
            31.6,
            1.2,
            3.4,
            3.62,
            WindowStyle { arch_rise: 0.6, frame_color: TRIM_STONE, frame_width: 0.18, panes: [2.0, 4.0], ..WindowStyle::default() },
        );
    }
    for i in 0..8 {
        let angle = ((f64::from(i) + 0.5) * PI) / 4.0 - (32.0 * PI) / 180.0;
        mesh.at(1494.9, -1407.3, 0.0);
        mesh.lathe(
            cos(angle) * 4.5,
            23.2,
            sin(angle) * 4.5,
            &[[0.36, 0.0], [0.3, 0.4], [0.27, 5.0], [0.42, 5.6]],
            15.0,
            TRIM_STONE,
            LatheOptions::segments(7),
        )
        .lathe(
            cos(angle) * 3.7,
            30.7,
            sin(angle) * 3.7,
            &[[0.3, 0.0], [0.24, 0.4], [0.22, 4.6], [0.36, 5.1]],
            15.0,
            TRIM_STONE,
            LatheOptions::segments(7),
        );
    }
}

/// Изогнутая низкая галерея и Зимний стадион.
fn add_winter_stadium(mesh: &mut MeshBuilder) {
    const GALLERY_YELLOW: Rgb = [234.0, 200.0, 116.0];
    const TRIM_WHITE: Rgb = [242.0, 238.0, 224.0];
    let gallery_path = [
        [665.0, 406.8],
        [662.0, 410.0],
        [658.2, 411.6],
        [653.8, 412.2],
        [621.0, 393.8],
        [618.8, 389.0],
        [619.2, 383.2],
        [621.2, 378.8],
        [624.8, 376.0],
        [659.4, 359.6],
        [664.8, 358.8],
        [669.8, 361.0],
        [672.6, 363.8],
        [674.2, 367.8],
        [673.8, 372.0],
        [665.0, 406.8],
    ];
    let gallery_length = gallery_path.windows(2).fold(0.0, |sum, pair| sum + length2(pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]));
    let bay_width = gallery_length / 29.0;
    let gallery = build_facade(
        mesh,
        &gallery_path,
        &FacadeSpec {
            wall_height: 7.2,
            depth: 0.4,
            wall_color: GALLERY_YELLOW,
            trim: TRIM_WHITE,
            bay_width,
            start_margin: 0.0,
            end_margin: 0.0,
            plinth: Some((0.7, GRANITE_RED)),
            floor_rows: &[FloorRow::new(1.2, 3.1, 4.0).arched(1.5)],
            window_segments: 6,
            belts: &[FacadeBelt::new(5.9, 0.25, 0.2), FacadeBelt::new(6.4, 0.35, 0.6), FacadeBelt::new(6.75, 0.45, 0.95)],
            ..FacadeSpec::default()
        },
    );
    for i in 0..29 {
        gallery.go(mesh, f64::from(i) * bay_width);
        add_wall_slab(mesh, WallSlab::new(0.0, 0.7, 0.7, 5.2, 0.4, 0.62, TRIM_WHITE));
    }
    const STADIUM_YELLOW: Rgb = [234.0, 206.0, 136.0];
    let stadium_front = [[1315.2, -323.8], [1355.0, -310.0]];
    let stadium_style = FacadeSpec {
        wall_height: 9.6,
        depth: 0.35,
        wall_color: STADIUM_YELLOW,
        trim: TRIM_WHITE,
        bay_width: 6.0,
        plinth: Some((0.9, GRANITE_RED)),
        floor_rows: &[FloorRow::new(1.6, 2.6, 4.4).arched(1.3)],
        belts: &[FacadeBelt::new(7.6, 0.3, 0.25), FacadeBelt::new(8.7, 0.4, 0.6), FacadeBelt::new(9.1, 0.5, 1.0)],
        ..FacadeSpec::default()
    };
    build_facade(mesh, &[[1290.0, -251.0], stadium_front[0]], &stadium_style);
    build_facade(mesh, &stadium_front, &FacadeSpec { floor_rows: &[], ..stadium_style });
    build_facade(mesh, &[stadium_front[1], [1329.8, -237.0]], &stadium_style);
    align_to_edge(mesh, stadium_front[0], stadium_front[1]);
    add_wall_slab(mesh, WallSlab::new(0.0, 9.6, 30.0, 2.6, -2.0, 0.6, STADIUM_YELLOW));
    add_wall_slab(mesh, WallSlab::new(0.0, 12.2, 31.0, 0.4, -2.0, 0.9, TRIM_WHITE));
    for i in 0..5 {
        let x = (f64::from(i) - 2.0) * 5.8;
        add_window(
            mesh,
            x,
            0.4,
            3.2,
            6.4,
            0.36,
            WindowStyle {
                arch_rise: 1.6,
                frame_color: TRIM_WHITE,
                frame_width: 0.3,
                panes: [3.0, 5.0],
                segments: 6,
                ..WindowStyle::default()
            },
        );
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 0.4, 3.0, 4.2, 0.0, 6), 0.6, [126.0, 110.0, 92.0]));
        add_medallion(mesh, [x, 10.9, 0.9], [0.85, 0.62], Medallion::Oval([224.0, 222.0, 214.0]), 0.25, 8);
    }
    mesh.inscription("ЗИМНИЙ СТАДИОН", [0.0, 12.9, 0.3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.6, 17.0, [196.0, 192.0, 176.0]);
}

/// Жёлтый дом с шестью колоннами и круглыми окнами.
fn add_columned_corner_house(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [238.0, 203.0, 118.0];
    const TRIM_WHITE: Rgb = [245.0, 242.0, 232.0];
    let portico_start = [-924.2, -1027.0];
    let portico_end = [-965.2, -1066.0];
    let facade_style = FacadeSpec {
        wall_height: 15.7,
        depth: 0.35,
        wall_color: FACADE_YELLOW,
        trim: TRIM_WHITE,
        bay_width: 4.05,
        plinth: Some((0.8, GRANITE_RED)),
        floor_rows: &[FloorRow::new(1.3, 1.5, 2.5), FloorRow::new(5.6, 1.5, 3.4), FloorRow::new(13.0, 1.2, 1.5)],
        belts: &[FacadeBelt::new(10.2, 1.7, 0.12), FacadeBelt::new(11.9, 0.4, 0.8), FacadeBelt::new(15.2, 0.45, 0.7)],
        ..FacadeSpec::default()
    };
    let add_round_window = |mesh: &mut MeshBuilder, x: f64, z: f64| {
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 10.6, 0.95, 0.95, 0.0, 6), z, FACADE_YELLOW));
    };
    let facade = build_facade(mesh, &[portico_start, portico_end, [-988.4, -1089.6]], &facade_style);
    let mut offset = 1.2;
    while offset < facade.total_length() - 1.0 {
        if (offset - 34.78).abs() > 11.6 {
            facade.go(mesh, offset);
            add_round_window(mesh, 0.0, 0.5);
        }
        offset += 1.9;
    }
    facade.go(mesh, 34.78);
    for i in 0..6 {
        let x = (f64::from(i) - 2.5) * 4.045;
        mesh.block(x, 0.0, 1.7, 1.9, 0.8, 1.9, 2.0, GRANITE_RED)
            .lathe(
                x,
                0.8,
                1.7,
                &[[0.8, 0.0], [0.8, 0.25], [0.72, 0.3], [0.7, 3.4], [0.58, 8.7], [0.62, 8.8], [0.86, 9.1]],
                15.0,
                TRIM_WHITE,
                LatheOptions::segments(12),
            )
            .block(x, 9.9, 1.7, 1.8, 0.3, 1.8, 15.0, TRIM_WHITE);
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 10.2, 22.0, 1.7, 0.35, 2.5, TRIM_WHITE).showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
    add_wall_slab(mesh, WallSlab::new(0.0, 11.9, 23.0, 0.45, 0.35, 3.1, TRIM_WHITE));
    for i in 0..11 {
        let x = (f64::from(i) - 5.0) * 1.9;
        add_round_window(mesh, x, 2.53);
        add_medallion(mesh, [x, 11.07, 2.54], [0.4, 0.4], Medallion::Oval(TRIM_WHITE), 0.05, 8);
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 0.2, 2.6, 3.6, 0.35, 2.6, [74.0, 54.0, 40.0]));
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 3.8, 2.6, 1.1, 0.55, 6), 2.6, [60.0, 46.0, 36.0]));
    add_flat_polygon(mesh, Polygon::new(&arch_outline(0.0, 0.4, 1.7, 3.0, 0.0, 6), 2.63, DARK_GLASS_COLOR).of(18.0).tiled([2.0, 3.0]));
    add_wall_slab(mesh, WallSlab::new(0.0, 12.3, 22.0, 3.7, -1.0, 0.9, FACADE_YELLOW));
    add_wall_slab(mesh, WallSlab::new(0.0, 16.0, 22.8, 0.5, -1.0, 1.3, TRIM_WHITE));
    add_wall_slab(mesh, WallSlab::new(0.0, 16.5, 11.0, 2.2, -1.0, 0.8, FACADE_YELLOW));
    add_wall_slab(mesh, WallSlab::new(0.0, 18.7, 11.8, 0.4, -1.0, 1.2, TRIM_WHITE));
    add_medallion(mesh, [0.0, 17.6, 0.9], [0.85, 0.84], Medallion::Oval(TRIM_WHITE), 0.25, 8);
    for side in [1.0, -1.0] {
        add_wall_slab(mesh, WallSlab::new(side * 1.7, 16.9, 1.0, 1.3, 0.8, 1.0, TRIM_WHITE));
    }
    for i in 0..5 {
        add_window(
            mesh,
            (f64::from(i) - 2.0) * 4.045,
            13.0,
            1.3,
            1.8,
            0.93,
            WindowStyle { frame_color: TRIM_WHITE, frame_width: 0.2, panes: [2.0, 3.0], ..WindowStyle::default() },
        );
    }
}

/// Охристое здание с пилястрами и тремя арками входа.
fn add_arch_portal_building(mesh: &mut MeshBuilder) {
    const SANDSTONE: Rgb = [178.0, 140.0, 92.0];
    const SANDSTONE_DARK: Rgb = [160.0, 124.0, 80.0];
    let start = [232.8, 500.2];
    let end = [194.6, 476.4];
    let facade_style = FacadeSpec {
        wall_height: 20.4,
        depth: 0.4,
        wall_color: SANDSTONE,
        trim: SANDSTONE_DARK,
        bay_width: 3.75,
        plinth: Some((1.1, [120.0, 96.0, 80.0])),
        floor_rows: &[
            FloorRow::new(1.9, 1.6, 3.0).arched(0.8),
            FloorRow::new(7.6, 1.7, 3.5).arched(0.85),
            FloorRow::new(13.6, 1.6, 3.1).arched(0.8),
        ],
        belts: &[
            FacadeBelt::new(6.3, 0.45, 0.35),
            FacadeBelt::new(12.4, 0.45, 0.35),
            FacadeBelt::new(18.3, 0.4, 0.4),
            FacadeBelt::new(18.9, 0.5, 0.9),
            FacadeBelt::new(19.6, 0.7, 1.3),
        ],
        ..FacadeSpec::default()
    };
    let facade = build_facade(mesh, &[start, end], &facade_style);
    for i in 1..facade.bays.len() {
        facade.go(mesh, (facade.bays[i] + facade.bays[i - 1]) / 2.0);
        for [y, height] in [[1.1, 5.2], [6.75, 5.6], [12.85, 5.4]] {
            add_wall_slab(mesh, WallSlab::new(0.0, y, 1.5, height, 0.4, 0.55, SANDSTONE).of(2.0));
        }
    }
    align_to_edge(mesh, start, end);
    const PORCH_DEPTH: f64 = 3.4;
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 13.4, 5.9, 0.4, PORCH_DEPTH, SANDSTONE));
    add_wall_slab(mesh, WallSlab::new(0.0, 5.9, 14.0, 0.5, 0.4, PORCH_DEPTH + 0.3, SANDSTONE_DARK));
    for i in 0..3 {
        let x = (f64::from(i) - 1.0) * 4.2;
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 0.1, 2.8, 5.0, 1.4, 6), PORCH_DEPTH + 0.03, [66.0, 50.0, 38.0]));
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 0.1, 2.0, 3.9, 1.0, 6), PORCH_DEPTH + 0.05, [92.0, 62.0, 40.0]));
        if i < 2 {
            mesh.lathe(
                x + 2.1,
                0.2,
                PORCH_DEPTH + 0.5,
                &[[0.42, 0.0], [0.3, 0.3], [0.27, 3.0], [0.42, 3.5]],
                16.0,
                [120.0, 84.0, 74.0],
                LatheOptions::segments(8),
            );
        }
    }
    add_balustrade(mesh, -6.6, 6.6, 6.4, PORCH_DEPTH, SANDSTONE_DARK, 0.9, 0.6);
}

pub fn add_central_landmarks(mesh: &mut MeshBuilder) {
    add_senate_and_synod(mesh);
    add_stroganov_palace(mesh);
    add_colonnaded_building(mesh);
    add_grey_dome(mesh);
    add_corner_tower_building(mesh);
    add_nicholas_monument(mesh);
    add_astoria_hotel(mesh);
    add_national_library(mesh);
    add_dlt_store(mesh);
    add_arcaded_corner_house(mesh);
    add_triple_portico_building(mesh);
    add_red_brick_row(mesh);
    add_yellow_mansard_building(mesh);
    add_granite_building(mesh);
    add_ochre_row_and_arcade(mesh);
    add_lion_portico_palace(mesh);
    add_equestrian_portico_hall(mesh);
    add_octagon_tower(mesh);
    add_winter_stadium(mesh);
    add_columned_corner_house(mesh);
    add_arch_portal_building(mesh);
}
