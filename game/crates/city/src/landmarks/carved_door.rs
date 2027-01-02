//! Двустворчатая резная дверь: одна на Биржу и на Исаакий.

use shared::geometry::{MeshBuilder, Rgb, SlabFaces, WallSlab, add_wall_slab};
use shared::landmarks::statues::{RoofFigure, add_roof_figure};

/// Двустворчатая резная дверь с наличником.
#[allow(clippy::too_many_arguments)]
pub fn add_carved_door(
    builder: &mut MeshBuilder,
    x: f64,
    y: f64,
    door_width: f64,
    door_height: f64,
    z: f64,
    panel_rows: u32,
    frame_color: Rgb,
) {
    const WOOD_COLOR: Rgb = [92.0, 80.0, 56.0];
    const SHADOW_COLOR: Rgb = [70.0, 62.0, 46.0];
    let frame_width = door_width * 0.09;
    for side in [1.0, -1.0] {
        add_wall_slab(
            builder,
            WallSlab::new(
                x + side * (door_width / 2.0 + frame_width / 2.0),
                y,
                frame_width,
                door_height + frame_width,
                z,
                z + 0.42,
                frame_color,
            ),
        );
    }
    add_wall_slab(builder, WallSlab::new(x, y + door_height, door_width, frame_width, z, z + 0.42, frame_color));
    add_wall_slab(
        builder,
        WallSlab::new(x, y + door_height + frame_width, door_width + frame_width * 3.2, frame_width * 0.8, z, z + 0.75, frame_color),
    );
    add_wall_slab(builder, WallSlab::new(x, y, door_width, door_height, z, z + 0.06, SHADOW_COLOR).of(23.0).showing(SlabFaces::FRONT_ONLY));
    for side in [1.0, -1.0] {
        let leaf_x = x + (side * door_width) / 4.0;
        let leaf_width = door_width / 2.0 - 0.06;
        for stile_side in [1.0, -1.0] {
            add_wall_slab(
                builder,
                WallSlab::new(
                    leaf_x + stile_side * (leaf_width / 2.0 - leaf_width * 0.06),
                    y,
                    leaf_width * 0.12,
                    door_height,
                    z,
                    z + 0.2,
                    WOOD_COLOR,
                )
                .of(23.0),
            );
        }
        for i in 0..=panel_rows {
            add_wall_slab(
                builder,
                WallSlab::new(
                    leaf_x,
                    y + (f64::from(i) * (door_height - leaf_width * 0.12)) / f64::from(panel_rows),
                    leaf_width * 0.76,
                    leaf_width * 0.12,
                    z,
                    z + 0.2,
                    WOOD_COLOR,
                )
                .of(23.0)
                .showing(SlabFaces::TOP | SlabFaces::BOTTOM),
            );
        }
        for i in 0..panel_rows {
            let row_height = door_height / f64::from(panel_rows);
            let row_y = y + f64::from(i) * row_height + leaf_width * 0.12;
            if row_height > leaf_width * 1.05 {
                add_roof_figure(
                    builder,
                    [leaf_x, row_y + 0.05, z + 0.1],
                    (row_height - leaf_width * 0.2) / 1.95,
                    23.0,
                    WOOD_COLOR,
                    RoofFigure {
                        variant: (f64::from(i) + (if side > 0.0 { 1.0 } else { 0.0 })) as u32,
                        is_low_detail: Some(true),
                        ..RoofFigure::default()
                    },
                );
            } else {
                add_wall_slab(
                    builder,
                    WallSlab::new(leaf_x, row_y + row_height * 0.14, leaf_width * 0.5, row_height * 0.5, z, z + 0.13, WOOD_COLOR).of(23.0),
                );
                builder.ball(
                    leaf_x,
                    row_y + row_height * 0.38,
                    z + 0.13,
                    [leaf_width * 0.14, leaf_width * 0.14, 0.09],
                    23.0,
                    WOOD_COLOR,
                    8,
                );
            }
        }
        builder.ball(x + side * door_width * 0.045, y + door_height * 0.34, z + 0.27, [0.09, 0.13, 0.07], 23.0, [170.0, 140.0, 80.0], 7);
    }
}
