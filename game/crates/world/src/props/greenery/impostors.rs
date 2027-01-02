//! Плоские деревья: ими рисуют плитку издали.

use city::tiles::Plant;
use gpu::scene::{Attribute, Geometry, Uniform, Uniforms};
use gpu::shaders::engine::page::props::shaders::{TREE_IMPOSTOR_FRAG, TREE_IMPOSTOR_VERT};
use render::materials::MaterialOptions;
use render::meshes::MeshKey;
use render::scene::Scene;
use shared::math::{Sphere, Vec3};

use super::trees::pick_tree_species;

/// Дальше этого в зеркале плоских деревьев нет.
const MIRROR_DISTANCE: f64 = 1800.0;

/// Место с поворотом и вид каждого дерева плитки.
pub(super) fn plant_trees(trees: &[Plant], [left, bottom]: [f64; 2]) -> (Vec<[f32; 4]>, Vec<[f32; 4]>) {
    let plant = |tree: &Plant| {
        let [x, z, height, seed] = [tree.x, tree.z, tree.height, tree.variant].map(|number| number as f32);
        let wide = f64::from(seed);
        let species = pick_tree_species(f64::from(height), wide, [left + f64::from(x), bottom - f64::from(z)]);
        let yaw = ((wide * 61.7) % 1.0) * 6.283;
        ([x, 0.02, z, yaw as f32], [height, 0.0, species as f32, seed])
    };
    trees.iter().map(plant).unzip()
}

/// Сетка плоских деревьев плитки, пока выключенная.
pub(super) fn add_tile_impostors(
    scene: &mut Scene,
    places: &[[f32; 4]],
    params: &[[f32; 4]],
    [left, bottom]: [f64; 2],
    shared: &Uniforms,
) -> MeshKey {
    let column = |rows: &[[f32; 4]]| {
        let mut column = Attribute::instances(rows.as_flattened().to_vec(), 4);
        column.buffer = column.buffer.freed_after_upload();
        column
    };
    let mut geometry = Geometry::new()
        .with("position", Attribute::vertices(vec![-1f32, -1.0, 0.0, 1.0, -1.0, 0.0, 1.0, 1.0, 0.0, -1.0, 1.0, 0.0], 3))
        .with("iA", column(places))
        .with("iB", column(params))
        .with_index(vec![0u16, 1, 2, 0, 2, 3]);
    geometry.instances = Some(places.len());
    geometry.sphere = Some(Sphere { center: Vec3::new(left + 250.0, 8.0, -bottom - 250.0), radius: 380.0 });
    let geometry = scene.store.add_geometry(geometry);
    let options = MaterialOptions { alpha_to_coverage: true, ..MaterialOptions::default() };
    let origin = Uniform::new(Vec3::new(left, 0.0, -bottom));
    let mut uniforms = Uniforms::new().with_shared("uO", &origin);
    uniforms.extend(shared);
    let mesh = scene.add_mesh(geometry, (TREE_IMPOSTOR_VERT, TREE_IMPOSTOR_FRAG), &uniforms, &options);
    let drawn = &mut scene.meshes[mesh];
    drawn.last_shadow_cascade = Some(2);
    drawn.has_levels = true;
    drawn.is_on = false;
    drawn.reflection_distance = MIRROR_DISTANCE;
    mesh
}
