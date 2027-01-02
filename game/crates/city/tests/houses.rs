mod plan_kit;

use std::ops::Range;

use city::geometry::wall_colors::{BRICK_WALLS, LIGHT_WALLS, MIXED_WALLS, MUTED_WALLS, ROOFS, WARM_WALLS};
use city::geometry::{FacadeGrid, houses::*};
use city::tiles::{CityPlan, TileMeshBuilder, road_segments, tile_origin};
use plan_kit::{PLAN, assert_print, flag, print_mesh};
use shared::digest::{Dice, Digest};
use shared::math::length2;

const REFERENCE: &str = include_str!("houses.json");

fn assert_rows(name: &str, run: impl Fn(&CityPlan, &mut Digest, usize, [f64; 2], Range<usize>) + Sync) {
    let plan = &*PLAN;
    std::thread::scope(|scope| {
        for rows in (0..67).collect::<Vec<usize>>().chunks(9).map(<[usize]>::to_vec) {
            let run = &run;
            scope.spawn(move || {
                for row in rows {
                    assert_print(REFERENCE, &format!("{name} {row}"), |digest| {
                        for tile in row * 65..row * 65 + 65 {
                            run(plan, digest, tile, tile_origin(tile), plan.buildings_in(tile));
                        }
                    });
                }
            });
        }
    });
}

fn print_built(digest: &mut Digest, mesh: TileMeshBuilder) {
    let built = mesh.finish();
    digest.number(flag(built.is_some()));
    if let Some(mesh) = built {
        print_mesh(digest, &mesh);
    }
}

fn height_of(house: House<'_>) -> f64 {
    house.top() - house.base()
}

fn lengths_of(ring: &[[f64; 2]]) -> impl Iterator<Item = (usize, f64)> {
    (0..ring.len()).map(|edge| {
        let (a, b) = (ring[edge], ring[(edge + 1) % ring.len()]);
        (edge, length2(b[0] - a[0], b[1] - a[1]))
    })
}

#[test]
fn palettes_всех_стилей_как_в_старой_игре() {
    assert_print(REFERENCE, "palettes", |digest| {
        for colors in [&WARM_WALLS[..], &MUTED_WALLS, &LIGHT_WALLS, &MIXED_WALLS, &BRICK_WALLS, &ROOFS] {
            digest.numbers(colors.as_flattened());
        }
        for style in 0..12 {
            for variant in 0..9 {
                digest.numbers(variant_palette(style, variant).unwrap_or_default().as_flattened());
            }
        }
    });
}

#[test]
fn balcony_columns_случайные_стены_как_в_старой_игре() {
    assert_print(REFERENCE, "balconies", |digest| {
        let mut dice = Dice::new(41);
        for i in 0..40000 {
            let (width, height) = (dice.between(3.0, 90.0), dice.between(3.0, 60.0));
            let (style, roll, kind) = (dice.below(12) as u8, dice.unit(), dice.below(8) as u8);
            let grid = FacadeGrid::new(width, height, style, roll, kind);
            let (is_main, ends) = (dice.below(2) > 0, dice.below(4));
            let columns = balcony_columns(kind, is_main, &grid, roll, [ends & 1 > 0, ends & 2 > 0]);
            let numbers: Vec<u32> = columns.iter().flat_map(|column| [column.first_bay, column.span]).collect();
            digest.numbers(&numbers).number(flag(is_balcony_bay(i, is_main)));
            digest.number(flag(is_rare_facade(style, height, roll)));
        }
    });
}

