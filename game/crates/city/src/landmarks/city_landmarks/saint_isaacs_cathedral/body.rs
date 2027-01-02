use crate::landmarks::city_landmarks::kit::{PEDESTAL_GRANITE, add_man};
use crate::landmarks::city_landmarks::saint_isaacs_cathedral::colors::{ISAAC_BRONZE, ISAAC_PLINTH, ISAAC_STONE};
use crate::landmarks::facade_kit::{ColumnStyle, WindowStyle, add_column, add_pediment, add_window};
use shared::geometry::{LatheOptions, MeshBuilder, WallSlab, add_wall_slab};
use shared::landmarks::statues::{ArmPose, FigureOptions, add_statue};

/// Ступени, стены и аттик
pub fn add_body(mesh: &mut MeshBuilder) {
    let isaac_body_height = 30.0;
    mesh.block(0.0, 0.0, 0.0, 100.0, 1.6, 88.0, 2.0, PEDESTAL_GRANITE);
    for i in (0..4).map(f64::from) {
        mesh.block(0.0, 0.1 + i * 0.4, 0.0, 104.0 - i * 1.0, 0.4, 92.0 - i * 1.0, 2.0, PEDESTAL_GRANITE);
    }
    mesh.block(0.0, 1.6, 0.0, 78.0, isaac_body_height, 50.0, 2.0, ISAAC_STONE)
        .block(0.0, 1.6, 0.0, 78.8, 2.6, 50.8, 2.0, ISAAC_PLINTH)
        .block(0.0, 24.4, 0.0, 79.0, 1.0, 51.0, 15.0, ISAAC_PLINTH)
        .block(0.0, 27.6, 0.0, 80.2, 0.7, 52.2, 15.0, ISAAC_PLINTH)
        .block(0.0, 28.3, 0.0, 81.4, 0.8, 53.4, 15.0, ISAAC_PLINTH)
        .block(0.0, 1.6 + isaac_body_height, 0.0, 70.0, 9.4, 42.0, 2.0, ISAAC_STONE)
        .block(0.0, 32.0, 0.0, 71.0, 1.0, 43.0, 15.0, ISAAC_PLINTH)
        .block(0.0, 39.9, 0.0, 71.4, 0.6, 43.4, 15.0, ISAAC_PLINTH)
        .block(0.0, 40.5, 0.0, 72.6, 0.8, 44.6, 15.0, ISAAC_PLINTH);
}

/// Окна, пилястры и угловые ангелы по бокам от портика
pub fn add_facade_sides(mesh: &mut MeshBuilder) {
    for side in [1.0, -1.0] {
        add_window(
            mesh,
            side * 30.6,
            6.2,
            3.6,
            9.4,
            25.0,
            WindowStyle {
                arch_rise: 1.8,
                panes: [4.0, 8.0],
                frame_color: ISAAC_PLINTH,
                frame_width: 0.5,
                depth: 0.3,
                segments: 6,
                ..WindowStyle::default()
            },
        );
        for column_side in [1.0, -1.0] {
            add_column(mesh, side * 30.6 + column_side * 2.9, 5.2, 25.5, 0.42, 10.8, ColumnStyle::plain(ISAAC_PLINTH, 6));
        }
        add_wall_slab(mesh, WallSlab::new(side * 30.6, 16.0, 8.0, 0.9, 25.0, 26.4, ISAAC_PLINTH));
        add_pediment(mesh, side * 30.6, 16.9, 8.6, 2.0, 25.0, 26.5, ISAAC_PLINTH, false);
        add_wall_slab(mesh, WallSlab::new(side * 30.6, 4.2, 7.6, 1.0, 25.0, 26.2, ISAAC_PLINTH));
        add_wall_slab(mesh, WallSlab::new(side * 30.6, 20.4, 6.0, 2.6, 25.0, 25.15, ISAAC_PLINTH));
        for pilaster_x in [23.8, 26.0, 35.4, 37.8] {
            add_wall_slab(mesh, WallSlab::new(side * pilaster_x, 4.2, 1.7, 17.6, 25.0, 25.4, ISAAC_PLINTH));
            add_wall_slab(mesh, WallSlab::new(side * pilaster_x, 21.8, 2.0, 2.4, 25.0, 25.65, ISAAC_BRONZE));
        }
        for shaft_x in [24.4, 31.4] {
            add_wall_slab(mesh, WallSlab::new(side * shaft_x, 33.0, 1.7, 6.9, 21.0, 21.3, ISAAC_PLINTH));
        }
        mesh.block(side * 33.4, 41.3, 19.6, 3.4, 1.4, 3.4, 2.0, ISAAC_STONE);
        add_statue(
            mesh,
            [side * 33.4 - 1.0, 42.7, 19.6],
            1.9,
            if side > 0.0 { 0.6 } else { 2.5 },
            23.0,
            ISAAC_BRONZE,
            FigureOptions { right_arm: ArmPose::Forward, has_wings: true, has_robe: true, ..FigureOptions::default() },
        );
        add_statue(
            mesh,
            [side * 33.4 + 1.2, 42.7, 19.6],
            1.9,
            if side > 0.0 { 0.6 } else { 2.5 },
            23.0,
            ISAAC_BRONZE,
            FigureOptions { has_wings: true, has_robe: true, ..FigureOptions::default() },
        );
        mesh.lathe(
            side * 33.4,
            42.7,
            21.0,
            &[[0.5, 0.0], [0.2, 0.5], [0.2, 2.6], [0.7, 3.2], [0.1, 4.0]],
            23.0,
            ISAAC_BRONZE,
            LatheOptions::segments(7),
        );
        for statue_x in [21.6, 38.6] {
            mesh.block(side * statue_x, 29.1, 25.6, 1.8, 1.2, 1.8, 2.0, ISAAC_STONE);
            add_man(mesh, [side * statue_x, 30.3, 25.6], 2.3, 23.0, ISAAC_BRONZE);
        }
    }
}
