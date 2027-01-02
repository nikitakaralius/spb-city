//! Сверка предметов улиц и дворов со старой игрой. Эталон снимает `node game/tools/props-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod plan_kit;
mod prop_space;

use canvas::Studio;
use city::geometry::FacadeGrid;
use city::landmarks::outer_landmarks::moscow_square::{TileSquare, place_square_flowerbeds};
use city::places::{YardPlot, build_railway_bridge, build_site_fences, draw_yards, find_yards, furnish_yards, tile_yards};
use city::props::scatter::{
    Placed, Playground, TileSpace, build_curb_snow, place_cafes, place_street_props, scatter_loose_props, scatter_playground_props,
    scatter_sidewalk_furniture, scatter_street_clutter,
};
use city::props::signs::{SIGN_SHEET, build_signs, window_lights};
use city::props::{
    Fences, KitSpots, Lamp, LooseProp, Prop, SegmentGrid, StreetKit, TrimmedFacade, is_near_moika_road, street_lamps, window_trim,
};
use city::tiles::{BuildingHits, GROUND_BASE, TileMeshBuilder, is_on_bridge_approach, road_segments, tile_origin};
use plan_kit::{PLAN, assert_print};
use prop_space::MadeUpSpace;
use shared::city::{Road, TILE_COUNT, hash01};
use shared::digest::{Dice, Digest};
use shared::driving::obstacles::Corridor;
use shared::geometry::FacadeTrim;
use shared::js;

const REFERENCE: &str = include_str!("props.json");
/// Центр, Невский, спальный район, Васильевский остров, Петроградская, окраина.
const TILES: [usize; 10] = [2242, 2243, 2308, 2178, 2374, 2241, 2115, 1660, 3102, 2697];

fn check(name: &str, run: impl FnOnce(&mut Digest)) {
    assert_print(REFERENCE, name, run);
}

struct Drawn {
    solids: TileMeshBuilder,
    snow: TileMeshBuilder,
    decals: TileMeshBuilder,
    spots: KitSpots,
}

impl Drawn {
    fn new() -> Self {
        Self {
            solids: TileMeshBuilder::for_street(),
            snow: TileMeshBuilder::for_tile(),
            decals: TileMeshBuilder::for_tile(),
            spots: KitSpots::default(),
        }
    }

    fn kit(&mut self) -> StreetKit<'_> {
        StreetKit {
            solids: &mut self.solids,
            snow: &mut self.snow,
            decals: &mut self.decals,
            spots: &mut self.spots,
            loose_origin: None,
            lanes: None,
        }
    }

    fn print(self, digest: &mut Digest) {
        for mesh in [self.solids, self.snow, self.decals] {
            print_mesh(digest, mesh);
        }
        digest.numbers(self.spots.seats.as_flattened()).numbers(self.spots.vases.as_flattened());
    }
}

fn print_mesh(digest: &mut Digest, mesh: TileMeshBuilder) {
    let Some(mesh) = mesh.finish() else {
        digest.text("пусто");
        return;
    };
    plan_kit::print_mesh(digest, &mesh);
    if let Some(split) = &mesh.split {
        digest.number(split.main_count as f64).numbers(&split.block_starts).number(split.top);
    }
}

fn print_loose(digest: &mut Digest, props: &[LooseProp]) {
    let numbers: Vec<f64> =
        props.iter().flat_map(|prop| [f64::from(prop.kind as u8), prop.at[0], prop.at[1], prop.yaw, prop.seed]).collect();
    digest.numbers(&numbers);
}

