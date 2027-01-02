use crate::landmarks::carved_door::add_carved_door;
use crate::landmarks::city_landmarks::kit::add_man;
use crate::landmarks::city_landmarks::saint_isaacs_cathedral::colors::{ISAAC_BRONZE, ISAAC_PLINTH, ISAAC_RED_GRANITE, ISAAC_STONE};
use crate::landmarks::facade_kit::add_pediment;
use crate::landmarks::facade_kit::add_roof_statue;
use shared::geometry::{MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_wall_slab};
use shared::landmarks::statues::{ColumnShaft, add_column_shaft};

/// Колонна из красного гранита с бронзовой капителью
fn add_granite_column(mesh: &mut MeshBuilder, x: f64, z: f64) {
    add_column_shaft(
        mesh,
        [x, 1.6, z],
        1.0,
        17.4,
        16.0,
        ISAAC_RED_GRANITE,
        ColumnShaft {
            capital_height: Some(2.5),
            base: Some((23.0, ISAAC_BRONZE)),
            capital: Some((23.0, ISAAC_BRONZE)),
            ..ColumnShaft::default()
        },
    );
}

/// Большой портик: шестнадцать колонн, фронтон с фигурами и двери
pub fn add_main_portico(mesh: &mut MeshBuilder) {
    for i in (0..8).map(f64::from) {
        add_granite_column(mesh, -20.0 + (i * 40.0) / 7.0, 38.5);
    }
    for x in [20.0, -20.0] {
        for z in [33.0, 28.0] {
            add_granite_column(mesh, x, z);
        }
    }
    for x in [8.6, 2.9, -2.9, -8.6] {
        add_granite_column(mesh, x, 33.0);
    }
    mesh.block(0.0, 19.0, 32.8, 43.2, 1.6, 13.4, 15.0, ISAAC_STONE).block(0.0, 20.6, 32.8, 43.0, 1.7, 13.2, 15.0, ISAAC_STONE).block(
        0.0,
        22.3,
        32.8,
        45.4,
        0.9,
        15.6,
        15.0,
        ISAAC_PLINTH,
    );
    add_wall_slab(
        mesh,
        WallSlab { faces: SlabFaces::FRONT_ONLY, ..WallSlab::new(0.0, 20.95, 26.0, 0.95, 39.4, 39.5, [206.0, 168.0, 82.0]).of(11.0) },
    );
    add_pediment(mesh, 0.0, 23.2, 45.8, 8.2, 21.0, 40.8, ISAAC_PLINTH, false);
    add_flat_polygon(
        mesh,
        Polygon { material: 23.0, ..Polygon::new(&[[-20.6, 23.9], [20.6, 23.9], [0.0, 30.5]], 40.84, [74.0, 80.0, 68.0]) },
    );
    for i in -8..=8_i32 {
        let figure_height = (1.0 - f64::from(i).abs() / 9.6) * 2.9;
        add_roof_statue(
            mesh,
            f64::from(i) * 1.9,
            23.9,
            41.0,
            figure_height * (if i != 0 { 1.0 } else { 1.12 }),
            ISAAC_BRONZE,
            (i + 8).unsigned_abs() % 3,
        );
    }
    for x in [-21.6, 0.0, 21.6] {
        mesh.block(x, if x != 0.0 { 24.0 } else { 31.2 }, 39.6, 2.0, 1.2, 2.0, 2.0, ISAAC_STONE);
        add_man(mesh, [x, if x != 0.0 { 25.2 } else { 32.4 }, 39.6], 2.7, 23.0, ISAAC_BRONZE);
    }
    add_carved_door(mesh, 0.0, 1.6, 5.4, 10.6, 25.05, 5, ISAAC_PLINTH);
    for side in [1.0, -1.0] {
        add_carved_door(mesh, side * 13.0, 1.6, 3.4, 7.2, 25.05, 4, ISAAC_PLINTH);
    }
}

/// Портик в один ряд колонн
pub fn add_side_portico(mesh: &mut MeshBuilder) {
    for i in (0..8).map(f64::from) {
        add_granite_column(mesh, -17.5 + i * 5.0, 46.0);
    }
    add_wall_slab(mesh, WallSlab::new(0.0, 19.0, 38.4, 3.3, 37.0, 47.2, ISAAC_STONE));
    add_wall_slab(mesh, WallSlab::new(0.0, 22.3, 40.6, 0.9, 37.0, 48.4, ISAAC_PLINTH));
    add_wall_slab(
        mesh,
        WallSlab { faces: SlabFaces::FRONT_ONLY, ..WallSlab::new(0.0, 20.95, 24.0, 0.95, 47.2, 47.3, [206.0, 168.0, 82.0]).of(11.0) },
    );
    add_pediment(mesh, 0.0, 23.2, 41.0, 7.4, 33.0, 48.6, ISAAC_PLINTH, false);
    add_flat_polygon(
        mesh,
        Polygon { material: 23.0, ..Polygon::new(&[[-18.4, 23.9], [18.4, 23.9], [0.0, 29.7]], 48.64, [74.0, 80.0, 68.0]) },
    );
    for i in -7..=7_i32 {
        let figure_height = (1.0 - f64::from(i).abs() / 8.6) * 2.6;
        add_roof_statue(mesh, f64::from(i) * 1.9, 23.9, 48.8, figure_height, ISAAC_BRONZE, (i + 8).unsigned_abs() % 3);
    }
    for x in [-19.4, 0.0, 19.4] {
        mesh.block(x, if x != 0.0 { 24.0 } else { 30.4 }, 47.4, 2.0, 1.2, 2.0, 2.0, ISAAC_STONE);
        add_man(mesh, [x, if x != 0.0 { 25.2 } else { 31.6 }, 47.4], 2.7, 23.0, ISAAC_BRONZE);
    }
    add_carved_door(mesh, 0.0, 1.6, 5.0, 10.0, 39.05, 5, ISAAC_PLINTH);
}
