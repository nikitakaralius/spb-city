use gpu::scene::{Attribute, Geometry, Uniform, Uniforms};
use render::frame_view::FrameView;
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::geometry::MeshBuilder;
use shared::js;
use shared::landmarks::LocalDetail;
use shared::math::{Mat4, Sphere, Vec3, length2};

use super::building::SURFACE;
use super::kit::owned;
use crate::physics::ground::CityGround;
use crate::sights::details::{add_lattice_panel, details};

/// Построенное место прячут чуть дальше, чем строят.
const KEEP_FURTHER: f64 = 1.12;

#[derive(Debug)]
struct Slot {
    detail: LocalDetail,
    mesh: Option<MeshKey>,
}

/// Мелочи вокруг мест: строятся, когда игрок подошёл, и убираются, когда ушёл.
#[derive(Debug)]
pub struct LocalDetails {
    slots: Vec<Slot>,
    matrix: Uniform,
    scale: Uniform,
    steps: u32,
}

impl Default for LocalDetails {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalDetails {
    pub fn new() -> Self {
        Self {
            slots: details().into_iter().map(|detail| Slot { detail, mesh: None }).collect(),
            matrix: Uniform::new(Mat4::IDENTITY),
            scale: Uniform::new(1.0),
            steps: 0,
        }
    }

    /// Сколько мест построено.
    pub fn shown(&self) -> usize {
        self.slots.iter().filter(|slot| slot.mesh.is_some()).count()
    }

    /// Раз в двенадцать кадров смотрит, что рядом. За раз строит одно место. `is_shown`: false убирает всё.
    pub fn step(&mut self, scene: &mut Scene, ground: &CityGround, view: &FrameView, is_shown: bool) {
        self.steps += 1;
        if !(self.steps - 1).is_multiple_of(12) {
            return;
        }
        let level = scene.graphics.level();
        for slot in &mut self.slots {
            let LocalDetail { x, y, radius, visible_from, .. } = slot.detail;
            let distance = js::max(0.0, length2(x - view.x, y - view.y) - radius) + js::max(0.0, view.eye_height - 25.0);
            let reach = if is_shown { visible_from[level] } else { -1.0 };
            match slot.mesh {
                Some(mesh) if distance > reach * KEEP_FURTHER => {
                    scene.drop_mesh(mesh);
                    slot.mesh = None;
                }
                None if distance < reach => {
                    slot.mesh = Some(build(scene, ground, &slot.detail, &self.matrix, &self.scale));
                    return;
                }
                _ => {}
            }
        }
    }
}

fn build(scene: &mut Scene, ground: &CityGround, detail: &LocalDetail, matrix: &Uniform, scale: &Uniform) -> MeshKey {
    let LocalDetail { x, y, radius, build, .. } = *detail;
    let mut builder = MeshBuilder::new();
    builder.lattice_panel = Some(add_lattice_panel);
    build(&mut builder, [x, y]);
    let mut geometry = Geometry::new();
    if let Some(mesh) = builder.finish().parts.pop() {
        geometry.set("aP", owned(Attribute::vertices(mesh.positions, 4)));
        geometry.set("aN", owned(Attribute::vertices(mesh.normals, 4)));
        geometry.set("aK", owned(Attribute::vertices(mesh.colors, 4)));
        geometry.set("aT", owned(Attribute::vertices(mesh.uvs, 2)));
        geometry = geometry.with_index(mesh.indices);
    }
    let height = ground.height(x, y, 0.0).unwrap_or(0.0);
    geometry.sphere = Some(Sphere { center: Vec3::new(x, height + 3.0, -y), radius: radius + 4.0 });
    let geometry = scene.store.add_geometry(geometry);
    let own = Uniforms::new().with("uO", Vec3::ZERO).with_shared("uMat", matrix).with_shared("uS", scale);
    let options = MaterialOptions { is_reflected: false, ..MaterialOptions::with_defines("#define LM\n") };
    let mesh = scene.add_mesh(geometry, SURFACE, &own, &options);
    scene.meshes[mesh].last_shadow_cascade = Some(1);
    mesh
}
