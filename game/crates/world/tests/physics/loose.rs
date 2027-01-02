//! Улица, которую громят: урны, мячи, кегли, сигнализация, снежные комья и наводнение.

use std::f64::consts::PI;

use serde_json::{Value, json};
use shared::js;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use world::physics::ground::TramSection;
use world::physics::loose::{
    LooseProps, MovingTram, Passerby, PropKind, ShapeBuilder, Spot, SpotState, StreetCar, StreetEvent, StreetFrame, StreetSound,
};
use world::physics::rigid::Knock;

use crate::golden::matches_golden;
use crate::street::{Drawn, FRAME, StreetRandom, TestStreet, atlas_painter, bytes_of, digest, spot, strips};

/// Виды в том порядке, в каком их хранила старая игра.
const KINDS: [PropKind; 16] = [
    PropKind::Urn,
    PropKind::Scooter,
    PropKind::Cone,
    PropKind::Chair,
    PropKind::Table,
    PropKind::Ball,
    PropKind::Cardboard,
    PropKind::Bottle,
    PropKind::Mannequin,
    PropKind::Bag,
    PropKind::Pin,
    PropKind::BowlingBall,
    PropKind::Goal,
    PropKind::Clod,
    PropKind::Snowman,
    PropKind::Litter,
];

/// Сколько моделей в общей сетке: после последней старая игра собирала сетку и две её картинки.
const SHAPES: usize = 369;

fn pin_x(index: u32) -> f64 {
    64.0 + f64::from(index % 4) * 0.35
}

fn street_spots() -> Vec<Spot> {
    let things = [
        (0, 59.4, -41.0, 0.2, 0.1),
        (0, 62.0, -39.0, 1.2, 0.9),
        (1, 57.0, -40.0, 0.6, 0.4),
        (2, 56.0, -43.0, 0.0, 0.5),
        (3, 60.8, -42.0, 2.0, 0.5),
        (4, 61.6, -43.0, 1.0, 0.5),
        (5, 60.2, -42.4, 0.0, 0.5),
        (6, 55.0, -46.0, 0.1, 0.5),
        (6, 55.5, -46.0, 0.1, 0.5),
        (6, 55.25, -46.0, 0.1, 0.5),
        (7, 61.0, -45.0, 0.0, 0.5),
        (8, 57.0, -48.0, 0.7, 0.5),
        (9, 59.0, -38.0, 0.3, 0.5),
        (13, 60.4, -41.5, 0.3, 0.5),
        (15, 74.0, -40.0, 0.0, 0.5),
        (16, 62.0, -33.0, 0.0, 0.5),
    ];
    let pins = (0..10).map(|index| (17, pin_x(index), -36.0 + f64::from(index / 4) * 0.35, 0.0, 0.1));
    things.into_iter().chain(pins).map(|(code, x, y, yaw, seed)| spot(code, x, y, yaw, seed)).collect()
}

struct Yard {
    street: TestStreet,
    props: LooseProps,
    random: StreetRandom,
    atlas: Box<dyn FnMut() -> bool>,
    shadow: u32,
    events: Vec<Value>,
    samples: Vec<Value>,
    /// Прохожие для отчёта: вместе с сидячими и без направления.
    walkers: Vec<Value>,
}

fn sound_name(sound: StreetSound) -> &'static str {
    match sound {
        StreetSound::Knock(Knock::Metal) => "metal",
        StreetSound::Knock(Knock::Plastic) => "plastic",
        StreetSound::Knock(Knock::Glass) => "glass",
        StreetSound::Knock(Knock::Cardboard) => "box",
        StreetSound::Knock(Knock::Ball) => "ball",
        StreetSound::Knock(Knock::Snow) => "snow",
        StreetSound::Splash => "splash",
        StreetSound::Flap => "flap",
        StreetSound::Wing => "wing",
        StreetSound::AlarmLow => "alarm0",
        StreetSound::AlarmHigh => "alarm1",
    }
}

/// У процессоров расходится последний бит, поэтому хеш считается по округлённым.
fn rounded(value: f64) -> f64 {
    js::round(value * 1e6) / 1e6 + 0.0
}

