use crate::landmarks::city_landmarks::kit::PEDESTAL_GRANITE;
use shared::geometry::MeshBuilder;
use shared::landmarks::statues::{ArmPose, FigureOptions, HorseOptions, add_horse, add_statue};

/// Укротители коней на Аничковом мосту
pub fn add_anichkov_horse_tamers(mesh: &mut MeshBuilder) {
    for [tamer_x, tamer_y, tamer_turn] in
        [[1507.8, -657.6, 166.0], [1514.0, -620.0, 166.0], [1559.2, -670.6, -14.0], [1568.7, -631.6, -14.0]]
    {
        mesh.at(tamer_x, tamer_y, tamer_turn)
            .block(0.0, -4.0, 0.0, 4.8, 4.2, 3.0, 2.0, PEDESTAL_GRANITE)
            .block(0.0, 0.0, 0.0, 4.2, 2.6, 2.4, 2.0, PEDESTAL_GRANITE)
            .block(0.0, 2.6, 0.0, 4.6, 0.3, 2.8, 2.0, PEDESTAL_GRANITE);
        add_horse(
            mesh,
            [-0.45, 2.9, -0.1],
            1.6,
            23.0,
            [54.0, 52.0, 43.0],
            HorseOptions {
                rear_angle: if tamer_x < 1540.0 { 0.55 } else { 0.4 },
                reins: Some([1.05, 0.98, 0.42]),
                ..HorseOptions::default()
            },
        );
        add_statue(
            mesh,
            [1.15, 2.9, 0.72],
            1.5,
            if tamer_x < 1540.0 { -0.5 } else { -2.4 },
            23.0,
            [54.0, 52.0, 43.0],
            FigureOptions {
                right_arm: if tamer_x < 1540.0 { ArmPose::Up } else { ArmPose::Forward },
                left_arm: if tamer_x < 1540.0 { ArmPose::Forward } else { ArmPose::Up },
                has_loincloth: true,
                is_striding: true,
                is_nude: Some(true),
                ..FigureOptions::default()
            },
        );
        mesh.solid(0.0, 0.0, 4.4, 2.4);
    }
}
