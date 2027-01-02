//! Сверка предметов улиц и дворов со старой игрой. Эталон снимает `node game/tools/props-reference.ts`.
#![cfg(target_arch = "aarch64")]

mod plan_kit;

use city::props::{KitSpots, LooseProp, Prop, StreetKit};
use city::tiles::{TileMeshBuilder, tile_origin};
use plan_kit::{PLAN, assert_print};
use shared::city::Road;
use shared::digest::{Dice, Digest};
use shared::driving::obstacles::Corridor;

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
    let props: [(&str, fn(u32) -> Prop); 31] = [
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
