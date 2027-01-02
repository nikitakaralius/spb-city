use std::f64::consts::PI;

use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, WindowStyle, add_balustrade, add_column, add_pediment, add_roof_statue,
    add_urn, add_window, build_facade,
};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js;

use crate::landmarks::famous_buildings::kit::SPIRE_GOLD;
// ../facade-kit/build-winter-palace-facades.ts: addRoofStatue
// ../facade-kit/build-winter-palace-facades.ts: addUrn

const IVORY_STONE: Rgb = [222.0, 218.0, 206.0];

/// Михайловский замок: фасады, обелиски, шпиль
pub fn build_mikhailovsky_castle(builder: &mut MeshBuilder) {
    let wall_color = [204.0, 138.0, 88.0];
    let trim_stone = [186.0, 176.0, 168.0];
    let dark_stone = [168.0, 160.0, 156.0];
    let red_stone = [104.0, 64.0, 58.0];
    let plinth_stone = [150.0, 144.0, 138.0];
    let outline = [
        [1254.0, 102.2],
        [1284.6, 112.8],
        [1287.6, 115.8],
        [1289.0, 119.6],
        [1288.6, 122.6],
        [1275.4, 160.2],
        [1277.4, 163.2],
        [1277.6, 165.0],
        [1277.0, 167.6],
        [1274.8, 170.4],
        [1271.4, 171.6],
        [1258.0, 209.6],
        [1255.2, 212.8],
        [1251.2, 214.2],
        [1230.0, 207.4],
        [1228.0, 213.4],
        [1215.0, 208.8],
        [1217.0, 202.6],
        [1195.6, 195.4],
        [1193.4, 201.8],
        [1179.0, 196.8],
        [1181.2, 190.4],
        [1163.6, 184.4],
        [1160.4, 182.4],
        [1158.8, 180.0],
        [1157.8, 176.2],
        [1170.8, 137.8],
        [1158.4, 133.6],
        [1156.2, 131.4],
        [1155.2, 128.0],
        [1155.8, 125.4],
        [1158.6, 122.0],
        [1162.6, 121.2],
        [1174.6, 125.4],
        [1187.6, 87.6],
        [1190.6, 84.2],
        [1195.2, 82.8],
        [1199.0, 83.2],
        [1226.4, 92.8],
    ];
    let facade_spec = FacadeSpec {
        wall_height: 21.0,
        depth: 0.4,
        wall_color,
        bay_width: 4.1,
        trim: trim_stone,
        panes: Some([3.0, 5.0]),
        plinth: Some((1.6, plinth_stone)),
        floor_rows: &[
            FloorRow::new(2.6, 1.6, 3.2),
            FloorRow::new(9.6, 1.5, 3.3).under(WindowOrnament::Shelf),
            FloorRow::new(15.8, 1.5, 2.0),
        ],
        belts: &[
            FacadeBelt::new(7.2, 0.9, 0.2),
            FacadeBelt::new(19.0, 1.1, 0.12),
            FacadeBelt::new(20.1, 0.35, 0.5),
            FacadeBelt::new(20.45, 0.7, 0.9),
        ],
        ..FacadeSpec::default()
    };
    let front_spec = FacadeSpec {
        belts: &[
            FacadeBelt::new(7.2, 0.9, 0.7),
            FacadeBelt::new(18.7, 1.3, 1.1).painted(red_stone),
            FacadeBelt::new(20.0, 0.4, 1.6),
            FacadeBelt::new(20.4, 0.7, 2.0),
        ],
        ..facade_spec
    };
    build_facade(builder, &outline[1..outline.len() - 2], &facade_spec);
    for [from, to] in [[outline[0], outline[1]], [outline[37], outline[38]]] {
        build_facade(builder, &[from, to], &front_spec);
        let wall_length = align_to_edge(builder, from, to);
        for i in 0..=7 {
            let x = -wall_length / 2.0 + 0.6 + (wall_length - 1.2) * i as f64 / 7.0;
            add_column(builder, x, 8.1, 1.0, 0.52, 10.6, ColumnStyle::plain(trim_stone, 8));
            add_wall_slab(builder, WallSlab::new(x, 1.6, 1.3, 5.6, 0.0, 0.75, wall_color).showing(SlabFaces::SIDES));
        }
        add_balustrade(builder, -wall_length / 2.0, wall_length / 2.0, 8.1, 1.05, trim_stone, 0.95, 0.6);
        for i in 0..4 {
            add_urn(builder, -wall_length / 2.0 + (i as f64 + 0.5) * wall_length / 4.0, 21.1, 0.6, 1.0, trim_stone);
        }
    }
    let front_length = align_to_edge(builder, [1227.2, 90.6], [1254.8, 100.0]);
    builder.block(0.0, 0.0, -1.0, front_length - 0.4, 0.01, 1.0, 15.0, trim_stone);
    for side in [1.0, -1.0] {
        add_wall_slab(
            builder,
            WallSlab::new(side * 8.5, 0.0, front_length / 2.0 - 2.3 + 0.35, 8.1, 0.0, 0.7, trim_stone).of(2.0).showing(SlabFaces::SIDES),
        );
        add_wall_slab(
            builder,
            WallSlab::new(side * 9.6, 8.6, front_length / 2.0 - 4.9 + 0.35, 10.1, 0.0, 0.7, dark_stone).showing(SlabFaces::SIDES),
        );
        add_wall_slab(builder, WallSlab::new(side * 2.6, 0.0, 1.0, 6.4, 0.0, 1.0, dark_stone));
    }
    add_wall_slab(builder, WallSlab::new(0.0, 5.8, 4.6, 2.3, 0.0, 0.7, trim_stone).of(2.0).showing(SlabFaces::SIDES | SlabFaces::BOTTOM));
    add_wall_slab(builder, WallSlab::new(0.0, 5.6, 6.4, 0.8, 0.0, 1.1, dark_stone));
    for side in [1.0, -1.0] {
        let passage_vertex = |builder: &mut MeshBuilder, y: f64, z: f64| {
            builder.add_vertex([side * 2.15, y, z], [-side, 0.0, 0.0], 15.0, dark_stone, [z, y])
        };
        let corners = [
            passage_vertex(builder, 0.0, -0.5),
            passage_vertex(builder, 0.0, 0.7),
            passage_vertex(builder, 5.8, 0.7),
            passage_vertex(builder, 5.8, -0.5),
        ];
        if side < 0.0 {
            builder.add_quad(corners);
        } else {
            builder.add_quad([corners[1], corners[0], corners[3], corners[2]]);
        }
    }
    add_wall_slab(builder, WallSlab::new(0.0, 8.1, front_length + 0.4, 0.6, 0.0, 1.1, dark_stone));
    add_wall_slab(builder, WallSlab::new(0.0, 8.6, 9.4, 10.1, 0.0, 0.3, trim_stone).of(2.0).showing(SlabFaces::SIDES));
    add_window(
        builder,
        0.0,
        9.2,
        4.2,
        8.0,
        0.3,
        WindowStyle {
            arch_rise: 2.1,
            panes: [4.0, 7.0],
            frame_color: dark_stone,
            frame_width: 0.7,
            depth: 0.35,
            segments: 8,
            ..WindowStyle::default()
        },
    );
    add_wall_slab(builder, WallSlab::new(0.0, 14.6, 4.4, 0.5, 0.3, 0.8, dark_stone));
    add_balustrade(builder, -3.0, 3.0, 8.7, 0.95, trim_stone, 0.95, 0.5);
    for side in [1.0, -1.0] {
        add_column(builder, side * 4.0, 8.7, 0.7, 0.42, 6.0, ColumnStyle::plain(trim_stone, 7));
    }
    for side in [1.0, -1.0] {
        for x in [10.4, 12.4] {
            add_column(builder, side * x, 8.7, 1.3, 0.55, 10.0, ColumnStyle::plain(trim_stone, 9));
        }
        add_wall_slab(builder, WallSlab::new(side * 12.6, 8.2, 4.0, 0.55, 0.7, 2.2, dark_stone));
        add_window(
            builder,
            side * 7.7,
            2.6,
            1.3,
            3.4,
            0.7,
            WindowStyle { arch_rise: 0.65, frame_color: dark_stone, panes: [2.0, 4.0], ..WindowStyle::default() },
        );
        add_window(
            builder,
            side * 7.9 + side * 1.0,
            10.0,
            1.3,
            2.8,
            0.7,
            WindowStyle { frame_color: dark_stone, panes: [2.0, 4.0], ..WindowStyle::default() },
        );
        add_window(
            builder,
            side * 8.9,
            15.6,
            1.3,
            1.8,
            0.7,
            WindowStyle { frame_color: dark_stone, panes: [2.0, 3.0], ..WindowStyle::default() },
        );
        builder
            .block(side * 6.3, 0.0, 2.6, 3.2, 1.6, 3.2, 2.0, plinth_stone)
            .block(side * 6.3, 1.6, 2.6, 2.6, 0.7, 2.6, 2.0, trim_stone)
            .lathe(
                side * 6.3,
                2.3,
                2.6,
                &[[1.45, 0.0], [0.95, 15.4], [0.01, 16.8]],
                2.0,
                [190.0, 180.0, 172.0],
                LatheOptions { flat: true, start_angle: PI / 4.0, ..LatheOptions::segments(4) },
            )
            .solid(side * 6.3, 2.6, 3.2, 3.2);
        add_roof_statue(builder, side * 6.3, 3.6, 3.7, 1.7, trim_stone, 1);
        for side2 in [1.0, -1.0] {
            add_medallion(builder, [side * 6.3 + side2 * 0.55, 6.6, 3.55], [0.42, 0.7], Medallion::Oval(trim_stone), 0.3, 7);
        }
        add_medallion(builder, [side * 6.3, 13.9, 3.4], [0.6, 0.85], Medallion::Oval([84.0, 80.0, 68.0]), 0.2, 10);
    }
    add_wall_slab(
        builder,
        WallSlab::new(0.0, 18.7, front_length + 0.6, 1.5, 0.0, 2.1, red_stone).showing(SlabFaces::SIDES | SlabFaces::BOTTOM),
    );
    add_wall_slab(builder, WallSlab::new(0.0, 20.2, front_length + 1.6, 0.6, 0.0, 2.7, dark_stone));
    for i in 0..26 {
        add_wall_slab(
            builder,
            WallSlab::new((i as f64 - 12.5) * 1.0, 19.1, 0.55, 0.6, 2.1, 2.16, [206.0, 168.0, 82.0])
                .of(11.0)
                .showing(SlabFaces::FRONT_ONLY),
        );
    }
    builder
        .block(0.0, 20.8, -3.4, front_length + 0.4, 4.6, 8.4, 15.0, dark_stone)
        .block(0.0, 25.4, -3.4, front_length + 1.4, 0.5, 9.4, 15.0, trim_stone)
        .block(0.0, 25.9, -3.4, 15.0, 0.9, 7.0, 15.0, dark_stone);
    add_pediment(builder, 0.0, 20.8, front_length + 2.0, 5.4, -0.4, 2.9, trim_stone, false);
    add_flat_polygon(builder, Polygon::new(&[[-13.0, 21.3], [13.0, 21.3], [0.0, 25.2]], 2.94, [170.0, 160.0, 150.0]));
    for pose in 0..19 {
        let i = f64::from(pose) - 9.0;
        let statue_height = (1.0 - i.abs() / 10.6) * 2.0;
        add_roof_statue(builder, i * 1.18, 21.3, 3.0, statue_height, [206.0, 198.0, 186.0], pose % 3);
    }
    builder.at(1167.0, 133.0, 18.8);
    builder.lathe(
        0.0,
        18.0,
        0.0,
        &[[5.6, 0.0], [5.6, 3.0], [6.0, 3.2], [6.0, 3.7], [4.0, 4.0], [3.6, 8.0], [4.2, 8.4], [4.0, 9.0]],
        15.0,
        wall_color,
        LatheOptions::segments(16),
    );
    for i in 0..8 {
        builder.column(js::cos(i as f64 * 0.7854) * 4.3, 22.0, js::sin(i as f64 * 0.7854) * 4.3, 0.3, 4.0, 15.0, IVORY_STONE);
    }
    builder
        .lathe(
            0.0,
            27.0,
            0.0,
            &[[3.8, 0.0], [3.0, 1.6], [1.6, 3.0], [1.2, 3.8], [0.95, 4.4], [0.14, 26.0]],
            11.0,
            SPIRE_GOLD,
            LatheOptions::segments(12),
        )
        .cross(0.0, 52.6, 0.0, 1.8);
    for i in 0..6 {
        add_urn(builder, js::cos(i as f64 * 1.0472) * 3.7, 27.0, js::sin(i as f64 * 1.0472) * 3.7, 0.9, SPIRE_GOLD);
    }
}
