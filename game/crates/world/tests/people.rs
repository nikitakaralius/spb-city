//! Сверка людей со старой игрой бит в бит: сетки, цвета, кости, клипы. Отпечатки снимает `game/tools/people-reference.ts`.

use std::collections::BTreeMap;

use serde_json::Value;
use shared::digest::{Dice, Digest};
use shared::people::{Grip, GripRoot, Pose};
use world::people::body::build_person;
use world::people::body::cloth::Wear;
use world::people::body::legs::leg_heights;
use world::people::body::outfit::{Bag, BodyOptions, CoatLength, Dog, Fingers, Glasses, HairStyle, Hat, LegFit, Scarf, Shoe, Skirt};
use world::people::body::sleeves::sleeve_sections;
use world::people::clips::{CLIP_SHEET, Clip};
use world::people::crowd::combined_person::build_combined_person;
use world::people::crowd::pedestrians::PEDESTRIANS;
use world::people::far_person::build_far_person;
use world::people::looks::{PLAYER_LOOKS, PersonLook};
use world::people::mesh_builder::{Material, PersonMesh};
use world::people::skeleton::Figure;

const TYPE_NAMES: [&str; 20] = [
    "student", "ded", "baba", "hip", "courier", "mom", "office", "tourist", "goth", "dog", "lady", "guy", "dress", "hoodie", "fisher",
    "kid", "uncle", "teen", "woman", "bomber",
];

fn reference() -> Value {
    serde_json::from_str(include_str!("people.json")).unwrap()
}

/// Отличия сетки от эталона: какие части не сошлись.
fn differences(reference: &Value, name: &str, mesh: &PersonMesh, extra: &[f64]) -> Option<String> {
    let expected = &reference["meshes"][name];
    assert!(expected.is_object(), "нет эталона {name}");
    let flat = |list: &[[f64; 3]]| Digest::new().numbers(list.as_flattened()).hex();
    let paint: Vec<f64> = mesh
        .paint
        .iter()
        .flat_map(|paint| [f64::from(paint.slot as u8), f64::from(paint.material as u8), paint.shade, f64::from(paint.part)])
        .collect();
    let mut wrong: Vec<String> = Vec::new();
    for (field, count) in [("vertices", mesh.positions.len()), ("indices", mesh.indices.len())] {
        if expected[field] != count {
            wrong.push(format!("{field} {count} вместо {}", expected[field]));
        }
    }
    if expected["dry"] != mesh.dry.map_or(-1, |dry| dry as i64) {
        wrong.push(format!("dry {:?} вместо {}", mesh.dry, expected["dry"]));
    }
    let prints = [
        ("места", flat(&mesh.positions)),
        ("нормали", flat(&mesh.normals)),
        ("краски", Digest::new().numbers(&paint).hex()),
        ("кости", flat(&mesh.bones)),
        ("углы", Digest::new().numbers(&mesh.indices).hex()),
        ("цвета", Digest::new().numbers(extra).hex()),
    ];
    wrong.extend(
        prints.iter().enumerate().filter(|(i, (_, print))| expected["prints"][i] != *print).map(|(_, (part, _))| (*part).to_owned()),
    );
    (!wrong.is_empty()).then(|| format!("{name}: {}", wrong.join(", ")))
}

fn player_look(index: usize) -> PersonLook {
    let fists = Some(Fingers::Fist);
    PersonLook { left_hand: fists, right_hand: fists, shoes: Some(0x15161a), number: index as f64, ..PLAYER_LOOKS[index] }
}

fn police_look(index: usize) -> PersonLook {
    let navy = PersonLook {
        top: Some(0x1b2743),
        pants: Some(0x141a2b),
        belt: Some(0x0b0c0f),
        hat: Some(Hat::Police),
        hat_color: Some(0x1a2440),
        shoes: Some(0x0c0d10),
        shoe: Some(Shoe::Boot),
        vest: Some(0xb6cc00),
        stripe: Some(0xe4e8ec),
        right_hand: Some(Fingers::Fist),
        number: index as f64,
        ..PersonLook::PLAIN
    };
    match index {
        0 => PersonLook { height: Some(1.82), fat: 0.35, ..navy },
        1 => PersonLook { height: Some(1.72), skin: Some(0xe0b592), ..navy },
        2 => PersonLook { height: Some(1.77), hair: Some(0x6a4a2a), ..navy },
        3 => PersonLook { height: Some(1.69), is_female: true, hair: Some(0x7a5530), ..navy },
        _ => PersonLook { height: Some(1.88), ..navy },
    }
}

