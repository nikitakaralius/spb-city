//! Бельё, растяжки и зонты на той же улице, что и в старой игре.

use std::f64::consts::PI;

use serde_json::{Value, json};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use world::physics::cloth::{Cloth, ClothFrame, Mount, UmbrellaStand};
use world::physics::rigid::{BodySpec, BodyType, RigidBody};

use crate::golden::matches_golden;
use crate::street::{Drawn, FRAME, StreetRandom, TestStreet, atlas_painter, bytes_of, digest, spot};

const UPRIGHT: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
const LYING: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];

struct Yard {
    street: TestStreet,
    cloth: Cloth,
    bodies: Vec<RigidBody>,
    tables: Vec<UmbrellaStand>,
    random: StreetRandom,
    atlas: Box<dyn FnMut() -> bool>,
    shadow: u32,
    flaps: usize,
    samples: Vec<Value>,
}

impl Yard {
    fn new() -> Self {
        let street = TestStreet::new(vec![spot(11, 62.0, -40.0, 0.4, 0.3), spot(12, 77.0, -56.0, PI / 2.0, 0.71)], &[]);
        let mut random = StreetRandom::new();
        random.name_meshes(1, 1);
        let table = |q: usize| UmbrellaStand { variant: q * 4, place: Vec3::new(58.0 + q as f64 * 3.0, 0.37, 42.0), rotation: UPRIGHT };
        Self {
            atlas: Box::new(atlas_painter(random.clone())),
            street,
            cloth: Cloth::default(),
            bodies: Vec::new(),
            tables: (0..3).map(table).collect(),
            random,
            shadow: 0,
            flaps: 0,
            samples: Vec::new(),
        }
    }

    fn run(&mut self, count: usize, mut before: impl FnMut(&mut TestStreet, &mut Vec<RigidBody>)) {
        for _ in 0..count {
            self.street.next_frame();
            before(&mut self.street, &mut self.bodies);
            self.street.blow();
            let street = &self.street;
            let frame = ClothFrame {
                dt: FRAME,
                time: street.time(),
                mode: street.mode,
                is_rich: street.is_rich,
                winter: street.winter,
                wetness: street.wetness,
                player: street.player,
                street: &street.city,
                tiles: &[&street.tile],
                bodies: &self.bodies,
                stands: &self.tables,
            };
            self.flaps += self.cloth.step(&frame, &mut self.atlas, &mut self.random).len();
            if street.mode != PlayerMode::Sub {
                self.shadow = u32::from(street.is_rich);
            }
        }
        self.sample();
    }

    fn mesh(&self) -> Value {
        if !self.cloth.is_atlas_ready() {
            return Value::Null;
        }
        let mesh = &self.cloth.mesh;
        let shape = [
            mesh.positions.as_flattened(),
            mesh.normals.as_flattened(),
            mesh.colors.as_flattened(),
            &vec![0.0; mesh.positions.len() * 3],
            mesh.uvs.as_flattened(),
        ]
        .concat();
        let still = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        Drawn {
            is_visible: self.cloth.is_visible(),
            shadow: self.shadow,
            indices: &mesh.indices,
            shape: bytes_of(shape),
            bones: bytes_of(still),
            origin: mesh.origin,
        }
        .to_json()
    }

    fn sample(&mut self) {
        let corners = self.cloth.installations.iter().map(|installation| {
            let mount = installation.mount.map(|mount| match mount {
                Mount::Laundry { at: [x, y], heading } => vec![x, y, heading],
                Mount::Banner { from, to, height } => vec![from[0], from[1], to[0], to[1], height],
            });
            let sheets = installation.sheets.iter().map(|sheet| {
                let [x, y, z] = sheet.points[sheet.points.len() - 1];
                json!([sheet.is_shown(), x, y, z])
            });
            json!([installation.is_hung(), mount, sheets.collect::<Vec<_>>()])
        });
        let points = self.cloth.installations.iter().flat_map(|installation| &installation.sheets).flat_map(|sheet| &sheet.points);
        let umbrellas =
            self.cloth.umbrellas.iter().map(|umbrella| {
                json!([umbrella.is_shown(), umbrella.openness, umbrella.opening_speed, umbrella.tilt[0], umbrella.tilt[1]])
            });
        self.samples.push(json!({
            "triangles": self.cloth.mesh.triangle_count(),
            "mesh": self.mesh(),
            "corners": corners.collect::<Vec<_>>(),
            "sheets": digest(&bytes_of(points.flatten().copied())),
            "umbrellas": umbrellas.collect::<Vec<_>>(),
            "flaps": self.flaps,
        }));
    }
}

fn nothing(_: &mut TestStreet, _: &mut Vec<RigidBody>) {}

#[test]
fn step_wind_blows_and_player_walks_through_matches_golden() {
    // Arrange
    let mut yard = Yard::new();
    let mut ball = RigidBody::new(BodyType::new(BodySpec::ball(0.4, 0.22)));
    ball.put(60.0, 1.0, 38.0);
    ball.is_present = true;
    ball.is_awake = true;
    ball.velocity = Vec3::new(1.5, 0.0, 1.0);
    yard.bodies.push(ball);

    // Act
    for _ in 0..8 {
        yard.run(40, |street, bodies| {
            street.player.x += 0.02;
            street.player.y += 0.02;
            bodies[0].place.x += 0.02;
        });
    }

    // Assert
    matches_golden("engine/cloth-walk", &Value::Array(yard.samples));
}

#[test]
fn step_storm_with_rain_matches_golden() {
    // Arrange
    let mut yard = Yard::new();
    yard.street.wind = [9.0, 4.0, 0.95];
    yard.street.wetness = 1.0;

    // Act
    for _ in 0..6 {
        yard.run(60, nothing);
    }
    yard.tables[1].rotation = LYING;
    yard.tables.truncate(2);
    yard.street.wind = [1.0, 0.0, 0.1];
    for _ in 0..6 {
        yard.run(60, nothing);
    }

    // Assert
    assert!(yard.flaps > 0);
    matches_golden("engine/cloth-storm", &Value::Array(yard.samples));
}

#[test]
fn step_season_quality_and_distance_change_matches_golden() {
    // Arrange
    let mut yard = Yard::new();

    // Act
    yard.run(40, nothing);
    yard.street.winter = 1.0;
    yard.run(40, nothing);
    yard.street.winter = 0.0;
    yard.street.is_rich = false;
    yard.run(60, nothing);
    yard.street.player.x = 105.0;
    yard.run(61, nothing);
    yard.street.player.x = 82.0;
    yard.street.player.y = -70.0;
    yard.run(60, nothing);
    yard.street.mode = PlayerMode::Sub;
    yard.run(5, nothing);
    yard.street.mode = PlayerMode::Walk;
    yard.street.player.x = 900.0;
    yard.run(60, nothing);

    // Assert
    matches_golden("engine/cloth-changes", &Value::Array(yard.samples));
}
