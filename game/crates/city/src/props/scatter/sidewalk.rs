use std::f64::consts::PI;

use shared::city::{Road, TILE_SIZE, hash01};

use super::{CurbSpot, CurbWalk, StreetSpace, is_central, walk_curbs};
use crate::props::street_kit::{Prop, Spot, StreetKit};

/// Расставляет киоски, кадки, клумбы, штендеры, цепи, часы и ремонт. `is_square`: улица зовётся площадью или мостом,
/// на ней не ставят ничего у домов.
pub fn scatter_sidewalk_furniture<'a>(
    roads: impl Iterator<Item = &'a Road>,
    origin: [f64; 2],
    space: &mut impl StreetSpace,
    kit: &mut StreetKit<'_>,
    is_square: impl Fn(&Road) -> bool,
) {
    let is_central = is_central(origin);
    let walk = CurbWalk { narrowest: 5.0, stride: if is_central { 13.0 } else { 31.0 } };
    let first_step = |road: &Road, side: f64| 11.0 + hash01(road.index as f64, side + 70.0) * 12.0;
    walk_curbs(roads, origin, &walk, first_step, |spot| {
        let roll = hash01(spot.index() * 13.0 + spot.edge, spot.along * 3.0 + spot.side * 5.0);
        let seed = hash01(spot.index() * 29.0 + spot.edge, spot.along * 11.0 + spot.side);
        if !is_square(spot.road)
            && let Some((prop, radius, nearest, turn)) = pick_by_wall(roll, seed, is_central, spot.road.class < 3)
            && let Some(place) = claim_deepest(spot, origin, space, radius, nearest)
        {
            let yaw = turn.map_or(spot.yaw(), |turn| spot.yaw() + PI / 2.0 + turn);
            kit.place(prop, place, yaw, seed);
        }
        if spot.along + CURB_SHIFT < spot.edge_length {
            place_by_curb(spot, origin, space, kit, seed, is_central);
        }
    });
}

/// Предмет у домов: что, радиус, насколько близко к дороге можно. Штендер стоит поперёк
/// тротуара и чуть повёрнут.
fn pick_by_wall(roll: f64, seed: f64, is_central: bool, is_main: bool) -> Option<(Prop, f64, f64, Option<f64>)> {
    let choice = match roll {
        ..0.05 if is_central => (Prop::Planter, 1.0, 3.3, None),
        ..0.2 if is_central => return None,
        ..0.21 if is_central && is_main => (Prop::Kiosk, 1.5, 3.3, None),
        ..0.25 if is_central => return None,
        ..0.36 if is_central => (Prop::SandwichBoard, 0.5, 3.3, Some((seed - 0.5) * 0.5)),
        ..0.46 if is_central => (Prop::Vase, 0.6, 3.3, None),
        ..0.5 if is_central => (Prop::FlowerBed, 1.7, 4.0, None),
        ..0.515 if is_central && is_main => (Prop::VentPavilion, 1.8, 4.5, None),
        ..0.57 if is_central => (Prop::Planter, 0.5, 3.3, None),
        ..0.035 if !is_central => (Prop::Kiosk, 1.5, 3.3, None),
        0.1..0.2 if !is_central => (Prop::FlowerBed, 1.7, 4.0, None),
        _ => return None,
    };
    Some(choice)
}

/// Самое далёкое от дороги свободное место.
fn claim_deepest(spot: &CurbSpot<'_>, origin: [f64; 2], space: &mut impl StreetSpace, radius: f64, nearest: f64) -> Option<Spot> {
    let mut offset = 11.0;
    while offset >= nearest + radius * 0.75 {
        let at = spot.aside(offset);
        let is_on_lawn = |reach: f64| space.is_on_lawn([at[0] + spot.direction[0] * reach, at[1] + spot.direction[1] * reach]);
        if is_inside(origin, at)
            && spot.has_sidewalk_behind(space, at)
            && ![0.0, radius, -radius].into_iter().any(is_on_lawn)
            && space.claim(at, radius)
        {
            return Some([at[0] - origin[0], at[1] - origin[1], 0.16]);
        }
        offset -= 0.8;
    }
    None
}

fn is_inside([left, bottom]: [f64; 2], [x, y]: [f64; 2]) -> bool {
    x > left && y > bottom && x < left + TILE_SIZE && y < bottom + TILE_SIZE
}

/// Насколько дальше по улице стоит то, что у бордюра.
const CURB_SHIFT: f64 = 6.2;

fn place_by_curb(
    spot: &CurbSpot<'_>,
    origin: [f64; 2],
    space: &mut impl StreetSpace,
    kit: &mut StreetKit<'_>,
    seed: f64,
    is_central: bool,
) {
    let roll = hash01(spot.index() * 41.0 + spot.edge, spot.along * 5.0 + spot.side * 3.0);
    let yaw = spot.yaw();
    let choice = match roll {
        ..0.22 if is_central => Some((Prop::ChainPosts { posts: 5 }, 0.5, 0.5, yaw)),
        ..0.32 => Some((Prop::BikeRack, 1.05, 1.4, yaw)),
        ..0.36 if is_central => Some((Prop::Clock, 0.8, 0.5, yaw + PI / 2.0)),
        ..0.4 => Some((Prop::Mailbox, 0.7, 0.4, yaw + PI)),
        ..0.43 => Some((Prop::Roadworks, 1.35, 1.5, yaw)),
        _ => None,
    };
    if let Some((prop, offset, radius, yaw)) = choice {
        let at = spot.forward(CURB_SHIFT).aside(offset);
        let mut is_clear = is_inside(origin, at) && spot.has_sidewalk_behind(space, at) && space.claim(at, radius);
        if let Prop::ChainPosts { .. } = prop {
            is_clear = is_clear && [-3.5, 3.5].into_iter().all(|end| space.claim(spot.forward(CURB_SHIFT + end).aside(0.5), 0.3));
        }
        if is_clear {
            kit.place(prop, [at[0] - origin[0], at[1] - origin[1], 0.16], yaw, seed);
        }
    }
    let width = spot.road.width;
    if roll > 0.86 && roll < 0.93 && spot.road.class < 4 && width >= 6.0 {
        let lane = if width > 10.0 { width / 2.0 - 1.75 - 3.4 } else { width / 4.0 };
        let [x, y] = [spot.at[0] + spot.normal[0] * lane, spot.at[1] + spot.normal[1] * lane];
        kit.steam([x - origin[0], y - origin[1], 0.05], seed);
    }
}
