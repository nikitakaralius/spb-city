use super::kit::SHOP_GLASS;
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    ColumnStyle, FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, WindowStyle, add_balustrade, add_column, add_roof_statue, add_window,
    arch_outline, build_facade,
};
use shared::geometry::{Medallion, MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

const COLONNADE_STONE: Rgb = [222.0, 218.0, 206.0];
/// Вероятно Александринский театр: лоджия из шести колонн.
pub fn build_alexandrinsky_theatre(builder: &mut MeshBuilder) {
    const YELLOW: Rgb = [224.0, 178.0, 96.0];
    let outline = [
        [1124.6, -766.2],
        [1119.6, -787.6],
        [1113.0, -786.0],
        [1105.6, -817.4],
        [1112.0, -818.8],
        [1106.8, -841.0],
        [1148.2, -851.0],
        [1153.6, -828.8],
        [1160.2, -830.4],
        [1167.6, -799.0],
        [1161.0, -797.4],
        [1166.2, -776.2],
    ];
    build_facade(
        builder,
        &outline,
        &FacadeSpec {
            wall_height: 21.0,
            depth: 0.25,
            wall_color: YELLOW,
            trim: COLONNADE_STONE,
            bay_width: 4.1,
            panes: Some([3.0, 5.0]),
            plinth: Some((0.9, [170.0, 164.0, 154.0])),
            floor_rows: &[
                FloorRow::new(1.3, 1.5, 2.9).under(WindowOrnament::Keystone),
                FloorRow::new(7.2, 1.6, 3.8).arched(0.8),
                FloorRow::new(13.4, 1.3, 1.7),
            ],
            belts: &[
                FacadeBelt::new(5.5, 0.45, 0.2),
                FacadeBelt::new(17.4, 0.5, 0.12),
                FacadeBelt::new(19.6, 0.5, 0.5),
                FacadeBelt::new(20.1, 0.9, 0.95),
            ],
            ..FacadeSpec::default()
        },
    );
    let front_length = align_to_edge(builder, outline[11], outline[0]);
    add_wall_slab(builder, WallSlab::new(0.0, 0.0, front_length, 0.9, 0.0, 4.4, [170.0, 164.0, 154.0]).of(2.0));
    add_wall_slab(builder, WallSlab::new(0.0, 0.9, front_length, 4.6, 0.0, 4.2, YELLOW));
    for i in 1..6 {
        add_wall_slab(
            builder,
            WallSlab::new(0.0, 0.9 + f64::from(i) * 0.77, front_length + 0.02, 0.07, 4.1, 4.23, [196.0, 152.0, 78.0])
                .showing(SlabFaces::SIDES),
        );
    }
    add_wall_slab(builder, WallSlab::new(0.0, 5.5, front_length + 0.5, 0.45, 0.0, 4.5, COLONNADE_STONE));
    for x in [-17.6, -8.1, 0.0, 8.1, 17.6] {
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.2, 2.1, 3.9, 0.0, 6), 4.36, COLONNADE_STONE));
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.2, 1.5, 3.5, 0.0, 6), 4.4, [150.0, 96.0, 44.0]));
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 2.8, 1.4, 0.9, 0.0, 6), 4.43, SHOP_GLASS).of(18.0).tiled([3.0, 2.0]));
        add_medallion(builder, [x, 4.75, 4.3], [0.35, 0.45], Medallion::Oval(COLONNADE_STONE), 0.25, 7);
    }
    add_wall_slab(builder, WallSlab::new(0.0, 5.95, 27.8, 12.0, 0.0, 0.1, YELLOW));
    for i in -3..=3 {
        add_window(
            builder,
            f64::from(i) * 4.0,
            6.3,
            1.5,
            3.6,
            0.1,
            WindowStyle { arch_rise: 0.75, frame_color: COLONNADE_STONE, panes: [2.0, 4.0], ..WindowStyle::default() },
        );
        add_window(
            builder,
            f64::from(i) * 4.0,
            12.6,
            1.2,
            1.5,
            0.1,
            WindowStyle { frame_color: COLONNADE_STONE, panes: [2.0, 2.0], ..WindowStyle::default() },
        );
        if i < 3 {
            add_wall_slab(builder, WallSlab::new(f64::from(i) * 4.0 + 2.0, 5.95, 0.8, 9.6, 0.1, 0.3, COLONNADE_STONE));
        }
    }
    add_wall_slab(builder, WallSlab::new(0.0, 15.6, 27.8, 1.3, 0.1, 0.26, [206.0, 202.0, 190.0]));
    for side in [1.0, -1.0] {
        let x = side * 17.6;
        add_wall_slab(builder, WallSlab::new(x, 5.95, 7.4, 12.5, 0.0, 4.2, YELLOW));
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 7.2, 2.7, 5.4, 1.35, 6), 4.25, COLONNADE_STONE));
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 7.4, 2.3, 5.0, 1.15, 6), 4.28, [186.0, 182.0, 172.0]));
        add_roof_statue(builder, x, 7.4, 4.6, 2.6, COLONNADE_STONE, u32::from(side > 0.0));
        add_wall_slab(builder, WallSlab::new(x, 15.6, 7.5, 1.7, 4.2, 4.34, COLONNADE_STONE).showing(SlabFaces::SIDES));
        for i in -1..=1 {
            add_medallion(builder, [x + f64::from(i) * 2.3, 16.4, 4.34], [0.8, 0.6], Medallion::Oval([196.0, 192.0, 180.0]), 0.2, 14);
        }
        add_wall_slab(builder, WallSlab::new(x, 21.4, 7.2, 2.1, 0.0, 3.6, YELLOW));
        add_wall_slab(builder, WallSlab::new(x, 23.5, 7.8, 0.35, 0.0, 4.0, COLONNADE_STONE));
    }
    for i in 0..6 {
        add_column_shaft(
            builder,
            [(f64::from(i) - 2.5) * 4.06, 5.95, 3.3],
            0.66,
            11.6,
            15.0,
            COLONNADE_STONE,
            ColumnShaft { is_fluted: true, ..ColumnShaft::default() },
        );
    }
    for side in [1.0, -1.0] {
        add_column(builder, side * 13.4, 5.95, 3.1, 0.6, 11.6, ColumnStyle::plain(COLONNADE_STONE, 8));
    }
    for i in -3..=3 {
        add_balustrade(builder, f64::from(i) * 4.06 - 1.35, f64::from(i) * 4.06 + 1.35, 5.95, 3.5, COLONNADE_STONE, 1.0, 0.5);
    }
    add_wall_slab(builder, WallSlab::new(0.0, 17.55, 28.0, 0.95, 0.0, 4.1, COLONNADE_STONE));
    add_wall_slab(builder, WallSlab::new(0.0, 18.5, front_length + 0.2, 1.1, 0.0, 4.3, YELLOW));
    add_wall_slab(builder, WallSlab::new(0.0, 19.6, front_length + 1.0, 0.5, 0.0, 4.8, COLONNADE_STONE));
    for i in 0..54 {
        add_wall_slab(
            builder,
            WallSlab::new((f64::from(i) - 26.5) * 0.82, 20.1, 0.4, 0.4, 4.3, 5.5, COLONNADE_STONE)
                .showing(SlabFaces::SIDES | SlabFaces::TOP),
        );
    }
    add_wall_slab(builder, WallSlab::new(0.0, 20.5, front_length + 3.0, 0.7, 0.0, 6.0, COLONNADE_STONE));
    add_wall_slab(builder, WallSlab::new(0.0, 21.2, front_length + 3.2, 0.16, 0.0, 6.1, [70.0, 92.0, 84.0]).of(17.0));
    add_wall_slab(builder, WallSlab::new(0.0, 21.4, 28.0, 1.9, 0.0, 3.2, YELLOW));
    add_wall_slab(builder, WallSlab::new(0.0, 23.3, 28.6, 0.3, 0.0, 3.5, COLONNADE_STONE));
    add_wall_slab(builder, WallSlab::new(0.0, 21.4, 14.4, 2.8, 0.0, 3.6, YELLOW));
    add_wall_slab(builder, WallSlab::new(0.0, 24.2, 15.2, 0.35, 0.0, 4.0, COLONNADE_STONE));
    add_medallion(builder, [0.0, 22.8, 3.6], [1.15, 1.15], Medallion::Oval(COLONNADE_STONE), 0.12, 14);
    add_medallion(builder, [0.0, 22.8, 3.7], [0.7, 0.75], Medallion::Oval([204.0, 166.0, 96.0]), 0.16, 10);
    for side in [1.0, -1.0] {
        add_roof_statue(builder, side * 3.4, 21.5, 3.8, 1.5, COLONNADE_STONE, u32::from(side > 0.0));
        let vertex = |builder: &mut MeshBuilder, vx: f64, vy: f64| {
            builder.add_vertex([vx, vy, 3.72], [0.0, 0.0, 1.0], 15.0, COLONNADE_STONE, [vx, vy])
        };
        let quad = [
            vertex(builder, side * 3.6, 22.6),
            vertex(builder, side * 6.6, 22.2),
            vertex(builder, side * 6.2, 23.7),
            vertex(builder, side * 3.7, 23.4),
        ];
        if side > 0.0 {
            builder.add_quad(quad);
        } else {
            builder.add_quad([quad[1], quad[0], quad[3], quad[2]]);
        }
    }
    builder
        .block(0.0, 21.0, -9.5, 28.0, 6.2, 16.0, 15.0, YELLOW)
        .block(0.0, 27.2, -9.5, 29.0, 0.5, 17.0, 15.0, COLONNADE_STONE)
        .block(0.0, 27.7, -9.5, 30.6, 0.6, 18.6, 15.0, COLONNADE_STONE)
        .block(0.0, 28.3, -9.5, 28.0, 0.4, 16.0, 15.0, YELLOW);
    add_balustrade(builder, -13.8, 13.8, 28.7, -1.8, COLONNADE_STONE, 1.1, 0.7);
    for i in 0..8 {
        add_wall_slab(builder, WallSlab::new((f64::from(i) - 3.5) * 4.0, 28.7, 0.8, 1.2, -2.2, -1.4, YELLOW));
    }
    add_wall_slab(builder, WallSlab::new(0.0, 25.0, 28.1, 0.3, -1.5, -1.38, COLONNADE_STONE));
    builder.solid(0.0, 2.0, front_length, 4.4);
}