#[test]
fn place_каждый_предмет_набора_как_в_старой_игре() {
    // Arrange
    type MakeProp = fn(u32) -> Prop;
    let props: [(&str, MakeProp); 31] = [
        ("litterBin", |_| Prop::LitterBin),
        ("sign", |_| Prop::RoadSign),
        ("advertColumn", |_| Prop::AdvertColumn),
        ("lit", |_| Prop::LightBox),
        ("cab", |_| Prop::Cabinet),
        ("parkingMeter", |_| Prop::ParkingMeter),
        ("kick", |_| Prop::Scooters),
        ("bins", |_| Prop::GarbageBins),
        ("cafe", |extra| Prop::Cafe { tables: 2 + extra }),
        ("bikes", |_| Prop::BikeRack),
        ("chain", |extra| Prop::ChainPosts { posts: 5 + extra }),
        ("vase", |_| Prop::Vase),
        ("bed", |_| Prop::FlowerBed),
        ("bowl", |_| Prop::FlowerBowl),
        ("ball", |_| Prop::FlowerRing),
        ("planter", |_| Prop::Planter),
        ("kiosk", |_| Prop::Kiosk),
        ("clock", |_| Prop::Clock),
        ("vent", |_| Prop::VentPavilion),
        ("roadworks", |_| Prop::Roadworks),
        ("aframe", |_| Prop::SandwichBoard),
        ("post", |_| Prop::Mailbox),
        ("tyres", |_| Prop::TyreBed),
        ("swan", |_| Prop::Swan),
        ("rug", |_| Prop::RugBeater),
        ("wash", |_| Prop::Laundry),
        ("domino", |_| Prop::DominoTable),
        ("shells", |extra| Prop::Garages { count: 3 + extra }),
        ("booth", |_| Prop::TransformerBooth),
        ("doves", |_| Prop::Dovecote),
        ("hoop", |_| Prop::BasketballHoop),
    ];
    for (number, (name, prop)) in props.into_iter().enumerate() {
        let mut dice = Dice::new(100 + number as u32);
        let mut drawn = Drawn::new();
        // Act
        for _ in 0..40 {
            let spot = [dice.between(0.0, 500.0), dice.between(0.0, 500.0), dice.between(0.0, 0.3)];
            let (yaw, seed) = (dice.between(-4.0, 4.0), dice.unit());
            let extra = if prop(0) == prop(1) { 0 } else { dice.below(3) };
            drawn.kit().place(prop(extra), spot, yaw, seed);
        }
        // Assert
        check(&format!("kit.{name}"), |digest| drawn.print(digest));
    }
}

#[test]
fn draw_сугробы_пар_и_ковёр_как_в_старой_игре() {
    // Arrange
    let mut dice = Dice::new(90);
    let mut drawn = Drawn::new();

    // Act
    let spot = |dice: &mut Dice| [dice.between(0.0, 500.0), dice.between(0.0, 500.0), dice.between(0.0, 0.3)];
    for _ in 0..40 {
        let mut kit = drawn.kit();
        kit.snow_heap(spot(&mut dice), dice.between(-4.0, 4.0), dice.unit(), dice.between(3.0, 10.0));
        kit.steam(spot(&mut dice), dice.unit());
        kit.flower_carpet(spot(&mut dice), dice.between(-4.0, 4.0), [dice.between(3.0, 12.0), dice.between(2.0, 6.0)]);
    }

    // Assert
    check("kit.ground", |digest| drawn.print(digest));
}

#[test]
fn place_клумбы_скверов_как_в_старой_игре() {
    // Arrange
    let mut drawn = Drawn::new();

    // Act
    for [x, y] in [[0.0, -10000.0], [300.0, -9800.0], [2000.0, 1500.0], [-500.0, 3000.0]] {
        place_square_flowerbeds(&mut drawn.kit(), TileSquare { x, y, size: 500.0 });
    }

    // Assert
    check("kit.square_flowerbeds", |digest| drawn.print(digest));
}

