use play::health::feet::{Exertion, Feet, FeetEvent, FeetWorld, Ground, Running, Scrape, Stamina};
use play::health::{PlayerBody, Scene};
use play::shots::{Hit, Trace};
use shared::js::hypot;
use shared::math::Vec3;
use shared::motion::{PlayerMode, Stance};
use shared::random::SeededRandom;

const STEP: f64 = 1.0 / 60.0;

struct Field;

impl FeetWorld for Field {
    fn trace(&self, _: Vec3, _: Vec3, _: Trace) -> Hit {
        unreachable!("крюк здесь не стреляет")
    }

    fn roof(&self, _: f64, _: f64) -> f64 {
        -1.0
    }

    fn enter_roof(&mut self, _: &mut PlayerBody, _: [f64; 3]) {}
}

/// Игрок в пустом поле: ноги спрашивают каждый кадр, как это делает ходьба.
struct Walker {
    player: PlayerBody,
    scene: Scene,
    feet: Feet,
    body: Running,
    way: f64,
    now: f64,
    events: Vec<FeetEvent>,
}

impl Walker {
    fn new(speed: f64, is_battle: bool) -> Self {
        let mut walker = Self {
            player: PlayerBody::default(),
            scene: Scene::default(),
            feet: Feet::new(is_battle),
            body: Running { velocity: [0.0, speed], ..Running::default() },
            way: 0.0,
            now: 0.0,
            events: Vec::new(),
        };
        walker.frames(1);
        walker
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            let Self { player, scene, feet, body, now, .. } = self;
            let mut ground = Ground { player, scene, world: &mut Field, now: *now };
            if let Some(velocity) = feet.step(&mut ground, body, STEP) {
                body.velocity = velocity;
            }
            feet.frame(&mut ground, STEP);
            self.way += self.speed() * STEP;
            self.now += STEP * 1000.0;
            self.events.extend(self.feet.take_events());
        }
    }

    fn speed(&self) -> f64 {
        hypot(&self.body.velocity)
    }

    fn press(&mut self) {
        self.feet.press(&self.player, &self.scene);
    }

    /// Бежит `seconds` секунд и отвечает, можно ли бежать дальше.
    fn run(&mut self, seconds: f64, speed: f64, agility: f64) -> bool {
        let mut is_allowed = true;
        for _ in 0..(seconds / STEP).round() as usize {
            is_allowed = self.feet.run(true, agility);
            self.player.y += if is_allowed { speed * agility * STEP } else { 0.0 };
            self.frames(1);
        }
        is_allowed
    }
}

#[test]
fn press_standing_crouches_and_second_press_stands_up() {
    // Arrange
    let mut walker = Walker::new(0.0, false);

    // Act
    walker.press();
    walker.frames(60);
    let crouched = (walker.player.stance, walker.feet.pace(), (walker.player.lowered * 100.0).round());
    walker.press();
    walker.frames(60);

    // Assert
    assert_eq!(crouched, (Stance::Crouch, 0.55, 62.0));
    assert_eq!((walker.feet.stance(), walker.feet.pace(), (walker.feet.lowered() * 100.0).round().abs()), (Stance::Stand, 1.0, 0.0));
}

#[test]
fn press_running_slides_faster_than_run_and_ends_in_crouch() {
    // Arrange
    let mut walker = Walker::new(11.0, false);

    // Act
    walker.press();
    walker.frames(1);
    let (stance, speed) = (walker.feet.stance(), walker.speed());
    walker.frames(120);

    // Assert
    assert!(stance == Stance::Slide && speed > 13.0 && speed < 14.0);
    assert_eq!(walker.feet.stance(), Stance::Crouch);
    let dust: usize =
        walker.events.iter().filter_map(|event| if let FeetEvent::Dust(puff) = event { Some(puff.count) } else { None }).sum();
    assert!(
        dust > 30 && matches!(walker.events[0], FeetEvent::SlideStarted) && matches!(walker.events.last(), Some(FeetEvent::SlideEnded))
    );
}

#[test]
fn slide_with_run_held_ends_on_feet() {
    // Arrange
    let mut walker = Walker::new(11.0, false);
    walker.feet.run(true, 1.0);

    // Act
    walker.press();
    walker.frames(1);
    let may_run = walker.feet.run(true, 1.0);
    walker.frames(120);

    // Assert
    assert!(!may_run && walker.feet.stance() == Stance::Stand && walker.feet.run(true, 1.0));
}

#[test]
fn slide_right_after_another_gives_no_new_push() {
    // Arrange
    let mut walker = Walker::new(11.0, false);
    walker.press();
    walker.frames(30);
    walker.press();
    walker.body.velocity = [0.0, 11.0];
    walker.frames(5);

    // Act
    walker.press();
    walker.frames(1);

    // Assert
    assert!(walker.feet.stance() == Stance::Slide && walker.speed() <= 11.0);
}

