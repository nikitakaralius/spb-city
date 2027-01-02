use render::camera_rig::CameraPose;
use serde_json::Value;
use shared::city::tile_index_at;
use shared::js::{cos, sin};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::random::SeededRandom;
use world::physics::surroundings::Action;
use world::player::{
    Arrival, FlightStart, Input, Legs, Locomotion, Moment, Place, Player, PlayerEvent, RideSpot, TileShape,
};
use world::traffic::trams::{StreetTrams, TramPlace, TramSection};

use crate::street::{Built, Town, build_tiles, open_ground};

const PRECISION: f64 = 1e-6;
const MODES: [(&str, PlayerMode); 9] = [
    ("walk", PlayerMode::Walk),
    ("fly", PlayerMode::Fly),
    ("boat", PlayerMode::Boat),
    ("car", PlayerMode::Car),
    ("tram", PlayerMode::Tram),
    ("top", PlayerMode::Top),
    ("roof", PlayerMode::Roof),
    ("plane", PlayerMode::Plane),
    ("glide", PlayerMode::Glide),
];

pub fn reference() -> Value {
    serde_json::from_str(include_str!("passes.json")).unwrap()
}

pub fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|part| part.as_f64().unwrap()).collect()
}

pub fn pair(value: &Value) -> [f64; 2] {
    numbers(value)[..2].try_into().unwrap()
}

fn triple(value: &Value) -> [f64; 3] {
    numbers(value)[..3].try_into().unwrap()
}

/// Флаг записан как `true` или как 1.
fn flag(value: &Value) -> bool {
    value.as_bool().unwrap_or(value.as_f64().unwrap_or(0.0) != 0.0)
}

fn or(value: &Value, other: f64) -> f64 {
    value.as_f64().unwrap_or(other)
}

struct TestLegs {
    walk_speed: f64,
    pace: f64,
    lowered: f64,
    boost: f64,
    slides: bool,
}

impl Legs for TestLegs {
    fn walk_speed(&mut self) -> f64 {
        self.walk_speed
    }

    fn boost(&mut self) -> f64 {
        self.boost
    }

    fn pace(&self) -> f64 {
        self.pace
    }

    fn lowered(&self) -> f64 {
        self.lowered
    }

    fn cadence(&self, speed: f64) -> f64 {
        speed * 1.3
    }

    fn land(&mut self, _: &mut Player, speed: f64, velocity: Option<[f64; 2]>) -> bool {
        self.slides && velocity.is_some() && speed > 3.0
    }
}

/// Один проход: город, игрок и сценарий трамвая с самолётом.
struct Pass {
    town: Town,
    body: Locomotion,
    legs: TestLegs,
    random: SeededRandom,
    events: Vec<PlayerEvent>,
    said: Vec<String>,
    clock: f64,
    tram: Option<(Value, f64)>,
    ride: Option<(Value, f64)>,
    pose: CameraPose,
}

fn tram_place(plan: &Value, time: f64) -> TramPlace {
    let speed = or(&plan["speed"], 0.0);
    let yaw = or(&plan["yaw"], 0.0);
    let heading = yaw + or(&plan["turn"], 0.0) * time;
    let (x, y) = (or(&plan["x"], 0.0) + sin(yaw) * speed * time, or(&plan["y"], 0.0) + cos(yaw) * speed * time);
    let back = TramSection { x: x - sin(heading) * 13.0, y: y - cos(heading) * 13.0, yaw: heading };
    TramPlace { x, y, heading: [sin(heading), cos(heading)], distance: 10.0, sections: [TramSection { x, y, yaw: heading }, back] }
}

fn ride_spot(plan: &Value, time: f64) -> RideSpot {
    let at = |name: &str| or(&plan[name], 0.0);
    let place =
        Place { x: at("x") + at("speed") * time, y: at("y") + sin(time) * 20.0, height: at("height") + at("climb") * time };
    RideSpot {
        distance: plan["distance"].as_f64(),
        up: plan["up"].as_f64(),
        ..RideSpot::new(place, std::f64::consts::PI / 2.0 + sin(time) * 0.4)
    }
}

