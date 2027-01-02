use std::path::Path;
use std::sync::Arc;

use app::screen::draw::{Ink, WHITE};
use app::screen::hud::label::Label;
use app::screen::layer::Place;
use app::screen::map::big::{BigMap, MapView};
use app::screen::map::caption::{Walker, describe};
use app::screen::map::labels::LandmarkLabels;
use app::screen::map::mini::{MiniMap, MiniView};
use app::screen::map::pins::Find;
use app::screen::map::places::metro_stations;
use shared::city::City;
use shared::math::{Depth, Mat4, Quat, Vec3};
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;
use world::physics::ground::CityGround;
use world::sights::labels::Labels;

use crate::gallery::Gallery;

const NEVSKY: [f64; 2] = [588.0, -425.0];

pub fn open_ground() -> CityGround {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../client/data");
    let read = |name: &str| std::fs::read(folder.join(name)).expect("карта на месте");
    CityGround::new(Arc::new(City::decode(&read("city.bin"), &read("roads/routes.json")).expect("карта читается")))
}

pub fn shoot(gallery: &mut Gallery, wanted: &str) {
    if !["minimap", "map", "map-far", "landmarks"].iter().any(|name| name.contains(wanted)) {
        return;
    }
    let ground = open_ground();
    let find = |x: f64, y: f64, is_found| Find { at: [x, y], title: "Кот на карнизе".into(), is_found };
    let finds = [find(640.0, -400.0, false), find(560.0, -470.0, true), find(2400.0, 900.0, false)];
    let view = |is_battle, yaw| MiniView {
        at: NEVSKY,
        yaw,
        height: 2.0,
        mode: PlayerMode::Walk,
        is_wanted: false,
        is_flooded: false,
        is_battle,
        finds: if is_battle { &[] } else { &finds },
    };
    if "minimap".contains(wanted) {
        let (mut city, mut battle) = (MiniMap::default(), MiniMap::default());
        let walker = Walker { at: NEVSKY, yaw: 1.9, height: 2.0, mode: PlayerMode::Walk, outside: 0.0, water_level: -2.0, metro: None };
        let caption = describe(&ground, &walker);
        println!("{caption:?}");
        gallery.shoot("minimap-city", [500.0, 260.0], 2.0, 5000.0, |desk| {
            city.show(desk, [24.0, 236.0], &ground, &view(false, 1.9), &mut |_, _, _| {});
            desk.put(
                "street",
                Label { text: caption.street.clone(), ink: Ink::new(17.0, 650, WHITE) },
                Place::new(172.0, 190.0, [0.0, 0.0]),
            );
        });
        gallery.shoot("minimap-battle", [500.0, 260.0], 2.0, 5000.0, |desk| {
            battle.show(desk, [24.0, 236.0], &ground, &view(true, 0.6), &mut |_, _, _| {});
        });
    }
    let stations = metro_stations(&ground.city);
    for (name, zoom) in [("map", 2.5), ("map-far", 0.35)] {
        if !name.contains(wanted) {
            continue;
        }
        let mut map = BigMap::open(NEVSKY);
        map.zoom_at([700.0, 450.0], zoom);
        let view = MapView { at: NEVSKY, yaw: 1.9, stations: &stations, finds: &finds };
        gallery.shoot(name, [1400.0, 900.0], 1.0, 5000.0, |desk| map.show(desk, &ground.city, &view, None));
    }
    if "landmarks".contains(wanted) {
        let camera = CameraMatrices {
            world: Mat4::compose(Vec3::new(-200.0, 260.0, 1400.0), Quat::default(), Vec3::ONE),
            projection: Mat4::perspective([-0.08, 0.08, 0.05, -0.05], 0.1, 30000.0, Depth::Symmetric),
        };
        let (mut labels, mut names) = (LandmarkLabels::default(), Labels::default());
        // имена проявляются не сразу
        for now in [1000.0, 1100.0, 1200.0, 1300.0] {
            gallery.shoot("landmarks", [1280.0, 800.0], 1.0, now, |desk| labels.show(desk, &mut names, &camera, PlayerMode::Fly, true));
        }
    }
}
