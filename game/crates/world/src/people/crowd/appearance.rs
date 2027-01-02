use shared::js::sin;
use shared::math::lerp;
use shared::people::pick_at;

use super::pedestrians::{PEDESTRIANS, PedestrianKind};
use super::person::Person;
use crate::people::accessories::Thing;
use crate::people::body::cloth::Wear;
use crate::people::body::outfit::{Bag, BodyOptions, CoatLength, Dog, Glasses, HairStyle, Hat, Scarf, Shoe, Skirt, Sleeve};
use crate::people::clips::Clip;
use crate::people::mesh_builder::Material;

const SKIN_COLORS: [u32; 6] = [0xe2b795, 0xd8a888, 0xecc4a4, 0xd3a07c, 0xe6bfa2, 0xc98f6c];

/// Внешность прохожего, посчитанная для одного сезона.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub is_winter: bool,
    pub kind: PedestrianKind,
    pub height_scale: f64,
    pub width_scale: f64,
    /// Какие вещи видны, по биту на вещь.
    pub things: u32,
    pub walk_clip: Clip,
    pub stand_clip: Clip,
    pub speed_factor: f64,
    /// Зерно цвета лица; плюс два у женщин.
    pub face: f64,
    pub build_scale: f64,
    /// Ткань и покрой одежды в битах для шейдера.
    pub cut: f64,
    /// Верх, низ, волосы, сумка.
    pub outfit_colors: [u32; 4],
    /// Вещь, обувь, кожа.
    pub detail_colors: [u32; 3],
    pub has_jacket: bool,
    /// Бит портфеля, если он есть.
    pub briefcase: u32,
}

/// Случайное число человека: одно и то же при каждом вызове с этой солью.
fn person_random(seed: f64) -> impl Fn(f64) -> f64 {
    move |salt| {
        let hash = sin(seed * 977.1 + salt * 37.7) * 43758.5453;
        hash - hash.floor()
    }
}

fn pick_kind(person: &Person, random: &impl Fn(f64) -> f64, night: f64) -> PedestrianKind {
    use PedestrianKind::{Courier, DogOwner, DressWoman, Guy, Hipster, Hoodie, Lady, Mother, OfficeWorker, OldWoman, Student};
    if person.is_kid || person.height_scale < 0.8 {
        return PedestrianKind::Child;
    }
    let total: f64 = PEDESTRIANS.iter().map(|pedestrian| pedestrian.weight).sum();
    let mut roll = random(0.0) * total;
    let mut kind = PEDESTRIANS[PEDESTRIANS.len() - 1].kind;
    for pedestrian in &PEDESTRIANS {
        roll -= pedestrian.weight;
        if roll <= 0.0 {
            kind = pedestrian.kind;
            break;
        }
    }
    let stays = person.following.is_some() || person.is_stationary;
    let is_misplaced = match kind {
        Mother => person.is_sitting || stays || night > 0.5,
        DogOwner | Courier => person.is_sitting,
        OldWoman => stays,
        _ => false,
    };
    if is_misplaced {
        kind = if random(9.0) < 0.5 { Guy } else { DressWoman };
    }
    match person.is_female {
        Some(true) if !kind.pedestrian().is_female => *pick_at(&[Student, Lady, DressWoman], random(8.0)),
        Some(false) if kind.pedestrian().is_female => *pick_at(&[Guy, Hipster, OfficeWorker, Hoodie], random(8.0)),
        _ => kind,
    }
}

/// Вещи типажа: какие у него есть и у какой доли людей.
fn pick_things(person: &Person, outfit: &BodyOptions, random: &impl Fn(f64) -> f64) -> u32 {
    let chances = [
        (Thing::Glasses, outfit.glasses != Glasses::None, 0.45),
        (Thing::Scarf, outfit.scarf != Scarf::None, 0.75),
        (Thing::Headphones, outfit.has_headphones, 0.4),
        (Thing::Backpack, outfit.has_backpack, 1.0),
        (Thing::Bag, outfit.bag != Bag::None, 0.8),
        (Thing::Camera, outfit.has_camera, 1.0),
        (Thing::DeliveryBox, outfit.has_delivery_box, 1.0),
        (Thing::Cart, outfit.has_cart, 1.0),
        (Thing::Pram, outfit.has_pram, 1.0),
        (Thing::Dog, outfit.dog != Dog::None, 1.0),
        (Thing::Stick, outfit.has_stick, 1.0),
        (Thing::Rod, outfit.has_rod, 1.0),
    ];
    let mut things = 0;
    for (thing, has, chance) in chances {
        if has && random(f64::from(20 + thing as u8)) < chance {
            things |= thing.bit();
        }
    }
    if person.is_ice_fisher {
        things &= !Thing::Rod.bit();
    }
    if person.is_sitting {
        things &= !(Thing::Stick.bit() | Thing::Cart.bit() | Thing::Pram.bit() | Thing::Dog.bit() | Thing::DeliveryBox.bit());
    }
    if outfit.hat.is_some_and(|hat| hat != Hat::Hidden) {
        things |= Thing::Hat.bit();
    }
    if outfit.has_long_hair || matches!(outfit.style, Some(HairStyle::Bob | HairStyle::Tail)) {
        things |= Thing::LongHair.bit();
    }
    if outfit.coat != CoatLength::None || outfit.skirt != Skirt::None {
        things |= Thing::Coat.bit();
    }
    things
}

