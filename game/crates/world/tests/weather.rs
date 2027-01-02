//! Сверка времени суток, ветра и наводнения со старой игрой бит в бит. Отпечатки снимает `game/tools/day-reference.ts`.

use gpu::scene::{UniformValue, Uniforms};
use render::sky::{SkyLight, WeatherKind};
use render::time_of_day::{Sky, TimeOfDay};
use render::weather::Weather;
use shared::digest::{Dice, Digest};
use shared::math::Vec3;
use shared::motion::PlayerMode;
use world::water::{Flood, NORMAL_WATER_LEVEL};
use world::weather::{DayState, Wind};

const MODES: [PlayerMode; 5] = [PlayerMode::Walk, PlayerMode::Car, PlayerMode::Tram, PlayerMode::Boat, PlayerMode::Fly];
const COLORS: [&str; 8] = ["uSun", "uSunC", "uZen", "uHor", "uHr2", "uGlow", "uAmbT", "uAmbB"];
const SHOWN: [&str; 8] = ["uGi", "uShm", "uNight", "uLit", "uCloud", "uWinter", "uAut", "uWet"];

fn print_of(name: &str) -> String {
    let reference: serde_json::Value = serde_json::from_str(include_str!("weather.json")).unwrap();
    reference["prints"][name].as_str().unwrap().to_owned()
}

fn shared_uniforms() -> Uniforms {
    let uniforms = COLORS.iter().fold(Uniforms::new(), |uniforms, name| uniforms.with(name, Vec3::ZERO));
    SHOWN.iter().fold(uniforms, |uniforms, name| uniforms.with(name, 0))
}

fn row_of(sky: &Sky) -> Vec<f64> {
    let mut row = vec![sky.azimuth, sky.elevation];
    for color in [sky.sun, sky.zenith, sky.horizon, sky.anti_sun_horizon, sky.glow, sky.ambient_top, sky.ambient_bottom] {
        row.extend(color);
    }
    row.extend([sky.night, sky.lit_windows, sky.exposure, sky.exposure_key, sky.clouds, sky.winter, sky.wetness]);
    row.extend(sky.highlight_tint);
    row.extend(sky.shadow_tint);
    row.extend([sky.saturation, sky.autumn]);
    row
}

fn place_in<T: PartialEq>(list: &[T], item: T) -> f64 {
    list.iter().position(|other| *other == item).unwrap() as f64
}

#[test]
#[cfg(target_arch = "aarch64")]
fn day_and_flood_random_changes_match_old_game() {
    // Arrange
    let shared = shared_uniforms();
    let mut weather = Weather::new(&shared);
    let mut day = DayState::new(Some("white"), None, TimeOfDay::Day);
    day.set_time(TimeOfDay::White, &mut weather);
    let mut flood = Flood::default();
    let mut light = SkyLight { indirect: 0.7, shadow: 1.0, is_city_graphics: true, has_volume_clouds: false };
    let mut mode = PlayerMode::Walk;
    let mut dice = Dice::new(5);
    let mut digest = Digest::new();

    // Act
    for round in 0..6000 {
        let mut events = Vec::new();
        let dt = dice.between(0.002, 0.3);
        match dice.below(400) {
            at @ 0..8 => day.set_time(TimeOfDay::ALL[at as usize], &mut weather),
            at @ 8..14 => day.set_weather(WeatherKind::ALL[at as usize - 8], &mut weather),
            14..17 => day.set_weather_at_once(WeatherKind::ALL[dice.below(6) as usize], &mut weather, 0.0),
            at @ 17..20 => day.set_rain(at == 17, &mut weather),
            at @ 20..24 => {
                if flood.set(at < 22, &mut day, &mut weather) && flood.is_flooding() {
                    events.push(5.0);
                }
            }
            24..26 => day.snap(),
            at @ 26..28 => light.has_volume_clouds = at == 27,
            28..36 => mode = MODES[dice.below(5) as usize],
            _ => {}
        }
        let news = flood.step(dt, mode, || round % 300 < 100);
        for (is_on, event, next) in [
            (news.loses_tram, 1.0, mode),
            (news.boards_boat, 2.0, PlayerMode::Boat),
            (news.is_aground, 3.0, PlayerMode::Walk),
            (news.has_peaked, 4.0, if news.boards_boat { PlayerMode::Boat } else { mode }),
        ] {
            if is_on {
                events.push(event);
                mode = next;
            }
        }
        day.step(dt);
        light.show(day.sky(), weather.kind(), &shared);
        let is_raining = f64::from(u8::from(day.is_raining()));
        let mut row =
            vec![place_in(&TimeOfDay::ALL, day.time()), place_in(&WeatherKind::ALL, weather.kind()), is_raining, flood.water_level()];
        row.push(place_in(&MODES, mode));
        row.extend(row_of(day.sky()));
        row.extend(COLORS.iter().flat_map(|name| shared.get(name).unwrap().vec3().to_array()));
        row.extend(SHOWN.iter().map(|name| match shared.get(name).unwrap().get() {
            UniformValue::Number(value) => value,
            other => panic!("{other:?}"),
        }));
        row.extend(events);
        digest.numbers(&row);
    }

    // Assert
    assert_eq!(digest.hex(), print_of("day"));
}

#[test]
#[cfg(target_arch = "aarch64")]
fn wind_sample_random_places_matches_old_game() {
    // Arrange
    let mut dice = Dice::new(1);
    let mut digest = Digest::new();

    // Act
    for round in 0..3000 {
        let wind = Wind::new(dice.unit(), round % 3 == 0, round % 5 == 0);
        let gust = wind.sample(dice.between(-9000.0, 9000.0), dice.between(-9000.0, 9000.0), dice.between(0.0, 4000.0));
        digest.numbers(&[gust.x, gust.y, gust.gust, gust.speed]);
    }

    // Assert
    assert_eq!(digest.hex(), print_of("wind"));
}

#[test]
fn flood_step_after_start_fires_second_cannon_once() {
    // Arrange
    let mut weather = Weather::new(&shared_uniforms());
    let mut day = DayState::new(None, None, TimeOfDay::Day);
    let mut flood = Flood::default();
    flood.set(true, &mut day, &mut weather);

    // Act
    let shots: Vec<usize> = (0..40).filter(|_| flood.step(0.1, PlayerMode::Walk, || true).fires_cannon).collect();

    // Assert
    assert_eq!(shots, [14]);
    assert!(flood.water_level() > NORMAL_WATER_LEVEL && day.is_raining());
}
