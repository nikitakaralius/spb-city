//! Пешие полицейские в городе из стен.

use std::f64::consts::PI;

use play::net::peers::Rival;
use play::net::protocol::Mode;
use play::police::patrol::{Cop, hit_chance};
use play::police::wanted::{Crime, TRAIL, Wanted};
use play::police::{Police, Witnessed};
use serde_json::{Value, json};
use shared::js::{hypot, min, round};
use shared::motion::PlayerMode;
use shared::people::{Aim, Gait, Pose, aim_pose, walk_pose};

use crate::golden::{golden, matches_golden, same};
use crate::town::{Stand, Town, Wall, wall};

const FPS: f64 = 60.0;
const FRAME: f64 = 1000.0 / 60.0;
const STRANGERS: [usize; 6] = [0, 1, 3, 6, 10, 15];
const TALL_HOUSE: Wall = wall(-20.0, 20.0, 10.0, 13.0);

struct PoliceStand {
    stand: Stand,
    police: Police,
    now: f64,
}

impl PoliceStand {
    fn new(town: Town) -> Self {
        let town = Town { are_figures_ready: false, ..town };
        Self { stand: Stand::new(town), police: Police::default(), now: 200.0 }
    }

    fn attack(&mut self, count: usize) {
        let person = Witnessed { is_officer: false, has_survived: false };
        self.police.witness(&self.stand.beat(), &vec![person; count]);
    }

    fn frame(&mut self) {
        let before = self.now;
        self.now += FRAME;
        self.police.step(&mut self.stand.beat(), (self.now - before) / 1000.0, false);
        let town = &mut self.stand.town;
        // Сцена с фигурами строится на следующем кадре после вызова.
        town.are_figures_ready |= self.police.wanted.is_on();
        for cop in self.police.patrol.cops.iter().flatten() {
            town.shown[cop.slot] = shared::math::Vec3::new(cop.x, cop.height, -cop.y);
        }
    }

    fn run(&mut self, seconds: f64) {
        self.run_each(seconds, |_| {});
    }

    fn run_each(&mut self, seconds: f64, mut each: impl FnMut(&mut Self)) {
        for _ in 0..round(seconds * FPS) as usize {
            self.frame();
            each(self);
        }
    }

    fn run_until(&mut self, mut is_ready: impl FnMut(&Self) -> bool) -> f64 {
        for i in 0..3600 {
            if is_ready(self) {
                return f64::from(i) / FPS;
            }
            self.frame();
        }
        panic!("Не дождались нужного состояния");
    }

    fn alive(&self) -> Vec<Cop> {
        self.police.patrol.alive().copied().collect()
    }

    fn snapshots(&self) -> Vec<Value> {
        self.police.patrol.cops.iter().flatten().map(snapshot).collect()
    }

    /// Ставит игрока к северу от полицейского, лицом к нему.
    fn stand_off(&mut self, cop: &Cop, distance: f64) {
        let player = &mut self.stand.player;
        (player.x, player.y, player.yaw) = (cop.x, cop.y + distance, PI);
    }
}

fn snapshot(cop: &Cop) -> Value {
    json!([cop.slot, cop.x, cop.y, cop.height, cop.yaw, cop.phase, cop.pitch, cop.kick, cop.is_aiming, cop.is_down])
}

/// Один полицейский вышел на игрока.
struct Duel {
    stand: PoliceStand,
    slot: usize,
}

impl Duel {
    fn new(level: usize, distance: f64, town: Town) -> Self {
        let mut stand = PoliceStand::new(town);
        stand.attack(STRANGERS[level]);
        stand.run_until(|stand| !stand.alive().is_empty());
        let cop = stand.alive()[0];
        stand.stand_off(&cop, distance);
        stand.run_until(|stand| stand.police.patrol.cops[cop.slot].is_some_and(|cop| cop.is_aiming));
        Self { stand, slot: cop.slot }
    }

    fn cop(&mut self) -> &mut Cop {
        self.stand.police.patrol.cops[self.slot].as_mut().expect("полицейский на месте")
    }

