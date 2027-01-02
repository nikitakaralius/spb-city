use play::battle::air::canopy_defines;
use play::battle::air::canopy_model::canopy_shape;
use play::battle::air::plane_model::plane_shape;
use play::battle::scooters::scooter_mesh;
use play::battle::zone::{wall_index, wall_points};
use play::jet::{flame_shape, jet_shape};

use crate::support::{REFERENCE, matches_reference};

#[test]
fn build_plane_canopy_and_jet_as_before() {
    matches_reference("shapes", &["plane", "canopy", "jet"], |name, digest, _| {
        // Act
        let shape = match name {
            "plane" => plane_shape(),
            "canopy" => canopy_shape(),
            _ => jet_shape(),
        };

        // Assert
        digest.numbers(shape.position.as_flattened()).numbers(shape.normal.as_flattened()).numbers(shape.look.as_flattened());
        digest.numbers(&shape.index);
    });
}

#[test]
fn build_scooter_wall_and_flame_as_before() {
    matches_reference("meshes", &["scooter", "wall", "flame"], |name, digest, _| {
        match name {
            "scooter" => digest.numbers(scooter_mesh().as_flattened()),
            "wall" => digest.numbers(&wall_points()).numbers(&wall_index()),
            _ => digest.numbers(&flame_shape().position.as_flattened().iter().map(|&value| value as f32).collect::<Vec<_>>()),
        };
    });
}

#[test]
fn defines_of_canopy_repeat_old_shader_text() {
    // Arrange
    let expected = REFERENCE["headers"].as_array().expect("заголовки записаны")[0].as_str().expect("это текст");

    // Act
    let defines = canopy_defines();

    // Assert
    let missing: Vec<&str> = expected.lines().filter(|line| !defines.lines().any(|own| own == *line)).collect();
    assert!(missing.is_empty(), "{missing:?}\n{defines}");
}
