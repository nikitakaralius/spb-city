use std::f64::consts::PI;

use shared::city::{Road, hash01};
use shared::js::atan2;
use shared::math::length2;
use shared::traffic::{ParkingSides, parking_sides};

use super::{CurbSpot, CurbWalk, StreetSpace, is_central, walk_curbs};
use crate::props::street_kit::{Prop, StreetKit};

/// Расставляет вдоль тротуаров урны, знаки, тумбы, щиты, паркоматы, самокаты и сугробы.
pub fn scatter_street_clutter<'a>(
    roads: impl Iterator<Item = &'a Road>,
    origin: [f64; 2],
    space: &mut impl StreetSpace,
    kit: &mut StreetKit<'_>,
) {
    let is_central = is_central(origin);
    let walk = CurbWalk { narrowest: 5.0, stride: if is_central { 15.5 } else { 24.0 } };
    let first_step = |road: &Road, side: f64| 6.0 + hash01(road.index as f64, side + 40.0) * 18.0;
    walk_curbs(roads, origin, &walk, first_step, |spot| {
        let roll = hash01(spot.index() * 31.0 + spot.edge, spot.along * 7.0 + spot.side);
        let seed = hash01(spot.index() * 17.0 + spot.edge, spot.along * 5.0 + spot.side + 9.0);
        let yaw = spot.yaw();
        let is_main = spot.road.class < 3;
        let choice = match roll {
            ..0.26 => Some((Prop::LitterBin, 0.75, 0.3, yaw)),
            ..0.42 => {
                let across = atan2(-spot.direction[0] * spot.side, spot.direction[1] * spot.side);
                Some((Prop::RoadSign, 0.55, 0.3, across + PI))
            }
            ..0.47 if is_main && is_central => Some((Prop::AdvertColumn, 1.5, 1.1, yaw)),
            ..0.53 if is_main => Some((Prop::LightBox, 1.1, 0.9, yaw + PI / 2.0)),
            ..0.6 => (length2(spot.at[0] + 150.0, spot.at[1]) > 430.0).then_some((Prop::Cabinet, 0.8, 0.6, yaw)),
            ..0.65 if is_central && parking_sides(spot.road) != ParkingSides::Nowhere => Some((Prop::ParkingMeter, 0.7, 0.35, yaw)),
            ..0.7 if is_central => Some((Prop::Scooters, 1.0, 1.2, yaw)),
            _ => None,
        };
        if let Some((prop, offset, radius, yaw)) = choice {
            let at = spot.aside(offset);
            if spot.has_sidewalk_behind(space, at) && space.claim(at, radius) {
                kit.place(prop, [at[0] - origin[0], at[1] - origin[1], 0.16], yaw, seed);
            }
        }
        if seed < 0.16 && spot.along + 7.0 < spot.edge_length {
            add_heap(&spot.forward(7.0), origin, space, kit, [roll, seed]);
        }
    });
}

fn add_heap(spot: &CurbSpot<'_>, origin: [f64; 2], space: &mut impl StreetSpace, kit: &mut StreetKit<'_>, [roll, seed]: [f64; 2]) {
    let at = spot.aside(0.55);
    if spot.has_sidewalk_behind(space, at) && space.claim_with_margin(at, 0.25, 3.0) {
        kit.snow_heap([at[0] - origin[0], at[1] - origin[1], 0.14], spot.yaw(), seed / 0.62, 3.0 + roll * 7.0);
    }
}
