use crate::landmarks::facade_kit::{FacadeBelt, FacadeSpec, add_balustrade, add_pediment, arch_outline, build_facade};
use crate::landmarks::{add_clock_face, align_to_edge};
use shared::geometry::{MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;

use crate::landmarks::famous_buildings::kit::DARK_GLASS;

/// Гостиный двор: аркады и портик с часами
pub fn build_gostiny_dvor(builder: &mut MeshBuilder) {
    let wall_yellow = [232.0, 196.0, 124.0];
    let shade_yellow = [198.0, 164.0, 104.0];
    let white = [226.0, 220.0, 204.0];
    let wall_height = 13.5;
    let corners = [[1023.8, -556.0], [935.6, -533.8], [936.0, -532.0], [919.2, -527.4], [918.8, -529.6], [828.2, -506.8]];
    let facade_spec =
        FacadeSpec { wall_height, depth: 0.35, wall_color: wall_yellow, trim: white, panes: Some([3.0, 4.0]), ..FacadeSpec::default() };
    let build_wing = |builder: &mut MeshBuilder, line: &[[f64; 2]]| {
        let facade = build_facade(
            builder,
            line,
            &FacadeSpec {
                floor_rows: &[],
                plinth: Some((0.5, [158.0, 148.0, 138.0])),
                belts: &[
                    FacadeBelt::new(6.1, 0.3, 0.12),
                    FacadeBelt::new(6.5, 0.35, 0.3),
                    FacadeBelt::new(11.9, 0.25, 0.12),
                    FacadeBelt::new(12.6, 0.35, 0.5),
                    FacadeBelt::new(12.95, 0.5, 0.8),
                ],
                has_balustrade: true,
                ..facade_spec
            },
        );
        let bay_count = js::round((facade.total_length() - 2.0) / 4.7);
        let bay_width = (facade.total_length() - 2.0) / bay_count;
        for i in 0..bay_count as usize {
            facade.go(builder, 1.0 + (i as f64 + 0.5) * bay_width);
            for [arch_y, arch_height] in [[0.2, 5.3], [6.95, 4.6]] {
                add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, arch_y, 3.3, arch_height, 1.5, 6), 0.42, white));
                add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, arch_y, 2.9, arch_height - 0.2, 1.35, 6), 0.46, shade_yellow));
                add_flat_polygon(
                    builder,
                    Polygon::new(&arch_outline(0.0, arch_y + 0.1, 1.9, arch_height - 1.1, 0.9, 6), 0.5, DARK_GLASS)
                        .of(18.0)
                        .tiled([2.0, 4.0]),
                );
            }
            add_balustrade(builder, -1.4, 1.4, 6.95, 0.62, white, 0.95, 0.55);
            for side in [1.0, -1.0] {
                add_wall_slab(
                    builder,
                    WallSlab::new(side * (bay_width / 2.0 - 0.36), 0.5, 0.42, 5.6, 0.35, 0.6, white).showing(SlabFaces::SIDES),
                );
                add_wall_slab(
                    builder,
                    WallSlab::new(side * (bay_width / 2.0 - 0.36), 6.9, 0.42, 5.0, 0.35, 0.6, white).showing(SlabFaces::SIDES),
                );
            }
        }
    };
    build_wing(builder, &[corners[0], corners[1]]);
    build_wing(builder, &[corners[4], corners[5]]);
    build_wing(builder, &[[824.2, -507.8], [821.6, -509.8], [819.4, -512.8], [662.2, -753.6]]);
    build_wing(builder, &[[1031.2, -578.8], [1035.2, -574.6], [1038.2, -570.4], [1037.2, -564.6], [1029.6, -558.2]]);
    build_wing(builder, &[[755.6, -810.4], [1031.2, -578.8]]);
    let portico_width = align_to_edge(builder, corners[2], corners[3]);
    builder.block(0.0, 0.0, -3.0, portico_width, 14.2, 6.4, 15.0, wall_yellow).block(
        0.0,
        0.0,
        2.2,
        portico_width + 1.0,
        0.6,
        5.0,
        2.0,
        [158.0, 148.0, 138.0],
    );
    for x in [-6.7, -2.4, 2.4, 6.7] {
        builder.column(x, 0.6, 3.2, 0.72, 12.2, 15.0, white);
    }
    for [x, arch_width] in [[-4.5, 2.6], [0.0, 3.0], [4.5, 2.6]] {
        for [y, arch_height] in [[0.6, 5.0], [7.0, 4.8]] {
            add_flat_polygon(
                builder,
                Polygon::new(&arch_outline(x, y, arch_width + 0.4, arch_height, arch_width / 2.0 + 0.2, 6), 0.25, white),
            );
            add_flat_polygon(
                builder,
                Polygon::new(&arch_outline(x, y, arch_width, arch_height - 0.2, arch_width / 2.0, 6), 0.3, shade_yellow),
            );
            add_flat_polygon(
                builder,
                Polygon::new(&arch_outline(x, y, arch_width - 0.9, arch_height - 1.0, arch_width / 2.0 - 0.5, 6), 0.34, DARK_GLASS)
                    .of(18.0)
                    .tiled([2.0, 4.0]),
            );
        }
    }
    builder.block(0.0, 12.8, 1.4, portico_width + 0.4, 1.6, 5.4, 15.0, white).block(
        0.0,
        14.4,
        1.2,
        portico_width + 1.6,
        0.5,
        6.8,
        15.0,
        white,
    );
    builder.pediment(0.0, 14.9, 1.2, portico_width + 1.6, 3.4, 6.8, 15.0, wall_yellow, 0.0);
    add_pediment(builder, 0.0, 14.9, portico_width + 1.8, 3.6, 4.5, 4.9, white, false);
    add_flat_polygon(builder, Polygon::new(&[[-6.6, 15.5], [6.6, 15.5], [0.0, 17.7]], 4.94, wall_yellow));
    add_clock_face(builder, 0.0, 16.35, 4.97, 0.68);
    builder.solid(0.0, 1.5, portico_width, 4.6);
}