#[test]
fn slide_on_ice_goes_farther_and_side_input_turns() {
    // Arrange
    let mut walkers = [(), (), ()].map(|()| Walker::new(11.0, false));
    walkers[1].body.is_on_ice = true;
    walkers[2].body.side = 1.0;

    // Act
    walkers.iter_mut().for_each(|walker| {
        walker.press();
        walker.frames(30);
    });
    let sideways = walkers[2].body.velocity[0];
    walkers.iter_mut().for_each(|walker| walker.frames(270));

    // Assert
    assert!(walkers[1].way > walkers[0].way + 1.0 && sideways > 2.0);
}

#[test]
fn press_in_air_slides_after_landing() {
    // Arrange
    let mut walker = Walker::new(11.0, false);
    walker.body.is_in_air = true;

    // Act
    walker.press();
    walker.frames(20);
    let flying = walker.feet.stance();
    walker.body.is_in_air = false;
    walker.frames(1);

    // Assert
    assert_eq!((flying, walker.feet.stance()), (Stance::Stand, Stance::Slide));
}

#[test]
fn jump_from_each_stance_stands_up_but_crouched_stays() {
    // Arrange
    let mut walkers = [Walker::new(0.0, false), Walker::new(0.0, false), Walker::new(11.0, false)];
    walkers[1].press();
    walkers[2].press();
    walkers[2].frames(1);

    // Act
    let jumped = walkers.each_mut().map(|walker| walker.feet.jump());

    // Assert
    assert_eq!((jumped, walkers.map(|walker| walker.feet.stance())), ([true, false, true], [Stance::Stand; 3]));
}

#[test]
fn frame_lost_feet_stands_up_and_drops_scooter() {
    let troubles: [fn(&mut Walker); 3] =
        [|walker| walker.player.mode = PlayerMode::Car, |walker| walker.scene.is_dead = true, |walker| walker.player.is_swimming = true];
    for spoil in troubles {
        // Arrange
        let (mut crouched, mut rider) = (Walker::new(0.0, false), Walker::new(0.0, true));
        crouched.press();
        rider.feet.mount(&rider.player, &rider.scene, 0.0);

        // Act
        for walker in [&mut crouched, &mut rider] {
            spoil(walker);
            walker.frames(2);
            walker.press();
        }

        // Assert
        assert_eq!((crouched.feet.stance(), rider.feet.stance()), (Stance::Stand, Stance::Stand));
    }
}

#[test]
fn slide_in_battle_starts_faster_but_is_not_quicker_overall() {
    for speed in [7.0, 8.5] {
        // Arrange
        let mut walker = Walker::new(speed, true);
        walker.press();
        walker.frames(1);
        let (started, from) = (walker.speed(), walker.way);

        // Act
        let mut seconds = 0.0;
        while walker.feet.stance() == Stance::Slide {
            walker.frames(1);
            seconds += STEP;
        }

        // Assert
        assert!(started > speed + 2.0 && seconds > 0.6 && (walker.way - from) / seconds < speed * 1.05);
    }
}

#[test]
fn view_running_widens_only_in_battle() {
    for (is_battle, is_wider) in [(true, true), (false, false)] {
        // Arrange
        let mut walker = Walker::new(8.5, is_battle);
        walker.frames(60);

        // Act
        let (_, zoom) = walker.feet.view([0.0; 3], 0.0);

        // Assert
        assert_eq!(60.0 * zoom > 64.0, is_wider);
    }
}

#[test]
fn run_for_long_stops_until_rested() {
    // Arrange
    let mut walker = Walker::new(0.0, true);

    // Act
    let tired = [walker.run(10.0, 7.0, 1.0), walker.run(5.0, 7.0, 1.0)];
    for _ in 0..240 {
        walker.feet.run(false, 1.0);
        walker.frames(1);
    }

    // Assert
    assert_eq!((tired, walker.run(STEP, 7.0, 1.0)), ([true, false], true));
}

#[test]
fn run_heavy_weapon_tires_as_fast_as_light() {
    // Arrange
    let tire = |agility: f64| {
        let mut walker = Walker::new(0.0, true);
        (0..1800).find(|_| !walker.run(STEP, 7.0, agility)).unwrap()
    };

    // Act
    let (light, heavy) = (tire(1.04), tire(0.9));

    // Assert
    assert!(i32::abs_diff(light, heavy) < 6, "{light} {heavy}");
}

#[test]
fn run_against_wall_spends_no_strength() {
    // Arrange
    let mut walker = Walker::new(0.0, true);

    // Act
    let is_allowed = walker.run(20.0, 0.0, 1.0);

    // Assert
    assert!(is_allowed && walker.feet.stamina().left == 1.0);
}

