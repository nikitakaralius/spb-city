//! Сверка города по плиткам и основы плиток со старой игрой. Эталон снимает `game/tools/city-plan-reference.ts`.

mod plan_kit;

use city::tiles::{
    MASK_CLEARINGS, TREE_CLEARINGS, TileMeshBuilder, YARD_CLEARINGS, is_sleeping_district, nearest_road, obstacle_cells, parking_spots,
    road_segments, tile_origin,
};
use city::traffic::{PARKED_RAIL_CARS, parking_occupancy};
use plan_kit::{PLAN, assert_print, flag, print_lists, print_mesh};
use shared::city::TILE_COUNT;
use shared::digest::{Dice, Digest};

const REFERENCE: &str = include_str!("plan.json");

fn check(name: &str, run: impl FnOnce(&mut Digest)) {
    assert_print(REFERENCE, name, run);
}

#[test]
fn open_plan_whole_city_places_lots_and_lines_as_old_game() {
    // Arrange
    let plan = &*PLAN;

    // Act
    // Assert
    check("lots", |digest| {
        for tile in 0..TILE_COUNT {
            digest.number(plan.lots.in_tile(tile).len() as f64);
            for item in plan.lots.in_tile(tile) {
                let lot = &item.lot;
                digest.numbers(&[f64::from(lot.kind), lot.x, lot.y, lot.angle, lot.length, lot.width, flag(item.is_extra)]);
                digest.numbers(lot.outline.as_flattened());
            }
        }
    });
    check("parkingSpots", |digest| {
        for item in (0..TILE_COUNT).flat_map(|tile| plan.lots.in_tile(tile)) {
            let spots = parking_spots(&item.lot).into_iter();
            let numbers: Vec<_> =
                spots.flat_map(|spot| [spot.at[0], spot.at[1], spot.direction[0], spot.direction[1], flag(spot.is_across)]).collect();
            digest.numbers(&numbers);
        }
    });
    check("powerWires", |digest| {
        for tile in 0..TILE_COUNT {
            digest.numbers(&plan.power_wires.in_tile(tile).flat_map(|wire| [wire.from, wire.to]).flatten().collect::<Vec<_>>());
        }
    });
    check("paths", |digest| {
        for path in (0..TILE_COUNT).flat_map(|tile| plan.paths.in_tile(tile)) {
            digest.numbers(&[f64::from(path.kind), flag(path.is_extra)]).numbers(&path.points);
        }
    });
    check("groundAreas", |digest| {
        for area in (0..TILE_COUNT).flat_map(|tile| plan.ground_areas.in_tile(tile)) {
            digest.numbers(&[f64::from(area.layer), flag(area.is_hole), flag(area.mask_color.is_some())]);
            digest.numbers(area.outline.as_flattened());
        }
    });
    check("clearSpots", |digest| {
        print_lists(digest, plan.clear_spots.iter().map(|spot| [spot.x, spot.y, spot.radius, spot.wire_radius.unwrap_or(0.0)]));
    });
    check("viewCorridors", |digest| {
        for corridor in &plan.view_corridors {
            digest.numbers([corridor.place, corridor.viewer].as_flattened());
        }
    });
}

#[test]
fn open_plan_whole_city_places_roads_and_points_as_old_game() {
    // Arrange
    let plan = &*PLAN;

    // Act
    // Assert
    check("roads", |digest| {
        for tile in 0..TILE_COUNT {
            digest.numbers(&plan.roads_in(tile).map(|road| road.index as f64).collect::<Vec<_>>());
        }
    });
    check("clipsDashes", |digest| {
        let clipped = plan.city.roads.iter().filter(|road| road.clips_dashes);
        digest.numbers(&clipped.map(|road| road.index as f64).collect::<Vec<_>>());
    });
    check("tram", |digest| print_lists(digest, (0..TILE_COUNT).flat_map(|tile| plan.tram_in(tile))));
    check("rail", |digest| print_lists(digest, (0..TILE_COUNT).flat_map(|tile| plan.rail_in(tile))));
    check("paintTracks", |digest| print_lists(digest, (0..TILE_COUNT).flat_map(|tile| plan.paint_tracks_in(tile))));
    check("streetNodes", |digest| {
        for node in (0..TILE_COUNT).flat_map(|tile| plan.street_nodes.in_tile(tile)) {
            digest.numbers(&[f64::from(node.kind), node.x, node.y, f64::from(node.value)]);
        }
    });
    check("cityStreetNodes", |digest| {
        for node in &plan.city.street_nodes {
            digest.numbers(&[f64::from(node.kind), node.x, node.y, f64::from(node.value)]);
        }
    });
    check("passages", |digest| {
        for passage in (0..TILE_COUNT).flat_map(|tile| plan.passages_in(tile)) {
            digest.number(passage.width).numbers(&passage.path);
        }
    });
    check("signalPosts", |digest| {
        for post in (0..TILE_COUNT).flat_map(|tile| plan.signal_posts.in_tile(tile)) {
            digest.numbers(&[post.x, post.y]);
        }
    });
    check("pointsOfInterest", |digest| {
        for point in (0..TILE_COUNT).flat_map(|tile| plan.points_of_interest.in_tile(tile)) {
            digest.numbers(&[point.x, point.y]).text(&point.name);
        }
    });
    check("junctions", |digest| {
        for road in &plan.city.roads {
            for [x, y] in (0..road.point_count()).map(|i| road.point(i)) {
                digest.number(flag(plan.junctions.is_at(x, y)));
            }
        }
    });
    check("parkingOccupancy", |digest| {
        for road in &plan.city.roads {
            digest.number(parking_occupancy(&plan.usage, road));
        }
    });
}