    /// Игрок ушёл за дома: его не видно и на прежнем месте его нет.
    fn slip_away(&mut self) {
        self.stand.stand.town.is_blind = true;
        self.stand.run(0.5);
        self.stand.stand.player.x += 50.0;
    }
}

#[test]
fn chase_through_town_with_houses_matches_recording() {
    // Arrange
    let mut stand = PoliceStand::new(Town::with_walls(&[TALL_HOUSE, wall(15.0, 30.0, -20.0, 0.0), wall(-35.0, -12.0, -15.0, -5.0)]));
    let mut frames = Vec::new();
    stand.attack(STRANGERS[3]);

    // Act
    for second in 0..40 {
        stand.stand.player.x += if second > 10 && second < 20 { 1.5 } else { 0.0 };
        stand.stand.player.yaw += 0.1;
        if second == 25 {
            let slot = stand.alive()[0].slot;
            stand.stand.town.fallen.insert(slot, false);
        }
        stand.run(1.0);
        let town = &stand.stand.town;
        frames.push(json!({
            "level": stand.police.wanted.level, "wounds": town.wounds.len(), "shots": town.shots.len(), "cops": stand.snapshots(),
        }));
    }

    // Assert
    matches_golden("police/chase", &json!(frames));
}

#[test]
fn search_in_block_of_houses_matches_recording() {
    // Arrange
    let marks = [-24.0, -8.0, 8.0, 24.0];
    let houses: Vec<Wall> = marks.iter().flat_map(|x| marks.map(|y| wall(x - 5.0, x + 5.0, y - 5.0, y + 4.0))).collect();
    let mut stand = PoliceStand::new(Town::with_walls(&houses));
    stand.attack(STRANGERS[5]);
    stand.run(12.0);
    stand.stand.town.is_blind = true;
    stand.stand.player.x += 80.0;

    // Act
    let frames: Vec<Value> = (0..32)
        .map(|_| {
            stand.run(1.0);
            json!(stand.snapshots())
        })
        .collect();

    // Assert
    matches_golden("police/search", &json!(frames));
}

#[test]
fn search_locked_cop_tries_other_ways_like_recorded() {
    for (name, is_near) in [("near", true), ("patrol", false)] {
        // Arrange
        let mut duel = Duel::new(5, 24.0, Town::default());
        let (slot, spot) = (duel.slot, [duel.stand.stand.player.x, duel.stand.stand.player.y]);
        duel.slip_away();
        duel.stand.run_until(|stand| {
            let cop = stand.police.patrol.cops[slot].expect("ещё ищет");
            let left = hypot(&[cop.x - spot[0], cop.y - spot[1]]);
            cop.pace == 1.7 && if is_near { left < 4.0 } else { left > 8.0 && stand.police.wanted.unseen > 8.0 }
        });
        let Cop { x, y, number, .. } = *duel.cop();
        duel.stand.stand.town.solid =
            Box::new(move |at_x, at_y| (0.1..2.0).contains(&hypot(&[at_x - x, at_y - y])) && hypot(&[at_x - x, at_y - y]) > 0.1);

        // Act
        let mut frames = Vec::new();
        for _ in 0..24 {
            duel.stand.run(0.25);
            frames.extend(duel.stand.police.officer(number).map(|cop| json!([cop.yaw, true])));
        }

        // Assert: в записи после ухода остаётся курс из последнего кадра, здесь полицейского уже нет.
        let recorded = golden(&format!("police/search-locked-{name}"));
        let recorded: Vec<&Value> = recorded.as_array().unwrap().iter().filter(|frame| frame[1] == true).collect();
        same(&json!(frames), &json!(recorded), name);
    }
}

#[test]
fn leave_wall_behind_cop_goes_along_it_like_recorded() {
    // Arrange
    let mut duel = Duel::new(1, 10.0, Town::default());
    duel.slip_away();
    duel.stand.run_until(|stand| stand.police.wanted.unseen > 15.9);
    let cop = *duel.cop();
    duel.stand.stand_off(&cop, 8.0);
    duel.stand.stand.town.solid = Box::new(move |x, y| y < cop.y - 1.0 || (x - cop.x).abs() > 3.0);

    // Act
    let mut last = cop;
    let frames: Vec<Value> = (0..15)
        .map(|_| {
            duel.stand.run_each(1.0, |stand| last = stand.police.patrol.cops[cop.slot].unwrap_or(last));
            snapshot(&last)
        })
        .collect();

    // Assert
    matches_golden("police/leave-corner", &json!(frames));
}