impl Pass {
    fn new(pass: &Value, tiles: &std::collections::HashMap<usize, TileShape>) -> Self {
        let mut streets = Built::default();
        if flag(&pass["tiles"]) {
            streets.0 = tiles.clone();
        }
        for bare in numbers(&pass["bare"]) {
            streets.0.entry(bare as usize).or_default();
        }
        let legs = &pass["legs"];
        let share = |name: &str| or(&legs[name], 1.0);
        let mut body = Locomotion::default();
        body.player.mode = PlayerMode::Walk;
        Self {
            town: Town::new(open_ground(), streets),
            body,
            legs: TestLegs {
                walk_speed: share("walkSpeed"),
                pace: share("pace"),
                lowered: share("lowered"),
                boost: share("boost"),
                slides: flag(&legs["slides"]),
            },
            random: SeededRandom::new(5),
            events: vec![],
            said: vec![],
            clock: 1000.0,
            tram: None,
            ride: None,
            pose: CameraPose { position: Vec3::new(0.0, 1.8, 0.0), yaw: 0.0, pitch: 0.0, roll: 0.0, height: 0.0, near: None },
        }
    }

    /// Даёт игроку сделать дело и собирает, что он сказал.
    fn with<T>(&mut self, dt: f64, input: Input, work: impl FnOnce(&mut Locomotion, &mut Moment<'_>) -> T) -> T {
        let Self { town, body, legs, random, events, .. } = self;
        let around = town.around();
        let mut moment = Moment { dt, input, around: &around, legs, random, events };
        let answer = work(body, &mut moment);
        for event in self.events.drain(..) {
            match event {
                PlayerEvent::Say(text) => self.said.push(text),
                PlayerEvent::JumpHint(text) => self.said.push(format!("Пробел{text}")),
                _ => {}
            }
        }
        answer
    }

    fn quietly<T>(&mut self, work: impl FnOnce(&mut Locomotion, &mut Moment<'_>) -> T) -> T {
        self.with(0.0, Input::default(), work)
    }

    fn set_tram(&mut self, plan: &Value) {
        self.tram = plan.is_object().then(|| (plan.clone(), 0.0));
        self.town.trams.clear();
        if let Some((plan, time)) = &self.tram {
            let mut line = StreetTrams::new(&self.town.ground.city);
            let id = line.call(&self.town.ground.city, [1116.0, 150.0], 0.0, &mut SeededRandom::new(1)).unwrap();
            let mut called = line.get(id).unwrap().clone();
            called.place = Some(tram_place(plan, *time));
            called.height = Some(0.3);
            called.door_openness = or(&plan["doors"], 0.0);
            called.speed = or(&plan["speed"], 0.0);
            self.town.trams.push(called);
        }
    }

    fn act(&mut self, step: &Value) {
        let at = &step["at"];
        match step["do"].as_str().unwrap() {
            "place" => {
                let (yaw, height) = (or(&step["yaw"], 0.0), step["height"].as_f64());
                self.quietly(|body, moment| body.place(moment, pair(at), yaw, height));
            }
            "set" => {
                let player = &mut self.body.player;
                [player.x, player.y] = pair(at);
                player.ground = or(&step["ground"], 0.0);
                player.eye_height = or(&step["eyes"], 0.0);
                player.camera_height = player.eye_height;
                player.yaw = or(&step["yaw"], 0.0);
                player.rise = 0.0;
                player.is_in_air = flag(&step["air"]);
            }
            "mode" => {
                let mode = MODES.iter().find(|(name, _)| step["mode"] == *name).unwrap().1;
                self.quietly(|body, moment| body.set_mode(moment, mode));
            }
            "arrive" => {
                let arrival: Option<Arrival> = self.body.jump().map(|jump| jump.arrival.clone());
                self.body.cancel_jump();
                if let Some(arrival) = arrival {
                    self.quietly(|body, moment| body.arrive(moment, arrival));
                }
            }
            "roof" => self.quietly(|body, moment| body.stand_on_roof(moment, triple(at))),
            "colonnade" => self.quietly(|body, moment| body.climb_colonnade(moment, 322.0)),
            "glide" => {
                let start = &step["start"];
                let part = |name: &str, other: f64| or(&start[name], other);
                let usual = FlightStart::new(
                    Place { x: part("x", 0.0), y: part("y", 0.0), height: part("height", 0.0) },
                    part("yaw", 0.0),
                );
                let start = FlightStart {
                    speed: part("speed", usual.speed),
                    sink: part("sink", usual.sink),
                    is_open: start["isOpen"].as_bool().unwrap_or(usual.is_open),
                    ..usual
                };
                self.quietly(|body, moment| body.start_glide(moment, start));
            }
            "open" => {
                let has_opened = self.quietly(|body, moment| body.open_glider(moment));
                self.said.push(has_opened.to_string());
            }
            "toggle" => self.body.toggle_glider(),
            "water" => self.town.water_level = or(&step["level"], 0.0),
            "winter" => self.town.is_winter = or(&step["share"], 0.0) > 0.5,
            "hull" => self.town.festival_ship = Some(triple(at)),
            "bus" => self.town.buses.push(triple(at)),
            "fence" => {
                let ends: [f64; 4] = numbers(&step["ends"]).try_into().unwrap();
                let tile = tile_index_at((ends[0] + ends[2]) / 2.0, (ends[1] + ends[3]) / 2.0).unwrap();
                let [x1, y1, x2, y2] = ends;
                self.town.ground.add_fences(tile, &[[x1, y1, x2, y2, or(&step["top"], 0.0)]]);
            }
            "tram" => self.set_tram(&step["plan"]),
            "board" => {
                let tram = self.town.trams[0].clone();
                self.quietly(|body, moment| body.board_tram(moment, &tram));
            }
            "act" => {
                let action = if self.body.player.mode == PlayerMode::Tram { Action::LeaveTram } else { Action::Descend };
                self.quietly(|body, moment| body.act(moment, action));
            }
            "ride" => {
                self.ride = Some((step["plan"].clone(), 0.0));
                let spot = ride_spot(&step["plan"], 0.0);
                self.quietly(|body, moment| body.start_ride(moment, Some(&spot)));
            }
            other => panic!("неизвестный шаг {other}"),
        }
    }

    fn frame(&mut self, step: &Value, dt: f64) {
        self.clock += dt * 1000.0;
        self.town.sea.set_time(self.clock / 1000.0);
        self.body.player.yaw += or(&step["turn"], 0.0);
        self.body.player.pitch += or(&step["tilt"], 0.0);
        let input = Input {
            forward: or(&step["forward"], 0.0),
            side: or(&step["side"], 0.0),
            is_fast: flag(&step["fast"]),
            is_up: flag(&step["up"]),
            is_down: flag(&step["down"]),
        };
        let spot = self.ride.as_mut().map(|(plan, time)| {
            *time += dt;
            ride_spot(plan, *time)
        });
        self.with(dt, input, |body, moment| match spot {
            Some(spot) if body.player.mode == PlayerMode::Plane => body.step_ride(moment, &spot),
            _ => body.step(moment),
        });
        if let Some((plan, time)) = &mut self.tram {
            *time += dt;
            self.town.trams[0].place = Some(tram_place(plan, *time));
        }
        let seconds = self.clock / 1000.0;
        self.with(dt, input, |body, moment| body.step_tram_ride(moment, seconds));
        let player = &self.body.player;
        let position = Vec3::new(player.x, player.camera_height, -player.y);
        self.pose = CameraPose { position, roll: 0.0, ..self.pose };
        self.body.place_camera(dt, &self.town.around(), &mut self.pose);
    }

    fn state(&self) -> Vec<f64> {
        let Locomotion { player, boat, glide, .. } = &self.body;
        let position = self.pose.position;
        let mut state = vec![
            player.x,
            player.y,
            player.eye_height,
            player.camera_height,
            player.ground,
            player.yaw,
            player.pitch,
            player.rise,
            player.roll,
            player.pitch_offset,
            player.shake,
            player.velocity[0],
            player.velocity[1],
            player.bob_phase,
            boat.speed,
            player.boat_yaw.unwrap_or(0.0),
            position.x,
            position.y,
            position.z,
            self.pose.roll,
        ];
        if let Some(flight) = glide.flight().filter(|_| player.mode == PlayerMode::Glide) {
            let above = flight.above.min(1e6);
            state.extend([flight.course, flight.speed, flight.sink, flight.bank, flight.canopy, above, flight.drift[0], flight.drift[1]]);
        }
        state
    }

    /// Первое расхождение с записью.
    fn difference(&mut self, expected: &Value) -> Option<String> {
        let player = &self.body.player;
        let mode = MODES.iter().find(|(_, mode)| *mode == player.mode).map_or("?", |(name, _)| name);
        if expected["mode"] != *mode {
            return Some(format!("режим: вышло {mode}, было {}", expected["mode"]));
        }
        let (is, was) = ([player.is_in_air, player.is_swimming, player.is_on_ice], numbers(&expected["is"]));
        if let Some(part) = (0..3).find(|&part| is[part] != (was[part] != 0.0)) {
            return Some(format!("{}: вышло {}", ["в воздухе", "плывёт", "на льду"][part], is[part]));
        }
        let was = numbers(&expected["at"]);
        let now = self.state();
        if let Some(part) = (0..was.len()).find(|&part| (now[part] - was[part]).abs() > PRECISION || now[part].is_nan()) {
            return Some(format!("число {part}: вышло {}, было {}\nвышло {now:?}\nбыло  {was:?}", now[part], was[part]));
        }
        let said = std::mem::take(&mut self.said);
        (expected["said"] != serde_json::json!(said)).then(|| format!("сказал {said:?}, было {}", expected["said"]))
    }
}

/// Повторяет проход и отвечает первым расхождением.
fn walk_through(pass: &Value, tiles: &std::collections::HashMap<usize, TileShape>) -> Option<String> {
    let mut walked = Pass::new(pass, tiles);
    let mut records = pass["trace"].as_array().unwrap().iter();
    for (number, step) in pass["steps"].as_array().unwrap().iter().enumerate() {
        let mut check = |walked: &mut Pass, frame: u64| {
            walked.difference(records.next().unwrap()).map(|text| format!("шаг {number} {step}, кадр {frame}: {text}"))
        };
        if step["do"] != "run" {
            walked.act(step);
            if let Some(text) = check(&mut walked, 0) {
                return Some(text);
            }
            continue;
        }
        let frames = step["frames"].as_u64().unwrap();
        let every = step["every"].as_u64().unwrap_or(10);
        for frame in 1..=frames {
            walked.frame(step, or(&step["dt"], 1.0 / 60.0));
            if frame % every == 0 || frame == frames {
                if let Some(text) = check(&mut walked, frame) {
                    return Some(text);
                }
            }
        }
    }
    assert!(records.next().is_none(), "записей больше, чем шагов");
    None
}

#[test]
fn step_same_input_follows_old_game() {
    // Arrange
    let reference = reference();
    let tiles = build_tiles(numbers(&reference["tiles"]).into_iter().map(|tile| tile as usize));
    let passes = reference["passes"].as_array().unwrap();

    // Act
    let wrong: Vec<String> = passes
        .iter()
        .filter_map(|pass| walk_through(pass, &tiles).map(|text| format!("{}: {text}", pass["name"])))
        .collect();

    // Assert
    assert!(wrong.is_empty(), "разошлись {} из {}:\n{}", wrong.len(), passes.len(), wrong.join("\n\n"));
}
