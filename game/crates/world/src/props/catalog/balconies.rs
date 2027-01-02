use shared::geometry::PropMesh;

use super::{IRON, STONE};

const SLAB_COLOR: [f64; 4] = [0.5, 0.49, 0.46, 0.0];

const PANEL_COLOR: [f64; 4] = [1.0, 1.0, 1.0, 0.2];

const FRAME_COLOR: [f64; 4] = [0.62, 0.62, 0.6, 0.0];

const GLASS_COLOR: [f64; 4] = [0.0, 0.0, 0.0, 0.3];

/// балкон с кованой решёткой издали
pub fn iron_balcony_far(mesh: &mut PropMesh) {
    mesh.block([0.0, -0.16, 0.45], [1.0, 0.16, 0.95], STONE);
    for x in [-0.485, -0.24, 0.0, 0.24, 0.485] {
        mesh.block([x, 0.0, 0.88], [0.03, 0.92, 0.02], IRON);
    }
    mesh.block([0.0, 0.92, 0.88], [1.0, 0.06, 0.05], IRON);
    for x in [-0.485, 0.485] {
        mesh.block([x, 0.92, 0.45], [0.03, 0.06, 0.88], IRON);
    }
}

/// балкон с кованой решёткой
pub fn iron_balcony(mesh: &mut PropMesh) {
    mesh.block([0.0, -0.16, 0.45], [1.0, 0.16, 0.95], STONE);
    for x in [-0.4, 0.4] {
        mesh.tapered_block([x, -0.5, 0.3], [0.09, 0.36, 0.5], STONE, [0.3, 1.0]);
    }
    const BARS: u32 = 11;
    for bar_index in 0..=BARS {
        mesh.block([-0.48 + 0.96 * f64::from(bar_index) / f64::from(BARS), 0.0, 0.88], [0.012, 0.92, 0.022], IRON);
    }
    for x in [-0.485, 0.485] {
        for bar_index in 0..5 {
            mesh.block([x, 0.0, 0.08 + 0.2 * f64::from(bar_index)], [0.014, 0.92, 0.022], IRON);
        }
    }
    mesh.block([0.0, 0.92, 0.88], [1.0, 0.05, 0.05], IRON);
    mesh.block([0.0, 0.1, 0.88], [1.0, 0.025, 0.025], IRON);
    for x in [-0.485, 0.485] {
        mesh.block([x, 0.92, 0.45], [0.022, 0.05, 0.88], IRON);
    }
}

/// открытый балкон панельного дома
pub fn panel_balcony(mesh: &mut PropMesh) {
    mesh.block([0.0, -0.12, 0.47], [1.0, 0.12, 0.96], SLAB_COLOR);
    mesh.block([0.0, 0.06, 0.92], [1.0, 0.9, 0.03], PANEL_COLOR);
    for x in [-0.487, 0.487] {
        mesh.block([x, 0.06, 0.46], [0.012, 0.9, 0.92], PANEL_COLOR);
    }
    mesh.block([0.0, 0.96, 0.92], [1.01, 0.05, 0.06], SLAB_COLOR);
}

/// застеклённый балкон панельного дома
pub fn glazed_balcony(mesh: &mut PropMesh) {
    panel_balcony(mesh);
    mesh.block([0.0, 1.0, 0.9], [0.98, 1.35, 0.02], GLASS_COLOR);
    for x in [-0.48, 0.48] {
        mesh.block([x, 1.0, 0.45], [0.008, 1.35, 0.88], GLASS_COLOR);
    }
    for x in [-0.485, -0.245, 0.0, 0.245, 0.485] {
        mesh.block([x, 1.0, 0.92], [0.02, 1.4, 0.05], FRAME_COLOR);
    }
    mesh.block([0.0, 2.36, 0.48], [1.03, 0.07, 1.02], FRAME_COLOR);
    mesh.block([0.0, 2.0, 0.92], [0.97, 0.04, 0.04], FRAME_COLOR);
}

/// открытый балкон издали
pub fn panel_balcony_far(mesh: &mut PropMesh) {
    mesh.block([0.0, -0.12, 0.47], [1.0, 0.12, 0.96], SLAB_COLOR);
    mesh.block([0.0, 0.0, 0.5], [1.0, 0.98, 0.88], PANEL_COLOR);
}

/// застеклённый балкон издали
pub fn glazed_balcony_far(mesh: &mut PropMesh) {
    mesh.block([0.0, -0.12, 0.47], [1.0, 0.12, 0.96], SLAB_COLOR);
    mesh.block([0.0, 0.0, 0.5], [1.0, 1.0, 0.88], PANEL_COLOR);
    mesh.block([0.0, 1.0, 0.49], [0.98, 1.36, 0.86], GLASS_COLOR);
    mesh.block([0.0, 2.36, 0.48], [1.03, 0.07, 1.02], FRAME_COLOR);
}