#[test]
fn mount_riding_scooter_gives_speed_and_raises_eyes() {
    // Arrange
    let mut walker = Walker::new(0.0, true);
    walker.body.forward = 1.0;

    // Act
    let is_mounted = walker.feet.mount(&walker.player, &walker.scene, 0.0);
    walker.frames(120);
    walker.scene.is_menu_open = true;
    walker.frames(2);
    walker.scene.is_menu_open = false;
    walker.press();

    // Assert
    assert!(is_mounted && walker.speed() == 12.0 && (walker.feet.lowered() + 0.15).abs() < 0.01);
    assert_eq!((walker.feet.stance(), walker.feet.run(true, 1.0), walker.feet.jump()), (Stance::Ride, false, true));
    assert!(matches!(walker.feet.take_events()[..], [FeetEvent::LeaveScooter]));
}

#[test]
fn land_with_timely_press_turns_fall_into_slide() {
    // Arrange
    let (mut street, mut roof, mut slow) = (Walker::new(0.0, false), Walker::new(0.0, false), Walker::new(0.0, false));
    roof.player.mode = PlayerMode::Roof;
    for walker in [&mut street, &mut roof, &mut slow] {
        walker.player.is_in_air = true;
        walker.press();
    }

    // Act
    let fast = street.feet.land(&street.player, &street.scene, 30.0, [12.0, 16.0], 0.0);
    let steep = roof.feet.land(&roof.player, &roof.scene, 24.0, [0.0, 0.0], 0.0);
    let hop = slow.feet.land(&slow.player, &slow.scene, 5.0, [1.0, 0.0], 0.0);
    street.frames(1);

    // Assert
    assert_eq!((fast, steep, hop, slow.feet.stance()), (true, true, false, Stance::Crouch));
    assert_eq!(street.body.velocity, [12.0, 16.0]);
    assert!(!street.feet.land(&street.player, &street.scene, 25.0, [12.0, 16.0], 0.0));
    let mut ground = Ground { player: &mut roof.player, scene: &roof.scene, world: &mut Field, now: 0.0 };
    assert!(roof.feet.roof_carry(&mut ground, 0.0, 0.0, STEP).unwrap()[1] > 10.0);
}

#[test]
fn land_without_press_early_or_before_fight_does_not_help() {
    // Arrange
    let (mut silent, mut early, mut waiting) = (Walker::new(0.0, false), Walker::new(0.0, false), Walker::new(0.0, true));
    for walker in [&mut silent, &mut early, &mut waiting] {
        walker.player.is_in_air = true;
        walker.body.is_in_air = true;
    }
    early.press();
    early.frames(48);
    waiting.press();

    // Act
    let helped = [silent, early, waiting].map(|mut walker| walker.feet.land(&walker.player, &walker.scene, 30.0, [10.0, 0.0], 0.0));

    // Assert
    assert_eq!(helped, [false; 3]);
}

#[test]
fn stamina_rest_returns_strength_and_ends_tiredness() {
    // Arrange
    let mut stamina = Stamina::default();
    let mut spend =
        |stamina: &mut Stamina, seconds: f64, effort: f64| (0..(seconds / 0.05) as usize).for_each(|_| stamina.step(effort, 0.05));
    stamina.spend(Exertion::Jump);
    stamina.spend(Exertion::Slide);
    let left = stamina.left;

    // Act
    spend(&mut stamina, 3.0, 0.0);
    let rested = stamina.left;
    spend(&mut stamina, 14.0, 1.0);
    let tired = stamina;
    spend(&mut stamina, 1.5, 0.0);
    let early = stamina.is_tired;
    spend(&mut stamina, 1.5, 0.0);

    // Assert
    assert!((left - 0.87).abs() < 1e-9 && rested == 1.0);
    assert!(tired.is_tired && tired.left == 0.0 && early && !stamina.is_tired);
}

#[test]
fn stamina_bar_in_city_is_shown_only_while_not_full() {
    // Arrange
    let (mut city, battle) = (Walker::new(0.0, false), Walker::new(0.0, true));
    let before = city.feet.stamina_bar(&city.player, &city.scene).is_shown;

    // Act
    city.feet.jump();

    // Assert
    assert!(
        !before
            && city.feet.stamina_bar(&city.player, &city.scene).is_shown
            && battle.feet.stamina_bar(&battle.player, &battle.scene).is_shown
    );
}

#[test]
fn scrape_picks_clip_and_rate_at_random() {
    let scrape = Scrape::new(&mut SeededRandom::new(1));
    assert!(scrape.clip.starts_with("slide-") && (0.94..1.06).contains(&scrape.rate));
}
