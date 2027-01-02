//! Спуск, арсенал и место оружия в руках.

use play::weapon::arsenal::{Arsenal, Deal, DealKind, Outfit, Source};
use play::weapon::catalog::weapon;
use play::weapon::heft::Heft;
use play::weapon::idle::{Doing, Idle, heaviness};
use play::weapon::lean::Footing;
use play::weapon::light::{GunLight, SkyColors};
use play::weapon::magazine::Rounds;
use play::weapon::modules::{Modules, rack};
use play::weapon::names::{Slot, WeaponName};
use play::weapon::pose::{Holding, Looker, Stance, lowered, pose_of, shake_view};
use play::weapon::projection::{Placing, Size, direction_to_world, seen_at};
use play::weapon::recoil::{PumpStage, Recoil};
use play::weapon::sprint::{ShiftKey, ShiftTaps, Sprint, free_hand};
use play::weapon::swing::Swing;
use play::weapon::trigger::{Trigger, TriggerEvent};
use serde_json::{Value, json};
use shared::digest::{Dice, Digest};
use shared::js;
use shared::math::Vec3;
use shared::motion::Run;
use shared::random::SeededRandom;

use crate::golden::{list, matches_golden};
use crate::support::{camera, flag, matches_reference};

fn digest_events(digest: &mut Digest, events: &[TriggerEvent]) {
    for event in events {
        let (kind, step) = match event {
            TriggerEvent::Sound(step) => ("sound", step.key()),
            TriggerEvent::Nudge(_) => ("nudge", ""),
            TriggerEvent::Drop(_) => ("drop", ""),
            TriggerEvent::Pump(PumpStage::Pull) => ("pump", "pull"),
            TriggerEvent::Pump(PumpStage::Push) => ("pump", "push"),
            TriggerEvent::Eject => ("eject", ""),
            TriggerEvent::Shot => ("shot", ""),
            TriggerEvent::Reload => ("reload", ""),
        };
        let drop = if let TriggerEvent::Drop(fling) = event { fling.velocity.to_array().to_vec() } else { Vec::new() };
        let pitch = if let TriggerEvent::Nudge(nudge) = event { nudge.pitch } else { 0.0 };
        digest.text(kind).text(step).numbers(&drop).number(pitch);
    }
}

fn random_trigger(name: WeaponName) -> Digest {
    let (mut digest, mut dice, mut modules, mut trigger) = (Digest::new(), Dice::new(80), Modules::default(), Trigger::default());
    let mut store = Rounds { loaded: 3, reserve: weapon(name).capacity * 2 };
    trigger.take(Some((name, &modules.of(name).weapon, store)));
    for _ in 0..2400 {
        let gun = modules.of(name).weapon;
        let act = dice.below(60);
        let ready = dice.below(40) != 0;
        if act < 3 {
            digest_events(&mut digest, &trigger.pull(&gun, store));
        }
        if act == 3 {
            trigger.release(Some(&gun), ready);
        }
        if act == 4 && dice.below(4) == 0 {
            trigger.begin_reload(&gun, store);
        }
        if act == 5 && dice.below(20) == 0 {
            let rows: Vec<Slot> = rack(name).keys().copied().collect();
            let slot = rows[dice.below(rows.len() as u32) as usize];
            let options = &rack(name)[&slot].options;
            modules.fit(name, slot, options[dice.below(options.len() as u32) as usize].name);
            let fitted = modules.of(name).weapon;
            store.refit(fitted.capacity);
            trigger.take(Some((name, &fitted, store)));
        }
        if act == 6 && dice.below(8) == 0 {
            store.reserve += 30;
        }
        digest_events(&mut digest, &trigger.step(&modules.of(name).weapon, &mut store, dice.between(0.004, 0.03), ready));
        digest.numbers(&[
            trigger.cooldown,
            trigger.pumped,
            flag(trigger.pulled),
            flag(trigger.tapped),
            flag(trigger.locked),
            trigger.reload.as_ref().map_or(-1.0, |reload| reload.time),
            trigger.reload.as_ref().map_or(-1.0, |reload| reload.duration()),
            store.loaded.into(),
            store.reserve.into(),
        ]);
    }
    digest
}