#[test]
fn place_урны_и_самокаты_свободными_предметами_как_в_старой_игре() {
    // Arrange
    let mut dice = Dice::new(91);
    let mut drawn = Drawn::new();

    // Act
    for i in 0..400 {
        let spot = [dice.between(0.0, 500.0), dice.between(0.0, 500.0), 0.0];
        let prop = if i % 2 == 1 { Prop::Scooters } else { Prop::LitterBin };
        StreetKit { loose_origin: Some([-1500.0, 2500.0]), ..drawn.kit() }.place(prop, spot, dice.between(-4.0, 4.0), dice.unit());
    }

    // Assert
    check("kit.loose", |digest| print_loose(digest, &drawn.spots.loose));
    assert!(drawn.solids.finish().is_none());
}

#[test]
fn place_на_полосе_предмет_не_рисуется_как_в_старой_игре() {
    // Arrange
    let props = [
        Prop::GarbageBins,
        Prop::ChainPosts { posts: 5 },
        Prop::BikeRack,
        Prop::Roadworks,
        Prop::Kiosk,
        Prop::Cafe { tables: 2 },
        Prop::Laundry,
        Prop::RugBeater,
        Prop::TyreBed,
        Prop::FlowerBed,
        Prop::DominoTable,
        Prop::Garages { count: 3 },
        Prop::TransformerBooth,
        Prop::Planter,
    ];
    let mut dice = Dice::new(92);

    // Act
    // Assert
    check("kit.lanes", |digest| {
        for tile in TILES {
            let [x, y] = tile_origin(tile);
            let roads: Vec<&Road> = PLAN.roads_in(tile).filter(|road| road.class < 6).collect();
            let corridor = Corridor::new(roads.iter().copied());
            let mut drawn = Drawn::new();
            for i in 0..120 {
                let road = roads[dice.below(roads.len() as u32) as usize];
                let [px, py] = road.point(dice.below(road.point_count() as u32) as usize);
                let spot = [px - x + dice.between(-14.0, 14.0), py - y + dice.between(-14.0, 14.0)];
                let (yaw, seed) = (dice.between(-4.0, 4.0), dice.unit());
                if spot.iter().any(|&v| !(2.0..=498.0).contains(&v)) {
                    continue;
                }
                let mut kit = StreetKit { lanes: Some((&corridor, [x, y])), ..drawn.kit() };
                kit.place(props[i % props.len()], [spot[0], spot[1], 0.16], yaw, seed);
            }
            drawn.print(digest);
        }
    });
}

fn roads_of(tile: usize) -> impl Iterator<Item = &'static Road> {
    PLAN.roads_in(tile).filter(|road| road.class < 6)
}

/// Печатает предметы каждой плитки, где всё, кроме дорог, выдумано.
fn check_tiles(name: &str, mut run: impl FnMut(usize, [f64; 2], &mut MadeUpSpace, &mut Drawn)) {
    check(name, |digest| {
        for tile in TILES {
            let mut drawn = Drawn::new();
            run(tile, tile_origin(tile), &mut MadeUpSpace::new(tile), &mut drawn);
            assert!(drawn.solids.vertex_count() + drawn.snow.vertex_count() > 1000, "плитка {tile} пустая");
            drawn.print(digest);
        }
    });
}

#[test]
fn scatter_street_clutter_на_настоящих_улицах_как_в_старой_игре() {
    check_tiles("scatter.clutter", |tile, origin, space, drawn| {
        scatter_street_clutter(roads_of(tile), origin, space, &mut drawn.kit());
    });
}

#[test]
fn scatter_sidewalk_furniture_на_настоящих_улицах_как_в_старой_игре() {
    let is_square = |road: &Road| {
        let name = PLAN.city.name(road.name_index).to_lowercase();
        name.contains("площадь") || name.contains("мост")
    };
    check_tiles("scatter.sidewalk", |tile, origin, space, drawn| {
        scatter_sidewalk_furniture(roads_of(tile), origin, space, &mut drawn.kit(), is_square);
    });
}

#[test]
fn build_curb_snow_на_настоящих_улицах_как_в_старой_игре() {
    check_tiles("scatter.snow", |tile, origin, space, drawn| build_curb_snow(&mut drawn.snow, roads_of(tile), origin, space));
}

