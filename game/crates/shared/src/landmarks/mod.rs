//! Памятники, общие для города и страницы: размеры, высоты, сетки, расчистки вокруг.

pub mod elagin_palace;
pub mod embankment_park;
pub mod nevsky_bridge;
mod outline;
pub mod southern_details;
pub mod statues;
mod tops;

pub use outline::extrude_outline;
pub use tops::{LandmarkTops, TopsCollector, TopsPatch};

use crate::geometry::MeshBuilder;

/// Памятник, сетку которого строят, только когда игрок рядом.
#[derive(Clone, Copy, Debug)]
pub struct LocalDetail {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    /// С какого расстояния виден, по качеству картинки от низкого.
    pub visible_from: [f64; 3],
    /// Строит вокруг точки `[x, y]` карты.
    pub build: fn(&mut MeshBuilder, [f64; 2]),
}

/// Круг без деревьев и прочей расстановки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clearing {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    /// Ближе этого не тянут провода к домам.
    pub wire_radius: Option<f64>,
}

impl Clearing {
    pub const fn new(x: f64, y: f64, radius: f64) -> Self {
        Self { x, y, radius, wire_radius: None }
    }
}

/// Поворот бывшего Ассигнационного банка, где теперь экономический университет.
pub const SKEWED_AXIS_DEGREES: f64 = 40.27;

/// Мощёный двор Константиновского дворца в Стрельне.
pub const STRELNA_YARD: [[f64; 2]; 22] = [
    [-14440.2, -9522.8],
    [-14419.5, -9524.5],
    [-14416.0, -9538.1],
    [-14411.6, -9547.5],
    [-14402.2, -9558.6],
    [-14392.0, -9566.8],
    [-14367.3, -9577.5],
    [-14352.0, -9578.5],
    [-14341.6, -9576.9],
    [-14318.0, -9565.8],
    [-14301.0, -9549.8],
    [-14293.6, -9533.8],
    [-14271.5, -9535.5],
    [-14268.2, -9490.4],
    [-14275.1, -9481.9],
    [-14278.0, -9465.4],
    [-14328.1, -9461.5],
    [-14372.3, -9458.1],
    [-14425.6, -9454.2],
    [-14428.5, -9470.2],
    [-14435.3, -9475.9],
    [-14437.0, -9483.2],
];
