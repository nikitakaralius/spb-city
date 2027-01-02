//! Сверка разметки, знаков и помех на всех улицах города со старой игрой бит в бит. Отпечатки снимает `node game/tools/driving-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod map_kit;

use std::collections::{BTreeMap, HashMap};

use map_kit::{decoded_city, flag};
use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, Road, TILE_COLUMNS, TILE_ROWS, TILE_SIZE, tile_index_at};
use shared::digest::{Dice, Digest};
use shared::driving::controls::{crossing_gaps, is_on_road, paint_controls, signal_faces};
use shared::driving::obstacles::{Corridor, Fence, Footprint, Furniture, clear_fences};
use shared::driving::posts::{PostSite, Sidewalk, select_posts};
use shared::driving::signs::{RoadSignFace, draw_road_sign};
use shared::driving::{
    BridgeDeck, CrossingSpan, DividerMode, LaneLayout, Mark, MarkKind, RoadPainter, StreetLayer, StripRole, mark_roads_with_tracks,
};
use shared::geometry::PropMesh;
use shared::js;

fn assert_print(name: &str, run: impl FnOnce(&mut Digest)) {
    map_kit::assert_print(include_str!("driving.json"), name, run);
}

type Tiles = BTreeMap<usize, Vec<usize>>;

/// Кто попадает в плитку вместе с полем 30 метров, как в старом `bucketByGrid`.
fn bucket<'a>(lines: impl Iterator<Item = &'a Vec<f32>>) -> Tiles {
    let mut tiles = Tiles::new();
    for (index, line) in lines.enumerate() {
        let range = |axis: usize, origin: f64, count: usize| {
            let values = || line[axis..].iter().step_by(2).map(|&v| f64::from(v));
            let cell = |v: f64| ((v - origin) / TILE_SIZE).floor();
            let (low, high) = (values().fold(1e9, f64::min), values().fold(-1e9, f64::max));
            f64::max(0.0, cell(low - 30.0)) as usize..f64::min(count as f64, cell(high + 30.0) + 1.0) as usize
        };
        for row in range(1, CITY_MIN_Y, TILE_ROWS) {
            for column in range(0, CITY_MIN_X, TILE_COLUMNS) {
                tiles.entry(row * TILE_COLUMNS + column).or_default().push(index);
            }
        }
    }
    tiles
}

fn marked_city() -> (City, Tiles, Tiles) {
    let mut city = decoded_city();
    let tiles = bucket(city.roads.iter().map(|road| &road.points));
    let rails = bucket(city.tram.iter());
    let lines: BTreeMap<usize, Vec<Vec<f32>>> =
        rails.iter().map(|(&tile, lines)| (tile, lines.iter().map(|&line| city.tram[line].clone()).collect())).collect();
    let pairs = lines.iter().filter_map(|(tile, lines)| Some((tiles.get(tile)?.as_slice(), lines.as_slice())));
    mark_roads_with_tracks(&mut city.roads, pairs);
    (city, tiles, rails)
}

fn describe_site(digest: &mut Digest, site: &PostSite) {
    digest.text(site.kind.name()).numbers(&[site.x, site.y, site.height, site.yaw, site.phase]);
}

fn role_number(role: StripRole) -> f64 {
    use StripRole::*;
    [Center, SharedDouble, SharedSingle, Lane, Edge, Approach, Change].iter().position(|&other| other == role).unwrap() as f64
}

#[derive(Default)]
struct Tally {
    digest: Digest,
    count: u32,
}

impl Tally {
    fn next(&mut self) -> &mut Digest {
        self.count += 1;
        &mut self.digest
    }

    fn print(&self) -> String {
        format!("{} {}", self.digest.hex(), self.count)
    }
}