fn pose_json(pose: &Pose) -> Value {
    let all = [
        ("tilt", json!(pose.tilt)),
        ("roll", json!(pose.roll)),
        ("dy", json!(pose.dy)),
        ("torso", json!(pose.torso)),
        ("head", json!(pose.head)),
        ("leftArm", json!(pose.left_arm)),
        ("rightArm", json!(pose.right_arm)),
        ("leftElbow", json!(pose.left_elbow)),
        ("rightElbow", json!(pose.right_elbow)),
        ("leftLeg", json!(pose.left_leg)),
        ("rightLeg", json!(pose.right_leg)),
        ("leftKnee", json!(pose.left_knee)),
        ("rightKnee", json!(pose.right_knee)),
    ];
    Value::Object(all.into_iter().filter(|(_, value)| !value.is_null()).map(|(name, value)| (name.to_owned(), value)).collect())
}

#[test]
fn pose_of_cop_matches_recording() {
    let (walks, aims) = ([0.0, 0.05, 1.7, 3.0, 5.6], [0.0, 2.1]);
    let walk = walks.iter().flat_map(|&pace| [0.0, 1.0, 2.5, 4.0].map(|phase| pose_json(&walk_pose(Gait { phase, pace }))));
    let aim = aims.iter().flat_map(|&pace| {
        [-20.0, 0.0, 40.0]
            .into_iter()
            .flat_map(move |pitch| [0.0, 1.0].map(|kick| pose_json(&aim_pose(Aim { gait: Gait { phase: 1.0, pace }, pitch, kick }))))
    });
    matches_golden("police/squad-walk", &Value::Array(walk.collect()));
    matches_golden("police/squad-aim", &Value::Array(aim.collect()));
}

#[test]
fn hit_player_in_open_takes_eight_after_reaction() {
    // Arrange
    let mut duel = Duel::new(1, 10.0, Town::default());

    // Act
    let waited = duel.stand.run_until(|stand| !stand.stand.town.shots.is_empty());
    duel.stand.run_until(|stand| !stand.stand.town.wounds.is_empty());

    // Assert
    assert!(waited > 0.75 && waited < 1.1, "{waited}");
    assert_eq!(duel.stand.stand.town.wounds[0].0, 8.0);
    assert!(duel.stand.stand.shots.iter().all(|shot| shot.rival.is_none() && shot.number == duel.slot as u8 + 1 || shot.number != 0));
}

#[test]
fn hit_chance_falls_with_distance_and_speed() {
    assert!(hit_chance(5, 15.0, 0.0) > hit_chance(1, 15.0, 0.0) && hit_chance(1, 5.0, 0.0) > hit_chance(1, 24.0, 0.0));
    assert_eq!((hit_chance(1, 20.0, 30.0), hit_chance(5, 0.0, 0.0)), (0.05, 0.65));
}

#[test]
fn death_of_player_forgives_him_and_sends_police_away() {
    // Arrange
    let mut duel = Duel::new(3, 10.0, Town::default());
    duel.stand.stand.town.dead = 0.1;

    // Act
    duel.stand.run(0.1);

    // Assert
    assert!(!duel.stand.police.wanted.is_on() && !duel.stand.police.patrol.is_deployed());
}

#[test]
fn player_in_plane_is_not_accused_and_driver_is_shot() {
    // Arrange
    let mut flying = PoliceStand::new(Town::default());
    flying.stand.player.mode = PlayerMode::Fly;
    let mut duel = Duel::new(1, 10.0, Town::default());
    duel.stand.stand.player.mode = PlayerMode::Car;

    // Act
    flying.attack(3);
    duel.stand.run(10.0);

    // Assert
    assert!(!flying.police.wanted.is_on() && !duel.stand.stand.town.wounds.is_empty());
}