impl Yard {
    fn new(spots: Vec<Spot>) -> Self {
        let parked = [[66.0 + 250.0, -(-47.0 + 250.0), 0.3, 0.0], [48.0 + 250.0, -(-44.0 + 250.0), 1.8, 0.0]];
        let street = TestStreet::new(spots, &parked);
        let mut random = StreetRandom::new();
        let mut names = random.clone();
        let mut left = SHAPES;
        let boat = strips(&mut |shape| shape.block([0.0; 3], [1.0, 1.0, 3.0], [1.0, 1.0, 1.0, 0.0]));
        let mut draw = |shape: &mut dyn FnMut(&mut dyn ShapeBuilder)| {
            names.name_meshes(1, 0);
            left -= 1;
            if left == 0 {
                names.name_meshes(1, 2);
            }
            strips(shape)
        };
        let props = LooseProps::with_shapes(&boat, &mut random, &mut draw);
        random.name_meshes(1, 1);
        Self {
            atlas: Box::new(atlas_painter(random.clone())),
            street,
            props,
            random,
            shadow: 0,
            events: Vec::new(),
            samples: Vec::new(),
            walkers: Vec::new(),
        }
    }

    /// Прохожий. Сидячие и те, кому некуда идти, предметов не касаются.
    fn add_walker(&mut self, x: f64, y: f64, yaw: Option<f64>, is_sitting: bool) {
        self.walkers.push(json!({ "x": x, "y": y, "z": 0, "yaw": yaw, "speed": 1.2, "seed": 1.1, "sit": u32::from(is_sitting) }));
        if let Some(yaw) = yaw.filter(|_| !is_sitting) {
            self.street.passersby.push(Passerby { x, y, height: 0.0, yaw, speed: 1.2 });
        }
    }

    fn launch(&mut self, kind: PropKind, at: [f64; 3], velocity: [f64; 3]) {
        let body = self.props.units(kind).iter().find(|unit| unit.is_present).expect("предмет на улице").bodies.start;
        let ([x, y, height], [vx, vy, up]) = (at, velocity);
        let body = &mut self.props.physics_mut().bodies[body];
        body.put(x, height, -y);
        body.wake();
        body.velocity = Vec3::new(vx, up, -vy);
    }

    fn kick(&mut self, x: f64, y: f64, velocity: [f64; 3]) {
        self.launch(PropKind::Ball, [x, y, 1.2], velocity);
    }

    fn log(&mut self, event: StreetEvent) {
        let frame = self.street.frame;
        self.events.push(match event {
            StreetEvent::Sound { sound, volume, at } => {
                json!([frame, "sound", sound_name(sound), volume, (at[0] - self.street.player.x) / 50.0])
            }
            StreetEvent::Cheer(pitch) => json!([frame, "ouch", pitch]),
            StreetEvent::Puff(puff) => {
                let (place, velocity) = (puff.place, puff.velocity);
                json!([frame, "emit", puff.count, place.x, place.y, place.z, velocity.x, velocity.y, velocity.z])
            }
            StreetEvent::Splash { place, strength } => json!([frame, "splash", place.x, place.y, place.z, strength]),
            StreetEvent::News(news) => json!([frame, "toast", news.text()]),
            StreetEvent::Drag(amount) => {
                self.street.drag = js::min(1.0, self.street.drag + amount);
                return;
            }
        });
    }

    fn run(&mut self, count: usize, mut before: impl FnMut(&mut Self, usize)) {
        for index in 0..count {
            self.street.next_frame();
            before(self, index);
            self.street.blow();
            let street = &self.street;
            let frame = StreetFrame {
                dt: FRAME,
                time: street.time(),
                mode: street.mode,
                is_intro_shown: false,
                is_rich: street.is_rich,
                may_rescan: true,
                water: street.water,
                winter: street.winter,
                wetness: street.wetness,
                night: 0.0,
                player: street.player,
                street: &street.city,
                tiles: &[&street.tile],
                passersby: &street.passersby,
                cars: &street.cars,
                standing_cars: &street.standing_cars,
                trams: &street.trams,
                driven: street.driven,
            };
            if street.mode != PlayerMode::Sub {
                self.shadow = u32::from(street.is_rich);
            }
            for event in self.props.step(&frame, &mut self.atlas, &mut self.random) {
                self.log(event);
            }
        }
        self.sample();
    }

