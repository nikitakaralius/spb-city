//! Образцы статуи и бюста: их расставляет по улицам сборщик плиток.

use shared::geometry::{MeshBuilder, Rgb};
use shared::js::pow;
use shared::landmarks::statues::{ArmPose, BustOptions, FigureOptions, add_bust, add_statue};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Сетка образца: по три числа на место и нормаль, по четыре на цвет.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatueModel {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    /// Цвет в линейных единицах, четвёртым числом блеск камня или бронзы.
    pub colors: Vec<f32>,
    pub indices: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatueModels {
    pub statue: StatueModel,
    pub bust: StatueModel,
}

const STATUE_COLOR: Rgb = [78.0, 88.0, 78.0];
const STONE_COLOR: Rgb = [128.0, 112.0, 104.0];

pub fn statue_models() -> &'static StatueModels {
    static MODELS: LazyLock<StatueModels> = LazyLock::new(|| StatueModels { statue: bake(build_statue), bust: bake(build_bust) });
    &MODELS
}

fn build_statue(statue: &mut MeshBuilder) {
    statue
        .block(0.0, 0.0, 0.0, 3.4, 0.35, 3.4, 2.0, STONE_COLOR)
        .block(0.0, 0.35, 0.0, 2.2, 0.3, 2.2, 2.0, STONE_COLOR)
        .block(0.0, 0.65, 0.0, 1.86, 0.14, 1.86, 2.0, STONE_COLOR)
        .block(0.0, 0.79, 0.0, 1.5, 2.0, 1.5, 2.0, STONE_COLOR)
        .block(0.0, 2.79, 0.0, 1.62, 0.1, 1.62, 2.0, STONE_COLOR)
        .block(0.0, 2.89, 0.0, 1.84, 0.16, 1.84, 2.0, STONE_COLOR);
    add_statue(
        statue,
        [0.0, 3.05, 0.0],
        1.45,
        PI / 2.0,
        23.0,
        STATUE_COLOR,
        FigureOptions { has_cloak: true, right_arm: ArmPose::Forward, ..FigureOptions::default() },
    );
}

fn build_bust(bust: &mut MeshBuilder) {
    bust.block(0.0, 0.0, 0.0, 1.3, 0.25, 1.3, 2.0, STONE_COLOR)
        .block(0.0, 0.25, 0.0, 0.86, 0.1, 0.86, 2.0, STONE_COLOR)
        .block(0.0, 0.35, 0.0, 0.68, 1.35, 0.62, 2.0, STONE_COLOR)
        .block(0.0, 1.7, 0.0, 0.8, 0.1, 0.74, 2.0, STONE_COLOR);
    add_bust(bust, [0.0, 1.8, 0.0], 1.5, PI / 2.0, 23.0, STATUE_COLOR, BustOptions::default());
}

fn bake(build: fn(&mut MeshBuilder)) -> StatueModel {
    let mut builder = MeshBuilder::new();
    build(&mut builder);
    let mesh = builder.mesh;
    let mut model = StatueModel { indices: mesh.indices, ..StatueModel::default() };
    let vertices = mesh.positions.as_chunks::<4>().0.iter().zip(mesh.normals.as_chunks::<4>().0).zip(mesh.colors.as_chunks::<4>().0);
    for ((&[x, y, z, material], normal), color) in vertices {
        let is_dull = material == 35.0 || material == 23.0;
        model.positions.extend([x, y, z]);
        model.normals.extend(normal[..3].iter().map(|&n| (f64::from(n) / 127.0) as f32));
        model.colors.extend(color[..3].iter().map(|&c| pow(f64::from(c) / 255.0, 2.2) as f32));
        model.colors.push(if is_dull { 0.48 } else { 0.51 });
    }
    model
}
