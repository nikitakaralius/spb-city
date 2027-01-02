//! Триумфальные ворота и памятник Екатерине II.

use crate::landmarks::city_landmarks::chariot::{ChariotStyle, add_chariot};
use shared::geometry::{
    ArchOptions, LatheOptions, LatheUv, Medallion, MeshBuilder, Rgb, TubeOptions, WallSlab, add_medallion, add_wall_slab,
};
use shared::js::{cos, min, sin};
use shared::landmarks::statues::{
    ArmPose, ColumnShaft, FigureOptions, RoofFigure, add_column_shaft, add_roof_figure, add_statue, add_winged_glory,
};
use std::f64::consts::PI;

/// Нарвские ворота с надписями и колесницей.
pub fn build_narva_gate(builder: &mut MeshBuilder, copper_color: Rgb, granite_color: Rgb, gold_color: Rgb) {
    const DARK_COPPER: Rgb = [112.0, 150.0, 132.0];
    const LIGHT_COPPER: Rgb = [150.0, 176.0, 160.0];
    const NICHE_COLOR: Rgb = [58.0, 84.0, 72.0];
    builder.at(-2339.1, -4249.3, 24.9).arch(
        0.0,
        0.0,
        0.0,
        [19.6, 17.4, 8.4],
        [8.4, 14.2],
        15.0,
        copper_color,
        ArchOptions { inner: Some(DARK_COPPER), ..ArchOptions::default() },
    );
    for side in [1.0, -1.0] {
        for side2 in [1.0, -1.0] {
            for x in [5.6, 9.2] {
                builder.block(side2 * x, 0.0, side * 4.9, 1.9, 2.5, 1.9, 2.0, granite_color);
                add_column_shaft(
                    builder,
                    [side2 * x, 2.5, side * 4.9],
                    0.66,
                    14.6,
                    15.0,
                    LIGHT_COPPER,
                    ColumnShaft { is_fluted: true, capital_height: Some(1.75), ..ColumnShaft::default() },
                );
                builder.solid(side2 * x, side * 4.9, 1.9, 1.9);
                add_statue(
                    builder,
                    [side2 * x, 19.7, side * 4.7],
                    1.55,
                    (-side * PI) / 2.0,
                    23.0,
                    copper_color,
                    FigureOptions { has_wings: true, has_robe: true, right_arm: ArmPose::Up, ..FigureOptions::default() },
                );
            }
            builder.block(side2 * 7.4, 2.5, side * 4.4, 1.5, 0.8, 0.9, 2.0, granite_color);
            add_statue(
                builder,
                [side2 * 7.4, 3.3, side * 4.6],
                1.6,
                (-side * PI) / 2.0,
                23.0,
                [80.0, 112.0, 98.0],
                FigureOptions { has_cloak: true, ..FigureOptions::default() },
            );
        }
    }
    for (side, names) in [(1.0, ["БОРОДИНО", "ТАРУТИНО", "М ЯРОСЛАВЕЦ", "КРАСНОЕ"]), (-1.0, ["КУЛЬМ", "ЛЕЙПЦИГ", "Ф ШАМПЕНУАЗ", "ПАРИЖ"])]
    {
        builder
            .block(side * 9.85, 0.0, 0.0, 0.4, 2.5, 8.7, 2.0, granite_color)
            .block(side * 9.9, 2.5, 0.0, 0.24, 2.7, 1.3, 15.0, [66.0, 92.0, 80.0])
            .block(side * 9.86, 6.6, 0.0, 0.2, 0.5, 8.6, 15.0, DARK_COPPER)
            .block(side * 9.86, 16.2, 0.0, 0.3, 0.9, 8.8, 15.0, DARK_COPPER);
        for (row, y) in [(0, 7.9), (1, 12.0)] {
            builder.block(side * 9.88, y, 0.0, 0.16, 3.0, 4.9, 15.0, LIGHT_COPPER).block(
                side * 9.96,
                y + 0.25,
                0.0,
                0.1,
                2.5,
                4.4,
                15.0,
                NICHE_COLOR,
            );
            for line in 0..2 {
                let name = names[2 - 2 * row + line];
                builder.inscription(
                    name,
                    [side * 10.03, y + 1.62 - line as f64 * 1.02, 0.0],
                    [0.0, 0.0, -side],
                    [side, 0.0, 0.0],
                    min(0.6, 4.0 / name.chars().count() as f64 / 0.8),
                    11.0,
                    gold_color,
                );
            }
        }
        for side2 in [1.0, -1.0] {
            builder.block(side * 9.9, 2.5, side2 * 3.6, 0.3, 13.7, 1.0, 15.0, LIGHT_COPPER);
        }
    }
    builder
        .block(0.0, 17.1, 0.0, 21.4, 2.2, 11.6, 15.0, copper_color)
        .block(0.0, 19.3, 0.0, 22.4, 0.5, 12.6, 15.0, DARK_COPPER)
        .block(0.0, 19.8, 0.0, 14.6, 4.6, 8.0, 15.0, copper_color)
        .block(0.0, 24.4, 0.0, 15.6, 0.6, 9.0, 15.0, DARK_COPPER);
    for turn in [0.0, 180.0] {
        builder.at(-2339.1, -4249.3, 24.9 + turn);
        for i in 0..30 {
            add_wall_slab(builder, WallSlab::new((f64::from(i) - 14.5) * 0.72, 18.86, 0.36, 0.44, 5.7, 6.05, DARK_COPPER));
        }
        add_wall_slab(builder, WallSlab::new(0.0, 17.75, 21.6, 0.16, 5.7, 5.92, DARK_COPPER));
        for side in [-1.0, 1.0] {
            add_winged_glory(builder, [side * 3.05, 14.15, 4.45], 1.05, side, 23.0, LIGHT_COPPER);
        }
        add_wall_slab(builder, WallSlab::new(0.0, 20.5, 12.6, 3.3, 3.95, 4.08, LIGHT_COPPER));
        add_wall_slab(builder, WallSlab::new(0.0, 20.72, 12.1, 2.86, 4.0, 4.12, NICHE_COLOR));
        for (text, y) in [("ПОБЕДОНОСНОЙ РОССИЙСКОЙ", 0.0), ("ИМПЕРАТОРСКОЙ ГВАРДИИ", 1.0), ("ПРИЗНАТЕЛЬНОЕ ОТЕЧЕСТВО", 2.0)]
        {
            builder.inscription(text, [0.0, 22.72 - y * 0.86, 4.16], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.56, 11.0, gold_color);
        }
    }
    add_chariot(
        builder,
        [-2339.1, -4249.3, 24.9 - 90.0],
        2.4,
        25.0,
        6,
        1.45,
        ChariotStyle { bronze: [74.0, 108.0, 94.0], driver_has_wings: true, ..ChariotStyle::default() },
    );
}