#[test]
fn paint_every_tile_matches_old_game() {
    // Arrange
    let (city, tiles, rails) = marked_city();
    let mut painter = RoadPainter::default();
    let palace_name = city.name_index("Дворцовый мост");
    let palace = city.roads.iter().filter(|road| road.name_index == palace_name).rev().max_by_key(|road| road.point_count()).unwrap();
    painter.prepare_deck(BridgeDeck { start: palace.first_point(), end: palace.last_point(), half_width: 11.0, runout: 7.0 }, palace);
    let mut visits: HashMap<[u32; 2], u32> = HashMap::new();
    for point in city.roads.iter().filter(|road| road.class <= 4).flat_map(|road| road.points.as_chunks::<2>().0) {
        *visits.entry(point.map(f32::to_bits)).or_default() += 1;
    }
    let is_junction = |x: f64, y: f64| visits.get(&[x, y].map(|v| (v as f32).to_bits())).is_some_and(|&count| count > 2);
    let curb = |span: CrossingSpan| {
        [
            -span.half_width + 0.1 * (span.x - span.x.floor()) + span.half_length * 0.01,
            span.half_width - 0.2 * (span.dx + span.dy) - span.height,
        ]
    };
    let [mut dash, mut solid, mut arrow, mut crossing, mut posts, mut placed] = std::array::from_fn(|_| Tally::default());

    // Act
    for (&tile, indices) in &tiles {
        let roads: Vec<&Road> = indices.iter().map(|&index| &city.roads[index]).collect();
        let track = |&line: &usize| {
            let points = city.tram[line].as_chunks::<2>().0.iter().enumerate();
            let height = |i: usize| if tile % 2 == 1 { 0.0 } else { (i % 9) as f64 * 0.5 };
            points.map(|(i, &[x, y])| [f64::from(x), f64::from(y), height(i)]).collect::<Vec<_>>()
        };
        let tracks: Vec<_> = rails.get(&tile).into_iter().flatten().map(track).collect();
        let layer = StreetLayer {
            roads: &roads,
            crossings: &crossing_gaps(roads.iter().copied()),
            tracks: &tracks,
            is_junction: &is_junction,
            is_blocked: &|x, y, height| height > 0.3 || is_on_road(roads.iter().copied(), x, y, height),
            curb: tile.is_multiple_of(3).then_some(&curb),
        };
        let mut paint = |mark: Mark| {
            let flat = mark.points.as_flattened();
            let tally = match mark.kind {
                MarkKind::Dash(_) => &mut dash,
                MarkKind::Solid(_) => &mut solid,
                MarkKind::Arrow => &mut arrow,
                MarkKind::Crossing { .. } => &mut crossing,
            };
            let digest = tally.next().number(mark.road.index as f64).numbers(flat);
            match mark.kind {
                MarkKind::Dash(role) | MarkKind::Solid(role) => _ = digest.number(role_number(role)),
                MarkKind::Crossing { across, is_yellow, anchor } => {
                    _ = digest.numbers(&across).numbers(&[flag(is_yellow), anchor[0], anchor[1]]);
                }
                MarkKind::Arrow => {}
            }
        };
        let mut groups = paint_controls(&layer, &mut paint);
        groups.extend(painter.paint_tile(&layer, &mut paint));
        for group in &groups {
            let digest = posts.next().number(group.options().len() as f64);
            group.options().iter().for_each(|site| describe_site(digest, site));
        }
        let is_allowed = |site: &PostSite| (site.x * 7.0).floor() % 5.0 != 0.0;
        for site in select_posts(groups, |x, y| tile_index_at(x, y) == Some(tile), is_allowed) {
            describe_site(placed.next(), &site);
        }
    }

    // Assert
    let prints: BTreeMap<String, String> = serde_json::from_str(include_str!("driving.json")).unwrap();
    for (name, tally) in [("arrow", arrow), ("crossing", crossing), ("posts", posts), ("placed", placed), ("dash", dash), ("solid", solid)]
    {
        assert_eq!(tally.print(), prints[&format!("marks.{name}")], "{name}");
    }
}

#[test]
fn lane_layout_every_road_matches_old_game() {
    let (city, ..) = marked_city();
    assert_print("layout", |digest| {
        for road in &city.roads {
            let layout = LaneLayout::of(road);
            let numbers = layout.map(|layout| [f64::from(layout.lane_count), layout.lane_width, f64::from(layout.shader_bits)]);
            digest.number(DividerMode::of(road) as u8).number(flag(road.clips_dashes)).numbers(numbers.as_ref().map_or(&[], |n| &n[..]));
        }
    });
    assert_print("faces", |digest| {
        for road in &city.roads {
            for &signal in &road.controls.signals {
                let faces = |shift: f64, direction| flag(signal_faces(road, signal.x + shift, signal.y, direction));
                digest.numbers(&[faces(0.0, 1), faces(0.3, -1), faces(9.0, -1)]);
            }
        }
    });
}

#[test]
fn draw_road_sign_every_face_matches_old_game() {
    assert_print("signs", |digest| {
        for face in RoadSignFace::ALL {
            let mut mesh = PropMesh::default();
            draw_road_sign(&mut mesh, face);
            let narrow = |values: &[f64]| values.iter().map(|&v| v as f32).collect::<Vec<_>>();
            digest.text(face.name());
            digest.numbers(&narrow(mesh.positions.as_flattened()));
            digest.numbers(&narrow(mesh.normals.as_flattened()));
            digest.numbers(&narrow(mesh.colors.as_flattened()));
            digest.numbers(&mesh.indices);
        }
    });
}

