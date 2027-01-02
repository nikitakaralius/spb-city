use super::kit::GRANITE_RED;
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    Colonnade, FacadeBelt, FacadeSpec, FloorRow, StripFaces, WindowBay, WindowOrnament, WindowStyle, add_balustrade, add_roof_statue,
    add_window, arch_outline, build_facade,
};
use shared::geometry::{MeshBuilder, Polygon, Rgb, WallSlab, add_flat_polygon, add_wall_slab};
use shared::math::length2;

/// Российская национальная библиотека с закруглённым углом и колоннадой.
pub fn add_national_library(mesh: &mut MeshBuilder) {
    const FACADE_GREY: Rgb = [206.0, 209.0, 214.0];
    const TRIM_WHITE: Rgb = [236.0, 236.0, 232.0];
    const STATUE_STONE: Rgb = [196.0, 196.0, 190.0];
    let facade_style = FacadeSpec {
        wall_height: 16.2,
        depth: 0.35,
        wall_color: FACADE_GREY,
        trim: TRIM_WHITE,
        plinth: Some((0.8, GRANITE_RED)),
        floor_rows: &[
            FloorRow::new(1.2, 1.7, 3.6).arched(0.85),
            FloorRow::new(7.2, 1.5, 3.0).under(WindowOrnament::Pediment),
            FloorRow::new(12.0, 1.3, 1.4),
        ],
        belts: &[
            FacadeBelt::new(5.9, 0.35, 0.25),
            FacadeBelt::new(14.0, 0.3, 0.25),
            FacadeBelt::new(14.5, 0.35, 0.9),
            FacadeBelt::new(14.85, 0.3, 1.15),
        ],
        ..FacadeSpec::default()
    };
    let corner_start = [1134.8, -567.2];
    let mut corner_path = Vec::new();
    build_facade(mesh, &[corner_start, [1124.6, -564.6]], &FacadeSpec { bay_width: 9.0, wall_height: 17.2, ..facade_style });
    build_facade(mesh, &[[1124.4, -565.6], [1115.8, -563.6], [1107.2, -561.4]], &FacadeSpec { bay_width: 4.3, ..facade_style });
    build_facade(mesh, &[[1083.6, -566.4], [1070.0, -578.2]], &FacadeSpec { bay_width: 4.4, ..facade_style });
    build_facade(
        mesh,
        &[[1069.2, -577.4], [1057.2, -587.8]],
        &FacadeSpec { wall_height: 17.2, bay_width: 7.6, skip: Some(&|bay: WindowBay| bay.index == 1), ..facade_style },
    );
    align_to_edge(mesh, [1069.2, -577.4], [1057.2, -587.8]);
    add_flat_polygon(mesh, Polygon::new(&arch_outline(3.9, 0.1, 3.0, 4.8, 1.2, 6), 0.4, [44.0, 42.0, 42.0]));
    add_window(
        mesh,
        3.9,
        7.6,
        3.0,
        5.0,
        0.35,
        WindowStyle { arch_rise: 1.5, frame_color: TRIM_WHITE, panes: [4.0, 5.0], ..WindowStyle::default() },
    );
    for i in 0..=10 {
        let t = f64::from(i) / 10.0;
        let start_weight = (1.0 - t) * (1.0 - t);
        let control_weight = 2.0 * t * (1.0 - t);
        let end_weight = t * t;
        corner_path.push([
            1107.4 * start_weight + 1093.2 * control_weight + 1082.8 * end_weight,
            -560.2 * start_weight - 556.7 * control_weight - 565.6 * end_weight,
        ]);
    }
    let mut corner_length = 0.0;
    for i in 0..10 {
        corner_length += length2(corner_path[i + 1][0] - corner_path[i][0], corner_path[i + 1][1] - corner_path[i][1]);
    }
    let column_step = (corner_length - 1.6) / 5.0;
    let corner_facade = build_facade(
        mesh,
        &corner_path,
        &FacadeSpec {
            wall_height: 18.2,
            bay_width: column_step,
            start_margin: 0.8,
            end_margin: 0.8,
            floor_rows: &[
                FloorRow::new(1.2, 2.0, 3.7).arched(1.0),
                FloorRow::new(7.3, 2.1, 4.2).arched(1.05),
                FloorRow::new(12.2, 1.4, 1.4),
            ],
            belts: &[
                FacadeBelt::new(5.9, 0.4, 0.9),
                FacadeBelt::new(14.0, 0.4, 1.0),
                FacadeBelt::new(14.5, 0.35, 1.5),
                FacadeBelt::new(14.85, 0.3, 1.8),
            ],
            colonnade: Some(Colonnade { from: 0.8, to: corner_length - 0.8, y: 6.3, height: 7.7, radius: 0.46, spacing: column_step }),
            ..facade_style
        },
    );
    for i in 0..5 {
        corner_facade.go(mesh, 0.8 + column_step * (f64::from(i) + 0.5));
        add_balustrade(mesh, -column_step / 2.0 + 0.6, column_step / 2.0 - 0.6, 6.3, 0.75, TRIM_WHITE, 0.95, 0.6);
    }
    for (word, share) in [("РОССИЙСКАЯ", 0.23), ("НАЦИОНАЛЬНАЯ", 0.5), ("БИБЛИОТЕКА", 0.77)] {
        corner_facade.go(mesh, corner_length * share);
        mesh.inscription(word, [0.0, 16.3, 0.42], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 0.7, 17.0, [70.0, 72.0, 74.0]);
    }
    let long_path = [[1104.2, -687.0], corner_start];
    let long_length = length2(30.6, 119.8);
    let bay_width = (long_length - 0.8) / 27.0;
    let long_facade = build_facade(
        mesh,
        &long_path,
        &FacadeSpec {
            bay_width,
            skip: None,
            colonnade: Some(Colonnade {
                from: 0.4 + 5.0 * bay_width,
                to: 0.4 + 22.0 * bay_width,
                y: 6.3,
                height: 7.7,
                radius: 0.5,
                spacing: bay_width,
            }),
            ..facade_style
        },
    );
    long_facade.strip(mesh, -0.4, 0.75, 16.2, 16.6, TRIM_WHITE, 15.0, StripFaces::ALL);
    for i in 5..22 {
        long_facade.go(mesh, 0.4 + bay_width * (f64::from(i) + 0.5));
        if i & 1 == 1 {
            mesh.block(0.0, 6.3, 0.75, 1.3, 0.6, 0.8, 15.0, TRIM_WHITE);
            add_roof_statue(mesh, 0.0, 6.9, 0.8, 1.45, STATUE_STONE, i % 4);
        } else {
            add_balustrade(mesh, -bay_width / 2.0 + 0.6, bay_width / 2.0 - 0.6, 6.3, 0.75, TRIM_WHITE, 0.95, 0.7);
        }
    }
    long_facade.go(mesh, long_length / 2.0);
    add_wall_slab(mesh, WallSlab::new(0.0, 16.2, 30.0, 1.9, -2.0, 0.5, FACADE_GREY));
    add_wall_slab(mesh, WallSlab::new(0.0, 18.1, 30.6, 0.35, -2.0, 0.8, TRIM_WHITE));
    mesh.block(0.0, 18.4, -0.5, 3.0, 0.8, 1.8, 15.0, TRIM_WHITE);
    add_roof_statue(mesh, 0.0, 19.2, -0.4, 2.0, STATUE_STONE, 2);
}