#[test]
fn step_random_play_shoots_and_reloads_as_before() {
    // Arrange
    let names = WeaponName::ALL.iter();

    // Act
    let actual = names.map(|&name| (name.key().to_owned(), random_trigger(name)));

    // Assert
    matches_reference("trigger", actual);
}

#[test]
fn take_random_finds_gives_same_deals() {
    // Arrange
    let (mut digest, mut dice, mut arsenal) = (Digest::new(), Dice::new(81), Arsenal::new(Outfit::start()));
    let any = |dice: &mut Dice| WeaponName::ALL[dice.below(WeaponName::ALL.len() as u32) as usize];
    let describe = |deal: Option<Deal>| match deal.map(|deal| deal.kind) {
        None => String::new(),
        Some(DealKind::Ammo) => "ammo ".to_owned(),
        Some(DealKind::New) => "new ".to_owned(),
        Some(DealKind::Swap(name)) => format!("swap {}", name.key()),
    };

    // Act
    for _ in 0..600 {
        if dice.below(50) == 0 {
            arsenal.reset();
        }
        let name = any(&mut dice);
        let held = (dice.below(4) != 0).then(|| any(&mut dice));
        let is_bag = dice.below(2) == 0;
        let drop = (dice.below(3) == 0).then(|| any(&mut dice));
        let rounds = (dice.below(4) == 0).then(|| Rounds { loaded: dice.below(20), reserve: dice.below(60) });
        let spent = arsenal.rounds_mut(any(&mut dice));
        spent.loaded = dice.below(spent.loaded + 1);
        spent.reserve = dice.below(spent.reserve + 1);
        digest.text(&describe(arsenal.offer(name, held, is_bag)));
        digest.text(&describe(arsenal.take(name, held, Source { is_bag, drop, rounds })));
        digest.text(&arsenal.slots().iter().map(|slot| slot.map_or("", WeaponName::key)).collect::<Vec<_>>().join(","));
        for &one in WeaponName::ALL {
            let Rounds { loaded, reserve } = arsenal.rounds(one);
            digest.numbers(&[loaded, reserve]);
        }
    }

    // Assert
    matches_reference("arsenal", [("deals".to_owned(), digest)]);
}

