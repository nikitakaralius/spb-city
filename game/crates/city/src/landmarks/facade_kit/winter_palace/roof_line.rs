use std::f64::consts::PI;

use shared::geometry::{
    GILT_COLOR, LatheOptions, Medallion, MeshBuilder, Polygon, SlabFaces, WallSlab, add_flat_polygon, add_medallion, add_wall_slab,
};
use shared::js::{self, cos, sin};

use super::layout::FacadeLayout;
use super::{ROOF_BASE, WALL_DEPTH, WALL_GREEN, add_roof_statue, add_urn};
use crate::landmarks::facade_kit::{STATUE_PATINA, TRIM_WHITE, add_balustrade, add_pediment};

/// Малые фронтоны над парами колонн.
pub fn add_small_pediments(builder: &mut MeshBuilder, facade: &FacadeLayout) {
    for pediment in &facade.pediments {
        let (x, width) = (pediment.x, pediment.width);
        add_pediment(builder, x, 21.9, width, 1.5, WALL_DEPTH - 0.6, WALL_DEPTH + 1.25, TRIM_WHITE, true);
        add_pediment(builder, x, 21.9, width - 0.9, 1.1, WALL_DEPTH, WALL_DEPTH + 1.3, [196.0, 206.0, 194.0], true);
        add_medallion(builder, [x, 21.6, WALL_DEPTH + 1.3], [0.85, 1.05], Medallion::GiltEmblem, 0.25, 8);
    }
}

/// Главный фронтон с часами, статуями и флагштоком.
pub fn add_clock_pediment(builder: &mut MeshBuilder) {
    let front = WALL_DEPTH;
    let attic = WallSlab::new(0.0, ROOF_BASE, 14.6, 1.2, -0.6, front + 0.7, TRIM_WHITE);
    add_wall_slab(builder, attic.showing(SlabFaces::SIDES | SlabFaces::TOP));
    add_pediment(builder, 0.0, ROOF_BASE + 1.2, 15.2, 3.6, -0.6, front + 1.0, TRIM_WHITE, false);
    let tympanum = [[-5.6, ROOF_BASE + 1.6], [5.6, ROOF_BASE + 1.6], [0.0, ROOF_BASE + 4.2]];
    add_flat_polygon(builder, Polygon::new(&tympanum, front + 1.04, WALL_GREEN));
    let clock_y = ROOF_BASE + 2.5;
    add_medallion(builder, [0.0, clock_y, front + 1.05], [0.95, 0.95], Medallion::Oval([30.0, 32.0, 34.0]), 0.05, 12);
    for [x, y] in [[0.0, 0.62], [0.42, 0.12]] {
        builder.bar([0.0, clock_y, front + 1.16], [x, clock_y + y, front + 1.16], 0.09 * 0.6, 15.0, GILT_COLOR);
    }
    for i in 0..12 {
        let angle = f64::from(i) * PI / 6.0;
        let y = ROOF_BASE + 2.44 + sin(angle) * 0.76;
        let mark = WallSlab::new(cos(angle) * 0.76, y, 0.12, 0.12, front + 1.05, front + 1.12, GILT_COLOR);
        add_wall_slab(builder, mark.showing(SlabFaces::FRONT_ONLY));
    }
    for (side, pose) in [(1.0, 1), (-1.0, 0)] {
        add_roof_statue(builder, side * 4.4, ROOF_BASE + 2.6, 0.0, 1.35, STATUE_PATINA, pose);
    }
    let pedestal = [[1.1, 0.0], [0.9, 0.5], [1.05, 1.0], [0.7, 1.6], [0.15, 1.9]];
    builder.lathe(0.0, ROOF_BASE + 4.7, 0.0, &pedestal, 15.0, STATUE_PATINA, LatheOptions::segments(10)).tapered_bar(
        [0.0, ROOF_BASE + 6.4, 0.0],
        [0.0, ROOF_BASE + 13.0, 0.0],
        [0.09, 0.05],
        17.0,
        [214.0, 216.0, 214.0],
    );
}

/// Балюстрада с вазами и статуями. `figures` считает фигуры по всему дворцу, отвечает новым числом.
pub fn add_parapet(builder: &mut MeshBuilder, facade: &FacadeLayout, mut figures: u32) -> u32 {
    let (half_length, columns) = (facade.half_length, &facade.columns);
    let has_statue = |&(index, &offset): &(usize, &f64)| {
        !columns[..index].iter().any(|other| (other - offset).abs() < 2.0)
            && !facade.pediments.iter().any(|pediment| (pediment.x - offset).abs() < pediment.width / 2.0)
            && !(facade.is_main_front && offset.abs() < 8.0)
    };
    let statues: Vec<f64> = columns.iter().enumerate().filter(has_statue).map(|(_, &offset)| offset).collect();
    let mut spans: Vec<[f64; 2]> = statues.iter().map(|offset| [offset - 0.5, offset + 0.5]).collect();
    spans.extend(facade.pediments.iter().map(|pediment| [pediment.x - pediment.width / 2.0, pediment.x + pediment.width / 2.0]));
    if facade.is_main_front {
        spans.push([-7.4, 7.4]);
    }
    spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
    spans.push([half_length, half_length]);
    let rail = |builder: &mut MeshBuilder, from, to| add_balustrade(builder, from, to, ROOF_BASE, 0.3, TRIM_WHITE, 1.1, 0.55);
    let mut cursor = -half_length;
    for [start, end] in spans {
        if start - cursor > 3.4 && !facade.is_plain_front {
            let middle = (start + cursor) / 2.0;
            rail(builder, cursor, middle - 0.35);
            rail(builder, middle + 0.35, start);
            builder.block(middle, ROOF_BASE, 0.3, 0.7, 1.15, 0.7, 15.0, TRIM_WHITE);
            add_urn(builder, middle, ROOF_BASE + 1.15, 0.3, 0.95, STATUE_PATINA);
        } else {
            rail(builder, cursor, start);
        }
        cursor = js::max(cursor, end);
    }
    for x in statues {
        builder.block(x, ROOF_BASE, 0.35, 1.0, 1.3, 1.0, 15.0, TRIM_WHITE);
        figures += 1;
        if figures % 3 == 2 {
            add_urn(builder, x, ROOF_BASE + 1.3, 0.35, 1.15, STATUE_PATINA);
        } else {
            add_roof_statue(builder, x, ROOF_BASE + 1.3, 0.35, 1.5, STATUE_PATINA, figures % 4);
        }
    }
    figures
}
