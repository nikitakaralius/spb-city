mod plan_kit;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use city::facades::{self, HungTrim, TakenSlots};
use city::tiles::{CityPlan, TileMeshBuilder, tile_origin};
use plan_kit::{PLAN, assert_print, flag, open_plan, print_mesh};
use shared::city::Buildings;
use shared::digest::{Dice, Digest};
use shared::geometry::FacadeTrim;

/// Правка колонки домов.
type Change = fn(&mut Buildings, usize);

const REFERENCE: &str = include_str!("facades.json");

static PRINTS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| serde_json::from_str(REFERENCE).unwrap());

/// Обмеренные дома по плиткам.
static HOUSES: LazyLock<BTreeMap<usize, usize>> = LazyLock::new(|| {
    let houses: BTreeSet<usize> = numbers("house").into_iter().collect();
    let tiles = (0..shared::city::TILE_COUNT).flat_map(|tile| PLAN.buildings_in(tile).map(move |house| (house, tile)));
    tiles.filter(|(house, _)| houses.contains(house)).collect()
});

fn numbers(kind: &str) -> Vec<usize> {
    PRINTS.keys().filter_map(|name| name.strip_prefix(kind)?.trim().parse().ok()).collect()
}

fn print_owner(digest: &mut Digest, plan: &CityPlan, house: usize) {
    let facade = facades::of_house(plan, house);
    digest.number(flag(facade.is_some()));
    digest.number(flag(facade.as_ref().is_some_and(|facade| facade.keeps_wall())));
    for edge in 0..plan.house(house).outline().len() {
        let covers = flag(facade.as_ref().is_some_and(|facade| facade.covers(edge)));
        let has_slots = facade.as_ref().is_some_and(|facade| facade.trim_slots(edge).is_some());
        digest.number(covers).number(covers).number(flag(has_slots));
    }
}

fn draw_house(mesh: &mut TileMeshBuilder, house: usize, mut seen: impl FnMut(usize, f64)) {
    let Some(facade) = facades::of_house(&PLAN, house) else { return };
    let height = f64::from(PLAN.city.buildings.height_quarters[house]) / 4.0;
    for edge in 0..PLAN.house(house).outline().len() {
        if let Some(top) = facade.draw_from(edge, mesh, tile_origin(HOUSES[&house]), height) {
            seen(edge, top);
        }
    }
}

fn print_built(digest: &mut Digest, mesh: TileMeshBuilder) {
    let classes: Vec<f64> = mesh.size_classes.iter().flat_map(|&(triangle, class)| [triangle as f64, f64::from(class)]).collect();
    digest.numbers(&classes);
    let built = mesh.finish();
    digest.number(flag(built.is_some()));
    if let Some(mesh) = built {
        print_mesh(digest, &mesh);
    }
}

fn mismatches(kind: &str, run: impl Fn(usize, &mut Digest)) -> Vec<usize> {
    let differs = |&number: &usize| {
        let mut digest = Digest::new();
        run(number, &mut digest);
        digest.hex() != PRINTS[&format!("{kind} {number}")]
    };
    numbers(kind).into_iter().filter(differs).collect()
}

#[test]
fn facades_of_measured_houses_match_old_game() {
    let different = mismatches("house", |house, digest| {
        print_owner(digest, &PLAN, house);
        let mut mesh = TileMeshBuilder::for_tile();
        draw_house(&mut mesh, house, |edge, top| {
            digest.number(edge as f64).number(top);
        });
        print_built(digest, mesh);
    });

    assert_eq!(different, Vec::<usize>::new());
}

#[test]
fn usual_houses_have_no_facade() {
    assert_print(REFERENCE, "strangers", |digest| {
        for house in (0..PLAN.city.buildings.count).step_by(7).filter(|house| !HOUSES.contains_key(house)) {
            print_owner(digest, &PLAN, house);
        }
    });
}

#[test]
fn close_details_of_every_tile_match_old_game() {
    let different = mismatches("close", |tile, digest| {
        let mut mesh = TileMeshBuilder::for_tile();
        facades::add_close_details(&PLAN, tile, &mut mesh, tile_origin(tile));
        print_built(digest, mesh);
    });

    assert_eq!(different, Vec::<usize>::new());
}

#[test]
fn crowded_tile_compacted_like_old_game() {
    let merged = Cell::new(0);
    let different = mismatches("compact", |tile, digest| {
        let mut mesh = TileMeshBuilder::for_tile();
        for _ in 0..40 {
            if mesh.vertex_count() > 64500 {
                break;
            }
            for (&house, _) in HOUSES.iter().filter(|&(_, &own)| own == tile) {
                draw_house(&mut mesh, house, |_, _| {});
            }
        }
        let before = mesh.vertex_count();
        facades::compact(tile, &mut mesh);
        merged.set(merged.get() + usize::from(mesh.vertex_count() < before));
        print_built(digest, mesh);
    });

    assert_eq!(different, Vec::<usize>::new());
    assert!(merged.get() > 0, "ни одна сетка не переполнилась");
}

#[test]
fn hung_trim_takes_same_slots_as_old_game() {
    use FacadeTrim::{CurvedPediment, Keystone, Mascaron, StraightPediment, TriangularPediment, WindowSill};
    assert_print(REFERENCE, "trim", |digest| {
        let pieces = [StraightPediment, TriangularPediment, CurvedPediment, WindowSill, Keystone, Mascaron].map(HungTrim::Piece);
        let kinds = [&[HungTrim::Balcony], &pieces[..]].concat();
        let (mut dice, mut taken, mut count) = (Dice::new(53), TakenSlots::default(), 0);
        for &house in HOUSES.keys() {
            let Some(facade) = facades::of_house(&PLAN, house) else { continue };
            for (edge, corner) in PLAN.house(house).outline().into_iter().enumerate() {
                let Some(slots) = facade.trim_slots(edge) else { continue };
                for _ in 0..60 {
                    let along = dice.between(-2.0, slots.width() + 2.0);
                    let (floor, kind, width) = (dice.below(8) as i32 - 1, dice.below(7) as usize, dice.between(0.3, 3.0));
                    digest.number(count);
                    if let Some(place) = slots.take(&mut taken, corner, along, floor, kinds[kind], width) {
                        count += 1;
                        digest.numbers(&[place.at[0], place.at[1], place.at[2], place.width, place.scale]);
                    }
                }
            }
        }
    });
}

#[test]
fn changed_house_loses_facade_together_with_partner() {
    let changes: [(Change, usize); 10] = [
        (|table, house| table.height_quarters[house] += 1, 64331),
        (|table, house| table.height_quarters[house] += 1, 64332),
        (|table, house| table.flags[house] += 1, 64331),
        (|table, house| table.style[house] += 1, 64332),
        (|table, house| table.flags[house] += 1, 64469),
        (|table, house| table.base_height_quarters[house] += 1, 64470),
        (|table, house| table.style[house] += 1, 64470),
        (|table, house| table.height_quarters[house] += 1, 64471),
        (|table, house| table.base_height_quarters[house] += 1, 64471),
        (|table, house| table.flags[house] += 2, 64533),
    ];
    let mut plan = open_plan();
    let original = plan.city.buildings.clone();
    for (i, (change, changed)) in changes.into_iter().enumerate() {
        plan.city.buildings = original.clone();
        change(&mut plan.city.buildings, changed);
        assert_print(REFERENCE, &format!("changed {i}"), |digest| {
            for &house in HOUSES.keys().filter(|&&house| house > 64320 && house < 64540) {
                print_owner(digest, &plan, house);
            }
        });
    }
}