    fn sample(&mut self) {
        let (props, street) = (&self.props, &self.street);
        let (physics, mesh) = (props.physics(), props.mesh());
        let vertices = &mesh.vertices;
        let no_art = vec![-1.0; mesh.vertex_count() * 2];
        let shape = [&vertices.positions, &vertices.normals, &vertices.colors, &vertices.bones, &no_art].map(Vec::as_slice).concat();
        let drawn = Drawn {
            is_visible: props.is_visible(),
            shadow: self.shadow,
            indices: &mesh.indices,
            shape: bytes_of(shape),
            bones: bytes_of(mesh.matrices.iter().copied()),
            origin: mesh.origin,
        };
        let bodies = physics.bodies.iter().filter(|body| body.is_present);
        let motion = bodies.flat_map(|body| [body.place, body.velocity, body.spin]).flat_map(|v| v.to_array());
        let placed = props.spots(street.tile.key()).unwrap_or_default().iter().map(|spot| match *spot {
            SpotState::Empty => -1,
            SpotState::Gone => -2,
            SpotState::Taken(variant) => variant as i64,
        });
        let first = KINDS.map(|kind| {
            let unit = &props.units(kind)[0];
            let place = physics.bodies[unit.bodies.start].place;
            json!([unit.is_present, place.x, place.y, place.z])
        });
        let player = street.player;
        let mut player_report = json!({
            "x": player.x, "y": player.y, "eyeHeight": player.eyes, "cameraHeight": 1.87, "yaw": player.yaw, "pitch": 0,
            "velocityX": player.velocity[0], "velocityY": player.velocity[1],
        });
        if street.drag > 0.0 {
            player_report["drag"] = json!(street.drag);
        }
        let mut sample = json!({
            "seen": true,
            "awake": physics.awake_count(),
            "size": [mesh.triangle_count(), mesh.indices.len() / 3, mesh.slot_count(), mesh.vertex_count()],
            "vehicles": physics.vehicles.len(),
            "people": physics.people.len(),
            "bodies": digest(&motion.flat_map(|value| rounded(value).to_le_bytes()).collect::<Vec<_>>()),
            "cloth": props.cloth.mesh.triangle_count(),
            "placed": placed.collect::<Vec<_>>(),
            "home": (0..26).map(|spot| props.is_at_home(&street.tile, spot)).collect::<Vec<_>>(),
            "first": first,
            "pushed": props.push_out([61.6, -43.1], 0.15),
            "player": player_report,
            "walkers": self.walkers,
        });
        if let (Value::Object(sample), Value::Object(drawn)) = (&mut sample, drawn.to_json()) {
            sample.extend(drawn);
        }
        self.samples.push(sample);
    }

    fn report(self) -> Value {
        json!({ "samples": self.samples, "events": self.events })
    }
}

fn nothing(_: &mut Yard, _: usize) {}