/// Памятник Екатерине II с девятью сидящими фигурами.
pub fn build_catherine_monument(builder: &mut MeshBuilder, bronze_color: Rgb, gold_color: Rgb) {
    const GRANITE_COLOR: Rgb = [122.0, 104.0, 100.0];
    const BASE_YAW: f64 = 76.6;
    builder
        .at(1175.0, -653.0, BASE_YAW)
        .lathe(
            0.0,
            0.0,
            0.0,
            &[[6.0, 0.0], [6.0, 0.4], [5.0, 0.4], [5.0, 0.9], [4.1, 0.9], [4.1, 1.5], [3.0, 1.5]],
            2.0,
            GRANITE_COLOR,
            LatheOptions { hard: true, ..LatheOptions::segments(32) },
        )
        .lathe(
            0.0,
            1.5,
            0.0,
            &[
                [3.25, 0.0],
                [3.25, 0.35],
                [3.0, 0.5],
                [2.75, 0.75],
                [2.62, 1.1],
                [2.55, 2.5],
                [2.68, 2.75],
                [2.95, 2.95],
                [2.95, 3.25],
                [2.7, 3.4],
                [1.7, 3.4],
            ],
            16.0,
            GRANITE_COLOR,
            LatheOptions::segments(32),
        )
        .lathe(
            0.0,
            4.9,
            0.0,
            &[
                [1.75, 0.0],
                [1.5, 0.35],
                [1.38, 0.8],
                [1.3, 3.0],
                [1.42, 3.3],
                [1.75, 3.65],
                [1.8, 3.95],
                [1.62, 4.1],
                [1.62, 4.4],
                [0.0, 4.4],
            ],
            16.0,
            GRANITE_COLOR,
            LatheOptions::segments(28),
        )
        .solid(0.0, 0.0, 8.0, 8.0);
    for i in 0..9 {
        let angle = ((f64::from(i) + 0.5) / 9.0) * PI * 2.0;
        builder.block(cos(angle) * 1.95, 4.9, sin(angle) * 1.95, 0.9, 0.62, 0.9, 16.0, GRANITE_COLOR);
        add_statue(
            builder,
            [cos(angle) * 2.0, 5.62, sin(angle) * 2.0],
            1.42,
            angle,
            23.0,
            bronze_color,
            FigureOptions { is_seated: true, has_cloak: true, ..FigureOptions::default() },
        );
    }
    builder.at(1175.0, -653.0, BASE_YAW + 90.0);
    const FIGURE_Y: f64 = 9.3;
    add_roof_figure(builder, [0.0, FIGURE_Y, 0.0], 2.55, 23.0, bronze_color, RoofFigure { variant: 1, ..RoofFigure::default() });
    builder.tube(
        &[
            [0.0, FIGURE_Y + 3.35, -0.22, 0.52, 0.16],
            [0.0, FIGURE_Y + 2.6, -0.42, 0.62, 0.2],
            [0.0, FIGURE_Y + 1.4, -0.6, 0.82, 0.24],
            [0.0, FIGURE_Y + 0.5, -0.78, 1.0, 0.3],
            [0.0, FIGURE_Y + 0.05, -0.95, 1.05, 0.36],
        ],
        23.0,
        bronze_color,
        TubeOptions { segments: Some(14), steps: Some(2), ..TubeOptions::default() },
    );
    builder.lathe(
        0.0,
        FIGURE_Y + 4.06,
        0.02,
        &[[0.2, 0.0], [0.24, 0.08], [0.21, 0.2], [0.1, 0.3], [0.03, 0.4]],
        11.0,
        gold_color,
        LatheOptions::segments(10),
    );
}

