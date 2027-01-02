//! Общая погода: те же случаи, что в `client/tests/net/city.test.ts`.

use play::net::city::{Author, CitySync, SharedCity};
use play::net::protocol::{Change, City, Daytime, Scene, Weather};

const OWN: u16 = 1;
const ANYA: u16 = 2;
const DAY: Scene = Scene { daytime: Daytime::Day, weather: Weather::Clear, flooded: false, raised: false };

struct Game {
    scene: Scene,
    salute: f64,
    is_water_settled: bool,
}

impl SharedCity for Game {
    fn scene(&self) -> Scene {
        self.scene.clone()
    }

    fn salute_left(&self) -> f64 {
        self.salute
    }

    fn set_flood(&mut self, is_flooded: bool) {
        self.scene.flooded = is_flooded;
        self.scene.weather = if is_flooded { Weather::Rain } else { Weather::Clear };
    }

    fn finish_flood(&mut self) {
        self.is_water_settled = true;
    }

    fn set_daytime(&mut self, daytime: Daytime) {
        self.scene.daytime = daytime;
    }

    fn set_weather(&mut self, weather: Weather) {
        self.scene.weather = weather;
    }

    fn raise_bridge(&mut self, is_raised: bool) {
        self.scene.raised = is_raised;
    }

    fn play_salute(&mut self, seconds: f64) {
        self.salute = seconds;
    }
}

struct Stand {
    game: Game,
    sync: CitySync,
    sent: Vec<Change>,
    news: Vec<String>,
    now: f64,
    time: f64,
}

impl Stand {
    fn new() -> Self {
        let game = Game { scene: DAY, salute: 0.0, is_water_settled: false };
        Self { game, sync: CitySync::default(), sent: Vec::new(), news: Vec::new(), now: 0.0, time: 100_000.0 }
    }

    fn entered(scene: Scene, salute: f64) -> Self {
        let mut stand = Self::new();
        stand.sync.enter(Some(&City { by: ANYA, scene, salute }), &mut stand.game, stand.time);
        stand.wait(400.0);
        stand
    }

    fn wait(&mut self, time: f64) {
        let end = self.now + time;
        while self.now < end {
            self.sent.extend(self.sync.step(&self.game, self.now, self.time));
            self.now += 50.0;
        }
    }

    fn receive(&mut self, by: u16, scene: Scene) {
        let author = Author { is_own: by == OWN, name: if by == ANYA { "Аня" } else { "Я" } };
        self.news.extend(self.sync.receive(&City { by, scene, salute: 0.0 }, author, &mut self.game, self.time));
    }
}

#[test]
fn enter_city_has_weather_takes_it_silently_and_water_is_already_high() {
    // Arrange
    let storm = Scene { weather: Weather::Storm, flooded: true, raised: true, ..DAY };

    // Act
    let stand = Stand::entered(storm.clone(), 130_000.0);

    // Assert
    assert_eq!((&stand.game.scene, stand.game.salute, stand.game.is_water_settled), (&storm, 30.0, true));
    assert!(stand.sent.is_empty() && stand.news.is_empty());
}

#[test]
fn enter_empty_city_brings_own_weather() {
    // Arrange
    let mut stand = Stand::new();
    stand.game.scene.weather = Weather::Snow;

    // Act
    stand.sync.enter(None, &mut stand.game, stand.time);
    stand.wait(400.0);

    // Assert
    assert_eq!(stand.sent, [Change { scene: Scene { weather: Weather::Snow, ..DAY }, salute: false }]);
}

#[test]
fn step_player_flips_through_times_sends_only_the_last() {
    // Arrange
    let mut stand = Stand::entered(DAY, 0.0);

    // Act
    for daytime in [Daytime::Dusk, Daytime::White, Daytime::Night] {
        stand.game.scene.daytime = daytime;
        stand.wait(100.0);
    }
    let early = stand.sent.len();
    stand.wait(400.0);

    // Assert
    assert_eq!(early, 0);
    assert_eq!(stand.sent, [Change { scene: Scene { daytime: Daytime::Night, ..DAY }, salute: false }]);
}

#[test]
fn receive_someone_changes_weather_applies_tells_and_does_not_echo() {
    // Arrange
    let mut stand = Stand::entered(DAY, 0.0);
    let night = Scene { daytime: Daytime::Night, weather: Weather::Storm, ..DAY };

    // Act
    stand.receive(ANYA, night.clone());
    stand.wait(400.0);

    // Assert
    assert_eq!((&stand.game.scene, stand.sent.len()), (&night, 0));
    assert_eq!(stand.news, ["Аня: ночь, гроза"]);
}

#[test]
fn receive_change_refused_returns_shared_weather_and_explains() {
    // Arrange
    let snow = Scene { weather: Weather::Snow, ..DAY };
    let mut stand = Stand::entered(snow.clone(), 0.0);

    // Act
    stand.game.scene.weather = Weather::Rain;
    stand.wait(400.0);
    stand.receive(ANYA, snow);
    stand.wait(400.0);

    // Assert
    assert_eq!((stand.game.scene.weather, stand.sent.len()), (Weather::Snow, 1));
    assert_eq!(stand.news, ["Погоду сейчас меняет Аня, подожди немного"]);
}

#[test]
fn receive_own_change_accepted_says_nothing() {
    // Arrange
    let mut stand = Stand::entered(DAY, 0.0);
    let rain = Scene { weather: Weather::Rain, ..DAY };
    stand.game.scene = rain.clone();
    stand.wait(400.0);

    // Act
    stand.receive(OWN, rain.clone());

    // Assert
    assert_eq!((&stand.game.scene, stand.news.len()), (&rain, 0));
}

#[test]
fn step_salute_ends_by_itself_is_not_sent_but_stopped_by_hand_is() {
    // Arrange
    let [mut faded, mut stopped] = [(); 2].map(|()| Stand::entered(DAY, 130_000.0));

    // Act
    faded.game.salute = 0.5;
    faded.wait(400.0);
    faded.game.salute = 0.0;
    faded.wait(400.0);
    stopped.game.salute = 0.0;
    stopped.wait(400.0);

    // Assert
    assert!(faded.sent.is_empty());
    assert_eq!(stopped.sent, [Change { scene: DAY, salute: false }]);
}

#[test]
fn step_weather_changes_after_shared_salute_is_over_does_not_start_it_again() {
    // Arrange
    let mut stand = Stand::entered(DAY, 130_000.0);

    // Act
    stand.time = 140_000.0;
    stand.game.scene.weather = Weather::Snow;
    stand.wait(400.0);

    // Assert
    assert_eq!((stand.game.salute, stand.sent[0].salute), (30.0, false));
}
