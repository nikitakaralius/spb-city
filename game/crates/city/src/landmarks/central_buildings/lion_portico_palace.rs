use super::kit::{DARK_GLASS_COLOR, GRANITE_RED, add_pilasters};
use crate::landmarks::align_to_edge;
use crate::landmarks::facade_kit::{
    FacadeBelt, FacadeSpec, FloorRow, PorticoStyle, WindowOrnament, add_balustrade, add_portico, arch_outline, build_facade,
};
use shared::geometry::{MeshBuilder, Polygon, Rgb, WallSlab, add_flat_polygon, add_wall_slab};
use shared::landmarks::statues::{LionOptions, LionPose, RoofFigure, add_lion, add_roof_figure};
use shared::math::length2;
use std::f64::consts::PI;

/// Жёлтый дворец с портиком, аркадой крыльца и львами.
pub fn add_lion_portico_palace(mesh: &mut MeshBuilder) {
    const FACADE_YELLOW: Rgb = [236.0, 202.0, 120.0];
    const TRIM_WHITE: Rgb = [244.0, 241.0, 230.0];
    let facade_style = FacadeSpec {
        wall_height: 15.6,
        depth: 0.35,
        wall_color: FACADE_YELLOW,
        trim: TRIM_WHITE,
        bay_width: 4.1,
        plinth: Some((0.9, GRANITE_RED)),
        floor_rows: &[
            FloorRow::new(1.4, 1.3, 2.5).arched(0.65),
            FloorRow::new(5.9, 1.4, 3.1).under(WindowOrnament::Pediment),
            FloorRow::new(11.2, 1.2, 1.5),
        ],
        belts: &[
            FacadeBelt::new(4.9, 0.35, 0.25),
            FacadeBelt::new(13.8, 0.35, 0.35),
            FacadeBelt::new(14.6, 0.4, 0.8),
            FacadeBelt::new(15.0, 0.35, 1.1),
        ],
        ..FacadeSpec::default()
    };
    let outline = [
        [-499.2, -446.0],
        [-490.8, -456.6],
        [-489.6, -455.8],
        [-470.8, -479.8],
        [-473.8, -482.2],
        [-459.0, -501.2],
        [-456.2, -498.8],
        [-437.4, -522.8],
        [-438.4, -523.8],
        [-429.0, -536.0],
        [-422.4, -533.0],
        [-422.2, -518.6],
        [-423.8, -518.6],
        [-422.6, -473.2],
        [-421.0, -473.2],
        [-420.4, -449.8],
        [-422.0, -449.8],
        [-420.8, -404.6],
        [-419.2, -404.8],
        [-418.8, -390.4],
        [-423.6, -387.8],
        [-435.8, -397.2],
        [-435.2, -398.2],
        [-451.8, -411.0],
        [-454.8, -407.2],
        [-473.8, -421.8],
        [-470.8, -425.6],
        [-487.6, -438.6],
        [-488.2, -437.6],
        [-499.2, -446.0],
    ];
    for wall in outline.windows(2) {
        let (start, end) = (wall[0], wall[1]);
        let wall_length = length2(end[0] - start[0], end[1] - start[1]);
        if wall_length < 6.0 {
            continue;
        }
        let facade = build_facade(mesh, &[start, end], &facade_style);
        if (wall_length - 23.7).abs() < 1.2 {
            add_pilasters(mesh, &facade, 0.8, 5.3, 8.5, 0.35, TRIM_WHITE, true);
        }
    }
    align_to_edge(mesh, [-454.8, -407.2], [-473.8, -421.8]);
    const PORCH_DEPTH: f64 = 2.0;
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 24.4, 5.6, 0.3, PORCH_DEPTH, FACADE_YELLOW));
    add_wall_slab(mesh, WallSlab::new(0.0, 5.5, 25.0, 0.55, 0.3, PORCH_DEPTH + 0.3, TRIM_WHITE));
    add_wall_slab(mesh, WallSlab::new(0.0, 0.0, 24.6, 1.0, 0.3, PORCH_DEPTH + 0.12, [150.0, 122.0, 112.0]).of(2.0));
    for i in 0..7 {
        let x = (f64::from(i) - 3.0) * 3.35;
        add_flat_polygon(mesh, Polygon::new(&arch_outline(x, 1.0, 2.5, 4.1, 1.25, 6), PORCH_DEPTH + 0.03, [74.0, 64.0, 52.0]));
        add_flat_polygon(
            mesh,
            Polygon::new(&arch_outline(x, 1.3, 1.5, 2.9, 0.7, 6), PORCH_DEPTH + 0.05, DARK_GLASS_COLOR).of(18.0).tiled([2.0, 3.0]),
        );
        for side in [1.0, -1.0] {
            add_wall_slab(mesh, WallSlab::new(x + side * 1.5, 3.6, 0.6, 0.28, PORCH_DEPTH, PORCH_DEPTH + 0.16, TRIM_WHITE));
        }
        add_balustrade(mesh, x - 1.2, x + 1.2, 6.05, PORCH_DEPTH - 0.05, TRIM_WHITE, 0.9, 0.6);
    }
    add_portico(
        mesh,
        0.0,
        23.6,
        8,
        6.05,
        8.3,
        0.5,
        PorticoStyle {
            wall: 0.35,
            projection: 1.2,
            pediment_rise: Some(0.0),
            tympanum: Some(FACADE_YELLOW),
            trim: TRIM_WHITE,
            has_plinth: false,
            roof_depth: 3.0,
            ..PorticoStyle::default()
        },
    );
    add_wall_slab(mesh, WallSlab::new(0.0, 16.4, 12.0, 1.1, -1.6, 2.0, FACADE_YELLOW));
    for side in [1.0, -1.0] {
        add_roof_figure(
            mesh,
            [side * 3.4, 17.5, 1.2],
            1.5,
            15.0,
            TRIM_WHITE,
            RoofFigure { variant: if side > 0.0 { 1 } else { 2 }, ..RoofFigure::default() },
        );
    }
    mesh.block(0.0, 17.2, 1.2, 3.4, 0.5, 0.6, 15.0, TRIM_WHITE).ball(0.0, 18.7, 1.2, [1.25, 1.15, 0.28], 15.0, TRIM_WHITE, 10);
    for side in [1.0, -1.0] {
        mesh.block(side * 3.4, 0.0, PORCH_DEPTH + 2.0, 1.8, 1.5, 3.6, 2.0, [142.0, 96.0, 86.0]).solid(
            side * 3.4,
            PORCH_DEPTH + 2.0,
            1.8,
            3.6,
        );
        add_lion(
            mesh,
            [side * 3.4, 1.5, PORCH_DEPTH + 1.9],
            1.2,
            -PI / 2.0,
            15.0,
            [232.0, 230.0, 222.0],
            LionOptions { pose: LionPose::Standing, ..LionOptions::default() },
        );
        mesh.ball(side * 3.4 + 0.35, 1.9, PORCH_DEPTH + 3.4, [0.36, 0.36, 0.36], 15.0, [232.0, 230.0, 222.0], 9);
    }
}