#[test]
fn ask_tile_helpers_random_places_answer_as_old_game() {
    // Arrange
    let plan = &*PLAN;

    // Act
    // Assert
    check("parkedRailCars", |digest| {
        print_lists(digest, PARKED_RAIL_CARS.map(|car| [car.x, car.y, car.degrees, f64::from(car.flags)]));
    });
    check("clearings", |digest| {
        print_lists(digest, TREE_CLEARINGS.iter().chain(&MASK_CLEARINGS).chain(&YARD_CLEARINGS));
    });
    check("sleepingDistricts", |digest| {
        let mut dice = Dice::new(11);
        for _ in 0..20000 {
            let (x, y) = (dice.between(-15000.0, 17500.0), dice.between(-17000.0, 16500.0));
            digest.number(flag(is_sleeping_district(x, y)));
        }
    });
    check("nearestRoad", |digest| {
        let mut dice = Dice::new(12);
        for tile in (0..TILE_COUNT).step_by(7) {
            let segments = road_segments(plan.roads_in(tile));
            let numbers = segments.iter().flat_map(|s| [s.from[0], s.from[1], s.to[0], s.to[1], s.half_width, f64::from(s.class)]);
            digest.numbers(&numbers.collect::<Vec<_>>());
            let [x, y] = tile_origin(tile);
            for _ in 0..40 {
                let (x, y, limit) = (x + dice.between(0.0, 500.0), y + dice.between(0.0, 500.0), dice.between(0.0, 60.0));
                let near = nearest_road(&segments, x, y, limit);
                digest.numbers(&near.map_or(vec![], |near| vec![near.distance, f64::from(near.class)]));
            }
        }
    });
    check("rings", |digest| {
        for building in (0..plan.city.buildings.count).step_by(5) {
            print_lists(digest, plan.rings_of(building).iter().map(|ring| ring.as_flattened()));
        }
    });
}

fn shake(mesh: &mut TileMeshBuilder, seed: u32, has_details: bool) {
    let mut dice = Dice::new(seed);
    let mut draw = |mesh: &mut TileMeshBuilder, count: u32| {
        for i in 0..count {
            let spots = [(); 3].map(|()| [dice.between(0.0, 500.0), dice.between(0.0, 9.0), -dice.between(0.0, 500.0)]);
            let [a, b, c] = spots.map(|spot| {
                let material = dice.below(45) as i16;
                let normal = [(); 3].map(|()| dice.between(-1.0, 1.0));
                let color = [dice.between(-40.0, 300.0), dice.between(0.0, 255.0), 7.6];
                let uv = [dice.between(-900.0, 900.0), dice.between(-9000.0, 9000.0)];
                mesh.add_vertex_with_alpha(spot, material, normal, color, uv, dice.between(0.0, 255.0))
            });
            if i % 2 == 1 { mesh.add_triangle(a, b, c) } else { mesh.add_quad(a, b, c, b) }
        }
    };
    draw(mesh, 400);
    if has_details {
        mesh.add_details(|mesh| draw(mesh, 150));
    }
    draw(mesh, 60);
}

#[test]
fn build_tile_mesh_random_triangles_packs_as_old_game() {
    // Arrange
    let mut mesh = TileMeshBuilder::for_tile();
    shake(&mut mesh, 21, false);
    let mut extra = TileMeshBuilder::for_tile();
    shake(&mut extra, 23, false);

    // Act
    mesh.join(extra);
    let mesh = mesh.finish().unwrap();

    // Assert
    check("tileMesh", |digest| {
        print_mesh(digest, &mesh);
        digest.numbers(&obstacle_cells(&mesh));
    });
}

#[test]
fn build_street_mesh_with_details_splits_as_old_game() {
    // Arrange
    let mut mesh = TileMeshBuilder::for_street();
    shake(&mut mesh, 22, true);

    // Act
    let mesh = mesh.finish().unwrap();

    // Assert
    let split = mesh.split.as_ref().unwrap();
    check("streetMesh", |digest| {
        print_mesh(digest, &mesh);
        digest.number(split.main_count as f64).numbers(&split.block_starts).number(split.top).numbers(&obstacle_cells(&mesh));
    });
}