#[test]
fn place_cafes_на_всех_плитках_как_в_старой_игре() {
    check("scatter.cafes", |digest| {
        for tile in 0..TILE_COUNT {
            let (mut space, mut drawn) = (MadeUpSpace::new(tile), Drawn::new());
            place_cafes(tile_origin(tile), &mut space, &mut drawn.kit());
            if !space.occupied.is_empty() {
                let loose = std::mem::take(&mut drawn.spots.loose);
                drawn.print(digest);
                print_loose(digest, &loose);
            }
        }
    });
}

#[test]
fn scatter_loose_props_на_настоящих_улицах_как_в_старой_игре() {
    check("scatter.loose", |digest| {
        for tile in TILES {
            // Arrange
            let origin = tile_origin(tile);
            let mut space = MadeUpSpace::new(tile);
            let mut dice = Dice::new(tile as u32);
            let mut loose = vec![];
            let mut playgrounds = vec![];
            for is_swing in [false, true] {
                for _ in 0..12 {
                    let [x, y] = [dice.between(0.0, 500.0), dice.between(0.0, 500.0)];
                    playgrounds.push(Playground { at: [x + origin[0], origin[1] + y], is_swing });
                }
            }
            // Act
            scatter_loose_props(roads_of(tile), origin, &mut space, &mut loose);
            scatter_playground_props(playgrounds, origin, &mut space, &mut loose);
            // Assert
            assert!(loose.len() > 10, "плитка {tile} пустая");
            print_loose(digest, &loose);
        }
    });
}

#[test]
fn furnish_yards_с_площадками_и_без_как_в_старой_игре() {
    check("yards", |digest| {
        for (is_far, count) in [(false, 0), (false, 30), (true, 0)] {
            for tile in TILES {
                // Arrange
                let origin = tile_origin(tile);
                let mut dice = Dice::new((origin[0] + 70000.0) as u32);
                let plot = |dice: &mut Dice| YardPlot {
                    at: [origin[0] + dice.between(0.0, 500.0), origin[1] + dice.between(0.0, 500.0)],
                    yaw: dice.between(-4.0, 4.0),
                    half: [dice.between(3.0, 9.0), dice.between(3.0, 6.0)],
                    seed: dice.unit(),
                };
                let plots: Vec<YardPlot> = (0..count).map(|_| plot(&mut dice)).collect();
                let mut drawn = Drawn::new();
                // Act
                furnish_yards(&plots, is_far, origin, &mut MadeUpSpace::new(tile), &mut drawn.kit());
                assert!(drawn.solids.vertex_count() > 1000, "плитка {tile} пустая");
                // Assert
                drawn.print(digest);
            }
        }
    });
}

#[test]
fn build_ограды_всех_плиток_как_в_старой_игре() {
    // Arrange
    let fences = Fences::new(&PLAN);

    // Act
    // Assert
    check("fences", |digest| {
        for tile in 0..TILE_COUNT {
            let mut mesh = TileMeshBuilder::for_tile();
            let segments = fences.build(&mut mesh, tile_origin(tile));
            let numbers: Vec<f64> = segments.iter().flat_map(|one| [one.from[0], one.from[1], one.to[0], one.to[1], one.top]).collect();
            digest.numbers(&numbers);
            print_mesh(digest, mesh);
        }
    });
}

#[test]
fn nearest_дорога_в_клетке_как_в_старой_игре() {
    let mut dice = Dice::new(93);
    check("roadGrid", |digest| {
        for tile in TILES {
            let [x, y] = tile_origin(tile);
            let grid = SegmentGrid::new(road_segments(PLAN.roads_in(tile)));
            for _ in 0..2000 {
                let at = [x + dice.between(0.0, 500.0), y + dice.between(0.0, 500.0)];
                let near = grid.nearest(at, dice.between(0.0, 9.0));
                digest.numbers(&near.map_or(vec![], |near| vec![near.distance, f64::from(near.class)]));
            }
        }
    });
}

