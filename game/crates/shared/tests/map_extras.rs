//! Сверка мелких частей карты и светофоров со старой игрой бит в бит. Отпечатки снимает `node game/tools/map-extras-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod map_kit;

use map_kit::{client_file, decoded_city, flag};
use shared::city::plantings::{FlowerbedShape, TREE_ROWS, flowerbeds, garden_paved_areas, shrub_beds};
use shared::city::{
    District, RailwayBridgeSpan, Road, extra_jets, fountains, has_embankment_stairs, is_pier_excluded, is_troitsky_bridge,
    row_section_placements,
};
use shared::digest::Digest;
use shared::places::summer_garden;
use shared::traffic::{CityUsage, ParkingSides, TrafficSignals, parking_sides, road_mid_point};

fn assert_print(name: &str, run: impl FnOnce(&mut Digest)) {
    map_kit::assert_print(include_str!("map_extras.json"), name, run);
}

#[test]
fn fountains_and_plantings_match_old_game() {
    assert_print("fountains", |digest| {
        for fountain in fountains() {
            digest.numbers(&[fountain.x, fountain.y, fountain.radius]);
            digest.numbers(fountain.outline.as_deref().unwrap_or_default().as_flattened());
            let basin = fountain.basin.map(|b| vec![b.length, b.width, b.cos_yaw, b.sin_yaw, f64::from(b.jet_rows)]);
            digest.numbers(&basin.unwrap_or_default());
        }
        digest.numbers(extra_jets().map(|jet| [jet.x, jet.y, jet.height, jet.strength]).as_flattened());
    });
    assert_print("plantings", |digest| {
        for outline in garden_paved_areas() {
            digest.numbers(outline.as_flattened());
        }
        for row in TREE_ROWS {
            let ends = [row.from, row.to].concat();
            digest.numbers(&ends.into_iter().chain(row.kind.map(f64::from)).collect::<Vec<_>>());
        }
        for bed in shrub_beds() {
            digest.numbers(&[bed.x, bed.y, bed.size[0], bed.size[1]]);
        }
        for bed in flowerbeds() {
            match bed.shape {
                FlowerbedShape::Bowl => digest.text("bowl").numbers(&[bed.x, bed.y]),
                FlowerbedShape::Ball => digest.text("ball").numbers(&[bed.x, bed.y]),
                FlowerbedShape::Carpet { degrees, length, width } => digest.text("carpet").numbers(&[bed.x, bed.y, degrees, length, width]),
            };
        }
        for path in summer_garden::trellises() {
            digest.numbers(path.as_flattened());
        }
        digest.numbers(summer_garden::FOUNTAINS.as_flattened());
        let cars: Vec<_> = row_section_placements().map(|car| [car.x, car.y, car.degrees, f64::from(car.flags)]).collect();
        digest.numbers(cars.as_flattened());
    });
}

#[test]
fn banks_and_piers_match_old_game() {
    let city = decoded_city();
    assert_print("banks", |digest| {
        let tests: [fn(f64, f64) -> bool; 3] = [|x, y| (x - 6290.0).abs() + (y + 3780.0).abs() < 290.0, |_, _| true, |_, _| false];
        for is_water in tests {
            let span = RailwayBridgeSpan::new(is_water);
            let [x, y] = span.start;
            let [dx, dy] = span.direction;
            digest.numbers(&[x, y, dx, dy, span.start_along, span.end_along, f64::from(span.span_count), span.half_width]);
            digest.numbers(&span.piers);
        }
        let bridges: Vec<&Road> = city.roads.iter().filter(|road| road.is_bridge).collect();
        for polygon in city.water.values().flatten() {
            for edge in 0..polygon.outline.len() / 2 {
                digest.number(flag(has_embankment_stairs(&polygon.outline, edge, bridges.iter().copied())));
            }
        }
    });
    assert_print("piers", |digest| {
        for road in &city.roads {
            digest.number(flag(is_troitsky_bridge(&city, road)));
            for [x, y] in (0..road.point_count()).map(|i| road.point(i)) {
                digest.number(flag(is_pier_excluded(road, x, y)));
            }
        }
    });
}

#[test]
fn district_metro_string_matches_old_game() {
    // Arrange
    let source = String::from_utf8(client_file("../src/engine/page/traffic/metro.data.ts")).unwrap();
    let packed = source.split(['"', '\'', '`']).max_by_key(|part| part.len()).unwrap();

    // Act
    let district = District::decode(packed).unwrap();

    // Assert
    assert_print("metro", |digest| {
        let District { lots, power_lines, construction_sites, metro_cars, rail_lines } = &district;
        let sizes = [lots.len(), power_lines.len(), construction_sites.len(), metro_cars.len(), rail_lines.len()];
        digest.numbers(&sizes.map(|size| size as f64));
        for lot in lots {
            digest.numbers(&[f64::from(lot.kind), lot.x, lot.y, lot.length, lot.width, lot.angle]);
            digest.numbers(lot.outline.as_flattened());
        }
        for line in power_lines {
            digest.number(flag(line.is_high_voltage)).numbers(line.path.as_flattened());
        }
        for site in construction_sites {
            digest.numbers(&[site.x, site.y, site.angle, site.numbers[0] as f64, site.numbers[1] as f64]);
        }
        for car in metro_cars {
            digest.numbers(&[car.x, car.y, car.angle]);
        }
        for line in rail_lines {
            digest.numbers(line.as_flattened());
        }
    });
}

#[test]
fn district_truncated_string_reports_bad_pack() {
    // Act
    let result = District::decode("gICA");

    // Assert
    assert!(result.is_err());
}

#[test]
fn street_cars_usage_and_parking_match_old_game() {
    let city = decoded_city();
    let usage = CityUsage::new(&city);
    assert_print("usage", |digest| {
        for x in (-15600..18000).step_by(170) {
            for y in (-17600..17000).step_by(170) {
                let around = usage.around(f64::from(x), f64::from(y));
                digest.numbers(&[around.density, around.home, around.center, around.industrial]);
            }
        }
        for road in &city.roads {
            let parking = match parking_sides(road) {
                ParkingSides::Nowhere => 0.0,
                ParkingSides::Left => 1.0,
                ParkingSides::Right => -1.0,
                ParkingSides::Both => 2.0,
            };
            digest.numbers(&road_mid_point(road)).number(parking);
        }
    });
}

#[test]
fn traffic_signals_whole_city_match_old_game() {
    let city = decoded_city();
    let signals = TrafficSignals::new(&city);
    assert_print("signals", |digest| {
        for road in &city.roads {
            for stop in signals.stops.get(&road.index).into_iter().flatten() {
                let mask = flag(stop.stops_forward) + 2.0 * flag(stop.stops_backward);
                digest.number(road.index as f64);
                digest.numbers(&[stop.segment as f64, stop.along, mask, stop.forward_distance, stop.backward_distance, stop.phase]);
            }
        }
        for post in &signals.posts {
            digest.numbers(&[post.x, post.y, post.height, post.direction[0], post.direction[1], post.side, post.phase]);
        }
    });
}
