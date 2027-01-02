//! Дворцовый мост и праздничный корабль.

use gpu::scene::Uniform;
use render::meshes::MeshKey;
use render::night::{LeafEdges, TowerLandmarks};
use render::scene::Scene;
use shared::city::project_lon_lat;
use shared::geometry::Mesh;
use shared::math::{Mat4, Sphere, Vec3};

use super::shapes::add_plain;
use super::workshop::BuiltBridge;

/// Мост в сцене: пролёты стоят, крылья поворачиваются вокруг петель.
pub struct Bridge {
    leaves: [Uniform; 2],
    hinges: [Vec3; 2],
    axis: Vec3,
    turn: f64,
}

impl Bridge {
    pub(super) fn new(scene: &mut Scene, built: BuiltBridge) -> Self {
        const REACH: f64 = 300.0;
        let BuiltBridge { fixed_span, leaves, hinges, axis, place } = built;
        let sphere = Sphere { center: Vec3::new(place.start_bank[0], 0.0, -place.start_bank[1]), radius: REACH };
        add_plain(scene, fixed_span, Some(sphere), &Uniform::new(Mat4::IDENTITY));
        let leaves = leaves.map(|leaf| {
            let matrix = Uniform::new(Mat4::IDENTITY);
            let mesh = add_plain(scene, leaf, Some(sphere), &matrix);
            mark_moving(scene, mesh);
            matrix
        });
        Self { leaves, hinges, axis, turn: 0.0 }
    }

    /// Как сейчас стоят крылья.
    pub fn leaf_matrices(&self) -> [Mat4; 2] {
        let leaf = |hinge: Vec3, turn: f64| {
            Mat4::IDENTITY.with_position(hinge) * Mat4::rotation_axis(self.axis, turn) * Mat4::IDENTITY.with_position(-hinge)
        };
        [leaf(self.hinges[0], self.turn), leaf(self.hinges[1], -self.turn)]
    }

    /// Поворачивает крылья, `turn`: радианы. true: сдвинулись.
    pub fn turn_leaves(&mut self, turn: f64) -> bool {
        if turn == self.turn {
            return false;
        }
        self.turn = turn;
        for (uniform, matrix) in self.leaves.iter().zip(self.leaf_matrices()) {
            uniform.set(matrix);
        }
        true
    }

    fn leaf_edges(&self) -> Vec<LeafEdges> {
        const HALF_WIDTH: f64 = 14.6;
        let [start, end] = self.hinges;
        let half_span = Vec3::new((end.x - start.x) / 2.0, 0.0, (end.z - start.z) / 2.0) * 0.99;
        let across = Vec3::new(self.axis.x * HALF_WIDTH, 0.0, self.axis.z * HALF_WIDTH);
        vec![LeafEdges { hinge: start, along: half_span, across }, LeafEdges { hinge: end, along: -half_span, across }]
    }

    /// Где ночью горят огни: Лахта, краны и края крыльев.
    pub fn tower_landmarks(&self, crane_tips: Vec<[f64; 3]>) -> TowerLandmarks {
        let [x, y] = project_lon_lat(30.1781, 59.98703);
        TowerLandmarks { lakhta: [x, y, 10.0], tips: crane_tips, leaves: self.leaf_edges() }
    }
}

/// Корабль праздника на Неве. До праздника спрятан, двигает его тот, кто праздник ведёт.
pub struct FestivalShip {
    pub mesh: MeshKey,
    pub matrix: Uniform,
}

impl FestivalShip {
    pub(super) fn new(scene: &mut Scene, built: Mesh) -> Self {
        let matrix = Uniform::new(Mat4::IDENTITY);
        let mesh = add_plain(scene, built, None, &matrix);
        scene.meshes[mesh].is_on = false;
        mark_moving(scene, mesh);
        Self { mesh, matrix }
    }
}

fn mark_moving(scene: &mut Scene, mesh: MeshKey) {
    if !scene.graphics.device.is_mobile {
        scene.meshes[mesh].mark_moving();
    }
}
