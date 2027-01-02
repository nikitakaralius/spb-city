use crate::landmarks::city_landmarks::colors::MONUMENT_BRONZE;
use shared::geometry::{MeshBuilder, Rgb};
use shared::landmarks::statues::{ArmPose, FigureOptions, HorseOptions, add_horse, add_statue};

#[derive(Clone, Copy, Debug)]
pub struct ChariotStyle {
    /// Крайние кони чуть отстают.
    pub is_fanned: bool,
    pub bronze: Rgb,
    pub driver_has_wings: bool,
}

impl Default for ChariotStyle {
    fn default() -> Self {
        Self { is_fanned: false, bronze: MONUMENT_BRONZE, driver_has_wings: false }
    }
}

/// Колесница с упряжкой и возницей. Место: точка на карте и поворот.
pub fn add_chariot(
    mesh: &mut MeshBuilder,
    [x, y, turn]: [f64; 3],
    front_x: f64,
    base_y: f64,
    horse_count: u32,
    scale: f64,
    style: ChariotStyle,
) {
    let bronze = style.bronze;
    let middle = (f64::from(horse_count) - 1.0) / 2.0;
    mesh.at(x, y, turn);
    for i in (0..horse_count).map(f64::from) {
        add_horse(
            mesh,
            [front_x + (if style.is_fanned { -(i - middle).abs() * 0.25 * scale } else { 0.0 }), base_y, (i - middle) * 0.95 * scale],
            scale,
            23.0,
            bronze,
            HorseOptions { rear_angle: 0.08, is_walking: true, ..HorseOptions::default() },
        );
    }
    mesh.block(front_x - 2.6 * scale, base_y + 0.35 * scale, 0.0, 1.5 * scale, 0.75 * scale, 1.5 * scale, 23.0, bronze).block(
        front_x - 1.95 * scale,
        base_y + 0.35 * scale,
        0.0,
        0.2 * scale,
        1.2 * scale,
        1.5 * scale,
        23.0,
        bronze,
    );
    for side in [1.0, -1.0] {
        mesh.bar(
            [front_x - 2.6 * scale, base_y + 0.5 * scale, side * 0.72 * scale],
            [front_x - 2.6 * scale, base_y + 0.5 * scale, side * 0.9 * scale],
            0.52 * scale,
            23.0,
            bronze,
        )
        .tapered_bar(
            [front_x - 2.6 * scale, base_y + 0.5 * scale, side * 0.9 * scale],
            [front_x - 2.6 * scale, base_y + 0.5 * scale, side * 0.94 * scale],
            [0.52 * scale, 0.01],
            23.0,
            bronze,
        );
    }
    add_statue(
        mesh,
        [front_x - 2.5 * scale, base_y + 1.05 * scale, 0.0],
        1.35 * scale,
        0.0,
        23.0,
        bronze,
        FigureOptions { right_arm: ArmPose::Up, has_robe: true, has_wings: style.driver_has_wings, ..FigureOptions::default() },
    );
}
