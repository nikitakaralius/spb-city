//! Тумбы гранитных парапетов набережной.

use shared::geometry::PropMesh;
use shared::js;
use shared::math::length2;

use super::InstanceLists;

const GRANITE: [f64; 4] = [0.225, 0.18, 0.16, 0.0];
/// Тумбы стоят только на парапетах этой высоты.
const PARAPET_TOP: f64 = 1.2;
const STEP: f64 = 2.4;

pub(super) fn post(mesh: &mut PropMesh) {
    mesh.block([0.0, 0.34, 0.0], [0.48, 0.14, 0.56], GRANITE);
    mesh.block([0.0, 0.48, 0.0], [0.35, 0.68, 0.42], GRANITE);
    mesh.block([0.0, 1.16, 0.0], [0.45, 0.09, 0.52], GRANITE);
    mesh.block([0.0, 1.25, 0.0], [0.3, 0.07, 0.36], GRANITE);
}

pub(super) fn post_far(mesh: &mut PropMesh) {
    mesh.block([0.0, 0.35, 0.0], [0.36, 0.88, 0.42], GRANITE);
}

/// Расставляет тумбы по парапетам плитки. В `packed` по восемь чисел на парапет:
/// начало, конец, толщина, верх и куда смотрит вода.
pub fn place_parapet_posts([origin_x, origin_y]: [f64; 2], packed: &[f32]) -> InstanceLists {
    let mut posts = InstanceLists::default();
    for wall in packed.as_chunks::<8>().0 {
        let [x0, y0, x1, y1, thickness, top, out_x, out_y] = wall.map(f64::from);
        if (top - PARAPET_TOP).abs() > 0.01 {
            continue;
        }
        let (dx, dy) = (x1 - x0, y1 - y0);
        let length = length2(dx, dy);
        let half_width = thickness / 2.0;
        let angle = js::atan2(dy, dx);
        let mut along = 0.0;
        while along <= length {
            let x = x0 + dx * along / length - out_x * half_width - origin_x;
            let z = -(y0 + dy * along / length - out_y * half_width - origin_y);
            posts.push([x, 0.0, z, angle], [1.0, 1.0, 1.0, 0.0]);
            along += STEP;
        }
    }
    posts
}