/// Одежда вдали: ткани, длина рукава, штанин и подола в битах для шейдера.
fn pack_clothing(outfit: &BodyOptions) -> u32 {
    let wear = match outfit.wear {
        Wear::Zip => 1,
        Wear::Tee => 2,
        Wear::Coat => 3,
        Wear::Suit => 4,
        Wear::Puff => 5,
        Wear::Knit => 6,
        Wear::Plaid => 7,
        Wear::Shirt => 8,
        Wear::Skin => 0,
    };
    let pants = match outfit.pants_material {
        Some(Material::Tee) => 1,
        Some(Material::Suit) => 2,
        _ => 0,
    };
    let has_skirt = outfit.skirt != Skirt::None;
    let has_long_hem = outfit.skirt == Skirt::Long || outfit.coat == CoatLength::Long;
    let legs = if outfit.has_shorts {
        1
    } else if !has_skirt || outfit.coat == CoatLength::Long {
        0
    } else if outfit.has_stockings {
        3
    } else {
        2
    };
    let upper = wear
        + 16 * pants
        + 64 * u32::from(outfit.shoe == Shoe::High && !has_skirt)
        + 128 * u32::from(outfit.has_vest)
        + 256 * u32::from(has_long_hem)
        + 512 * u32::from(outfit.bag == Bag::Briefcase);
    let has_skirt_color = outfit.has_skirt_color && outfit.coat == CoatLength::None;
    let lower = u32::from(outfit.sleeve == Sleeve::Short) + 2 * legs + 8 * u32::from(has_skirt_color);
    64 * upper + 4 * lower
}

impl Appearance {
    /// Тип, рост, вещи, цвета, походка. Зависит только от числа человека и сезона; типаж запоминается за человеком.
    pub fn describe(person: &mut Person, is_winter: bool, night: f64) -> Self {
        let random = person_random(person.seed);
        let kind =
            person.kind.unwrap_or_else(|| if person.is_ice_fisher { PedestrianKind::Fisher } else { pick_kind(person, &random, night) });
        person.kind = Some(kind);
        let pedestrian = kind.pedestrian();
        let outfit = pedestrian.outfit(is_winter);
        let colors = pedestrian.colors(&random, is_winter);
        let has_mixed_gender = matches!(kind, PedestrianKind::Tourist | PedestrianKind::Child);
        let is_female = pedestrian.is_female || (has_mixed_gender && random(12.0) < 0.5);
        let height_scale = if kind == PedestrianKind::Child {
            ((person.height_scale * 1.84) / 1.84) * if person.height_scale < 0.9 { 1.0 } else { 0.7 }
        } else {
            lerp(pedestrian.height_range[0], pedestrian.height_range[1], random(13.0)) / 1.84
        };
        let look = Self {
            is_winter,
            kind,
            height_scale,
            width_scale: 0.95 + random(14.0) * 0.12,
            things: pick_things(person, outfit, &random),
            walk_clip: *pick_at(pedestrian.walk_clips, random(15.0)),
            stand_clip: *pick_at(pedestrian.stand_clips, random(16.0)),
            speed_factor: pedestrian.speed_factor,
            face: (random(17.0) * 250.0).floor() / 256.0 + if is_female { 2.0 } else { 0.0 },
            build_scale: (1.0 + 0.18 * outfit.fat) * if is_female { 0.95 } else { 1.0 },
            cut: f64::from(pack_clothing(outfit)),
            outfit_colors: [colors.top, colors.pants, colors.hair, colors.bag],
            detail_colors: [
                if outfit.hat == Some(Hat::Hood) { colors.top } else { colors.thing },
                colors.shoes,
                colors.skin.unwrap_or_else(|| *pick_at(&SKIN_COLORS, random(18.0))),
            ],
            has_jacket: matches!(outfit.wear, Wear::Zip | Wear::Puff | Wear::Coat),
            briefcase: if outfit.bag == Bag::Briefcase { Thing::Bag.bit() } else { 0 },
        };
        person.look = Some(look);
        look
    }
}