#[allow(clippy::too_many_lines)]
fn random_walk(name: WeaponName) -> Digest {
    let (mut digest, mut dice, mut random) = (Digest::new(), Dice::new(82), SeededRandom::new(5));
    let built = Modules::default().of(name);
    let (gun, view) = (&built.weapon, &built.view);
    let mut now = 1000.0;
    let (mut trigger, mut store) = (Trigger::default(), Rounds { loaded: gun.capacity, reserve: 500 });
    let (mut stance, mut recoil, mut swing, mut heft, mut idle) =
        (Stance::default(), Recoil::new(name), Swing::default(), Heft::default(), Idle::default());
    let (mut sprint, mut taps) = (Sprint::new(if dice.below(2) == 0 { Run::BATTLE } else { Run::CITY }), ShiftTaps::default());
    trigger.take(Some((name, gun, store)));
    stance.take_in_hands(Some(gun));
    let mut player = Looker::default();
    let (mut vx, mut vy, mut aim, mut phase) = (0.0, 0.0, 0.0, 0.0);
    for i in 0..1800 {
        let dt = dice.between(0.006, 0.03);
        now += dt * 1000.0;
        let resting = i > 1000;
        if i % 90 == 0 {
            (vx, vy) = if resting { (0.0, 0.0) } else { (dice.between(-7.0, 7.0), dice.between(-7.0, 7.0)) };
            aim = if resting { 0.0 } else { dice.unit() };
            if !resting && dice.below(3) == 0 {
                trigger.begin_reload(gun, store);
            }
            if dice.below(4) == 0 {
                taps.press(ShiftKey::Left, now);
            }
            if dice.below(4) == 0 {
                taps.release(ShiftKey::Left, now);
            }
        }
        if !resting && dice.below(40) == 0 {
            recoil.shot(dice.between(0.5, 2.0), &mut random);
            (stance.slide, stance.flash) = (1.0, 1.0);
            stance.rise += gun.climb;
            store.loaded = store.loaded.saturating_sub(3);
        }
        player.x += vx * dt;
        player.y += vy * dt;
        if !resting {
            player.yaw += dice.between(-0.1, 0.1);
        }
        let speed = js::hypot(&[vx, vy]);
        phase += speed * dt;
        let wanted = dice.below(6) != 0;
        let forward = dice.between(-0.2, 1.0);
        let running = sprint.ask(now, wanted, forward, dice.below(200) == 0, &mut taps);
        trigger.step(gun, &mut store, dt, false);
        let pose = pose_of(gun, trigger.reload.as_ref());
        recoil.step(dt);
        stance.follow_pose(&pose, dt);
        player.pitch = stance.climb_view(player.pitch, dt);
        let walked = stance.follow_player(player, dt);
        sprint.step(now, dt, speed, trigger.reload.is_some());
        let crouched = dice.unit() * flag(i % 400 > 200);
        let sliding = dice.unit() * flag(i % 300 > 250);
        let footing = Footing { crouched, sliding, ..Footing::default() };
        let carried = sprint.place(name, footing.lean(Placing::new(gun.at, gun.turn)), phase);
        let weight = heaviness(view.time);
        heft.step(dt, Some([vx, vy]), player.yaw);
        swing.step(dt, player.yaw, weight);
        let busy = !resting && dice.below(3) == 0;
        idle.step(dt, Doing { speed: walked, busy, crouched, weight }, &mut random);
        let held =
            stance.hold(&Holding { view, carried, recoil: &recoil, aim, carry: sprint.carry(), breadth: 0.7, phase, speed: walked, dt });
        let placed = lowered(swing.place(heft.place(idle.place(held), aim), aim), if i % 500 > 450 { 0.5 } else { 0.0 });
        let mut numbers = [placed.shift.to_array(), placed.turn.to_array()].concat();
        numbers.extend([player.pitch, walked, sprint.carry(), sprint.raise(), sprint.boost(), flag(sprint.is_ready()), flag(running)]);
        numbers.extend([footing.shaky_speed(walked), footing.steadiness()]);
        digest.numbers(&numbers);
        let angles = shake_view(Vec3::new(0.1, 0.2, 0.3), stance.tilt, recoil.view().turn, sprint.look(phase), aim);
        digest.numbers(&angles.to_array());
        let mut hand = [stance.hand.shift.to_array(), stance.hand.turn.to_array()].concat();
        hand.extend([stance.slide, stance.flash, stance.raise]);
        digest.numbers(&hand);
        if i % 20 == 0 {
            digest_sight(&mut digest, &mut dice, placed, gun.muzzle);
        }
    }
    digest
}

fn digest_sight(digest: &mut Digest, dice: &mut Dice, placed: Placing, muzzle: Vec3) {
    let camera = camera(dice);
    let lens = Size { width: dice.between(300.0, 2000.0), height: dice.between(300.0, 2000.0) }.gun_lens();
    let muzzle = placed.point(muzzle);
    let mut numbers = lens.to_vec();
    for point in [muzzle, seen_at(&camera, lens, muzzle), direction_to_world(&camera, placed.forward())] {
        numbers.extend(point.to_array());
    }
    numbers.push(Size { width: dice.between(300.0, 900.0), height: 900.0 }.breadth());
    digest.numbers(&numbers);
    let sky = SkyColors { sun: Vec3::new(3.0, 2.8, 2.4), top: Vec3::new(0.3, 0.45, 0.7), bottom: Vec3::new(0.25, 0.22, 0.2) };
    let light = GunLight::new(&camera, Vec3::new(0.4, 0.8, 0.45), sky);
    let colors = [light.sun, light.sun_color, light.sky, light.earth].map(Vec3::to_array).concat();
    digest.numbers(&[colors, light.smoke_color().to_vec()].concat());
}

#[test]
fn hold_random_walk_moves_every_weapon_as_before() {
    // Arrange
    let names = WeaponName::ALL.iter();

    // Act
    let actual = names.map(|&name| (name.key().to_owned(), random_walk(name)));

    // Assert
    matches_reference("hands", actual);
}

struct Runner {
    now: f64,
    sprint: Sprint,
    taps: ShiftTaps,
}

impl Runner {
    fn new(speeds: Run) -> Self {
        Self { now: 0.0, sprint: Sprint::new(speeds), taps: ShiftTaps::default() }
    }

