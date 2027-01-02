use shared::geometry::{MeshBuilder, Rgb, SlabFaces, WallSlab, add_wall_slab};

use super::layout::FacadeLayout;
use super::{CORNICE_BASE, FIRST_FLOOR_TOP, PLINTH_COLOR, ROOF_BASE, WALL_DEPTH, WALL_GREEN};
use crate::landmarks::facade_kit::TRIM_WHITE;

/// Кусок стены. В игре материал у этих кусков не задан, получается штукатурка.
fn add_wall_piece(builder: &mut MeshBuilder, from: f64, to: f64, bottom: f64, height: f64) {
    if to - from > 0.02 {
        let piece = WallSlab::new((from + to) / 2.0, bottom, to - from, height, 0.0, WALL_DEPTH, WALL_GREEN);
        add_wall_slab(builder, piece.showing(SlabFaces::SIDES));
    }
}

/// Зелёные стены с цоколем, в первом этаже с проёмами под арки.
pub fn add_walls(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    let (half_length, wall_end, overhang) = (facade.half_length, facade.wall_end, facade.start_overhang());
    let mut start = -half_length - overhang;
    let openings = facade.arches.iter().map(|arch| (arch.x, arch.width)).chain([(wall_end, 0.0)]);
    for (x, width) in openings {
        add_wall_piece(builder, start, x - width / 2.0, 0.0, FIRST_FLOOR_TOP);
        let length = x - width / 2.0 - start;
        if length > 0.1 {
            let plinth = WallSlab::new((start + x - width / 2.0) / 2.0, 0.0, length, 0.95, 0.0, WALL_DEPTH + 0.14, PLINTH_COLOR);
            add_wall_slab(builder, plinth.of(2.0).showing(SlabFaces::SIDES | SlabFaces::TOP));
        }
        start = x + width / 2.0;
    }
    if facade.is_main_front {
        let edge = half_length + WALL_DEPTH;
        for (from, to) in [(-half_length - WALL_DEPTH, -11.8), (-7.8, -2.8), (2.8, 7.8), (11.8, edge)] {
            add_wall_piece(builder, from, to, FIRST_FLOOR_TOP, 1.1);
        }
    } else {
        add_wall_piece(builder, -half_length - overhang, wall_end, FIRST_FLOOR_TOP, 1.1);
    }
    let middle = (wall_end - half_length - overhang) / 2.0;
    let upper = WallSlab::new(middle, 9.1, wall_end + half_length + overhang, ROOF_BASE - 10.1, 0.0, WALL_DEPTH, WALL_GREEN);
    add_wall_slab(builder, upper.showing(SlabFaces::SIDES));
}

/// Карнизы между этажами и под крышей.
pub fn add_cornices(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    let (half_length, wall_end, overhang) = (facade.half_length, facade.wall_end, facade.start_overhang());
    let widening = if facade.is_start_convex && facade.is_end_convex { 1.0 } else { 0.0 };
    let sides = if facade.is_start_convex || facade.is_end_convex { SlabFaces::SIDES } else { SlabFaces::FRONT_ONLY };
    let cornice = |y: f64, height: f64, depth: f64, color: Rgb| {
        let width = wall_end + half_length + overhang + (depth - WALL_DEPTH) * 2.0 * widening;
        let slab = WallSlab::new((wall_end - half_length - overhang) / 2.0, y, width, height, 0.0, depth, color);
        slab.showing(SlabFaces::TOP | SlabFaces::BOTTOM | sides)
    };
    if facade.is_main_front {
        let mut cursor = -half_length - WALL_DEPTH;
        let openings = facade.arches.iter().map(|arch| (arch.x, arch.width)).chain([(half_length + WALL_DEPTH, 0.0)]);
        for (x, width) in openings {
            let (middle, length) = ((cursor + x - width / 2.0) / 2.0, x - width / 2.0 - cursor);
            add_wall_slab(builder, WallSlab::new(middle, FIRST_FLOOR_TOP, length, 0.45, 0.0, WALL_DEPTH + 0.14, TRIM_WHITE));
            cursor = x + width / 2.0;
        }
    } else {
        add_wall_slab(builder, cornice(FIRST_FLOOR_TOP, 0.45, WALL_DEPTH + 0.14, TRIM_WHITE));
    }
    for (y, height, out) in [(9.1, 0.5, 0.42), (9.6, 0.28, 0.1), (CORNICE_BASE, 0.5, 0.16), (21.1, 0.45, 0.5), (21.55, 0.55, 0.8)] {
        add_wall_slab(builder, cornice(y, height, WALL_DEPTH + out, TRIM_WHITE));
    }
}
