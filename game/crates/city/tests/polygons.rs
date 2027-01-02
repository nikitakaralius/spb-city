//! Сверка действий с многоугольниками со старой игрой. Эталон снимает `game/tools/city-polygons-reference.ts`.

mod plan_kit;

use city::geometry::clip::{
    Ends, JoinStyle, Operation, Path, Point, Polygon, clip_paths, clip_to_polygons, offset_paths, offset_paths_with, to_path,
};
use city::geometry::{fill_polygon, triangulate};
use city::tiles::TileMeshBuilder;
use plan_kit::{PLAN, assert_print};
use shared::digest::{Dice, Digest};

const REFERENCE: &str = include_str!("polygons.json");
const OPERATIONS: [Operation; 3] = [Operation::Intersection, Operation::Union, Operation::Difference];
const SIZES: [(u32, u32); 4] = [(6, 100), (12, 37), (60, 11), (4000, 1)];

fn print_path(digest: &mut Digest, path: &[Point]) {
    digest.numbers(&path.iter().flat_map(|point| [point.x as f64, point.y as f64]).collect::<Vec<_>>());
}

fn print_paths(digest: &mut Digest, paths: &[Path]) {
    digest.number(paths.len() as f64);
    for path in paths {
        print_path(digest, path);
    }
}

fn print_polygon(digest: &mut Digest, polygon: &Polygon) {
    print_path(digest, &polygon.outer);
    print_paths(digest, &polygon.holes);
}

fn scatter(dice: &mut Dice, count: u32, size: u32, step: u32) -> Path {
    (0..count).map(|_| Point::new(i64::from(dice.below(size) * step), i64::from(dice.below(size) * step))).collect()
}

fn boxes(dice: &mut Dice, count: u32, size: u32, step: u32) -> Vec<Path> {
    let draw = |_| {
        let [x, y] = [0, 1].map(|_| i64::from(dice.below(size) * step));
        let [w, h] = [0, 1].map(|_| i64::from((1 + dice.below(size)) * step));
        let mut path = vec![Point::new(x, y), Point::new(x + w, y), Point::new(x + w, y + h), Point::new(x, y + h)];
        if dice.below(3) == 0 {
            path.reverse();
        }
        path
    };
    (0..count).map(draw).collect()
}

fn shapes(dice: &mut Dice, size: u32, step: u32) -> [Vec<Path>; 2] {
    let corners = 3 + dice.below(9);
    let mut subjects = vec![scatter(dice, corners, size, step)];
    let count = dice.below(4);
    subjects.extend(boxes(dice, count, size, step));
    let mut clips = vec![];
    if dice.below(4) > 0 {
        let count = dice.below(4);
        clips = boxes(dice, count, size, step);
        let corners = 3 + dice.below(5);
        clips.push(scatter(dice, corners, size, step));
    }
    [subjects, clips]
}

fn check_batches(name: &str, seed: u32, mut run: impl FnMut(&mut Digest, &mut Dice, u32, u32)) {
    for (kind, (size, step)) in SIZES.into_iter().enumerate() {
        for batch in 0..20 {
            assert_print(REFERENCE, &format!("{name} {kind} {batch}"), |digest| {
                let mut dice = Dice::new(1000 * kind as u32 + batch + seed);
                for _ in 0..100 {
                    run(digest, &mut dice, size, step);
                }
            });
        }
    }
}

#[test]
fn clip_paths_random_shapes_returns_same_points_as_clipper() {
    check_batches("clip", 0, |digest, dice, size, step| {
        // Arrange
        let [subjects, clips] = shapes(dice, size, step);

        // Act
        // Assert
        for operation in OPERATIONS {
            print_paths(digest, &clip_paths(operation, &subjects, &clips));
        }
    });
}

#[test]
fn clip_to_polygons_random_shapes_nests_holes_as_clipper() {
    check_batches("polygons", 500, |digest, dice, size, step| {
        // Arrange
        let [subjects, clips] = shapes(dice, size, step);

        // Act
        // Assert
        for operation in OPERATIONS {
            let polygons = clip_to_polygons(operation, &subjects, &clips);
            digest.number(polygons.len() as f64);
            polygons.iter().for_each(|polygon| print_polygon(digest, polygon));
        }
    });
}

