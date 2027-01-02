//! Сверка запросов к городу со старой игрой бит в бит. Отпечатки снимает `game/tools/ground-reference.ts`.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use serde_json::Value;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, tile_index_at};
use shared::digest::{Dice, Digest};
use shared::driving::surface::RaisedBridge;
use shared::js;
use world::physics::ground::{
    CityGround, PalaceBridge, ParkedCars, StreetTram, TramPush, TramSection, WallSegment, curb_segments, push_from_trams,
};

static REFERENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("ground.json")).unwrap());

pub fn open_city() -> Arc<City> {
    let file = |name: &str| std::fs::read(format!("{}/../../../client/data/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    Arc::new(City::open(&file("city.bin"), &file("roads/routes.json")).unwrap())
}

#[derive(Default)]
struct Prints(BTreeMap<&'static str, String>);

impl Prints {
    fn record(&mut self, name: &'static str, run: impl FnOnce(&mut Digest)) {
        let mut digest = Digest::new();
        run(&mut digest);
        self.0.insert(name, digest.hex());
    }

    /// Все различия сразу, иначе не понять, где началось.
    fn check(self) {
        let wrong: Vec<_> = self.0.iter().filter(|(name, hex)| REFERENCE["prints"][**name] != ***hex).map(|(name, _)| name).collect();
        assert!(wrong.is_empty(), "не совпали: {wrong:?}");
    }
}

fn flag(value: bool) -> f64 {
    f64::from(u8::from(value))
}

/// Точки там, где игра: у дорог, у воды и просто по карте, немного за краем.
fn scatter(city: &City, dice: &mut Dice) -> Vec<[f64; 2]> {
    let bridges: Vec<_> = city.roads.iter().filter(|road| road.is_bridge || road.heights.is_some()).collect();
    let shores: Vec<_> = city.water.values().flatten().collect();
    let near = |dice: &mut Dice, source: &[f32], reach: f64| {
        let at = dice.below(source.len() as u32 / 2) as usize * 2;
        [source[at], source[at + 1]].map(|v| f64::from(v) + dice.between(-reach, reach))
    };
    (0..60000)
        .map(|i| match i % 4 {
            0 => {
                let road = &city.roads[dice.below(city.roads.len() as u32) as usize];
                near(dice, &road.points, 25.0)
            }
            1 => {
                let road = bridges[dice.below(bridges.len() as u32) as usize];
                near(dice, &road.points, 12.0)
            }
            2 => {
                let shore = shores[dice.below(shores.len() as u32) as usize];
                near(dice, &shore.outline, 30.0)
            }
            _ => [dice.between(CITY_MIN_X - 300.0, -CITY_MIN_X + 3000.0), dice.between(CITY_MIN_Y - 300.0, -CITY_MIN_Y + 300.0)],
        })
        .collect()
}

fn square(x: f64, y: f64, r: f64, extra: &[f64]) -> Vec<WallSegment> {
    let sides = [[-r, -r, r, -r], [r, -r, r, r], [r, r, -r, r], [-r, r, -r, -r]];
    sides.map(|[a, b, c, d]| WallSegment::from_slice(&[&[x + a, y + b, x + c, y + d], extra].concat())).into()
}

fn record_heights(prints: &mut Prints, names: [&'static str; 3], ground: &CityGround, points: &[[f64; 2]]) {
    let leveled = || points.iter().enumerate().map(|(i, &[x, y])| (x, y, [1.9, 6.0, 30.0][i % 3]));
    prints.record(names[0], |digest| {
        leveled().for_each(|(x, y, level)| _ = digest.number(ground.height(x, y, level).unwrap_or(-99.0)));
    });
    prints.record(names[1], |digest| {
        leveled().for_each(|(x, y, level)| _ = digest.number(ground.deck_height(x, y, level).unwrap_or(-9.0)));
    });
    prints.record(names[2], |digest| {
        leveled().for_each(|(x, y, level)| _ = digest.number(ground.road_height(x, y, level).unwrap_or(-99.0)));
    });
}

fn record_walls(prints: &mut Prints, ground: &CityGround, dice: &mut Dice, centre: usize) {
    prints.record("landmarks", |digest| {
        for _ in 0..3000 {
            let (x, y) = (dice.between(30.0, 110.0), dice.between(-110.0, -40.0));
            digest.number(flag(ground.landmark_walls.contains(x, y)));
        }
    });
    prints.record("walls", |digest| {
        for row in 0..5 {
            for column in 0..5 {
                for wall in ground.wall_segments(Some(centre + row * 65 + column - 2 * 65 - 2)) {
                    let WallSegment { from, to, top, bottom, is_fence } = *wall;
                    digest.numbers(&[from[0], from[1], to[0], to[1], top, bottom, flag(is_fence)]);
                }
            }
        }
    });
    prints.record("pushes", |digest| {
        for i in 0..20000 {
            let is_near_fence = i % 5 == 0;
            let x = if is_near_fence { dice.between(555.0, 605.0) } else { dice.between(0.0, 1100.0) };
            let y = if is_near_fence { dice.between(-455.0, -395.0) } else { dice.between(-900.0, 100.0) };
            let level = if i % 7 == 0 { 4.0 } else { 0.0 };
            let feet = if i % 3 == 0 { dice.between(0.0, 2.5) } else { f64::NEG_INFINITY };
            let to = ground.push_out_of_walls(x, y, dice.between(0.25, 1.2), level, feet);
            digest.numbers(&[to.x, to.y, flag(to.is_at_low_fence)]);
        }
    });
}

fn record_vehicles(prints: &mut Prints, dice: &mut Dice) {
    prints.record("trams", |digest| {
        for i in 0..5000 {
            let heading = dice.between(-3.0, 3.0);
            let section = |x, y, heading| TramSection { x, y, heading };
            let tram = StreetTram {
                sections: [section(0.0, 0.0, heading), section(js::sin(heading) * 14.0, js::cos(heading) * 14.0, heading + 0.1)],
                distance: dice.between(0.0, 45.0),
                height: 0.1,
                door_openness: dice.unit() * 1.5,
            };
            let other = StreetTram { sections: [section(8.0, 3.0, 1.0), section(20.0, 9.0, 1.1)], ..tram };
            let eyes = if i % 9 == 0 { 6.0 } else { 1.9 };
            let at = [dice.between(-9.0, 9.0), dice.between(-20.0, 20.0)];
            match push_from_trams(at, eyes, &[tram, other]) {
                TramPush::To(to) => digest.numbers(&to),
                TramPush::Boarded { tram, seat } => digest.numbers(&[tram as f64, seat[0], seat[1]]),
            };
        }
    });
    prints.record("parked", |digest| {
        let packed: Vec<f32> = (0..40).map(|i| if i % 4 == 2 { dice.between(-3.0, 3.0) } else { dice.between(0.0, 30.0) } as f32).collect();
        digest.numbers(&packed);
        let parked = ParkedCars::new([500.0, -500.0], &packed);
        for _ in 0..20000 {
            let before = [dice.between(500.0, 530.0), dice.between(-530.0, -500.0)];
            let after = before.map(|v| v + dice.between(-1.5, 1.5));
            digest.numbers(&parked.push(before, after));
        }
    });
}

#[test]
fn ask_ground_everywhere_match_old_game() {
    // Arrange
    let city = open_city();
    let mut ground = CityGround::new(Arc::clone(&city));
    let mut dice = Dice::new(91);
    let points = scatter(&city, &mut dice);
    let mut prints = Prints::default();
    let centre = tile_index_at(588.0, -425.0).unwrap();

    // Act
    prints.record("water", |digest| points.iter().for_each(|&[x, y]| _ = digest.number(flag(ground.is_water(x, y)))));
    record_heights(&mut prints, ["height", "deck", "road-height"], &ground, &points);
    let (start_bank, end_bank) = ([-507.0, 342.5], [-353.0, 134.5]);
    let length = js::hypot(&[154.0, 208.0]);
    ground.palace_bridge.place = Some(RaisedBridge { start_bank, end_bank, length, leaf_start: 101.0, leaf_end: 157.0 });
    ground.palace_bridge.set_raised(true);
    ground.palace_bridge.step(4.5);
    let bridge_points: Vec<_> = (0..4000).map(|_| [dice.between(-520.0, -340.0), dice.between(120.0, 360.0)]).collect();
    record_heights(&mut prints, ["height-raised", "deck-raised", "road-height-raised"], &ground, &bridge_points);
    ground.palace_bridge = Default::default();
    prints.record("another-road", |digest| {
        let bridges: Vec<usize> =
            city.roads.iter().filter(|road| road.is_bridge || road.heights.is_some()).map(|road| road.index).collect();
        for &at in &points {
            let own = bridges[dice.below(bridges.len() as u32) as usize];
            let angle = dice.between(0.0, 6.0);
            let height = dice.between(-0.5, 8.0);
            digest.number(flag(ground.is_on_another_road(own, at, height, [js::cos(angle), js::sin(angle)])));
        }
    });
    prints.record("roads-near", |digest| {
        for &[x, y] in &points[..4000] {
            for radius in [0, 1] {
                let roads: Vec<f64> = ground.roads_near(x, y, radius).iter().map(|&road| road as f64).collect();
                digest.numbers(&roads);
            }
        }
    });
    prints.record("street-names", |digest| {
        points[..6000].iter().for_each(|&[x, y]| _ = digest.text(ground.street_name(x, y, 45.0).unwrap_or("")));
    });
    prints.record("addresses", |digest| {
        for &[x, y] in &points[..6000] {
            let address = ground.address_in_front(x, y, dice.between(-3.0, 3.0)).unwrap_or_default();
            digest.text(&address.street).text(&address.name);
        }
    });
    prints.record("piers", |digest| {
        for pier in &ground.piers.all {
            digest.numbers(&[pier.x, pier.y, pier.direction[0], pier.direction[1], pier.half_along, pier.half_across]);
        }
        digest.number(points.iter().filter(|[x, y]| ground.piers.contains(*x, *y)).count() as f64);
    });
    prints.record("water-obstacles", |digest| {
        for &tile in city.water.keys() {
            for it in ground.water_obstacles_in(tile) {
                let reach = shared::math::length2(it.half_length, it.half_width);
                let [x, y] = it.direction;
                digest.numbers(&[it.x, it.y, x, y, it.half_length, it.half_width, flag(it.is_pier), reach]);
            }
        }
        for &[x, y] in &points {
            digest.number(flag(ground.is_water_blocked(x, y, false))).number(flag(ground.is_water_blocked(x, y, true)));
        }
    });
    prints.record("inside-buildings", |digest| {
        points.iter().for_each(|&[x, y]| _ = digest.number(flag(ground.is_inside_building(x, y))));
    });
    let curbs = curb_segments(&city);
    prints.record("curbs", |digest| {
        curbs.iter().for_each(|WallSegment { from, to, .. }| _ = digest.numbers(&[from[0], from[1], to[0], to[1]]));
    });
    let landmarks = [square(52.0, -60.0, 11.0, &[]), square(90.0, -60.0, 5.0, &[3.0]), square(70.0, -90.0, 5.0, &[30.0, 6.0])].concat();
    ground.landmark_walls.set_outlines(&landmarks);
    ground.add_landmark_segments(landmarks.into_iter().chain(curbs));
    ground.add_fences(centre, &[[560.0, -450.0, 600.0, -450.0, 1.1], [600.0, -450.0, 600.0, -400.0, 2.3]]);
    record_walls(&mut prints, &ground, &mut dice, centre);
    record_vehicles(&mut prints, &mut dice);

    // Assert
    prints.check();
}

#[test]
fn step_palace_bridge_raises_in_nine_seconds_and_opens_gap() {
    // Arrange
    let place = RaisedBridge { start_bank: [0.0, 0.0], end_bank: [100.0, 0.0], length: 100.0, leaf_start: 40.0, leaf_end: 60.0 };
    let mut bridge = PalaceBridge::default();
    bridge.place = Some(place);
    let asked = [bridge.set_raised(true), bridge.set_raised(true)];

    // Act
    let moved = (0..200).filter(|_| bridge.step(0.05)).count();

    // Assert
    assert_eq!(asked, [true, false]);
    assert!((180..=181).contains(&moved) && bridge.raise() > 0.9998 && bridge.gap().is_some());
}