#[test]
fn step_summer_street_gets_wrecked_matches_golden() {
    // Arrange
    let mut yard = Yard::new(street_spots());
    yard.add_walker(60.5, -34.0, Some(0.5), false);
    yard.add_walker(65.0, -44.0, None, false);
    yard.add_walker(52.0, -40.0, Some(0.5), true);
    let car = |x, y, yaw, speed, is_bus, has_alarm| StreetCar { x, y, yaw, speed, height: 0.0, is_bus, has_alarm };
    yard.street.cars = vec![car(38.0, -42.5, PI / 2.0, 9.0, false, false), car(80.0, -68.0, 1.6, 0.0, true, true)];
    yard.street.standing_cars.push(car(60.0, -57.0, 1.6, 0.0, false, false));
    yard.street.trams.push(MovingTram {
        sections: vec![TramSection { x: 45.0, y: -66.0, heading: 1.57 }],
        height: 0.0,
        speed: 5.0,
        distance: 30.0,
    });
    let drive = |yard: &mut Yard| yard.street.cars[0].x += 9.0 / 60.0;

    // Act
    yard.run(20, nothing);
    yard.run(60, |yard, _| {
        drive(yard);
        yard.street.player.velocity[1] = 3.0;
        yard.street.player.y += 0.05;
    });
    yard.street.player.velocity[1] = 0.0;
    yard.run(120, |yard, frame| {
        drive(yard);
        if frame % 40 == 0 {
            yard.kick(61.0, -47.0, [14.0, 0.0, 0.0]);
        }
    });
    yard.kick(74.0, -37.0, [0.0, -12.0, -1.0]);
    yard.run(90, nothing);
    yard.kick(64.3, -39.0, [0.0, 16.0, -3.0]);
    yard.run(60, |yard, frame| {
        if frame == 30 {
            yard.kick(64.9, -39.0, [0.0, 16.0, -3.0]);
        }
    });
    yard.run(200, nothing);
    yard.run(400, |yard, frame| {
        if frame % 20 == 0 && frame < 200 {
            yard.kick(pin_x(frame as u32 / 20), -39.0, [0.0, 17.0, -3.0]);
        }
    });
    yard.run(560, nothing);

    // Assert
    matches_golden("engine/loose-summer", &yard.report());
}

#[test]
fn step_winter_clods_fall_matches_golden() {
    // Arrange
    let clods = (0..4).map(|index| spot(13, 61.5 + f64::from(index) * 0.4, -38.0, 0.3, 0.5));
    let mut yard = Yard::new(street_spots().into_iter().chain(clods).collect());
    yard.street.winter = 1.0;
    for (x, y) in [(60.0, -37.0), (61.5, -36.0), (58.5, -36.5)] {
        yard.add_walker(x, y, Some(0.5), false);
    }

    // Act
    yard.run(20, nothing);
    yard.run(150, |yard, frame| {
        if frame % 50 == 0 {
            yard.launch(PropKind::Clod, [60.0 + (frame / 50) as f64, -40.0, 3.0], [0.0, 4.0, -2.0]);
        }
    });
    yard.run(150, nothing);
    yard.street.winter = 0.0;
    yard.run(60, nothing);

    // Assert
    matches_golden("engine/loose-winter", &yard.report());
}

#[test]
fn step_flood_wind_and_mode_changes_matches_golden() {
    // Arrange
    let mut yard = Yard::new(street_spots());
    yard.street.wetness = 1.0;
    yard.street.wind = [8.0, 5.0, 0.9];
    yard.street.player.y = 2.0;

    // Act
    yard.run(30, nothing);
    for index in 0..3 {
        yard.kick(58.0 + f64::from(index), 4.0, [0.0, 9.0, 2.0]);
        yard.run(60, nothing);
    }
    yard.street.player.y = -44.0;
    yard.run(300, nothing);
    yard.street.water = 0.4;
    yard.run(20, nothing);
    for body in yard.props.physics_mut().bodies.iter_mut().filter(|body| body.is_present) {
        body.wake();
    }
    yard.run(120, nothing);
    yard.street.water = -1.6;
    yard.street.is_rich = false;
    yard.run(60, nothing);
    yard.street.driven =
        Some(StreetCar { x: 52.0, y: -46.0, yaw: PI / 2.0, speed: 8.0, height: 0.15 - 0.15, is_bus: false, has_alarm: true });
    yard.street.mode = PlayerMode::Car;
    yard.run(60, |yard, _| {
        if let Some(car) = &mut yard.street.driven {
            car.x += 8.0 / 60.0;
        }
    });
    yard.street.mode = PlayerMode::Boat;
    yard.run(10, nothing);
    yard.street.mode = PlayerMode::Sub;
    yard.run(5, nothing);
    yard.street.mode = PlayerMode::Walk;
    yard.street.is_rich = true;
    yard.street.player.x = 380.0;
    yard.run(30, nothing);
    yard.street.player.x = 60.0;
    yard.run(40, nothing);

    // Assert
    matches_golden("engine/loose-flood", &yard.report());
}
