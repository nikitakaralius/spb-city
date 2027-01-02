//! Ночной свет и новогодние гирлянды против старой игры: эталон снимает game/tools/night-reference.ts.
#![allow(clippy::approx_constant)]

use render::new_year::{Branch, DecorationsBuilder, LitTrees, Surroundings, TreeTile, is_in_garland_zone, tree_bulbs};
use render::night::{
    CityLights, CityLightsBuilder, Glow, LampBridge, LampPoints, LampSources, LampTile, LeafEdges, TowerLandmarks, TowerLights, wet_lamps,
};
use serde_json::{Value, json};
use shared::city::{City, hash01};
use shared::digest::{Dice, Digest};
use shared::js;
use shared::math::{Mat4, Vec2, Vec3};
use std::sync::LazyLock;

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("night.json")).unwrap());

static CITY: LazyLock<City> = LazyLock::new(|| {
    let read = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    City::decode(&read("city.bin"), &read("roads/routes.json")).unwrap()
});

/// Вода и стены вместо настоящих: клетки, выбранные наугад, одинаковые у обеих игр.
fn is_speckled(cell: f64, share: f64, salt: f64) -> impl Fn(f64, f64) -> bool {
    move |x, y| hash01((x / cell).floor() + salt, (y / cell).floor()) < share
}

#[derive(Default)]
struct Print(Digest);

impl Print {
    fn list<T: Copy + Into<f64>>(mut self, numbers: &[T]) -> Self {
        self.0.number(numbers.len() as f64).numbers(numbers);
        self
    }

    fn hex(self) -> String {
        self.0.hex()
    }
}

fn print<T: Copy + Into<f64>>(numbers: &[T]) -> String {
    Print::default().list(numbers).hex()
}

fn vector(dice: &mut Dice, low: [f64; 3], high: [f64; 3]) -> Vec3 {
    let [x, y, z] = std::array::from_fn(|axis| dice.between(low[axis], high[axis]));
    Vec3::new(x, y, z)
}

#[test]
fn build_city_lights_whole_city_matches_old_game() {
    // Arrange
    let is_near_water = is_speckled(40., 0.3, 0.);
    let mut builder = CityLightsBuilder::default();

    // Act
    let started = std::time::Instant::now();
    let lights: CityLights = std::iter::repeat_with(|| builder.step(&CITY, &is_near_water)).flatten().next().unwrap();
    println!("огни города: {:?}", started.elapsed());

    // Assert
    let water: Vec<f64> = lights.water_lamps.iter().map(|&lamp| lamp as f64).collect();
    assert_eq!(json!([lights.lamp_count(), water.len(), lights.car_count()]), REFERENCE["counts"]);
    let prints =
        json!([print(&lights.lamp_places), print(&lights.lamp_looks), print(&water), print(&lights.car_paths), print(&lights.car_looks)]);
    assert_eq!(prints, REFERENCE["city"]);
}

fn tower_landmarks(dice: &mut Dice) -> (TowerLandmarks, Vec<Mat4>) {
    let mut turned = || Mat4::rotation_y(dice.between(-3., 3.)).with_position(Vec3::new(dice.between(-9., 9.), dice.between(0., 9.), 4.));
    let matrices = vec![turned(), turned()];
    let mut part = || vector(dice, [-30., 0., -30.], [30., 9., 30.]);
    let leaves = (0..2).map(|_| LeafEdges { hinge: part(), along: part(), across: part() }).collect();
    let tips = serde_json::from_value(REFERENCE["tips"].clone()).unwrap();
    (TowerLandmarks { lakhta: [-7000.5, 6400.25, 10.], tips, leaves }, matrices)
}

#[test]
fn place_tower_lights_all_towers_matches_old_game() {
    // Arrange
    let (landmarks, matrices) = tower_landmarks(&mut Dice::new(71));

    // Act
    let mut lights = TowerLights::new(&landmarks);
    let first = lights.first_leaf_light() * 3;
    let leaf_places = lights.leaf_places(&matrices);
    lights.places.truncate(first);
    lights.places.extend(leaf_places);

    // Assert
    assert_eq!(Print::default().list(&lights.places).list(&lights.looks).hex(), REFERENCE["towers"].as_str().unwrap());
}