fn yards_of_city() -> impl Iterator<Item = Vec<YardPlot>> {
    (0..TILE_COUNT).map(|tile| find_yards(tile_origin(tile), &MadeUpSpace::new(tile)))
}

#[test]
fn find_yards_по_всему_городу_как_в_старой_игре() {
    check("yards.found", |digest| {
        let numbers = |yard: &YardPlot| [yard.at[0], yard.at[1], yard.yaw, yard.half[0], yard.half[1], yard.seed];
        yards_of_city().flatten().for_each(|yard| _ = digest.numbers(&numbers(&yard)));
    });
}

#[test]
fn draw_yards_холст_получает_те_же_вызовы() {
    // Arrange
    let mut canvas = Studio::fingerprint().canvas(8, 8);

    // Act
    let yards = yards_of_city().filter(|yards| !yards.is_empty());
    yards.for_each(|yards| draw_yards(&mut canvas, &yards, "rgb(255,0,0)", "rgb(0,0,255)"));

    // Assert
    check("yards.drawn", |digest| _ = digest.numbers(&canvas.get_image_data(0, 0, 8, 8).data));
}

/// Сетки всех плиток, где что-то построено.
fn check_city(name: &str, new_mesh: fn() -> TileMeshBuilder, build: impl Fn(usize, &mut TileMeshBuilder)) {
    check(name, |digest| {
        for tile in 0..TILE_COUNT {
            let mut mesh = new_mesh();
            build(tile, &mut mesh);
            if let Some(mesh) = mesh.finish() {
                digest.number(tile as f64);
                plan_kit::print_mesh(digest, &mesh);
            }
        }
    });
}

#[test]
fn build_railway_bridge_по_всему_городу_как_в_старой_игре() {
    check_city("railwayBridge", TileMeshBuilder::for_tile, |tile, mesh| build_railway_bridge(mesh, &PLAN, tile));
}

#[test]
fn build_site_fences_вокруг_домов_как_в_старой_игре() {
    check_city("siteFences", TileMeshBuilder::for_street, |tile, mesh| {
        build_site_fences(mesh, &PLAN, tile, &BuildingHits::new(&PLAN, tile));
    });
}

#[test]
fn facade_grid_стены_всех_стилей_как_в_старой_игре() {
    let mut dice = Dice::new(94);
    check("facadeGrid", |digest| {
        for i in 0..20000 {
            let [width, height] = [dice.between(2.0, 90.0), dice.between(2.0, 70.0)];
            let (style, roll) = (dice.below(10) as u8, dice.unit());
            let kind = if i % 2 == 1 { 0 } else { 1 + dice.below(7) as u8 };
            let grid = FacadeGrid::new(width, height, style, roll, kind);
            let [floors, bays] = [grid.floor_count, grid.bay_count].map(f64::from);
            digest.numbers(&[floors, grid.floor_height, grid.first_floor, bays, grid.bay_width, grid.seed]);
        }
    });
}

#[test]
fn window_trim_случайные_фасады_как_в_старой_игре() {
    let name_of = |kind| match kind {
        FacadeTrim::StraightPediment => "straightPediment",
        FacadeTrim::TriangularPediment => "triangularPediment",
        FacadeTrim::CurvedPediment => "curvedPediment",
        FacadeTrim::WindowSill => "windowSill",
        FacadeTrim::Keystone => "keystone",
        FacadeTrim::Mascaron => "mascaron",
    };
    let mut dice = Dice::new(95);
    check("windowTrim", |digest| {
        for _ in 0..3000 {
            // Arrange
            let style = dice.below(2) as u8;
            let grid = FacadeGrid::new(dice.between(4.0, 60.0), dice.between(6.0, 30.0), style, dice.unit(), 0);
            let base = dice.between(0.0, 2.0);
            let wall_color = [(); 3].map(|()| dice.between(20.0, 255.0));
            let facade = TrimmedFacade { grid, is_stalinist: style == 1, base, wall_color, has_shop: dice.below(2) == 1 };
            // Act
            let pieces = window_trim(&facade, |along, floor, half| (along * 7.0 + f64::from(floor) * 3.0 + half) % 10.0 > 1.0);
            // Assert
            for piece in pieces {
                let color = f64::from(piece.color);
                digest.text(name_of(piece.kind)).numbers(&[piece.along, piece.height, piece.width, color, piece.stretch]);
            }
        }
    });
}