#[test]
fn house_все_дома_города_те_же_размеры_и_цвета() {
    assert_rows("houses", |plan, digest, _, [x, y], houses| {
        for house in houses.map(|number| plan.house(number)) {
            let outline = house.outline();
            let metrics = outline_metrics(&outline);
            digest.number(f64::from(house.seed())).number(f64::from(house.facade_kind()));
            digest.number(f64::from(house.series())).number(house.encoded_series());
            let OutlineMetrics { area, width, angle, cos, sin, x: middle_x, y: middle_y, half_length, half_width } = metrics;
            digest.numbers(&[area, width, angle, cos, sin, middle_x, middle_y, half_length, half_width]);
            let size = oriented_size(&outline);
            digest.numbers(&[size.direction[0], size.direction[1], size.length, size.width]);
            for is_new in [false, true] {
                digest.numbers(&house.wall_color(house.style(), house.roll(1.0), is_new));
                let variant = metrics.style_variant(house.style(), height_of(house), house.roll(1.0), length2(x, y), is_new);
                digest.number(f64::from(variant));
            }
        }
    });
}

#[test]
fn walls_все_дома_города_те_же_входы_эркеры_и_башенки() {
    assert_rows("walls", |plan, digest, tile, _, houses| {
        let roads = road_segments(plan.roads_in(tile));
        for house in houses.map(|number| plan.house(number)) {
            let (ring, style, height) = (house.outline(), house.style(), height_of(house));
            digest.number(main_facade_edge(&ring, &roads).map_or(-0.5, |edge| edge as f64));
            let spots = entrance_spots(house, &roads);
            let numbers: Vec<f64> =
                spots.iter().flat_map(|spot| [spot.at[0], spot.at[1], spot.direction[0], spot.direction[1], spot.roll]).collect();
            digest.numbers(&numbers);
            if !matches!(style, 0 | 1 | 6) {
                continue;
            }
            let cover = NeighbourCover::around(house);
            let is_covered = |x, y| cover.height_at(x, y) > 0.0;
            let turret = turret_corner(house, &ring, height, &roads, is_covered);
            digest.number(turret.map_or(-1.0, |edge| edge as f64));
            digest.numbers(turret.map(|edge| corner_turret_center(&ring, edge)).as_ref().map_or(&[][..], |center| center));
            for (edge, width) in lengths_of(&ring) {
                let front = street_front(&ring, edge, &roads);
                let shop = shopfront(house, style, front);
                digest.numbers(&[
                    f64::from(front.flags()),
                    f64::from(shop.flags()),
                    flag(is_street_facade(&ring, edge, &roads)),
                    flag(is_edge_covered(is_covered, &ring, edge)),
                ]);
                let spans = split_edge_by_cover(&cover, &ring, edge);
                let spans: Vec<f64> = spans.iter().flat_map(|span| [span.from, span.to, flag(span.is_covered)]).collect();
                let windows = bay_windows(house, &ring, edge, [width, height], style, is_covered);
                let windows: Vec<f64> = windows.iter().flat_map(|window| [window.start, window.width, f64::from(window.span)]).collect();
                digest.numbers(&spans).numbers(&windows);
                digest.number(flag(has_portico(house, style, width, &FacadeGrid::new(width, height, style, 0.5, 0))));
            }
        }
    });
}

