//! Сверка того, что памятники берут с карты города, и подписей мест. Эталон снимает `game/tools/sights-streaming-reference.ts`.
#![cfg(target_arch = "aarch64")]

use city::landmarks::construction::LandmarkPlan;
use render::camera::Camera;
use render::device::Device;
use render::quality::{Care, Graphics};
use render::settings::{GraphicsSettings, SettingsHome};
use shared::city::City;
use shared::digest::{Dice, Digest};
use shared::js::to_fixed;
use shared::math::Vec3;
use world::props::TowerSpot;
use world::sights::distances::first_ranges;
use world::sights::labels::{ISAAC_CENTER, LabelView, Labels};
use world::sights::plan::SightsPlan;

#[derive(serde::Deserialize)]
struct Collected {
    palace: String,
    bridge: String,
    diameter: String,
    near: [f64; 2],
    pylons: String,
    cranes: String,
    tips: String,
}

#[derive(serde::Deserialize)]
struct Reference {
    desktop: Collected,
    mobile: Collected,
    labels: Vec<String>,
}

fn reference() -> Reference {
    serde_json::from_str(include_str!("sights/surroundings.json")).unwrap()
}

fn print<'a>(rows: impl IntoIterator<Item = &'a [f64]>) -> String {
    let mut digest = Digest::new();
    let mut count = 0;
    for row in rows {
        digest.numbers(row);
        count += 1;
    }
    format!("{count} {}", digest.hex())
}

fn check_plan(is_mobile: bool, expected: &Collected) {
    let city = City::open(include_bytes!("../../../../client/data/city.bin"), include_bytes!("../../../../client/data/roads/routes.json"));
    let plan = SightsPlan::new(&city.unwrap(), is_mobile).unwrap();

    let LandmarkPlan { winter_palace, diameter_sections, .. } = &plan.landmarks;
    let widths: Vec<[f64; 1]> = diameter_sections.iter().map(|section| [section.deck_width]).collect();
    let sections = diameter_sections.iter().zip(&widths);
    let diameter = sections.flat_map(|(section, width)| [section.points.as_flattened(), &section.heights, width]);
    let print_towers = |towers: &[TowerSpot]| {
        let rows: Vec<[f64; 4]> = towers.iter().map(|tower| [tower.x, tower.y, tower.heading, tower.scale]).collect();
        print(rows.iter().map(|row| &row[..]))
    };
    assert_eq!(print(winter_palace.iter().map(|wall| &wall[..])), expected.palace);
    assert_eq!(print(plan.bridge_profile.iter().map(|point| &point[..])), expected.bridge);
    assert_eq!(print(diameter), expected.diameter);
    assert_eq!(print_towers(&plan.pylons), expected.pylons);
    assert_eq!(print_towers(&plan.cranes), expected.cranes);
    assert_eq!(print(plan.crane_tips().iter().map(|tip| &tip[..])), expected.tips);
    let red = plan.red_tips();
    assert_eq!(red[..7].iter().map(|tip| tip[2]).collect::<Vec<_>>(), [181., 62., 62., 62., 121., 121., 121.], "первыми горят южные мачты");
    assert_eq!(red[21..], plan.crane_tips());
    let home = SettingsHome { is_mobile, has_full_effects: false, pixel_ratio: 1.0 };
    let care = Care { landmark_reach: 0.8, ..Care::new(0) };
    let device = Device { is_mobile, ..Device::default() };
    assert_eq!(first_ranges(&Graphics::new(device, care, GraphicsSettings::new(home, 1), 1)), expected.near);
}

#[test]
fn plan_on_computer_matches_old_game() {
    check_plan(false, &reference().desktop);
}

#[test]
fn plan_on_phone_matches_old_game() {
    check_plan(true, &reference().mobile);
}

#[test]
fn labels_from_roofs_and_sky_match_old_game() {
    // Arrange
    let expected = reference().labels;
    let mut dice = Dice::new(5);
    let mut labels = Labels::default();
    let mut camera = Camera::player();
    camera.set_aspect(16.0 / 9.0);
    let mut is_on_colonnade = false;

    for (frame, expected) in expected.iter().enumerate() {
        // Act
        if frame % 6 == 0 {
            is_on_colonnade = frame % 18 == 0;
            camera.position = if is_on_colonnade {
                Vec3::new(ISAAC_CENTER[0], 43.0, -ISAAC_CENTER[1] + 18.5)
            } else {
                let (x, y, z) = (dice.between(-3000.0, 3000.0), dice.between(40.0, 900.0), dice.between(-3000.0, 3000.0));
                Vec3::new(x, y, z)
            };
            camera.set_angles([dice.between(-0.5, 0.1), dice.between(-3.0, 3.0), 0.0]);
        }
        camera.update();
        let eye = [camera.position.x, camera.position.z];
        let view = LabelView { to_screen: camera.to_screen(), eye, window: [1600.0, 900.0], menu_bottom: 44.0, is_on_colonnade };
        let half_width = |text: &str| 4.0 * text.split(',').next().unwrap().chars().count() as f64 + 5.0;
        let mut shown = labels.arrange(&view, half_width);

        // Assert
        shown.sort_by_key(|label| label.label);
        let px = |value: f64| to_fixed(value, 1) + "px";
        let lines: Vec<String> = shown
            .iter()
            .map(|label| {
                let [x, y] = label.at.map(px);
                format!("{} | translate({x},{y}) | {} | {}", label.text, px(label.shift), px(label.stem))
            })
            .collect();
        let print = Digest::new().text(&lines.join("\n")).hex();
        assert_eq!(&format!("{} {print}", lines.len()), expected, "кадр {frame}: {lines:#?}");
    }
}
