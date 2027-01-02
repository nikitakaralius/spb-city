use crate::landmarks::facade_kit::{
    FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, WindowStyle, add_balustrade, add_pediment, add_window, arch_outline, build_facade,
};
use crate::landmarks::{add_flat_roof, align_to_edge, align_to_edge_with_offset};
use shared::geometry::{MeshBuilder, Polygon, WallSlab, add_flat_polygon, add_wall_slab};

use crate::landmarks::famous_buildings::kit::DARK_GLASS;

/// Дворец с портиком, по координатам Аничков, не подтверждено
pub fn build_anichkov_palace(builder: &mut MeshBuilder) {
    let wall_color = [232.0, 206.0, 164.0];
    let white = [238.0, 234.0, 224.0];
    let outline = [
        [1307.8, -710.8],
        [1315.0, -712.6],
        [1313.4, -719.0],
        [1323.6, -721.6],
        [1325.2, -715.0],
        [1351.6, -721.6],
        [1354.6, -708.8],
        [1339.6, -705.2],
        [1344.4, -686.0],
        [1348.6, -668.6],
        [1353.8, -648.0],
        [1368.2, -651.6],
        [1371.4, -639.0],
        [1329.0, -628.4],
        [1325.8, -641.2],
        [1331.8, -642.6],
        [1317.6, -699.6],
        [1311.0, -698.0],
    ];
    let wall_height = 15.6;
    build_facade(
        builder,
        &[&outline[..], &[outline[0]][..]].concat(),
        &FacadeSpec {
            wall_height,
            depth: 0.3,
            wall_color,
            trim: white,
            start_margin: 0.9,
            end_margin: 0.9,
            bay_width: 3.1,
            panes: Some([2.0, 3.0]),
            window_frame_width: 0.26,
            plinth: Some((0.35, [150.0, 142.0, 134.0])),
            floor_rows: &[
                FloorRow::new(0.7, 1.3, 0.8).under(WindowOrnament::WithoutSill),
                FloorRow::new(2.7, 1.35, 2.3),
                FloorRow::new(7.2, 1.45, 2.9).under(WindowOrnament::Shelf),
                FloorRow::new(11.6, 1.3, 1.7),
            ],
            belts: &[
                FacadeBelt::new(1.9, 0.2, 0.15),
                FacadeBelt::new(5.9, 0.35, 0.3),
                FacadeBelt::new(10.8, 0.22, 0.18),
                FacadeBelt::new(13.9, 0.3, 0.25),
                FacadeBelt::new(14.7, 0.4, 0.8),
                FacadeBelt::new(15.1, 0.3, 0.95),
            ],
            ..FacadeSpec::default()
        },
    );
    add_flat_roof(builder, &outline, wall_height, 3.0, [136.0, 140.0, 140.0]);
    for i in 0..outline.len() {
        let wall_length = align_to_edge(builder, outline[i], outline[(i + 1) % outline.len()]);
        if wall_length >= 9.0 {
            add_balustrade(builder, -wall_length / 2.0, wall_length / 2.0, wall_height, 0.1, white, 1.1, 0.6);
            builder.solid(0.0, -4.0, wall_length, 8.0);
        }
    }
    align_to_edge_with_offset(builder, [1344.4, -686.0], [1348.6, -668.6], 5.6);
    builder
        .block(0.0, 0.0, -3.0, 17.0, 7.3, 11.0, 15.0, wall_color)
        .block(0.0, 7.3, -3.0, 17.8, 0.5, 11.8, 15.0, white)
        .block(0.0, 7.8, -3.0, 18.6, 0.35, 12.6, 15.0, white)
        .block(0.0, 8.1, -3.0, 16.2, 6.0, 10.4, 15.0, wall_color)
        .block(0.0, 14.0, -3.0, 17.2, 0.7, 11.4, 15.0, white)
        .block(0.0, 14.7, -3.0, 18.2, 0.35, 12.4, 15.0, white)
        .block(0.0, 15.0, -3.0, 16.4, 0.3, 10.6, 3.0, [136.0, 140.0, 140.0]);
    for x in [-7.6, -2.6, 2.6, 7.6] {
        builder.column(x, 0.3, 3.3, 0.62, 7.0, 15.0, white);
    }
    for i in 0..3 {
        let x = (i as f64 - 1.0) * 5.1;
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.4, 4.0, 6.3, 2.0, 8), 2.56, white));
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.4, 3.3, 5.8, 1.65, 8), 2.6, DARK_GLASS).of(18.0).tiled([4.0, 6.0]));
        add_window(
            builder,
            x,
            8.9,
            3.4,
            4.2,
            2.2,
            WindowStyle { frame_color: white, panes: [3.0, 4.0], frame_width: 0.25, ..WindowStyle::default() },
        );
        for side in [1.0, -1.0] {
            add_wall_slab(builder, WallSlab::new(x + side * 2.35, 8.3, 0.5, 5.7, 2.15, 2.45, white));
        }
    }
    add_wall_slab(builder, WallSlab::new(0.0, 0.4, 1.9, 2.9, 2.5, 2.75, [104.0, 70.0, 44.0]));
    for side in [1.0, -1.0] {
        for z in [-6.0, -1.0] {
            builder.block(side * 8.55, 0.4, z, 0.12, 6.0, 2.6, 18.0, DARK_GLASS).block(
                side * 8.16,
                8.9,
                z,
                0.12,
                4.2,
                2.8,
                18.0,
                DARK_GLASS,
            );
        }
    }
    builder.block(0.0, wall_height - 0.4, -10.6, 18.0, 2.6, 5.0, 15.0, wall_color).block(
        0.0,
        wall_height + 2.2,
        -10.6,
        18.8,
        0.4,
        5.8,
        15.0,
        white,
    );
    add_flat_polygon(builder, Polygon::new(&[[-8.6, wall_height], [8.6, wall_height], [0.0, wall_height + 2.7]], -7.9, wall_color));
    add_pediment(builder, 0.0, wall_height, 18.0, 2.9, -8.2, -7.5, white, false);
    builder.solid(0.0, -1.0, 17.0, 14.0);
}
