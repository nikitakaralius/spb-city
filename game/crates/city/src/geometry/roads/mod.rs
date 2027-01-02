//! Мосты и эстакады: проезжая часть, тротуары, бортики, перила, низ и опоры.

mod crossings;
mod deck;
mod segment;
mod sides;
mod tracks;
mod underside;

pub use crossings::{NearbySegment, RoadsideHit, nearby_segments, probe_crossings};
pub use deck::{nevsky_deck_depth, nevsky_roadside_width};
pub use sides::{RailingStyle, railing_style_at};
pub use tracks::{TrackLine, is_near_track, lift_tracks_onto_bridges};

use deck::{Deck, road_nodes};
use segment::{Cover, Paint, Segment};
use shared::city::{Road, TILE_SIZE};
use shared::geometry::Rgb;
use shared::math::length2;

use crate::tiles::{CityPlan, TileMeshBuilder, tile_origin};

const ASPHALT: Rgb = [70.0, 71.0, 74.0];

/// Строит часть моста или эстакады, которая лежит в плитке. На земле дорогу рисует улица.
pub fn add_road(mesh: &mut TileMeshBuilder, plan: &CityPlan, road: &Road, tile: usize) {
    if road.has_own_deck {
        return;
    }
    let (nodes, length) = road_nodes(&plan.city, road);
    let deck = Deck::new(&plan.city, road, length);
    let is_arched = road.is_bridge && road.is_over_water && road.class > 0 && !road.is_high_bridge();
    let ceiling = plan.bridge_ceiling.as_ref().filter(|_| is_arched);
    let origin = tile_origin(tile);
    let last = nodes.len() - 2;
    for (i, pair) in nodes.windows(2).enumerate() {
        let (from, to) = (pair[0], pair[1]);
        let middle = [(from.x + to.x) / 2.0, (from.y + to.y) / 2.0];
        let is_low = from.z < 0.31 && to.z < 0.31;
        let is_on_ground = !road.is_bridge && ((from.z == 0.0 && to.z == 0.0) || (deck.is_footway && is_low));
        let is_here = (0..2).all(|axis| (middle[axis] - (origin[axis] + TILE_SIZE / 2.0)).abs() <= TILE_SIZE / 2.0);
        if !is_here || is_on_ground {
            continue;
        }
        let segment = Segment::new(plan, tile, &deck, [from, to], ceiling);
        if !road.is_bridge && is_low {
            segment.add_strip(mesh, [from, to], [-deck.half_width, deck.half_width], 0.05, 0, ASPHALT);
            continue;
        }
        let ends = [i == 0, i == last];
        add_carriageway(mesh, &segment, ends, middle);
        sides::add_roadsides(mesh, &segment, ends);
        sides::add_curbs(mesh, &segment, i as f64);
        if road.is_bridge {
            underside::add_underside(mesh, &segment, ends[1], middle, length);
        }
    }
}

/// Проезжая часть или пешеходная дорожка, у воды с деформационными швами.
fn add_carriageway(mesh: &mut TileMeshBuilder, segment: &Segment<'_>, ends: [bool; 2], [x, y]: [f64; 2]) {
    let Segment { deck, from, to, length, .. } = *segment;
    let (road, half) = (deck.road, deck.half_width);
    if deck.is_footway {
        let runs = segment.runs(|at| {
            let is_crossed = probe_crossings(road, &segment.nearby, [at.x, at.y, at.z], [0.0, 0.0], segment.direction).is_on_carriageway;
            if is_crossed { Cover::Road } else { Cover::Open }
        });
        for (start, end, _) in runs.into_iter().filter(|&(_, _, cover)| cover == Cover::Open) {
            let is_asphalt = road.is_extra_deck && road.first_point()[0] < 0.0;
            let (material, color) = if is_asphalt { (0, ASPHALT) } else { (1, [150.0, 146.0, 138.0]) };
            segment.add_strip(mesh, [start, end], [-half, half], 0.05, material, color);
        }
    } else {
        segment.add_strip(mesh, [from, to], [-half, half], 0.05, 0, ASPHALT);
        if deck.is_water_bridge && !deck.is_troitsky && road.nevsky_half == 0 && length > 1.0 {
            let seams = [(from, [0.08 / length, 0.4 / length]), (to, [1.0 - 0.4 / length, 1.0 - 0.08 / length])];
            for (node, seam) in seams.into_iter().zip(ends).filter_map(|(seam, is_end)| is_end.then_some(seam)) {
                let is_continued = segment.nearby.iter().any(|other| {
                    let is_at = |[x, y]: [f64; 2]| length2(x - node.x, y - node.y) < 0.6;
                    other.road.is_bridge && other.road.class < 5 && (is_at(other.start) || is_at(other.end()))
                });
                if !is_continued {
                    segment.add_strip(mesh, seam.map(|t| segment.at(t)), [-half, half], 0.058, 0, [70.0, 40.0, 74.0]);
                }
            }
        }
    }
    if road.nevsky_half > 0 {
        segment.add_strip(mesh, [from, to], [half - 0.05, half + nevsky_roadside_width(road, x, y)], 0.045, 0, ASPHALT);
    }
}
