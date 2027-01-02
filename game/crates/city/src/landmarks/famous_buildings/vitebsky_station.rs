use std::f64::consts::PI;

use crate::landmarks::facade_kit::{Colonnade, FacadeBelt, FacadeSpec, FloorRow, WindowOrnament, arch_outline, build_facade};
use crate::landmarks::{add_clock_face, align_to_edge, align_to_edge_with_offset};
use shared::geometry::{
    LatheOptions, Medallion, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js;

use crate::landmarks::famous_buildings::kit::{DARK_GLASS, IRON_BLACK};

/// Витебский вокзал: окно, купол, часовая башня
pub fn build_vitebsky_station(builder: &mut MeshBuilder) {
    let wall_color = [212.0, 203.0, 180.0];
    let trim_color = [206.0, 186.0, 158.0];
    let roof_green = [120.0, 146.0, 142.0];
    let dome_green = [164.0, 186.0, 182.0];
    let plinth_color = [120.0, 84.0, 76.0];
    let facade_spec = FacadeSpec {
        wall_height: 15.0,
        depth: 0.35,
        wall_color,
        trim: [222.0, 214.0, 194.0],
        bay_width: 3.2,
        panes: Some([3.0, 6.0]),
        window_frame_width: 0.2,
        plinth: Some((1.2, plinth_color)),
        floor_rows: &[FloorRow::new(1.6, 1.5, 3.1).under(WindowOrnament::Keystone), FloorRow::new(6.8, 1.5, 5.2).arched(0.6)],
        belts: &[
            FacadeBelt::new(5.4, 0.5, 0.2),
            FacadeBelt::new(12.9, 0.35, 0.14),
            FacadeBelt::new(13.7, 0.4, 0.6),
            FacadeBelt::new(14.1, 0.8, 1.1).painted(roof_green),
        ],
        ..FacadeSpec::default()
    };
    let right_wing_line = [
        [748.4, -2083.6],
        [744.2, -2086.8],
        [742.0, -2083.8],
        [736.0, -2088.4],
        [738.4, -2091.4],
        [733.8, -2094.8],
        [736.0, -2097.4],
        [711.8, -2116.6],
    ];
    let left_wing_line = [
        [694.6, -2128.2],
        [690.4, -2131.4],
        [691.0, -2132.2],
        [687.8, -2135.8],
        [685.6, -2140.0],
        [685.2, -2143.6],
        [685.4, -2147.4],
        [686.4, -2151.2],
        [688.4, -2155.0],
    ];
    let front_line = [
        [686.8, -2156.2],
        [691.6, -2162.4],
        [692.6, -2161.6],
        [701.0, -2172.2],
        [700.0, -2173.2],
        [704.6, -2179.0],
        [709.4, -2175.4],
        [713.6, -2181.2],
        [711.8, -2182.8],
        [714.4, -2186.0],
        [716.2, -2184.6],
        [718.4, -2187.4],
        [724.4, -2182.6],
        [723.4, -2181.2],
        [732.8, -2173.8],
        [734.2, -2175.4],
        [742.4, -2169.0],
    ];
    build_facade(builder, &right_wing_line, &facade_spec);
    build_facade(
        builder,
        &left_wing_line[2..],
        &FacadeSpec { colonnade: Some(Colonnade { from: 0.8, to: 23.6, y: 6.2, height: 7.4, radius: 0.34, spacing: 1.9 }), ..facade_spec },
    );
    build_facade(builder, &left_wing_line[0..2], &FacadeSpec { floor_rows: &[], ..facade_spec });
    build_facade(builder, &front_line, &facade_spec);
    {
        let side_wing = build_facade(
            builder,
            &right_wing_line[6..],
            &FacadeSpec { wall_height: 16.2, depth: 0.2, wall_color, floor_rows: &[], ..FacadeSpec::default() },
        );
        for i in 0..12 {
            side_wing.go(builder, 1.4 + i as f64 * 2.55);
            builder.block(0.0, 15.0, 0.2, 0.9, 1.9, 0.7, 15.0, wall_color);
        }
    }
    let front_width = align_to_edge(builder, [707.2, -2110.6], [690.8, -2123.2]);
    builder
        .block(0.0, 0.0, -7.0, front_width, 19.6, 14.6, 15.0, wall_color)
        .block(0.0, 0.0, -7.0, front_width + 0.4, 1.2, 15.0, 2.0, plinth_color)
        .block(0.0, 19.6, -7.0, front_width + 1.6, 0.5, 16.2, 15.0, facade_spec.trim)
        .block(0.0, 20.1, -7.0, front_width + 2.4, 0.7, 17.0, 3.0, roof_green)
        .block(0.0, 20.8, -7.0, front_width - 0.6, 2.6, 13.6, 15.0, wall_color);
    add_wall_slab(builder, WallSlab::new(0.0, 1.2, front_width, 4.4, 0.3, 0.5, trim_color).showing(SlabFaces::SIDES));
    add_wall_slab(builder, WallSlab::new(0.0, 5.6, front_width + 0.4, 0.6, 0.3, 0.8, facade_spec.trim));
    add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 6.8, 12.0, 11.6, 6.0, 14), 0.62, facade_spec.trim));
    add_flat_polygon(builder, Polygon::new(&arch_outline(0.0, 7.0, 10.4, 10.6, 5.2, 14), 0.68, DARK_GLASS).of(18.0).tiled([9.0, 9.0]));
    for x in [-3.5, -1.75, 0.0, 1.75, 3.5] {
        add_wall_slab(
            builder,
            WallSlab::new(x, 7.0, 0.16, 10.6 - (5.2 - (js::pow(5.2, 2.0) - x * x).sqrt()), 0.66, 0.86, [96.0, 100.0, 96.0])
                .of(17.0)
                .showing(SlabFaces::SIDES),
        );
    }
    add_wall_slab(builder, WallSlab::new(0.0, 12.2, 10.4, 0.22, 0.66, 0.88, [96.0, 100.0, 96.0]).of(17.0).showing(SlabFaces::SIDES));
    add_medallion(builder, [0.0, 18.2, 0.7], [1.3, 0.8], Medallion::Oval(facade_spec.trim), 0.4, 8);
    for side in [1.0, -1.0] {
        add_wall_slab(builder, WallSlab::new(side * 8.3, 1.2, 3.6, 18.4, 0.3, 1.3, wall_color));
        add_wall_slab(builder, WallSlab::new(side * 8.3, 5.6, 3.9, 0.6, 1.2, 1.7, facade_spec.trim));
        for x in [7.2, 9.4] {
            add_wall_slab(builder, WallSlab::new(side * x, 14.4, 0.8, 4.0, 1.3, 1.6, facade_spec.trim));
        }
        add_medallion(builder, [side * 8.3, 15.4, 1.3], [0.9, 1.7], Medallion::Oval([196.0, 186.0, 160.0]), 0.4, 8);
        add_wall_slab(builder, WallSlab::new(side * 8.3, 20.1, 4.0, 0.9, 0.3, 2.0, facade_spec.trim));
        builder
            .block(side * 8.3, 20.8, -0.6, 3.8, 4.6, 3.6, 15.0, wall_color)
            .block(side * 8.3, 25.4, -0.6, 4.4, 0.5, 4.2, 15.0, facade_spec.trim)
            .block(side * 8.3, 25.9, -0.6, 2.2, 0.9, 2.2, 15.0, wall_color);
        add_medallion(builder, [side * 8.3, 23.0, 1.2], [1.0, 1.5], Medallion::Oval(facade_spec.trim), 0.35, 8);
    }
    for i in 0..8 {
        let x = (i as f64 - 3.5) * 1.65;
        builder.block(x, 20.8, -0.3, 0.9, 3.2, 1.2, 15.0, wall_color);
        add_flat_polygon(
            builder,
            Polygon::new(&[[x + 0.5, 21.3], [x + 1.15, 21.3], [x + 1.15, 22.9], [x + 0.5, 22.9]], -0.18, [150.0, 130.0, 86.0]),
        );
    }
    add_wall_slab(builder, WallSlab::new(0.0, 23.4, 13.0, 0.4, -0.9, 0.5, facade_spec.trim));
    for door_x in [-4.0, 0.0, 4.0] {
        for i in 0..8 {
            let from_angle = i as f64 / 8.0 * PI;
            let to_angle = (i as f64 + 1.0) / 8.0 * PI;
            let canopy_vertex = |builder: &mut MeshBuilder, angle: f64, z: f64, up: f64| {
                builder.add_vertex(
                    [door_x + js::cos(angle) * 2.0, 4.1 + js::sin(angle) * 0.9, z],
                    [js::cos(angle) * up, up, 0.0],
                    17.0,
                    IRON_BLACK,
                    [z, angle],
                )
            };
            let quad = [
                canopy_vertex(builder, from_angle, 4.0, 1.0),
                canopy_vertex(builder, from_angle, 0.5, 1.0),
                canopy_vertex(builder, to_angle, 0.5, 1.0),
                canopy_vertex(builder, to_angle, 4.0, 1.0),
            ];
            builder.add_quad(quad);
            let quad = [
                canopy_vertex(builder, to_angle, 4.0, -1.0),
                canopy_vertex(builder, to_angle, 0.5, -1.0),
                canopy_vertex(builder, from_angle, 0.5, -1.0),
                canopy_vertex(builder, from_angle, 4.0, -1.0),
            ];
            builder.add_quad(quad);
        }
        add_flat_polygon(builder, Polygon::new(&arch_outline(door_x, 3.9, 4.0, 1.05, 1.0, 6), 4.02, IRON_BLACK).of(17.0));
        add_flat_polygon(builder, Polygon::new(&arch_outline(door_x, 1.2, 2.8, 2.6, 0.0, 6), 0.54, [74.0, 52.0, 40.0]));
        add_flat_polygon(builder, Polygon::new(&arch_outline(door_x, 1.6, 2.3, 2.0, 0.0, 6), 0.6, DARK_GLASS).of(18.0).tiled([2.0, 2.0]));
        for side in [1.0, -1.0] {
            builder.bar([door_x + side * 1.95, 4.0, 3.9], [door_x + side * 1.95, 1.2, 3.7], 0.07, 17.0, IRON_BLACK);
        }
    }
    align_to_edge_with_offset(builder, [707.2, -2110.6], [690.8, -2123.2], -20.0);
    builder.block(0.0, 14.0, 0.0, 25.0, 7.6, 24.0, 15.0, wall_color).block(0.0, 21.6, 0.0, 26.4, 0.6, 25.4, 15.0, facade_spec.trim);
    for side in [0.0, 1.0, 2.0, 3.0] {
        for i in 0..5 {
            let x = (i as f64 - 2.0) * 4.4;
            if side % 2.0 != 0.0 {
                builder.block((side - 2.0) * 12.45, 17.0, x, 0.3, 2.6, 3.2, 18.0, DARK_GLASS);
            } else {
                builder.block(x, 17.0, (side - 1.0) * 12.0, 3.2, 2.6, 0.3, 18.0, DARK_GLASS);
            }
        }
    }
    {
        let mut dome_profile = vec![];
        for i in 0..=8 {
            let angle = i as f64 / 8.0 * 1.1;
            dome_profile.push([js::cos(angle) * 14.6, js::sin(angle) * 12.6]);
        }
        builder.lathe(0.0, 22.2, 0.0, &[[15.2, 0.0], [15.2, 1.0], [14.6, 1.2]], 15.0, dome_green, LatheOptions::segments(32)).lathe(
            0.0,
            23.4,
            0.0,
            &dome_profile,
            3.0,
            roof_green,
            LatheOptions::segments(32),
        );
        for i in 0..16 {
            let angle = i as f64 / 16.0 * 6.2832;
            for k in 0..8 {
                builder.bar(
                    [js::cos(angle) * dome_profile[k][0], 23.45 + dome_profile[k][1], js::sin(angle) * dome_profile[k][0]],
                    [js::cos(angle) * dome_profile[k + 1][0], 23.45 + dome_profile[k + 1][1], js::sin(angle) * dome_profile[k + 1][0]],
                    0.22,
                    17.0,
                    dome_green,
                );
            }
        }
        let dome_top = dome_profile[8];
        builder.lathe(
            0.0,
            23.4 + dome_top[1],
            0.0,
            &[[dome_top[0] + 0.5, 0.0], [dome_top[0] + 0.5, 0.7], [0.1, 0.9]],
            15.0,
            dome_green,
            LatheOptions::segments(24),
        );
        for i in 0..8 {
            let angle = i as f64 * 0.7854;
            builder.block(js::cos(angle) * dome_top[0], 24.0 + dome_top[1], js::sin(angle) * dome_top[0], 1.7, 1.2, 1.7, 17.0, dome_green);
        }
        builder
            .lathe(
                0.0,
                24.0 + dome_top[1],
                0.0,
                &[[1.2, 0.0], [0.6, 1.4], [0.2, 2.2], [0.1, 7.4]],
                17.0,
                IRON_BLACK,
                LatheOptions::segments(8),
            )
            .ball(0.0, 28.0 + dome_top[1], 0.0, [0.45, 0.45, 0.45], 17.0, IRON_BLACK, 8);
    }
    builder.solid(0.0, 20.0, front_width, 1.0);
    align_to_edge_with_offset(builder, [742.0, -2083.8], [736.0, -2088.4], -3.7);
    builder
        .block(0.0, 15.0, 0.0, 7.4, 12.6, 7.4, 15.0, wall_color)
        .block(0.0, 17.6, 0.0, 7.9, 0.5, 7.9, 15.0, facade_spec.trim)
        .block(0.0, 27.6, 0.0, 8.6, 0.5, 8.6, 15.0, facade_spec.trim)
        .block(0.0, 28.1, 0.0, 9.6, 0.5, 9.6, 3.0, roof_green);
    for i in 0..4 {
        align_to_edge_with_offset(builder, [742.0, -2083.8], [736.0, -2088.4], -3.7);
        let point = builder.to_scene(0.0, 0.0);
        builder.at(point[0], -point[1], js::atan2(-4.6, -6.0) / (PI / 180.0) + i as f64 * 90.0);
        add_clock_face(builder, 0.0, 23.6, 3.76, 1.35);
        add_wall_slab(builder, WallSlab::new(0.0, 20.2, 3.0, 1.2, 3.7, 3.9, facade_spec.trim));
        for side in [1.0, -1.0] {
            add_wall_slab(builder, WallSlab::new(side * 3.2, 18.1, 1.1, 9.5, 3.7, 4.0, facade_spec.trim));
            add_medallion(builder, [side * 3.2, 19.4, 4.0], [0.45, 1.0], Medallion::Oval(wall_color), 0.2, 7);
        }
    }
    align_to_edge_with_offset(builder, [742.0, -2083.8], [736.0, -2088.4], -3.7);
    builder.lathe(
        0.0,
        28.6,
        0.0,
        &[[4.6, 0.0], [4.5, 1.2], [4.0, 2.8], [2.8, 4.2], [1.6, 4.7], [1.6, 5.4], [0.4, 5.6], [0.3, 7.0], [0.1, 13.0]],
        3.0,
        dome_green,
        LatheOptions::segments(16),
    );
}