/// Выдуманные плитки вокруг игрока: те же, что строит эталон.
struct Tile {
    origin: [f64; 2],
    lamps: Vec<f32>,
    trees: Vec<f32>,
    tree_looks: Vec<f32>,
    facades: Option<Vec<f32>>,
}

fn make_tile(dice: &mut Dice, [x, y]: [f64; 2], lamps: usize) -> Tile {
    let kinds = [0., 0., -1., -3., 0.5, 1., 2., 9., 14.];
    let floats = |numbers: Vec<f64>| numbers.into_iter().map(|number| number as f32).collect::<Vec<_>>();
    let lamp = |dice: &mut Dice| {
        let place = [dice.between(0., 500.), dice.between(0., 6.), dice.between(-500., 0.)];
        let turn = dice.between(-3., 3.) + 6.28318 * if dice.below(3) > 0 { 0. } else { 7. + f64::from(dice.below(12)) };
        [place[0], place[1], place[2], turn, f64::from(dice.below(3))]
    };
    let lamps = floats((0..lamps).flat_map(|_| lamp(dice)).collect());
    let tree = |dice: &mut Dice| [dice.between(0., 500.), 0., dice.between(-500., 0.), dice.between(-3., 3.)];
    let trees = floats((0..200).flat_map(|_| tree(dice)).collect());
    let look = |dice: &mut Dice| [dice.between(2., 14.), 0., f64::from(dice.below(6)), dice.unit()];
    let tree_looks = floats((0..200).flat_map(|_| look(dice)).collect());
    let facade = |dice: &mut Dice| {
        let angle = dice.between(-3., 3.);
        let kind = kinds[dice.below(9) as usize];
        let place = [x + dice.between(0., 500.), y + dice.between(0., 500.)];
        [place[0], place[1], js::cos(angle), js::sin(angle), dice.between(2., 9.), dice.between(0.5, 9.), kind]
    };
    let facades = floats((0..150).flat_map(|_| facade(dice)).collect());
    Tile { origin: [x, y], lamps, trees, tree_looks, facades: (dice.below(6) > 0).then_some(facades) }
}

#[test]
fn collect_lamp_points_around_player_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(71);
    tower_landmarks(&mut dice);
    let eyes = [[-430., 260.], [1800., -700.], [-1400., -1190.], [300., 50.], [-430., 260.], [640., -420.]];
    let mut rounds = Vec::new();
    for (round, [x, y]) in eyes.into_iter().enumerate() {
        let eye = [x + dice.between(-20., 20.), y + dice.between(-20., 20.)];
        let yaw = dice.between(-4., 4.);
        let corner = |at: f64, step: usize| (at / 500. - 1. + step as f64).floor() * 500.;
        let lamp_count = if round == 4 { 420 } else { 60 };
        let tiles: Vec<Tile> = (0..9).map(|i| make_tile(&mut dice, [corner(eye[0], i % 3), corner(eye[1], i / 3)], lamp_count)).collect();
        let wall = |dice: &mut Dice| {
            let (x, y) = (eye[0] + dice.between(-600., 600.), eye[1] + dice.between(-600., 600.));
            [x, y, x + dice.between(-30., 30.), y + dice.between(-30., 30.)]
        };
        let outlines = (0..300).map(|_| wall(&mut dice)).collect();
        let glow = |dice: &mut Dice| Glow {
            place: [eye[0] + dice.between(-600., 600.), eye[1] + dice.between(-600., 600.)],
            brightness: f64::from(dice.below(4)) / 2.,
        };
        let glows = (0..40).map(|_| glow(&mut dice)).collect();
        let angle = dice.between(-3., 3.);
        let (sin, cos) = (js::sin(angle), js::cos(angle));
        let place = |along: f64, across: f64| [eye[0] - 100. + along * cos - across * sin, -eye[1] + along * sin + across * cos];
        let tree_tiles = tiles.iter().map(|tile| TreeTile { origin: tile.origin, places: &tile.trees, looks: &tile.tree_looks });

        // Act
        let trees = LitTrees::around(tree_tiles, eye);
        let sources = LampSources {
            tiles: tiles.iter().map(|tile| LampTile { origin: tile.origin, lamps: &tile.lamps }).collect(),
            facades: tiles.iter().filter_map(|tile| tile.facades.as_deref()).collect(),
            outlines,
            bridge: (round == 2).then_some(LampBridge { length: 250., place: &place }),
            garlands: if round % 2 == 1 { &trees.glows } else { &[] },
            glows,
        };
        let points = LampPoints::collect(&sources, eye, round % 2 == 1);
        let wet = wet_lamps(&points.lamps, Vec2::new(eye[0], eye[1]), yaw);
        let mut tree_print = Print::default().list(&trees.glows.concat());
        for (places, looks) in trees.places.iter().zip(&trees.looks) {
            tree_print = tree_print.list(&places.concat()).list(&looks.concat());
        }
        rounds.push(json!({
            "counts": [points.spots.len() / 3, points.lamps.len() / 5, points.signs.len(), trees.glows.len()],
            "spots": print(&points.spots),
            "sizes": print(&points.sizes),
            "lamps": print(&points.lamps),
            "wet": print(&wet.iter().flat_map(|lamp| lamp.to_array()).collect::<Vec<_>>()),
            "trees": tree_print.hex(),
        }));
    }

    // Assert
    assert_eq!(Value::from(rounds), REFERENCE["around"]);
}