/// Московские триумфальные ворота: двенадцать колонн.
pub fn build_moscow_triumphal_gate(builder: &mut MeshBuilder, granite_color: Rgb, gold_color: Rgb) {
    const DARK_IRON: Rgb = [52.0, 68.0, 60.0];
    const IRON_COLOR: Rgb = [46.0, 60.0, 54.0];
    const LIGHT_IRON: Rgb = [66.0, 86.0, 76.0];
    let column_xs = [-15.6, -10.0, -4.7, 4.7, 10.0, 15.6];
    builder.at(202.3, -5308.8, 1.6);
    for x in column_xs {
        for z in [-3.1, 3.1] {
            builder
                .block(x, 0.0, z, 2.9, 0.9, 2.9, 2.0, granite_color)
                .lathe(x, 0.9, z, &[[1.24, 0.0], [1.26, 0.16], [1.1, 0.3]], 23.0, DARK_IRON, LatheOptions::segments(20))
                .lathe(
                    x,
                    1.2,
                    z,
                    &[[1.08, 0.0], [1.05, 3.4], [0.88, 11.4]],
                    39.0,
                    LIGHT_IRON,
                    LatheOptions { uv: LatheUv::Turn { u_repeats: 20.0, v_repeats: 11.4 }, ..LatheOptions::segments(20) },
                )
                .lathe(
                    x,
                    12.6,
                    z,
                    &[[0.88, 0.0], [0.96, 0.06], [0.96, 0.16], [0.9, 0.22], [0.9, 0.5], [1.02, 0.56], [1.3, 1.0], [1.34, 1.2], [1.3, 1.3]],
                    23.0,
                    LIGHT_IRON,
                    LatheOptions::segments(20),
                )
                .block(x, 13.9, z, 2.75, 0.6, 2.75, 23.0, DARK_IRON)
                .block(x, 14.5, z, 2.7, 0.7, 2.7, 23.0, DARK_IRON)
                .solid(x, z, 2.4, 2.4);
        }
    }
    builder
        .block(0.0, 15.2, 0.0, 36.0, 1.5, 9.6, 23.0, DARK_IRON)
        .block(0.0, 16.7, 0.0, 35.4, 2.7, 9.0, 23.0, IRON_COLOR)
        .block(0.0, 19.4, 0.0, 38.0, 0.9, 11.6, 23.0, DARK_IRON)
        .block(0.0, 20.3, 0.0, 35.0, 2.4, 8.6, 23.0, DARK_IRON);
    for turn in [0.0, 180.0] {
        builder.at(202.3, -5308.8, 1.6 + turn);
        add_wall_slab(builder, WallSlab::new(0.0, 16.45, 36.4, 0.22, 4.8, 4.98, LIGHT_IRON));
        for i in 0..44 {
            add_wall_slab(builder, WallSlab::new((f64::from(i) - 21.5) * 0.84, 19.08, 0.42, 0.32, 4.5, 5.35, LIGHT_IRON));
        }
        for i in 0..15 {
            let x = (f64::from(i) - 7.0) * 2.34;
            add_roof_figure(
                builder,
                [x, 16.72, 4.62],
                1.22,
                23.0,
                LIGHT_IRON,
                RoofFigure { variant: i & 1, has_wings: true, is_low_detail: Some(true), ..RoofFigure::default() },
            );
            if i < 14 {
                add_medallion(builder, [x + 1.17, 17.85, 4.5], [0.46, 0.62], Medallion::Oval(DARK_IRON), 0.2, 16);
                add_medallion(builder, [x + 1.17, 17.9, 4.68], [0.2, 0.3], Medallion::Oval(LIGHT_IRON), 0.1, 8);
            }
        }
        builder.inscription(
            "ПОБЕДОНОСНЫМ РОССИЙСКИМ ВОЙСКАМ",
            [0.0, 20.95, 4.34],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            1.05,
            11.0,
            gold_color,
        );
        for x in column_xs {
            builder
                .block(x, 22.7, 3.0, 1.6, 0.6, 1.3, 23.0, DARK_IRON)
                .tube(
                    &[
                        [x, 23.3, 3.0, 0.34, 0.24],
                        [x, 23.9, 3.0, 0.4, 0.28],
                        [x, 24.7, 3.0, 0.58, 0.36],
                        [x, 25.05, 3.0, 0.5, 0.3],
                        [x, 25.2, 3.0, 0.2, 0.18],
                    ],
                    23.0,
                    LIGHT_IRON,
                    TubeOptions { segments: Some(10), steps: Some(1), ..TubeOptions::default() },
                )
                .ball(x, 25.55, 3.0, [0.32, 0.36, 0.34], 23.0, LIGHT_IRON, 14)
                .lathe(
                    x,
                    25.6,
                    3.0,
                    &[[0.44, 0.0], [0.36, 0.1], [0.3, 0.3], [0.1, 0.46], [0.06, 0.8], [0.02, 1.1]],
                    23.0,
                    DARK_IRON,
                    LatheOptions::segments(10),
                );
            for side in [-1.0, 1.0] {
                for [dx, y] in [[1.5, 26.7], [2.0, 25.6]] {
                    builder.bar([x + side * 0.2, 23.3, 2.8], [x + side * dx, y, 2.8], 0.055, 23.0, DARK_IRON);
                }
                builder.tube(
                    &[
                        [x + side * 0.75, 24.5, 2.72, 0.3, 0.05],
                        [x + side * 1.25, 25.3, 2.72, 0.45, 0.06],
                        [x + side * 1.62, 26.2, 2.72, 0.3, 0.04],
                    ],
                    23.0,
                    LIGHT_IRON,
                    TubeOptions { segments: Some(6), steps: Some(1), ..TubeOptions::default() },
                );
                add_medallion(builder, [x + side * 0.62, 23.85, 3.2], [0.42, 0.5], Medallion::Oval(LIGHT_IRON), 0.16, 12);
            }
        }
    }
}