#[test]
fn cop_shot_by_other_player_flinches_then_falls() {
    // Arrange
    let mut duel = Duel::new(1, 10.0, Town::default());
    let number = duel.cop().number;

    // Act
    duel.stand.police.patrol.struck(&mut duel.stand.stand.beat(), number, 40.0, [0.0, 0.0]);
    let wounded = *duel.cop();
    duel.stand.police.patrol.struck(&mut duel.stand.stand.beat(), number, 70.0, [0.0, 0.0]);
    duel.stand.run(0.1);

    // Assert
    assert!(wounded.health == 60.0 && wounded.kick == 0.7 && wounded.ready <= 0.4);
    assert!(duel.cop().is_down && duel.cop().health == 0.0);
}

#[test]
fn walk_step_up_cop_rises_smoothly_and_car_pushes_him_aside() {
    // Arrange
    let mut duel = Duel::new(1, 24.0, Town::default());
    let start = duel.cop().x;
    (duel.stand.stand.town.floor, duel.stand.stand.town.shove) = (Box::new(|_, _, _| Some(0.5)), 0.02);

    // Act
    duel.stand.frame();
    let first = duel.cop().height;
    duel.stand.run(1.0);

    // Assert
    assert!(first > 0.0 && first < 0.2 && (duel.cop().height - 0.5).abs() < 0.01);
    assert!(duel.cop().x - start > 0.5);
}

/// Полицейский стоит в 15 метрах от своего игрока, а другой игрок в розыске в `away` метрах от полицейского.
fn rival_near(away: f64, has_wall: bool) -> Vec<Option<u16>> {
    let mut stand = PoliceStand::new(Town::default());
    stand.attack(1);
    stand.run_until(|stand| !stand.alive().is_empty());
    let cop = stand.alive()[0];
    stand.stand_off(&cop, 15.0);
    if has_wall {
        stand.stand.town.walls.push(wall(cop.x + 3.0, cop.x + 4.0, cop.y - 40.0, cop.y + 40.0));
    }
    let rival = Rival { id: 5, mode: Mode::Walk, x: cop.x + away, y: cop.y, eyes: 1.72, yaw: 0.0, vx: 0.0, vy: 0.0, speed: 0.0 };
    stand.stand.rivals.push(rival);
    stand.run(6.0);
    stand.stand.shots.iter().filter(|shot| shot.number == cop.number).map(|shot| shot.rival).collect()
}

#[test]
fn fight_rival_nearer_than_suspect_is_shot_unless_hidden() {
    for (away, has_wall, expected) in [(8.0, false, Some(5)), (22.0, false, None), (8.0, true, None)] {
        let targets = rival_near(away, has_wall);
        assert!(!targets.is_empty() && targets.iter().all(|&target| target == expected), "{away} {has_wall}: {targets:?}");
    }
}

#[test]
fn report_tells_aiming_cop_with_pistol() {
    // Arrange
    let mut duel = Duel::new(1, 10.0, Town::default());
    let cop = *duel.cop();

    // Act
    let report = duel.stand.police.report(&duel.stand.stand.town);

    // Assert
    let told = report.iter().find(|officer| officer.number == cop.number).unwrap();
    assert_eq!((told.health, told.place.x, told.place.mode), (100, cop.x, Mode::Walk));
    assert!((told.place.pitch - cop.pitch * PI / 180.0).abs() < 1e-12 && told.place.weapon.name().is_some());
}

#[test]
fn wanted_stars_grow_with_crimes_and_go_out_unseen() {
    // Arrange
    let mut wanted = Wanted::default();
    let spot = play::police::wanted::LastSeen::default();

    // Act
    let levels = [Crime::Scared, Crime::Wounded, Crime::Person, Crime::Police, Crime::Police].map(|crime| {
        wanted.commit(crime, spot);
        wanted.level
    });
    let level = wanted.level;
    (0..23).for_each(|_| wanted.step(1.0));
    let (still, lost) = (wanted.level, wanted.is_lost());
    (0..2).for_each(|_| wanted.step(1.0));

    // Assert
    assert_eq!(levels, [1, 1, 1, 2, 3]);
    assert_eq!((still, lost, wanted.is_on()), (level, true, false));
    assert!(min(TRAIL, 23.0) == TRAIL);
}