/// Люди, в которых каждая вещь и каждый покрой встречаются хотя бы раз.
fn looks() -> Vec<(String, PersonLook)> {
    const HATS: [Hat; 14] = [
        Hat::Hidden,
        Hat::Beanie,
        Hat::PomPom,
        Hat::Cap,
        Hat::FlatCap,
        Hat::Ushanka,
        Hat::Headscarf,
        Hat::Hood,
        Hat::Beret,
        Hat::Panama,
        Hat::Brim,
        Hat::Police,
        Hat::TopHat,
        Hat::Helmet,
    ];
    const STYLES: [HairStyle; 13] = [
        HairStyle::Bald,
        HairStyle::Bob,
        HairStyle::Braid,
        HairStyle::Bun,
        HairStyle::Crop,
        HairStyle::Curly,
        HairStyle::Knot,
        HairStyle::Long,
        HairStyle::Part,
        HairStyle::Short,
        HairStyle::Side,
        HairStyle::Tail,
        HairStyle::Top,
    ];
    const WEARS: [Wear; 9] = [Wear::Tee, Wear::Shirt, Wear::Knit, Wear::Zip, Wear::Suit, Wear::Coat, Wear::Puff, Wear::Plaid, Wear::Skin];
    const FITS: [LegFit; 6] = [LegFit::Regular, LegFit::Wide, LegFit::Slim, LegFit::Tight, LegFit::Sport, LegFit::Roll];
    const SHOES: [Shoe; 6] = [Shoe::Sneaker, Shoe::Shoe, Shoe::Boot, Shoe::High, Shoe::Army, Shoe::Heel];
    const GLASSES: [Glasses; 3] = [Glasses::None, Glasses::Clear, Glasses::Dark];
    const SCARVES: [Scarf; 3] = [Scarf::None, Scarf::Hanging, Scarf::Tucked];
    const SKIRTS: [Skirt; 3] = [Skirt::None, Skirt::Knee, Skirt::Long];
    const BAGS: [Bag; 3] = [Bag::CrossBody, Bag::Shoulder, Bag::Briefcase];
    const HANDS: [Fingers; 4] = [Fingers::Relaxed, Fingers::Fist, Fingers::HoldPhone, Fingers::Pointing];
    let person = |x: usize, is_female: bool| PersonLook { number: x as f64, is_female, ..PersonLook::PLAIN };
    let mut looks: Vec<(String, PersonLook)> = (0..8).map(|x| (format!("player {x}"), player_look(x))).collect();
    looks.extend((0..5).map(|x| (format!("police {x}"), police_look(x))));
    for (x, hat) in HATS.into_iter().enumerate() {
        let (glasses, scarf) = (GLASSES[x % 3], SCARVES[(x + 1) % 3]);
        let look =
            PersonLook { hat: Some(hat), hat_color: Some(0x8a3028), glasses, scarf, gloves: Some(0x101010), ..person(x, x % 2 == 1) };
        looks.push((format!("hat {x}"), look));
    }
    for (x, style) in STYLES.into_iter().enumerate() {
        let (has_beard, has_mustache) = (x % 3 == 0, x % 4 == 0);
        let look = PersonLook { style: Some(style), has_beard, has_mustache, has_headphones: true, ..person(x, x % 2 == 1) };
        looks.push((format!("hair {x}"), look));
        looks.push((format!("hair under hat {x}"), PersonLook { style: Some(style), hat: Some(Hat::Cap), ..person(x, x % 2 == 0) }));
    }
    for (x, wear) in WEARS.into_iter().enumerate() {
        let wear = Some(wear);
        let look = PersonLook {
            wear,
            fat: x as f64 / 10.0 - 0.3,
            has_bare_arms: x % 2 == 1,
            belt: Some(0x111111),
            has_backpack: true,
            bag: BAGS[x % 3],
            ..person(x, x % 2 == 1)
        };
        looks.push((format!("wear {x}"), look));
        let look = PersonLook {
            wear,
            coat: if x % 2 == 0 { CoatLength::Hip } else { CoatLength::Long },
            skirt: SKIRTS[x % 3],
            skirt_color: Some(0x445566),
            stockings: Some(0x223344),
            has_long_hair: true,
            has_camera: true,
            ..person(x, true)
        };
        looks.push((format!("coat {x}"), look));
        let look = PersonLook { wear, skirt: SKIRTS[x % 2 + 1], has_umbrella: true, has_phone: true, ..person(x, true) };
        looks.push((format!("skirt {x}"), look));
        let look =
            PersonLook { wear, vest: Some(0xb6cc00), stripe: Some(0xffffff), has_delivery_box: true, has_stick: true, ..person(x, false) };
        looks.push((format!("vest {x}"), look));
    }
    for (x, fit) in FITS.into_iter().enumerate() {
        let (right_hand, left_hand) = (Some(HANDS[x % 4]), Some(HANDS[x % 2]));
        looks.push((
            format!("legs {x}"),
            PersonLook { leg_fit: Some(fit), has_shorts: x % 2 == 1, right_hand, left_hand, ..person(x, false) },
        ));
    }
    for (x, shoe) in SHOES.into_iter().enumerate() {
        let fit = if x % 2 == 1 { LegFit::Slim } else { LegFit::Wide };
        looks.push((format!("shoe {x}"), PersonLook { shoe: Some(shoe), leg_fit: Some(fit), ..person(x, x % 2 == 1) }));
    }
    let shirtless = PersonLook { top: Some(0xd8a888), pants: Some(0xd8a888), is_bald: true, number: 3.5, ..PersonLook::PLAIN };
    looks.push(("shirtless".to_owned(), shirtless));
    looks
}