#[test]
fn sidewalk_random_ground_matches_old_game() {
    const SIZE: usize = 12;
    assert_print("sidewalk", |digest| {
        let mut dice = Dice::new(8);
        for _ in 0..40 {
            let mut positions = vec![];
            for i in 0..SIZE * SIZE {
                let mut along = |at: usize| match at {
                    0 => 0.0,
                    _ if at == SIZE - 1 => 10000.0,
                    _ => js::round((at * 10000) as f64 / (SIZE - 1) as f64 + dice.between(-300.0, 300.0)),
                };
                let (x, z) = (along(i % SIZE), along(i / SIZE));
                positions.extend([x as i16, 0, -z as i16, if dice.below(12) != 0 { 1 } else { 4 }]);
            }
            let mut indices: Vec<u32> = vec![];
            for row in 0..SIZE - 1 {
                for column in 0..SIZE - 1 {
                    let (a, size) = ((row * SIZE + column) as u32, SIZE as u32);
                    if dice.below(5) != 0 {
                        indices.extend([a, a + 1, a + size + 1, a, a + size + 1, a + size]);
                    }
                }
            }
            let sidewalk = Sidewalk::new(&positions, &indices, 20.0);
            for _ in 0..300 {
                let (x, y, angle) = (dice.between(0.0, 500.0), dice.between(0.0, 500.0), dice.between(-4.0, 4.0));
                let half_length = dice.between(1.0, 4.0);
                let half_width = dice.between(2.0, 20.0);
                let span = CrossingSpan { x, y, height: 0.0, dx: js::cos(angle), dy: js::sin(angle), half_length, half_width };
                digest.number(flag(sidewalk.contains(x, y))).numbers(&sidewalk.crossing_width(span, 500.0));
            }
        }
    });
}

#[test]
fn clear_lanes_random_obstacles_matches_old_game() {
    let (city, tiles, _) = marked_city();
    let corridor_of = |tile: usize| Corridor::new(tiles.get(&tile).into_iter().flatten().map(|&index| &city.roads[index]));
    assert_print("fences", |digest| {
        let mut dice = Dice::new(9);
        let mut fences = vec![];
        for _ in 0..4000 {
            let road = &city.roads[dice.below(city.roads.len() as u32) as usize];
            let offset = dice.between(0.0, road.width);
            let style = if dice.below(8) != 0 { 1 } else { 2 };
            let height = if dice.below(8) != 0 { 0.8 } else { 1.5 };
            let near = |i| {
                let [x, y] = road.point(i);
                [x + offset + dice.between(-1.0, 1.0), y + dice.between(-1.0, 1.0)]
            };
            fences.push(Fence { style, height, points: (0..road.point_count()).map(near).collect() });
        }
        for fence in clear_fences(&fences, tile_index_at, corridor_of) {
            let head = [f64::from(fence.style), fence.height];
            digest.numbers(&[&head, fence.points.as_flattened()].concat());
        }
    });
    assert_print("corridor", |digest| {
        let mut dice = Dice::new(10);
        for &tile in tiles.keys().step_by(9) {
            let corridor = corridor_of(tile);
            let east = CITY_MIN_X + (tile % TILE_COLUMNS) as f64 * TILE_SIZE;
            let north = CITY_MIN_Y + (tile / TILE_COLUMNS) as f64 * TILE_SIZE;
            for _ in 0..200 {
                let (x, y) = (east + dice.between(0.0, 500.0), north + dice.between(0.0, 500.0));
                let (angle, along) = (dice.between(-4.0, 4.0), dice.between(0.0, 3.0));
                let footprint = Footprint { x, y, angle, along, across: dice.between(0.0, 2.0) };
                digest.numbers(&[flag(corridor.overlaps(Footprint::point(x, y))), flag(corridor.overlaps(footprint))]);
                let (height, angle) = (dice.between(0.0, 1.0), dice.between(-4.0, 4.0));
                // старая игра хранит место от угла плитки, последний бит при обратном пересчёте свой
                let place = [east + (x - east), north - (north - y)];
                let stop = corridor.blocks_furniture(Furniture::Stop, place, height, angle);
                let bench = corridor.blocks_furniture(Furniture::Bench, place, 0.1, dice.between(-4.0, 4.0));
                let loose = corridor.blocks_loose(dice.below(15), x, y);
                digest.numbers(&[if stop { 0.0 } else { 8.0 }, if bench { 0.0 } else { 8.0 }, if loose { 0.0 } else { 5.0 }]);
            }
        }
    });
}