#[test]
fn offset_paths_random_shapes_returns_same_points_as_clipper() {
    check_batches("offset", 700, |digest, dice, size, step| {
        // Arrange
        let [subjects, _] = shapes(dice, size, step);
        let distance = dice.between(-3.0, 6.0);

        // Act
        // Assert
        for ends in [Ends::Closed, Ends::Round, Ends::Flat] {
            for joins in [JoinStyle::Round, JoinStyle::Sharp] {
                print_paths(digest, &offset_paths_with(&subjects, distance, ends, joins));
            }
        }
    });
}

#[test]
fn triangulate_random_rings_cuts_same_triangles_as_old_game() {
    check_batches("triangles", 900, |digest, dice, size, step| {
        // Arrange
        let ring_count = 1 + dice.below(5);
        let counts: Vec<u32> = (0..ring_count).map(|ring| if ring > 0 { 1 + dice.below(6) } else { 3 + dice.below(120) }).collect();
        let mut holes = vec![];
        let mut points = vec![];
        for count in counts {
            holes.push(points.len());
            points.extend(scatter(dice, count, size, step).into_iter().map(Point::to_meters));
        }

        // Act
        let triangles = triangulate(&points, &holes[1..]);

        // Assert
        digest.numbers(&triangles);
    });
}

fn print_filled(digest: &mut Digest, polygons: &[Polygon]) {
    let mut mesh = TileMeshBuilder::for_tile();
    for polygon in polygons {
        digest.number(1.0);
        print_polygon(digest, polygon);
        fill_polygon(&mut mesh, polygon, |mesh, x, y| mesh.add_vertex([x, 1.0, -y], 9, [0.0, 1.0, 0.0], [1.0, 2.0, 3.0], [0.0, 0.0]));
    }
    digest.numbers(&mesh.finish().map(|mesh| mesh.indices).unwrap_or_default());
}

#[test]
fn clip_city_buildings_returns_same_outlines_as_old_game() {
    let plan = &*PLAN;
    let count = plan.city.buildings.count;
    for batch in 0..count.div_ceil(4000) {
        assert_print(REFERENCE, &format!("buildings {batch}"), |digest| {
            for building in (batch * 4000..count.min(batch * 4000 + 4000)).step_by(9) {
                // Arrange
                let rings = plan.rings_of(building);
                let [x, y] = rings[0][0];
                let paths: Vec<Path> = rings.into_iter().map(|ring| to_path(ring, [x - 50.0, y - 50.0])).collect();

                // Act
                // Assert
                for (distance, joins) in [(-1.5, JoinStyle::Sharp), (0.6, JoinStyle::Sharp), (-0.4, JoinStyle::Round)] {
                    print_paths(digest, &offset_paths_with(&paths, distance, Ends::Closed, joins));
                }
                print_filled(digest, &clip_to_polygons(Operation::Union, &paths, &[]));
            }
        });
    }
}

#[test]
fn clip_city_roads_leaves_same_blocks_as_old_game() {
    let roads = &PLAN.city.roads;
    for batch in 0..20 {
        assert_print(REFERENCE, &format!("streets {batch}"), |digest| {
            let mut dice = Dice::new(5000 + batch);
            for _ in 0..15 {
                // Arrange
                let road = &roads[dice.below(roads.len() as u32) as usize];
                let [x, y] = road.point(0).map(|v| (v / 250.0).floor() * 250.0);
                let is_near = |[px, py]: [f64; 2]| (px - x - 125.0).abs() < 150.0 && (py - y - 125.0).abs() < 150.0;
                let points = |road: &shared::city::Road| (0..road.point_count()).map(|i| road.point(i)).collect::<Vec<_>>();
                let near = roads.iter().map(|road| (road, points(road))).filter(|(_, points)| points.iter().any(|&point| is_near(point)));
                let outlines: Vec<Path> =
                    near.flat_map(|(road, points)| offset_paths(&[to_path(points, [x, y])], road.width / 2.0, Ends::Round)).collect();
                let frame = [(-1500, -1500), (26500, -1500), (26500, 26500), (-1500, 26500)].map(|(x, y)| Point::new(x, y)).to_vec();

                // Act
                let union = clip_paths(Operation::Union, &outlines, &[]);
                let blocks = clip_paths(Operation::Difference, &[frame], &union);
                let smooth = offset_paths(&offset_paths(&blocks, -1.6, Ends::Closed), 1.6, Ends::Closed);

                // Assert
                print_paths(digest, &blocks);
                print_paths(digest, &smooth);
                print_filled(digest, &clip_to_polygons(Operation::Difference, &smooth, &outlines[..outlines.len().min(2)]));
            }
        });
    }
}
