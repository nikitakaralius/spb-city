use shared::geometry::PropMesh;

const PEDESTAL_COLOR: [f64; 4] = [0.33, 0.25, 0.22, 0.0];

const BRONZE_COLOR: [f64; 4] = [0.075, 0.095, 0.08, 0.0];

/// бронзовая фигура в рост или бюст
fn add_figure(mesh: &mut PropMesh, base_y: f64, scale: f64, is_bust: bool) {
    if !is_bust {
        mesh.cylinder(
            [0.0, base_y, 0.0],
            &[[0.2 * scale, 0.0], [0.2 * scale, 0.1 * scale], [0.17 * scale, 0.9 * scale]],
            BRONZE_COLOR,
            9,
            [1.0, 0.75],
        );
        mesh.block([0.0, base_y, 0.0], [0.7 * scale, 0.08 * scale, 0.6 * scale], BRONZE_COLOR);
    }
    let torso: &[[f64; 2]] = if is_bust {
        &[[0.16, 0.0], [0.3, 0.22], [0.3, 0.42], [0.1, 0.55], [0.08, 0.62]]
    } else {
        &[[0.2, 0.0], [0.19, 0.25], [0.25, 0.55], [0.22, 0.66], [0.08, 0.74], [0.07, 0.8]]
    };
    let torso: Vec<_> = torso.iter().map(|point| point.map(|part| part * scale)).collect();
    mesh.cylinder([0.0, base_y + if is_bust { 0.0 } else { 0.85 * scale }, 0.0], &torso, BRONZE_COLOR, 10, [1.0, 0.62]);
    mesh.cylinder(
        [0.0, base_y + if is_bust { 0.58 } else { 1.6 } * scale, 0.01],
        &[
            [0.04 * scale, 0.0],
            [0.1 * scale, 0.05 * scale],
            [0.118 * scale, 0.15 * scale],
            [0.1 * scale, 0.25 * scale],
            [0.03 * scale, 0.3 * scale],
        ],
        BRONZE_COLOR,
        9,
        [0.9, 1.0],
    );
    if !is_bust {
        for side in [-1.0, 1.0] {
            mesh.cylinder(
                [side * 0.29 * scale, base_y + 0.85 * scale, if side > 0.0 { 0.1 * scale } else { 0.0 }],
                &[[0.05 * scale, 0.0], [0.075 * scale, 0.35 * scale], [0.08 * scale, 0.62 * scale], [0.03 * scale, 0.7 * scale]],
                BRONZE_COLOR,
                6,
                [1.0, 1.0],
            );
        }
    }
}

/// памятник в рост на ступенчатом постаменте
pub fn statue(mesh: &mut PropMesh) {
    mesh.block([0.0, 0.0, 0.0], [3.4, 0.35, 3.4], PEDESTAL_COLOR);
    mesh.block([0.0, 0.35, 0.0], [2.0, 0.4, 2.0], PEDESTAL_COLOR);
    mesh.tapered_block([0.0, 0.75, 0.0], [1.5, 2.1, 1.5], PEDESTAL_COLOR, [0.93, 0.93]);
    mesh.block([0.0, 2.85, 0.0], [1.7, 0.2, 1.7], PEDESTAL_COLOR);
    add_figure(mesh, 3.05, 1.45, false);
}

/// бюст на постаменте
pub fn bust(mesh: &mut PropMesh) {
    mesh.block([0.0, 0.0, 0.0], [1.3, 0.25, 1.3], PEDESTAL_COLOR);
    mesh.tapered_block([0.0, 0.25, 0.0], [0.72, 1.55, 0.72], PEDESTAL_COLOR, [0.85, 0.85]);
    add_figure(mesh, 1.8, 1.15, true);
}
