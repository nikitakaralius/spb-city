use play::health::feet::grapple::{pull, recovery};
use play::health::feet::{Feet, FeetEvent, FeetWorld, Ground, Running};
use play::health::{PlayerBody, Scene};
use play::net::pilot::EYES;
use play::shots::{Hit, Surface, Trace};
use shared::js::hypot;
use shared::math::{Mat4, Vec3};
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;

const WALL: Target = Target { point: Vec3::new(0.0, 16.0, -20.0), distance: 25.0, surface: Some(Surface::Stone) };

#[derive(Clone, Copy)]
struct Target {
    point: Vec3,
    distance: f64,
    surface: Option<Surface>,
}

struct City {
    target: Target,
    /// Преграда отвечает и на проверки троса, а не только на выстрел.
    is_everywhere: bool,
    roof: f64,
}

impl FeetWorld for City {
    fn trace(&self, _: Vec3, _: Vec3, trace: Trace) -> Hit {
        let Target { point, distance, surface } = self.target;
        let is_seen = self.is_everywhere || trace.range == 55.0;
        let (surface, distance) = if is_seen { (surface, distance) } else { (None, trace.range) };
        Hit { surface, distance, point, body: None, target: None }
    }

    fn roof(&self, _: f64, _: f64) -> f64 {
        self.roof
    }

    fn enter_roof(&mut self, player: &mut PlayerBody, _: [f64; 3]) {
        (player.pitch, player.rise) = (-0.05, 0.0);
    }
}

struct Climber {
    player: PlayerBody,
    scene: Scene,
    city: City,
    feet: Feet,
    body: Running,
    now: f64,
}

impl Climber {
    fn new(target: Target, is_battle: bool) -> Self {
        Self {
            player: PlayerBody::default(),
            scene: Scene { is_fighting: is_battle, ..Scene::default() },
            city: City { target, is_everywhere: false, roof: -1.0 },
            feet: Feet::new(is_battle),
            body: Running { side: 1.0, forward: 1.0, ..Running::default() },
            now: 0.0,
        }
    }