#[test]
fn building_hits_случайные_точки_десяти_плиток_как_в_старой_игре() {
    let mut dice = Dice::new(96);
    check("buildingHits", |digest| {
        for tile in TILES {
            let [left, bottom] = tile_origin(tile);
            let hits = BuildingHits::new(&PLAN, tile);
            for _ in 0..1500 {
                let at = [left + dice.between(-20.0, 520.0), bottom + dice.between(-20.0, 520.0)];
                let (angle, half) = (dice.between(-4.0, 4.0), dice.between(0.1, 6.0));
                let blocked = [
                    hits.is_inside(at, GROUND_BASE),
                    hits.is_inside(at, 32),
                    hits.hits_square(at, half),
                    hits.hits_at_offsets(at, angle, [[half * 2.0, half], [-half, 0.0]]),
                    hits.is_in_pond(at),
                ];
                let [a, b, c, d, e] = blocked.map(|is_blocked| f64::from(u8::from(is_blocked)));
                digest.numbers(&[a, b, c, d, e, hits.ray(at, [js::cos(angle), js::sin(angle)], 30.0, half * 2.0)]);
            }
        }
    });
}

#[test]
fn is_on_bridge_approach_случайные_точки_у_съезда_как_в_старой_игре() {
    let mut dice = Dice::new(97);
    check("bridgeApproach", |digest| {
        for _ in 0..5000 {
            let at = [dice.between(4560.0, 5040.0), dice.between(-1520.0, -1180.0)];
            digest.number(f64::from(u8::from(is_on_bridge_approach(at, dice.between(0.0, 3.0)))));
        }
    });
}

#[test]
fn is_near_moika_road_случайные_точки_центра_как_в_старой_игре() {
    let mut dice = Dice::new(98);
    check("moika", |digest| {
        for tile in TILES {
            let [left, bottom] = tile_origin(tile);
            for _ in 0..600 {
                let at = [left + dice.between(0.0, 500.0), bottom + dice.between(0.0, 500.0)];
                digest.number(f64::from(u8::from(is_near_moika_road(&PLAN, PLAN.roads_in(tile), at))));
            }
        }
    });
}

#[test]
fn street_lamps_весь_город_как_в_старой_игре() {
    check("lamps", |digest| {
        for tile in 0..TILE_COUNT {
            let lamps = street_lamps(&PLAN, tile, &BuildingHits::new(&PLAN, tile));
            let packed = |lamp: &Lamp| [lamp.at[0], lamp.at[1], lamp.at[2], lamp.packed_angle(), f64::from(lamp.kind as u8)];
            digest.numbers(&lamps.iter().flat_map(packed).collect::<Vec<_>>());
        }
    });
}

/// Какие фасады обмерены, здесь условно: так же подставлено в старую игру, когда снимался эталон.
fn has_own_facade(building: usize, edge: usize) -> bool {
    (building * 31 + edge).is_multiple_of(9)
}

