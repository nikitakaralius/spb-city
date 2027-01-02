use city::tiles::{CityPlan, Surroundings, ViewCorridor};
use render::device::Device;
use render::frame_view::{FrameView, PlayerMode};
use render::quality::{Care, Graphics};
use render::settings::{GraphicsSettings, Setting, SettingsHome};
use serde_json::Value;
use shared::digest::Dice;
use shared::js;
use shared::landmarks::Clearing;

const MODES: [PlayerMode; 11] = [
    PlayerMode::Intro,
    PlayerMode::Walk,
    PlayerMode::Fly,
    PlayerMode::Boat,
    PlayerMode::Car,
    PlayerMode::Tram,
    PlayerMode::Top,
    PlayerMode::Roof,
    PlayerMode::Metro,
    PlayerMode::Plane,
    PlayerMode::Glide,
];

#[expect(clippy::approx_constant, reason = "в сценарии эталона угол записан двумя знаками")]
pub const FULL_TURN: f64 = 6.28;

/// Число из эталона.
pub fn print_of(name: &str) -> Value {
    let prints: Value = serde_json::from_str(include_str!("../town.json")).unwrap();
    prints[name].clone()
}

/// Часы, у которых каждый взгляд стоит времени.
pub struct Clock(pub f64);

impl Clock {
    pub fn now(&mut self) -> f64 {
        self.0 += 0.3;
        self.0
    }
}

pub fn graphics() -> Graphics {
    let home = SettingsHome { is_mobile: false, has_full_effects: true, pixel_ratio: 1.0 };
    Graphics::new(Device::default(), Care::new(0), GraphicsSettings::new(home, 2), 2)
}

pub struct Walker {
    pub view: FrameView,
    pub graphics: Graphics,
    pub has_much_memory: bool,
    angle: f64,
    speed: f64,
}

impl Walker {
    pub fn new() -> Self {
        let view = FrameView { mode: PlayerMode::Walk, ..FrameView::default() };
        Self { view, graphics: graphics(), has_much_memory: true, angle: 0.0, speed: 0.0 }
    }

    pub fn shuffle_device(&mut self, dice: &mut Dice) {
        let requested = dice.below(4) as usize;
        let is_mobile = dice.below(3) == 0;
        let is_integrated = dice.below(3) == 0 && !is_mobile;
        self.graphics.device = Device { is_mobile, is_integrated, ..Device::default() };
        self.graphics.requested = requested;
        self.graphics.economy = u8::from(dice.below(3) == 0);
        self.graphics.care.is_weak = dice.below(3) == 0;
        self.graphics.care.is_middling = dice.below(3) == 0;
        self.graphics.care.reach = [1.0, 0.8, 0.62, 0.45][dice.below(4) as usize];
        let reach = [0.5, 0.8, 1.0, 1.2][dice.below(4) as usize];
        self.graphics.settings.choose(Setting::Reach, reach, requested);
        self.has_much_memory = dice.below(2) > 0;
    }

    pub fn walk(&mut self, dice: &mut Dice, clock: &mut Clock) {
        let Self { view, angle, speed, .. } = self;
        if dice.below(60) == 0 {
            *angle = dice.between(0.0, FULL_TURN);
            *speed = [0.0, 1.5, 15.0, 60.0, 200.0][dice.below(5) as usize];
            view.mode = MODES[dice.below(11) as usize];
            view.eye_height = [1.7, 20.0, 90.0, 200.0, 400.0][dice.below(5) as usize];
        }
        if dice.below(400) == 0 {
            view.x = dice.between(-14000.0, 17000.0);
            view.y = dice.between(-16000.0, 16000.0);
        }
        let elapsed = if dice.below(300) == 0 { 3000.0 } else { dice.between(8.0, 60.0) };
        clock.0 += elapsed;
        view.x += js::cos(*angle) * *speed * (elapsed / 1000.0);
        view.y += js::sin(*angle) * *speed * (elapsed / 1000.0);
        view.eye_height = js::max(1.7, view.eye_height + dice.between(-0.5, 0.5));
    }
}

fn client_file(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../client/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Настоящий город с теми же расчистками, что в эталоне `client/tests/engine/requests/city.json`.
pub fn open_plan() -> CityPlan {
    let request: Value = serde_json::from_slice(&client_file("tests/engine/requests/city.json")).unwrap();
    let rows = |name: &str| -> Vec<Vec<f64>> { serde_json::from_value(request[name].clone()).unwrap() };
    let clearing = |spot: Vec<f64>| Clearing {
        wire_radius: spot.get(3).copied().filter(|&radius| radius > 0.0),
        ..Clearing::new(spot[0], spot[1], spot[2])
    };
    let around = Surroundings {
        clear_spots: rows("clearSpots").into_iter().map(clearing).collect(),
        view_corridors: rows("viewCorridors")
            .into_iter()
            .map(|spot| ViewCorridor { place: [spot[0], spot[1]], viewer: [spot[2], spot[3]] })
            .collect(),
        skips_diameter_lamps: request["skipDiameterLamps"].as_bool().unwrap(),
        draws_roof_caps: request["cap"].as_bool().unwrap(),
    };
    CityPlan::open(&client_file("data/city.bin"), &client_file("data/roads/routes.json"), around).unwrap()
}

/// Запрос записан, когда в городе ещё были сценки с котами: лишние места есть только там.
#[test]
fn describe_city_for_generator_matches_old_request() {
    // Arrange
    let request: Value = serde_json::from_slice(&client_file("tests/engine/requests/city.json")).unwrap();
    let rows = |name: &str| -> Vec<Vec<f64>> { serde_json::from_value(request[name].clone()).unwrap() };
    let is_same = |ours: &[f64], old: &[f64]| ours.iter().zip(old).all(|(a, b)| (a - b).abs() < 1e-9);

    // Act
    let around = world::town::city_surroundings(false, false);

    // Assert
    let (old_clearings, old_corridors) = (rows("clearSpots"), rows("viewCorridors"));
    let clearings = around.clear_spots.iter().map(|spot| [spot.x, spot.y, spot.radius, spot.wire_radius.unwrap_or(0.0)]);
    let corridors = around.view_corridors.iter().map(|way| [way.place[0], way.place[1], way.viewer[0], way.viewer[1]]);
    assert!(clearings.clone().all(|spot| old_clearings.iter().any(|old| is_same(&spot, old))));
    assert!(corridors.clone().all(|way| old_corridors.iter().any(|old| is_same(&way, old))));
    assert_eq!([old_clearings.len() - clearings.len(), old_corridors.len() - corridors.len()], [9, 10]);
}