#[test]
fn sheds_все_постройки_и_навесы_города_как_в_старой_игре() {
    assert_rows("sheds", |plan, digest, tile, origin, houses| {
        let roads = road_segments(plan.roads_in(tile));
        let around = NeighbourHouses::in_tile(plan, tile);
        let mut mesh = TileMeshBuilder::for_tile();
        let mut dice = Dice::new(tile as u32);
        for house in houses.map(|number| plan.house(number)) {
            let rings = house.rings();
            let (style, metrics) = (house.style(), outline_metrics(&rings[0]));
            let at = rings[0][0].map(|v| v + dice.between(-9.0, 9.0));
            let (height, max_base) = (dice.between(0.0, 20.0), dice.between(0.0, 20.0));
            digest.number(flag(plan.is_inside_neighbour(tile, house.number, at, height, max_base)));
            if !matches!(style, 4 | 5 | 7 | 9) {
                continue;
            }
            let variant = match style {
                7 => outbuilding_variant(house, &metrics, height_of(house), &roads, &around, length2(origin[0], origin[1])),
                _ => 2,
            };
            let doors = entrance_edges(house, [style, variant], &rings[0], &metrics, &roads, &around);
            digest.number(f64::from(variant)).numbers(&doors.iter().map(|&edge| edge as f64).collect::<Vec<_>>());
            if plan.city.buildings.flags[house.number] & 2 == 0 {
                continue;
            }
            let canopy = describe_canopy(plan, house, &rings, tile, &metrics);
            digest.numbers(&[
                f64::from(canopy.kind as u8),
                canopy.bottom,
                canopy.top,
                canopy.wall_style.map_or(-1.0, f64::from),
                canopy.post_half_width,
                canopy.post_spacing,
                canopy.inset,
            ]);
            let segments = canopy.obstacles.iter();
            let segments =
                segments.flat_map(|road| [road.from[0], road.from[1], road.to[0], road.to[1], road.half_width, f64::from(road.class)]);
            digest.numbers(&canopy.color).numbers(&segments.collect::<Vec<_>>());
            add_canopy_supports(&mut mesh, &rings, &canopy, &metrics, origin);
        }
        print_built(digest, mesh);
    });
}

#[test]
fn roofs_все_крыши_города_как_в_старой_игре() {
    assert_rows("roofs", |plan, digest, _, origin, houses| {
        let mut mesh = TileMeshBuilder::for_tile();
        mesh.walls = Some(vec![]);
        let mut parts = RoofParts::new(true);
        for house in houses.map(|number| plan.house(number)) {
            let rings = house.rings();
            let is_old = matches!(house.style(), 0 | 1 | 6 | 10) && plan.city.buildings.flags[house.number] & 3 == 0;
            let split = (is_old && house.base() < 3.0).then(|| split_by_cover(house, &rings));
            let roof = RoofPlan {
                house,
                rings: &rings,
                split_rings: split.as_ref().map_or(&rings, |(rings, _)| rings),
                firewalls: split.as_ref().map(|(_, flags)| flags.as_slice()),
                firewall_color: [166.0, 144.0, 126.0],
                eave: house.top(),
                origin,
            };
            add_roof(&mut mesh, &mut parts, roof);
        }
        add_roof_caps(&mut mesh, &parts, origin);
        let items: Vec<f64> = parts.items.iter().flat_map(|item| [item.at[0], item.at[1], item.at[2], item.packed()]).collect();
        let dormers = parts.dormers.iter();
        let dormers: Vec<f64> =
            dormers.flat_map(|dormer| [dormer.at[0], dormer.at[1], dormer.at[2], dormer.angle, flag(dormer.is_antenna)]).collect();
        let walls: Vec<f64> = mesh.walls.iter().flatten().flat_map(wall_numbers).collect();
        digest.numbers(&items).numbers(&dormers).numbers(&walls);
        print_built(digest, mesh);
    });
}

fn split_by_cover(house: House<'_>, rings: &[Ring]) -> (Vec<Ring>, Vec<Vec<bool>>) {
    let cover = NeighbourCover::around(house);
    let split = |ring: &Ring| {
        let edges = (0..ring.len()).flat_map(|edge| {
            let (a, b) = (ring[edge], ring[(edge + 1) % ring.len()]);
            let spans = split_edge_by_cover(&cover, ring, edge);
            spans.into_iter().map(move |span| ([0, 1].map(|axis| a[axis] + (b[axis] - a[axis]) * span.from), span.is_covered))
        });
        edges.unzip()
    };
    rings.iter().map(split).unzip()
}

fn wall_numbers(wall: &city::tiles::Wall) -> [f64; 16] {
    let [r, g, b] = wall.color.map(f64::from);
    let ([x0, z0], [x1, z1]) = (wall.from, wall.to);
    let [first, second] = wall.details;
    let building = f64::from(wall.building);
    [x0, z0, x1, z1, wall.low, wall.high, wall.arch, building, r, g, b, wall.style, wall.flags, wall.roll, first, second]
}