    fn with<Answer>(&mut self, act: impl FnOnce(&mut Feet, &mut Ground<'_>, &Running) -> Answer) -> Answer {
        let Self { player, scene, city, feet, body, now } = self;
        act(feet, &mut Ground { player, scene, world: city, now: *now }, body)
    }

    fn fire(&mut self) -> Vec<FeetEvent> {
        let camera = CameraMatrices { world: Mat4::default(), projection: Mat4::default() };
        self.with(|feet, ground, _| feet.fire_grapple(ground, &camera));
        self.feet.take_events()
    }

    fn release(&mut self) -> bool {
        self.with(|feet, ground, _| feet.release_grapple(ground))
    }

    fn step(&mut self, dt: f64) -> Option<[f64; 2]> {
        let velocity = self.with(|feet, ground, body| feet.step(ground, body, dt));
        self.body.velocity = velocity.unwrap_or(self.body.velocity);
        velocity
    }

    fn frame(&mut self, dt: f64) {
        self.now += dt * 1000.0;
        self.with(|feet, ground, _| feet.frame(ground, dt));
    }

    fn fall(&mut self, dt: f64) {
        self.player.rise -= 18.0 * dt;
        self.player.eye_height += self.player.rise * dt;
    }
}

fn is_hooked(events: &[FeetEvent]) -> bool {
    matches!(events, [FeetEvent::Hooked(Some(_))])
}

#[test]
fn pull_keeps_side_speed_and_limits_acceleration() {
    let next = pull([8.0, 0.0, 0.0], [0.0, 10.0, 0.0], 15.0, 0.1);
    assert!(next[0] == 8.0 && (next[1] - 4.3).abs() < 1e-12 && next[2] == 0.0);
    assert!(hypot(&pull([25.0, 20.0, 5.0], [0.0, 10.0, 0.0], 25.0, 0.1)) <= 29.001);
    assert_eq!([recovery(100.0, false), recovery(0.0, true), recovery(25.0, true), recovery(100.0, true)], [5.0, 6.0, 9.0, 12.0]);
}

#[test]
fn release_keeps_speed_and_new_shot_waits_for_reload() {
    // Arrange
    let mut climber = Climber::new(WALL, false);
    climber.fire();
    (0..5).for_each(|_| {
        climber.step(1.0 / 60.0);
    });
    let [vx, vy] = climber.body.velocity;

    // Act
    let is_released = climber.release();
    let events = climber.feet.take_events();
    let again = climber.fire();
    let next = climber.step(1.0 / 60.0).unwrap();
    climber.player.is_in_air = false;

    // Assert
    assert!(climber.player.rise > 0.0 && vx > 0.0 && vy > 0.0 && is_released && next[1] > vy * 0.98);
    assert!(matches!(events[..], [FeetEvent::Hooked(None)]) && again.is_empty());
    assert_eq!(climber.step(1.0 / 60.0), None);
}

#[test]
fn fire_in_battle_works_only_in_fight_and_waits_full_reload() {
    // Arrange
    let mut climber = Climber::new(WALL, true);
    climber.scene.is_fighting = false;
    let before = climber.fire();
    climber.scene.is_fighting = true;

    // Act
    let first = climber.fire();
    climber.step(1.0 / 60.0);
    climber.release();
    climber.feet.take_events();
    climber.now = 5999.0;
    let label = climber.feet.grapple_label(&climber.player, &climber.scene, 5000.0);
    let early = climber.fire();
    climber.now = 6001.0;

    // Assert
    assert!(before.is_empty() && is_hooked(&first) && early.is_empty() && is_hooked(&climber.fire()));
    assert_eq!(label.as_deref(), Some("Q · 1.0 с"));
}

#[test]
fn fire_missed_or_as_passenger_does_nothing() {
    // Arrange
    let mut climber = Climber::new(Target { surface: None, distance: 55.0, ..WALL }, false);

    // Act
    let missed = climber.fire();
    climber.city.target = WALL;
    climber.scene.is_passenger = true;
    let seated = climber.fire();
    climber.scene.is_passenger = false;

    // Assert
    assert!(matches!(missed[..], [FeetEvent::Say(_)]) && seated.is_empty() && is_hooked(&climber.fire()));
}

#[test]
fn hook_works_on_every_surface() {
    for surface in [Surface::Stone, Surface::Metal, Surface::Ground, Surface::Prop, Surface::Water, Surface::Person] {
        // Arrange
        let mut climber = Climber::new(Target { point: Vec3::new(0.0, 0.0, -15.0), distance: 15.0, surface: Some(surface) }, false);
        climber.body = Running::default();

        // Act
        climber.fire();

        // Assert
        assert!(climber.step(1.0 / 60.0).unwrap()[1] > 0.0, "{surface:?}");
    }
}

#[test]
fn hook_on_roof_lifts_player_and_keeps_speed_after_release() {
    // Arrange
    let mut climber = Climber::new(WALL, false);
    climber.player.mode = PlayerMode::Roof;
    climber.fire();
    let start = climber.step(1.0 / 60.0).unwrap();

    // Act
    climber.fire();
    let next = climber.step(1.0 / 60.0).unwrap();

    // Assert
    assert!(climber.player.is_in_air && climber.player.is_jumping && next[0] >= start[0] * 0.98);
}

#[test]
fn hook_on_ledge_puts_player_on_roof_at_any_frame_rate() {
    for fps in [30.0, 60.0, 120.0] {
        // Arrange
        let mut climber = Climber::new(WALL, false);
        climber.city.roof = 16.0;
        climber.body.side = 0.0;
        climber.fire();

        // Act
        for _ in 0..(fps * 2.0) as usize {
            if climber.player.mode != PlayerMode::Walk || climber.step(1.0 / fps).is_none() {
                break;
            }
            climber.player.y = f64::min(19.62, climber.player.y + climber.body.velocity[1] / fps);
            climber.fall(1.0 / fps);
            climber.frame(1.0 / fps);
        }

        // Assert
        assert_eq!(climber.player.mode, PlayerMode::Roof, "{fps}");
    }
}

#[test]
fn swing_past_hook_lets_go_without_braking() {
    // Arrange
    let mut climber = Climber::new(WALL, false);
    (climber.player.is_in_air, climber.player.rise, climber.body.velocity) = (true, 8.0, [0.0, 22.0]);
    climber.fire();
    for i in 1..=5 {
        climber.player.y = f64::from(i) * 4.0;
        climber.step(1.0 / 60.0);
    }
    let speed = climber.body.velocity[1];

    // Act
    climber.player.y += 0.4;
    climber.player.rise = -2.0;
    let next = climber.step(1.0 / 60.0).unwrap();

    // Assert
    assert!(next[1] > speed - 0.2 && climber.player.rise == -2.0);
}

#[test]
fn hook_on_asphalt_gives_high_jump_with_run_up() {
    for fps in [30.0, 60.0, 120.0] {
        // Arrange
        let mut climber = Climber::new(Target { point: Vec3::new(0.0, 0.0, -6.0), distance: 6.24, surface: Some(Surface::Ground) }, false);
        climber.body = Running::default();
        climber.fire();
        let mut peak = 0.0;

        // Act
        while climber.player.eye_height > EYES || peak == 0.0 {
            let [_, vy] = climber.step(1.0 / fps).unwrap();
            climber.player.y += vy / fps;
            climber.fall(1.0 / fps);
            peak = f64::max(peak, climber.player.eye_height - EYES);
        }

        // Assert
        assert!(peak > 2.8 && peak <= 3.1 && climber.player.y > 15.0 && climber.player.y < 20.0, "{peak} {}", climber.player.y);
        assert!(climber.player.rise >= -10.5 && climber.player.rise < 0.0);
    }
}

#[test]
fn fly_above_roof_edge_continues_over_roof_keeping_speed_and_view() {
    // Arrange
    let mut climber = Climber::new(WALL, false);
    climber.city.roof = 12.0;
    (climber.player.is_in_air, climber.player.eye_height, climber.player.rise, climber.player.pitch) = (true, 16.0, 3.0, 0.4);
    climber.fire();
    climber.step(1.0 / 60.0);
    let (rising, speed) = (climber.player.rise, hypot(&climber.body.velocity));

    // Act
    climber.frame(1.0 / 60.0);
    let over = climber.step(1.0 / 60.0).unwrap();

    // Assert
    assert_eq!((climber.player.mode, climber.player.pitch), (PlayerMode::Roof, 0.4));
    assert!(climber.player.is_in_air && climber.player.rise >= rising && hypot(&over) >= speed * 0.98);
}

#[test]
fn fly_below_roof_edge_stays_on_foot() {
    // Arrange
    let mut climber = Climber::new(WALL, false);
    climber.city.roof = 30.0;
    (climber.player.is_in_air, climber.player.eye_height) = (true, 16.0);
    climber.fire();
    climber.step(1.0 / 60.0);

    // Act
    climber.frame(1.0 / 60.0);

    // Assert
    assert_eq!(climber.player.mode, PlayerMode::Walk);
}

#[test]
fn rope_on_screen_goes_to_hook() {
    // Arrange
    let mut climber = Climber::new(Target { point: Vec3::new(0.0, 0.0, -10.0), ..WALL }, false);
    climber.fire();
    let mut projection = Mat4::default();
    (projection.elements[0], projection.elements[5]) = (1.0, 1.0);

    // Act
    let rope = climber.feet.grapple().rope(&CameraMatrices { world: Mat4::default(), projection }, 1000.0, 600.0).unwrap();

    // Assert
    assert!((rope.length - hypot(&[150.0, 300.0])).abs() < 1e-9 && rope.turn < 0.0);
    assert_eq!(climber.feet.grapple_label(&climber.player, &climber.scene, 0.0).as_deref(), Some("Q · 10 м"));
}