#[test]
fn hang_tree_bulbs_every_kind_matches_old_game() {
    // Arrange
    let branches: Vec<Vec<Vec<f64>>> = serde_json::from_value(REFERENCE["branches"].clone()).unwrap();
    let branch = |numbers: &Vec<f64>| Branch {
        radius: numbers[0],
        points: numbers[1..].as_chunks::<3>().0.iter().map(|&[x, y, z]| Vec3::new(x, y, z)).collect(),
    };

    // Act
    let prints: Vec<String> = branches
        .iter()
        .enumerate()
        .map(|(kind, branches)| tree_bulbs(kind, &branches.iter().map(branch).collect::<Vec<_>>()))
        .map(|bulbs| Print::default().list(&bulbs.places).list(&bulbs.looks).hex())
        .collect();

    // Assert
    assert_eq!(json!(prints), REFERENCE["treeBulbs"]);
}

#[test]
fn build_decorations_whole_city_matches_old_game() {
    // Arrange
    let (is_building, is_solid) = (is_speckled(12., 0.25, 5.), is_speckled(7., 0.05, 11.));
    let around = Surroundings {
        is_blocked: &|x, y| is_building(x, y) || is_solid(x, y),
        free_spot: &|x, y, radius| (hash01(x, y) >= 0.1).then_some([x + radius, y - radius / 2.]),
    };
    let mut builder = DecorationsBuilder::default();

    // Act
    let built = std::iter::repeat_with(|| builder.step(&CITY, &around)).flatten().next().unwrap();

    // Assert
    let mesh = &built.mesh;
    let result = json!({
        "counts": [built.bulbs.count(), mesh.vertex_count(), mesh.indices.len()],
        "bulbs": Print::default().list(&built.bulbs.places).list(&built.bulbs.looks).hex(),
        "mesh": Print::default().list(&mesh.positions).list(&mesh.normals).list(&mesh.colors).hex(),
        "indices": print(&mesh.indices),
        "solids": print(&built.solids.concat()),
    });
    assert_eq!(result, REFERENCE["garlands"]);
}

#[test]
fn is_in_garland_zone_random_places_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(5);

    // Act
    let found: String = (0..4000)
        .map(|_| (dice.between(-2500., 2700.), dice.between(-1000., 700.)))
        .map(|(x, y)| if is_in_garland_zone(x, y) { '1' } else { '0' })
        .collect();

    // Assert
    assert_eq!(found, REFERENCE["zones"].as_str().unwrap());
}
