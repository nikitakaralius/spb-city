use crate::landmarks::align_to_edge_with_offset;
use crate::landmarks::facade_kit::arch_outline;
use shared::geometry::{MeshBuilder, Polygon, Rgb, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::js;

use crate::landmarks::famous_buildings::kit::DARK_GLASS;

const DARK_GRANITE: Rgb = [146.0, 124.0, 116.0];
const LIGHT_GRANITE: Rgb = [188.0, 172.0, 154.0];
const PORTAL_COLOR: Rgb = [92.0, 78.0, 74.0];
const PLINTH_COLOR: Rgb = [126.0, 108.0, 102.0];
const PILASTER_COLOR: Rgb = [178.0, 158.0, 144.0];
const WINDOW_BOTTOM: f64 = 5.6;

struct WingSpec {
    wall_height: f64,
    wall_color: Rgb,
    pier_color: Rgb,
    outset: f64,
    cornice_height: f64,
    extra_depth: f64,
}

const PLAIN_WING: WingSpec = WingSpec {
    wall_height: 30.6,
    wall_color: LIGHT_GRANITE,
    pier_color: LIGHT_GRANITE,
    outset: 0.5,
    cornice_height: 1.6,
    extra_depth: 0.0,
};

/// Большой дом на Литейном: крылья и две башни
pub fn build_bolshoy_dom(builder: &mut MeshBuilder) {
    add_wing(
        builder,
        [1863.4, 1096.0],
        [1861.2, 1062.4],
        WingSpec { wall_height: 30.4, wall_color: DARK_GRANITE, pier_color: PILASTER_COLOR, outset: 0.9, ..PLAIN_WING },
    );
    add_wing(
        builder,
        [1863.7, 1045.0],
        [1863.2, 1011.0],
        WingSpec { wall_height: 30.4, wall_color: DARK_GRANITE, pier_color: PILASTER_COLOR, outset: 0.9, ..PLAIN_WING },
    );
    let center_length = add_wing(
        builder,
        [1861.0, 1062.4],
        [1860.6, 1045.2],
        WingSpec { wall_height: 30.4, wall_color: DARK_GRANITE, pier_color: PILASTER_COLOR, outset: 0.5, extra_depth: 3.0, ..PLAIN_WING },
    );
    for x in [-5.0, 0.0, 5.0] {
        add_wall_slab(builder, WallSlab::new(x, 0.0, 3.0, 5.0, 0.0, 1.0, PORTAL_COLOR).of(2.0));
        add_flat_polygon(builder, Polygon::new(&arch_outline(x, 0.0, 2.1, 4.0, 0.0, 6), 1.04, [58.0, 44.0, 36.0]));
    }
    add_wall_slab(builder, WallSlab::new(0.0, 5.0, center_length + 1.0, 0.6, 0.0, 1.6, DARK_GRANITE));
    for side in [1.0, -1.0] {
        let tower_y = if side > 0.0 { 1103.0 } else { 1004.0 };
        builder.at(1870.0, tower_y, 0.0);
        builder.block(0.0, 0.0, 0.0, 15.2, 36.0, 14.8, 15.0, LIGHT_GRANITE).block(0.0, 0.0, 0.0, 16.2, 5.4, 15.8, 2.0, PLINTH_COLOR);
        builder.at(1870.0, tower_y, 0.0);
        for face in 0..4 {
            builder.at(1870.0, tower_y, face as f64 * 90.0);
            let half_depth = if face % 2 != 0 { 7.6 } else { 7.4 };
            if face == 0 && side > 0.0 || face == 2 && side < 0.0 {
                builder.at(1870.0, tower_y, face as f64 * 90.0);
            }
            for x in [-3.1, 3.1] {
                add_flat_polygon(
                    builder,
                    Polygon {
                        alpha: 191.0,
                        ..Polygon::new(&arch_outline(x, 6.6, 4.2, 26.6, 0.0, 6), half_depth + 0.05, DARK_GLASS).of(18.0).tiled([4.0, 18.0])
                    },
                );
                for i in 0..7 {
                    add_wall_slab(
                        builder,
                        WallSlab::new(x, 9.2 + i as f64 * 3.7, 4.2, 0.8, half_depth, half_depth + 0.2, LIGHT_GRANITE)
                            .showing(SlabFaces::TOP),
                    );
                }
            }
            for x in [-3.2, 3.2] {
                add_flat_polygon(
                    builder,
                    Polygon::new(&arch_outline(x, 1.6, 1.4, 2.4, 0.0, 6), half_depth + 0.54, DARK_GLASS).of(18.0).tiled([2.0, 3.0]),
                );
            }
        }
        let wing_from = if side > 0.0 { [1897.0, 1110.6] } else { [1876.0, 996.0] };
        let wing_to = if side > 0.0 { [1876.6, 1110.6] } else { [1893.4, 996.0] };
        add_wing(
            builder,
            wing_from,
            wing_to,
            WingSpec {
                wall_height: 33.6,
                wall_color: LIGHT_GRANITE,
                pier_color: LIGHT_GRANITE,
                extra_depth: 9.0,
                cornice_height: 4.2,
                ..PLAIN_WING
            },
        );
        for i in 0..4 {
            add_flat_polygon(
                builder,
                Polygon::new(&arch_outline((i as f64 - 1.5) * 4.2, 30.4, 2.2, 1.5, 0.0, 6), 0.8, DARK_GLASS).of(18.0).tiled([2.0, 1.0]),
            );
        }
        if side > 0.0 {
            add_wing(
                builder,
                [1943.6, 1106.0],
                [1897.0, 1106.8],
                WingSpec { wall_height: 30.6, wall_color: LIGHT_GRANITE, pier_color: LIGHT_GRANITE, outset: 0.7, ..PLAIN_WING },
            );
        } else {
            add_wing(
                builder,
                [1893.4, 999.4],
                [1940.4, 998.6],
                WingSpec { wall_height: 30.6, wall_color: LIGHT_GRANITE, pier_color: LIGHT_GRANITE, outset: 0.7, ..PLAIN_WING },
            );
        }
    }
    add_wing(
        builder,
        [1971.4, 1108.0],
        [1943.6, 1108.4],
        WingSpec { wall_height: 30.6, wall_color: LIGHT_GRANITE, pier_color: LIGHT_GRANITE, ..PLAIN_WING },
    );
    add_wing(
        builder,
        [1940.6, 995.2],
        [1968.6, 994.6],
        WingSpec { wall_height: 30.6, wall_color: LIGHT_GRANITE, pier_color: LIGHT_GRANITE, ..PLAIN_WING },
    );
    builder.at(1870.0, 1103.0, 0.0).bar([0.0, 35.8, 0.0], [0.0, 50.0, 0.0], 0.12, 23.0, [80.0, 80.0, 82.0]);
}

/// Крыло: окна сплошной полосой между пилонами. Отдаёт длину.
fn add_wing(builder: &mut MeshBuilder, from: [f64; 2], to: [f64; 2], wing: WingSpec) -> f64 {
    let WingSpec { wall_height, wall_color, pier_color, outset, cornice_height, extra_depth } = wing;
    let wing_length = align_to_edge_with_offset(builder, from, to, outset);
    let bay_count = js::max(1.0, js::round((wing_length - 0.6) / 3.3));
    let bay_step = (wing_length - 0.6) / bay_count;
    add_wall_slab(
        builder,
        WallSlab::new(
            0.0,
            0.0,
            wing_length + (if extra_depth != 0.0 { 0.4 } else { 0.0 }),
            wall_height,
            -outset - 0.3 - extra_depth,
            0.0,
            wall_color,
        )
        .showing(SlabFaces::SIDES | SlabFaces::TOP),
    );
    add_flat_polygon(
        builder,
        Polygon {
            alpha: 191.0,
            ..Polygon::new(
                &[
                    [-wing_length / 2.0 + 0.3, WINDOW_BOTTOM],
                    [wing_length / 2.0 - 0.3, WINDOW_BOTTOM],
                    [wing_length / 2.0 - 0.3, wall_height - cornice_height],
                    [-wing_length / 2.0 + 0.3, wall_height - cornice_height],
                ],
                0.04,
                DARK_GLASS,
            )
            .of(18.0)
            .tiled([bay_count * 2.0, js::round((wall_height - WINDOW_BOTTOM) / 1.7)])
        },
    );
    for i in 0..=bay_count as usize {
        add_wall_slab(
            builder,
            WallSlab::new(
                (i as f64 - bay_count / 2.0) * bay_step,
                WINDOW_BOTTOM,
                if i % bay_count as usize != 0 { bay_step * 0.42 } else { bay_step * 0.5 },
                wall_height - cornice_height - WINDOW_BOTTOM,
                0.0,
                0.55,
                pier_color,
            )
            .showing(SlabFaces::SIDES),
        );
    }
    let mut y = WINDOW_BOTTOM + 2.5;
    while y < wall_height - cornice_height - 1.0 {
        add_wall_slab(builder, WallSlab::new(0.0, y, wing_length - 0.6, 1.05, 0.0, 0.2, wall_color).showing(SlabFaces::TOP));
        y += 3.5;
    }
    add_wall_slab(builder, WallSlab::new(0.0, wall_height - cornice_height, wing_length + 0.3, cornice_height, 0.0, 0.75, wall_color));
    add_wall_slab(builder, WallSlab::new(0.0, 0.0, wing_length + 0.4, WINDOW_BOTTOM, 0.0, 0.8, PLINTH_COLOR).of(2.0));
    for i in 0..bay_count as usize {
        add_flat_polygon(
            builder,
            Polygon::new(&arch_outline((i as f64 + 0.5 - bay_count / 2.0) * bay_step, 1.6, 1.25, 2.4, 0.0, 6), 0.84, DARK_GLASS)
                .of(18.0)
                .tiled([2.0, 3.0]),
        );
    }
    wing_length
}
