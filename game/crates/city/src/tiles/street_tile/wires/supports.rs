use crate::geometry::clip::{CLIP_SCALE, Path};
use crate::geometry::roads::is_near_track;
use crate::tiles::TileMeshBuilder;
use crate::tiles::street_tile::site::Site;

/// На каком расстоянии закрепить растяжку: на стене дома, иначе на столбе, который ставится здесь же на тротуаре.
pub(super) fn find_support(
    ground: &mut TileMeshBuilder,
    site: &Site<'_>,
    blocks: &[Path],
    [x, y, z]: [f64; 3],
    direction: [f64; 2],
    min_reach: f64,
    height: f64,
) -> Option<f64> {
    let wall = site.hits.ray([x, y], direction, min_reach + 9.0, height + 0.5);
    if wall < min_reach + 9.0 {
        // стена вплотную не опора
        return Some(wall).filter(|&wall| wall > 0.0);
    }
    if z >= 0.6 {
        return None;
    }
    let mut reach = min_reach;
    while reach < min_reach + 6.0 {
        let at = [x + direction[0] * reach, y + direction[1] * reach];
        let is_taken = site.is_on_roadway(at)
            || !is_on_block(site, blocks, at)
            || is_near_track(site.plan, site.tile, at, 1.7)
            || site.is_in_water(at)
            || site.is_in_house(at);
        if !is_taken {
            add_pole(ground, site, at, height + 0.2);
            return Some(reach);
        }
        reach += 0.8;
    }
    None
}

/// За краем плитки кварталы не видны, там верим на слово.
fn is_on_block(site: &Site<'_>, blocks: &[Path], at: [f64; 2]) -> bool {
    if !site.is_in_tile(at) {
        return true;
    }
    let [x, y] = [0, 1].map(|axis| (at[axis] - site.origin[axis]) * CLIP_SCALE);
    let mut is_inside = false;
    for ring in blocks {
        for (i, a) in ring.iter().enumerate() {
            let b = ring[(i + ring.len() - 1) % ring.len()];
            let ([ax, ay], [bx, by]) = ([a.x as f64, a.y as f64], [b.x as f64, b.y as f64]);
            if (ay > y) != (by > y) && x < ((bx - ax) * (y - ay)) / (by - ay) + ax {
                is_inside = !is_inside;
            }
        }
    }
    is_inside
}

fn add_pole(ground: &mut TileMeshBuilder, site: &Site<'_>, [x, y]: [f64; 2], height: f64) {
    const METAL: i16 = 2;
    const HALF: f64 = 0.09;
    for [ux, uy] in [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]] {
        let (near, far) = ([(ux + uy) * HALF, (uy - ux) * HALF], [(ux - uy) * HALF, (uy + ux) * HALF]);
        let [a, b, c, d] = [(near, 0.0), (far, 0.0), (far, height), (near, height)].map(|([dx, dy], height)| {
            ground.add_vertex(site.local([x + dx, y + dy], height), METAL, [ux, 0.0, -uy], [74.0, 80.0, 78.0], [0.0, height])
        });
        ground.add_quad(a, b, c, d);
    }
}