fn digest_signs(digest: &mut Digest, tile: usize) {
    let mut canvas = Studio::fingerprint().canvas(SIGN_SHEET, SIGN_SHEET);
    let hits = BuildingHits::new(&PLAN, tile);
    let Some(signs) = build_signs(&mut canvas, &PLAN, tile, &hits, has_own_facade) else {
        digest.text("нет домов");
        return;
    };
    let lights: Vec<f64> = signs.lights.iter().flat_map(|light| light.packed()).collect();
    digest.numbers(&lights).text(&canvas.filled_texts().join("|"));
    if let Some(boards) = &signs.boards {
        plan_kit::print_mesh(digest, &boards.mesh);
        digest.number(f64::from(boards.image_height));
        digest.numbers(&boards.pixels[..24].iter().map(|&pixel| f64::from(pixel)).collect::<Vec<_>>());
    }
    let lamps = street_lamps(&PLAN, tile, &hits);
    let windows = window_lights(&PLAN, tile, &lamps, &signs.lights);
    digest.numbers(&windows.iter().flat_map(|light| light.packed()).collect::<Vec<_>>());
}

#[test]
fn build_signs_плитки_центра_как_в_старой_игре() {
    check("signs.center", |digest| TILES.iter().for_each(|&tile| digest_signs(digest, tile)));
}

#[test]
fn build_signs_двести_плиток_по_всему_городу_как_в_старой_игре() {
    check("signs.city", |digest| TILES.into_iter().chain((0..200).map(|i| 900 + i * 13)).for_each(|tile| digest_signs(digest, tile)));
}

#[test]
fn tile_yards_по_настоящей_земле_всего_города_как_в_старой_игре() {
    check("yards.real", |digest| {
        for tile in 0..TILE_COUNT {
            let yards = tile_yards(&PLAN, tile, &BuildingHits::new(&PLAN, tile));
            let numbers = |yard: &YardPlot| [yard.at[0], yard.at[1], yard.yaw, yard.half[0], yard.half[1], yard.seed];
            digest.numbers(yards.iter().map(numbers).collect::<Vec<_>>().as_flattened());
        }
    });
}

#[test]
fn place_street_props_на_настоящих_плитках_как_в_старой_игре() {
    let tiles = TILES.into_iter().chain((0..100).map(|i| 700 + i * 29));
    check("street_props", |digest| {
        let (mut loose_count, mut vertex_count) = (0, 0);
        for tile in tiles {
            // Arrange
            let [left, bottom] = tile_origin(tile);
            let hits = BuildingHits::new(&PLAN, tile);
            let mut dice = Dice::new(tile as u32);
            let mut spots = |count: usize| -> Vec<[f64; 2]> {
                (0..count).map(|_| [dice.between(0.0, 500.0) + left, bottom + dice.between(0.0, 500.0)]).collect()
            };
            let (porches, signs, stops, metro, cars) = (spots(30), spots(20), spots(5), spots(3), spots(40));
            let circles = |spots: &[[f64; 2]], radius: f64| spots.iter().map(move |&spot| (spot, radius)).collect::<Vec<_>>();
            let placed = Placed {
                occupied: [circles(&signs, 1.3), circles(&stops, 4.0), circles(&metro, 3.0)].concat(),
                doors: [porches, metro].concat(),
                cars,
            };
            let lamps = street_lamps(&PLAN, tile, &hits);
            let is_lawn = |[x, y]: [f64; 2]| hash01((x / 30.0).floor(), (y / 30.0).floor() + 2.0) < 0.3;
            let mut space = TileSpace::new(&PLAN, tile, &hits, &lamps, placed, is_lawn);
            let mut drawn = Drawn::new();
            // Act
            let mut kit = StreetKit { loose_origin: Some([left, bottom]), ..drawn.kit() };
            place_street_props(&PLAN, tile, &tile_yards(&PLAN, tile, &hits), &mut space, &mut kit);
            // Assert
            loose_count += drawn.spots.loose.len();
            vertex_count += drawn.solids.vertex_count() + drawn.snow.vertex_count();
            print_loose(digest, &drawn.spots.loose);
            drawn.print(digest);
        }
        assert!(loose_count > 1000 && vertex_count > 1_000_000, "пусто: {loose_count}, {vertex_count}");
    });
}