#[test]
#[cfg(target_arch = "aarch64")]
fn build_person_every_pedestrian_matches_old_game() {
    // Arrange
    let reference = reference();

    // Act
    let mut wrong = Vec::new();
    for (pedestrian, name) in PEDESTRIANS.iter().zip(TYPE_NAMES) {
        for (season, is_winter) in [("summer", false), ("winter", true)] {
            for detail in [false, true] {
                let mesh = build_person(pedestrian.outfit(is_winter), detail);
                wrong.extend(differences(&reference, &format!("{name} {season} {}", u8::from(detail)), &mesh, &[]));
            }
        }
    }
    wrong.extend(differences(&reference, "combined 0", &build_combined_person(true), &[]));
    wrong.extend(differences(&reference, "combined 1", &build_combined_person(false), &[]));
    wrong.extend(differences(&reference, "far", &build_far_person(), &[]));

    // Assert
    assert!(wrong.is_empty(), "не сошлись {}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
#[cfg(target_arch = "aarch64")]
fn model_every_look_matches_old_game() {
    // Arrange
    let reference = reference();

    // Act
    let mut wrong = Vec::new();
    for (name, look) in looks() {
        for detail in [false, true] {
            let model = look.model(detail);
            let mut colors = model.palette.as_flattened().to_vec();
            colors.push(model.style_code);
            wrong.extend(differences(&reference, &format!("{name} {}", u8::from(detail)), &model.mesh, &colors));
        }
    }

    // Assert
    assert!(wrong.is_empty(), "не сошлись {}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
#[cfg(target_arch = "aarch64")]
fn bake_every_clip_matches_old_game() {
    // Arrange
    let reference = reference();
    let tracks = reference["tracks"].as_array().unwrap();
    assert_eq!(tracks.len(), Clip::all().count());

    // Act
    let mut wrong = Vec::new();
    for (clip, expected) in Clip::all().zip(tracks) {
        let track = clip.track();
        let row = CLIP_SHEET.width * 4;
        let texels = &CLIP_SHEET.texels[track.first_frame * row..(track.first_frame + track.frame_count + 1) * row];
        let same = expected["print"] == Digest::new().numbers(texels).hex()
            && expected["frames"] == track.frame_count
            && expected["first"] == track.first_frame
            && expected["period"].as_f64() == Some(track.period)
            && expected["stride"].as_f64() == Some(track.stride_length)
            && expected["miss"].as_f64() == Some(track.miss)
            && expected["hands"] == clip.hands();
        if !same {
            wrong.push(format!("{clip:?} {track:?} {}, ждали {expected}", clip.hands()));
        }
    }

    // Assert
    assert!(wrong.is_empty(), "не сошлись {}:\n{}", wrong.len(), wrong.join("\n"));
}

fn some<const SIZE: usize>(dice: &mut Dice, low: f64, high: f64) -> Option<[f64; SIZE]> {
    Some(std::array::from_fn(|_| dice.between(low, high)))
}

fn one(dice: &mut Dice, low: f64, high: f64) -> Option<f64> {
    Some(dice.between(low, high))
}

fn some_grip(dice: &mut Dice, root: GripRoot) -> Grip {
    Grip {
        hand_point: [dice.between(-0.5, 0.5), dice.between(0.6, 1.7), dice.between(-0.2, 0.6)],
        finger_direction: std::array::from_fn(|_| dice.between(-1.0, 1.0)),
        palm_normal: std::array::from_fn(|_| dice.between(-1.0, 1.0)),
        elbow_direction: if dice.unit() < 0.5 { some(dice, -1.0, 1.0) } else { None },
        root,
        weight: None,
        intended_arm: None,
    }
}

#[test]
fn pose_any_angles_and_grips_matches_old_game() {
    // Arrange
    let reference = reference();
    let mut dice = Dice::new(11);
    let mut figure = Figure::new(3.0, 2.0, -5.0, 1.7);
    let mut print = Digest::new();
    let mut samples = Vec::new();

    // Act
    for round in 0..400 {
        let dice = &mut dice;
        let mut pose = Pose {
            tilt: one(dice, -40.0, 40.0),
            roll: one(dice, -20.0, 20.0),
            dy: one(dice, -0.5, 0.5),
            torso: some(dice, -40.0, 40.0),
            head: some(dice, -40.0, 40.0),
            left_arm: some(dice, -90.0, 160.0),
            right_arm: some(dice, -90.0, 160.0),
            left_elbow: one(dice, 0.0, 120.0),
            right_elbow: one(dice, 0.0, 120.0),
            left_leg: some(dice, -40.0, 90.0),
            right_leg: some(dice, -40.0, 90.0),
            left_knee: one(dice, 0.0, 90.0),
            right_knee: one(dice, 0.0, 90.0),
            left_foot: one(dice, -30.0, 30.0),
            pelvis_yaw: one(dice, -20.0, 20.0),
            pelvis_roll: one(dice, -20.0, 20.0),
            pelvis_shift: one(dice, -0.1, 0.1),
            free: (round % 3 == 0).then_some(true),
            ..Pose::default()
        };
        if round % 2 == 1 {
            let root = match round % 8 {
                1 | 5 => GripRoot::Feet,
                3 => GripRoot::Hip,
                _ => GripRoot::Chest,
            };
            pose.left_grip = Some(some_grip(dice, root));
        }
        if round % 5 == 0 {
            pose.right_grip = Some(Grip { weight: (round % 10 != 0).then_some(0.4), ..some_grip(dice, GripRoot::Feet) });
        }
        figure.heading = dice.between(-400.0, 400.0);
        figure.is_heading_reversed = round % 7 == 0;
        figure.pose(&pose);
        let mut numbers: Vec<f64> = figure.bones.iter().flat_map(|bone| bone.elements).collect();
        numbers.push(figure.miss);
        print.numbers(&numbers);
        if round % 20 == 0 {
            samples.push([&[figure.miss], &figure.bones[13].elements[..]].concat());
        }
    }

    // Assert
    for (round, (sample, expected)) in samples.iter().zip(reference["samples"].as_array().unwrap()).enumerate() {
        for (number, expected) in sample.iter().zip(expected.as_array().unwrap()) {
            assert!((number - expected.as_f64().unwrap()).abs() < 1e-6, "проба {round}: {number} вместо {expected}");
        }
    }
    #[cfg(target_arch = "aarch64")]
    assert_eq!(reference["prints"]["poses"], print.hex());
}

fn vertices_by(mesh: &PersonMesh, key: impl Fn(usize) -> u8) -> BTreeMap<u8, usize> {
    (0..mesh.paint.len()).fold(BTreeMap::new(), |mut counts, vertex| {
        *counts.entry(key(vertex)).or_default() += 1;
        counts
    })
}

#[test]
fn build_person_crowd_options_marks_every_thing_and_hand_pose() {
    // Arrange
    let person = BodyOptions {
        is_for_crowd: true,
        glasses: Glasses::Clear,
        scarf: Scarf::Hanging,
        has_headphones: true,
        has_umbrella: true,
        has_phone: true,
        has_backpack: true,
        bag: Bag::CrossBody,
        has_camera: true,
        has_delivery_box: true,
        has_cart: true,
        has_pram: true,
        dog: Dog::Big,
        has_stick: true,
        has_rod: true,
        ..BodyOptions::PLAIN
    };

    // Act
    let mesh = build_person(&person, true);
    let by_part = vertices_by(&mesh, |vertex| mesh.paint[vertex].part);

    // Assert
    let things = [(0, 3300), (1, 126), (2, 126), (3, 128), (4, 118), (5, 99), (6, 218), (7, 92), (8, 133), (9, 132), (10, 200), (11, 443)];
    let rest = [(12, 381), (16, 38), (17, 52), (18, 232), (19, 232), (20, 232), (21, 232), (22, 232), (23, 232)];
    assert_eq!(by_part, things.into_iter().chain(rest).collect());
}

#[test]
fn build_person_suit_with_hat_keeps_vertices_of_each_material() {
    // Arrange
    let person = BodyOptions {
        wear: Wear::Suit,
        hat: Some(Hat::Cap),
        shoe: Shoe::Shoe,
        pants_material: Some(Material::Suit),
        bag: Bag::Briefcase,
        ..BodyOptions::PLAIN
    };

    // Act
    let mesh = build_person(&person, true);
    let by_material = vertices_by(&mesh, |vertex| mesh.paint[vertex].material as u8);

    // Assert
    assert_eq!(by_material, BTreeMap::from([(0, 862), (1, 626), (2, 89), (7, 264), (9, 162), (18, 942), (19, 767)]));
}

fn assert_near(numbers: &[f64], expected: &[f64]) {
    assert_eq!(numbers.len(), expected.len(), "{numbers:?}");
    for (number, expected) in numbers.iter().zip(expected) {
        assert!((number - expected).abs() < 1e-9, "{number} вместо {expected}");
    }
}

#[test]
fn sleeve_sections_bottom_near_section_adds_nothing() {
    // Arrange
    let bottom = 1.235;

    // Act
    let heights: Vec<f64> = sleeve_sections(1.6, bottom).iter().map(|section| section.section[1]).collect();

    // Assert
    assert_near(&heights, &[1.424, 1.429, 1.418, 1.39, 1.352, 1.3, 1.245]);
}

#[test]
fn sleeve_sections_bottom_between_sections_adds_section_at_bottom() {
    // Arrange
    let bottom = 0.945;

    // Act
    let sections: Vec<[f64; 4]> = sleeve_sections(1.03, bottom).iter().map(|section| section.section).collect();

    // Assert
    let expected = [[0.2295, 1.01, 0.0345, 0.0395], [0.2305, 0.965, 0.0305, 0.0345], [0.23075, 0.945, 0.029, 0.033]];
    assert_near(sections.as_flattened(), expected.as_flattened());
}

#[test]
fn leg_heights_low_detail_keeps_top_and_bottom() {
    // Arrange
    let (top, bottom) = (0.955, 0.045);

    // Act
    let heights = leg_heights(top, bottom, true);

    // Assert
    assert_near(&heights, &[0.955, 0.66, 0.455, 0.18, 0.045]);
}
