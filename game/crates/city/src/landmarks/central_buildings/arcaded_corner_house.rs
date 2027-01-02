use super::kit::{GRANITE_RED, WROUGHT_IRON_COLOR, add_railing_panel};
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    Colonnade, FacadeBelt, FacadeSpec, FloorRow, PorticoStyle, StripFaces, WindowOrnament, add_portico, build_facade,
};
use shared::geometry::{MeshBuilder, Rgb, SlabFaces, WallSlab, add_wall_slab};
use shared::js::atan2;
use shared::math::length2;
use std::f64::consts::PI;

/// Жёлтый дом с закруглённым углом и двумя портиками.
pub fn add_arcaded_corner_house(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [234.0, 208.0, 136.0];
    const TRIM_WHITE: Rgb = [240.0, 237.0, 226.0];
    let facade_style = FacadeSpec {
        wall_height: 14.1,
        depth: 0.35,
        wall_color: FACADE_YELLOW,
        trim: TRIM_WHITE,
        bay_width: 3.6,
        plinth: Some((0.7, GRANITE_RED)),
        floor_rows: &[
            FloorRow::new(0.9, 2.1, 3.2).arched(1.05),
            FloorRow::new(5.7, 1.3, 2.7).under(WindowOrnament::Shelf),
            FloorRow::new(10.2, 1.2, 1.5),
        ],
        belts: &[
            FacadeBelt::new(4.6, 0.35, 0.25),
            FacadeBelt::new(12.6, 0.35, 0.35),
            FacadeBelt::new(13.3, 0.35, 0.8),
            FacadeBelt::new(13.65, 0.3, 1.05),
        ],
        ..FacadeSpec::default()
    };
    let main_start = [701.6, 341.8];
    let main_end = [779.8, 319.0];
    build_facade(mesh, &[main_start, main_end], &facade_style);
    align_to_edge(mesh, main_start, main_end);
    add_portico(
        mesh,
        -3.0,
        24.5,
        8,
        5.0,
        6.9,
        0.44,
        PorticoStyle {
            wall: 0.35,
            projection: 0.95,
            tympanum: Some(FACADE_YELLOW),
            trim: TRIM_WHITE,
            has_plinth: false,
            roof_depth: 3.0,
            ..PorticoStyle::default()
        },
    );
    add_wall_slab(mesh, WallSlab::new(-3.0, 4.5, 25.4, 0.5, 0.3, 1.7, TRIM_WHITE).showing(SlabFaces::SIDES | SlabFaces::TOP));
    let corner_path = [main_end, [782.6, 319.6], [785.4, 320.6], [787.8, 322.4], [789.4, 325.2], [789.6, 328.0], [789.2, 331.0]];
    let mut corner_length = 0.0;
    for i in 0..6 {
        corner_length += length2(corner_path[i + 1][0] - corner_path[i][0], corner_path[i + 1][1] - corner_path[i][1]);
    }
    let bay_width = corner_length / 5.0;
    build_facade(
        mesh,
        &corner_path,
        &FacadeSpec {
            depth: 0.5,
            bay_width,
            start_margin: 0.0,
            end_margin: 0.0,
            colonnade: Some(Colonnade { from: 0.0, to: corner_length, y: 5.1, height: 7.4, radius: 0.3, spacing: bay_width }),
            ..facade_style
        },
    )
    .strip(mesh, 0.5, 1.6, 4.7, 5.0, TRIM_WHITE, 15.0, StripFaces::ALL);
    for i in 0..6 {
        let segment_length = length2(corner_path[i + 1][0] - corner_path[i][0], corner_path[i + 1][1] - corner_path[i][1]);
        let ux = (corner_path[i + 1][0] - corner_path[i][0]) / segment_length;
        let uz = (corner_path[i + 1][1] - corner_path[i][1]) / segment_length;
        let center_x = (corner_path[i][0] + corner_path[i + 1][0]) / 2.0 + uz * 1.5;
        let center_z = (corner_path[i][1] + corner_path[i + 1][1]) / 2.0 - ux * 1.5;
        mesh.at(center_x, center_z, (atan2(uz, ux) * 180.0) / PI);
        add_railing_panel(mesh, -segment_length * 0.62, segment_length * 0.62, 5.0, 0.0, 0.95, WROUGHT_IRON_COLOR);
    }
    build_facade(mesh, &[[789.2, 331.0], [782.6, 347.6]], &facade_style);
    let side_start = [784.2, 348.4];
    let side_end = [776.0, 369.6];
    build_facade(mesh, &[side_start, side_end], &facade_style);
    align_to_edge(mesh, side_start, side_end);
    add_portico(
        mesh,
        0.0,
        21.6,
        6,
        5.0,
        6.9,
        0.5,
        PorticoStyle {
            wall: 0.35,
            projection: 1.1,
            tympanum: Some(FACADE_YELLOW),
            trim: TRIM_WHITE,
            has_plinth: false,
            roof_depth: 3.0,
            ..PorticoStyle::default()
        },
    );
    add_wall_slab(mesh, WallSlab::new(0.0, 4.5, 22.4, 0.5, 0.3, 1.9, TRIM_WHITE).showing(SlabFaces::SIDES | SlabFaces::TOP));
}