    fn down(&mut self) {
        self.taps.press(ShiftKey::Left, self.now);
    }

    fn tap_then_hold(&mut self, gap: f64) {
        self.down();
        self.taps.release(ShiftKey::Left, self.now);
        self.now += gap;
        self.down();
    }

    fn run(&mut self, frames: u32, speed: f64) {
        for _ in 0..frames {
            self.now += 1000.0 / 60.0;
            self.sprint.ask(self.now, true, 1.0, false, &mut self.taps);
            self.sprint.step(self.now, 1.0 / 60.0, speed, false);
        }
    }

    fn boost(&mut self, forward: f64) -> f64 {
        self.sprint.ask(self.now, true, forward, false, &mut self.taps);
        self.sprint.boost()
    }
}

fn placing(Placing { shift, turn }: Placing) -> Value {
    json!({ "at": list(shift), "turn": list(turn) })
}

#[test]
fn step_run_then_tactical_then_stop_moves_as_before() {
    // Arrange
    let mut runner = Runner::new(Run::CITY);
    let mut path = Vec::new();
    let mut record = |runner: &mut Runner, frames: u32, speed: f64| {
        for _ in 0..frames {
            runner.run(1, speed);
            path.push(json!([runner.sprint.carry(), runner.sprint.raise(), runner.sprint.is_ready()]));
        }
    };
    runner.down();

    // Act
    record(&mut runner, 30, 11.0);
    runner.taps.release(ShiftKey::Left, runner.now);
    runner.now += 100.0;
    runner.down();
    record(&mut runner, 40, 11.0);
    record(&mut runner, 40, 0.0);

    // Assert
    matches_golden("weapon/sprint-follow", &path.into());
}

#[test]
fn place_running_and_tactical_sways_as_before() {
    for name in [WeaponName::Pistol, WeaponName::Rifle, WeaponName::Shotgun] {
        for (kind, is_tactical) in [("run", false), ("tactical", true)] {
            // Arrange
            let hip = Placing::new(Vec3::new(0.1, -0.1, -0.4), Vec3::new(0.0, 0.05, 0.0));
            let mut runner = Runner::new(Run::CITY);
            if is_tactical {
                runner.tap_then_hold(100.0);
            } else {
                runner.down();
            }
            runner.run(120, 11.0);

            // Act
            let poses: Vec<Value> = [0.0, 0.7, 2.0, 4.5]
                .iter()
                .map(|&phase| json!({ "gun": placing(runner.sprint.place(name, hip, phase)), "look": list(runner.sprint.look(phase)) }))
                .collect();

            // Assert
            matches_golden(&format!("weapon/sprint-place-{}-{kind}", name.key()), &poses.into());
        }
    }
}

#[test]
fn free_hand_swings_as_before() {
    // Arrange
    let phases = [0.0, 0.7, std::f64::consts::FRAC_PI_2, 4.5];

    // Act
    let hands: Vec<Value> = phases.iter().map(|&phase| placing(free_hand(phase))).collect();

    // Assert
    matches_golden("weapon/sprint-hand", &hands.into());
}

#[test]
fn boost_double_tap_dashes_only_forward_and_in_time() {
    for (gap, forward, expected) in [(319.0, 1.0, 1.2), (320.0, 1.0, 1.0), (100.0, 0.0, 1.0)] {
        // Arrange
        let mut runner = Runner::new(Run::CITY);
        runner.tap_then_hold(gap);

        // Act
        let boost = runner.boost(forward);

        // Assert
        assert_eq!(boost, expected, "пауза {gap}, вперёд {forward}");
    }
}

#[test]
fn boost_one_of_two_shifts_released_keeps_double_tap() {
    // Arrange
    let mut runner = Runner::new(Run::CITY);
    runner.tap_then_hold(100.0);
    runner.taps.press(ShiftKey::Right, runner.now);

    // Act
    runner.taps.release(ShiftKey::Left, runner.now);
    let one_held = runner.boost(1.0);
    runner.taps.release(ShiftKey::Right, runner.now);
    let none_held = runner.boost(1.0);

    // Assert
    assert_eq!([one_held, none_held], [1.2, 1.0]);
}
