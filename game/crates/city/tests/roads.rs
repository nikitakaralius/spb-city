//! Сверка мостов, эстакад и рельсов со старой игрой. Эталон снимает `game/tools/city-roads-reference.ts`.

mod plan_kit;

use std::collections::BTreeMap;

use city::geometry::roads::{add_road, is_near_track, lift_tracks_onto_bridges, nearby_segments, probe_crossings, railing_style_at};
use city::tiles::{TileMeshBuilder, tile_origin};
use plan_kit::{PLAN, assert_print, flag, print_mesh};
use shared::city::TILE_COUNT;
use shared::digest::{Dice, Digest};
use shared::js::{cos, sin};

const REFERENCE: &str = include_str!("roads.json");

#[test]
fn add_road_whole_city_builds_same_bridges_as_old_game() {
    // Arrange
    let plan = &*PLAN;
    let prints: BTreeMap<String, String> = serde_json::from_str(REFERENCE).unwrap();
    let expected: BTreeMap<String, String> = prints.into_iter().filter(|(name, _)| name.starts_with("roads ")).collect();

    // Act
    let mut built = BTreeMap::new();
    for tile in 0..TILE_COUNT {
        let mut mesh = TileMeshBuilder::for_tile();
        for road in plan.roads_in(tile) {
            add_road(&mut mesh, plan, road, tile);
        }
        if let Some(mesh) = mesh.finish() {
            let mut digest = Digest::new();
            print_mesh(&mut digest, &mesh);
            built.insert(format!("roads {tile}"), digest.hex());
        }
    }

    // Assert
    assert!(expected.len() > 500, "плиток с мостами: {}", expected.len());
    let wrong: Vec<_> = expected.iter().filter(|(name, print)| built.get(*name) != Some(print)).map(|(name, _)| name).collect();
    assert!(wrong.is_empty() && built.len() == expected.len(), "не совпали {} из {}: {wrong:?}", wrong.len(), expected.len());
}

#[test]
fn lift_tracks_whole_city_raises_rails_as_old_game() {
    let plan = &*PLAN;
    let print = |digest: &mut Digest, tile: usize, lines: Vec<&[f32]>| {
        for line in lift_tracks_onto_bridges(plan.roads_in(tile), lines) {
            digest.number(flag(line.is_raised)).number(line.points.len() as f64);
            for point in &line.points {
                digest.numbers(point);
            }
        }
    };
    assert_print(REFERENCE, "raised tram", |digest| (0..TILE_COUNT).for_each(|tile| print(digest, tile, plan.tram_in(tile).collect())));
    assert_print(REFERENCE, "raised paint", |digest| {
        (0..TILE_COUNT).for_each(|tile| print(digest, tile, plan.paint_tracks_in(tile).collect()));
    });
}

#[test]
fn probes_random_points_answer_as_old_game() {
    let plan = &*PLAN;
    assert_print(REFERENCE, "nearTrack", |digest| {
        let mut dice = Dice::new(31);
        for tile in 0..TILE_COUNT {
            let [x, y] = tile_origin(tile);
            for _ in 0..20 {
                let at = [x + dice.between(0.0, 500.0), y + dice.between(0.0, 500.0)];
                digest.number(flag(is_near_track(plan, tile, at, dice.between(1.0, 60.0))));
            }
        }
    });
    assert_print(REFERENCE, "crossings", |digest| {
        let mut dice = Dice::new(32);
        for tile in (0..TILE_COUNT).step_by(5) {
            for road in plan.roads_in(tile) {
                let [x, y] = road.first_point();
                let segments = nearby_segments(plan, tile, road, [x - 40.0, y - 40.0], [x + 40.0, y + 40.0]);
                digest.numbers(&segments.iter().map(|segment| segment.length).collect::<Vec<_>>());
                for _ in 0..4 {
                    let turn = dice.between(0.0, 6.0);
                    let at = [x + dice.between(-9.0, 9.0), y + dice.between(-9.0, 9.0), road.height(0)];
                    let hit = probe_crossings(road, &segments, at, [sin(turn), cos(turn)], [cos(turn), -sin(turn)]);
                    digest.numbers(&[hit.is_on_carriageway, hit.is_on_pavement, hit.is_near_parallel].map(flag));
                }
            }
        }
    });
    assert_print(REFERENCE, "railings", |digest| {
        let mut dice = Dice::new(33);
        for _ in 0..9000 {
            let style = railing_style_at(dice.between(-500.0, 1600.0), dice.between(-900.0, 200.0));
            digest.numbers(&style.color).number(style.pattern);
        }
    });
}
