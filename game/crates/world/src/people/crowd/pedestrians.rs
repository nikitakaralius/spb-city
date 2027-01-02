use shared::js::round;

use crate::people::body::cloth::Wear;
use crate::people::body::outfit::{Bag, Beard, BodyOptions, CoatLength, Dog, Glasses, HairStyle, Hat, LegFit, Scarf, Shoe, Skirt, Sleeve};
use crate::people::clips::Clip;
use crate::people::mesh_builder::Material;

/// Типаж прохожего.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PedestrianKind {
    /// студентка
    Student,
    /// дед
    OldMan,
    /// бабушка
    OldWoman,
    /// хипстер
    Hipster,
    /// курьер
    Courier,
    /// мама с коляской
    Mother,
    /// из офиса
    OfficeWorker,
    /// турист
    Tourist,
    /// гот
    Goth,
    /// с собакой
    DogOwner,
    /// дама
    Lady,
    /// парень
    Guy,
    /// в платье
    DressWoman,
    /// в капюшоне
    Hoodie,
    /// рыбак
    Fisher,
    /// ребёнок
    Child,
    /// дядька
    Uncle,
    /// подросток
    Teenager,
    /// женщина
    Woman,
    /// в бомбере
    Bomber,
}

impl PedestrianKind {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn pedestrian(self) -> &'static PedestrianType {
        &PEDESTRIANS[self.index()]
    }

    /// Занят делом и не отвлекается на телефон.
    pub fn is_busy(self) -> bool {
        matches!(self, Self::OfficeWorker | Self::DogOwner | Self::Mother | Self::OldWoman | Self::Courier | Self::OldMan | Self::Fisher)
    }
}

/// Откуда берётся цвет: списки и соль случайного числа человека.
enum Shade {
    Fixed(u32),
    Pick(&'static [&'static [u32]], f64),
    BySeason {
        winter: &'static [&'static [u32]],
        summer: &'static [&'static [u32]],
        salt: f64,
    },
    /// Обычно неброский верх, изредка яркий.
    EverydayTop,
}

/// Типаж: вес, рост, клипы, одежда по сезонам, цвета.
pub struct PedestrianType {
    pub kind: PedestrianKind,
    pub is_female: bool,
    /// Как часто встречается.
    pub weight: f64,
    pub height_range: [f64; 2],
    pub walk_clips: &'static [Clip],
    pub stand_clips: &'static [Clip],
    pub speed_factor: f64,
    pub summer: BodyOptions,
    pub winter: BodyOptions,
    colors: [Shade; 6],
    skin: Option<u32>,
}

/// Цвета прохожего.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PedestrianColors {
    pub top: u32,
    pub pants: u32,
    pub hair: u32,
    pub shoes: u32,
    pub thing: u32,
    pub bag: u32,
    /// Своя кожа типажа, иначе её выбирают отдельно.
    pub skin: Option<u32>,
}

fn pick_from(lists: &[&[u32]], t: f64) -> u32 {
    let count: usize = lists.iter().map(|list| list.len()).sum();
    let index = (t * count as f64).floor() as usize % count;
    *lists.iter().copied().flatten().nth(index).unwrap_or(&0)
}

impl Shade {
    fn color(&self, random: &impl Fn(f64) -> f64, is_winter: bool) -> u32 {
        match *self {
            Self::Fixed(color) => color,
            Self::Pick(lists, salt) => pick_from(lists, random(salt)),
            Self::BySeason { winter, summer, salt } => pick_from(if is_winter { winter } else { summer }, random(salt)),
            Self::EverydayTop => {
                let lists: &[&[u32]] = if random(7.0) < 0.16 { &[BRIGHT] } else { &[EVERYDAY, PALE] };
                pick_from(lists, random(1.0))
            }
        }
    }
}

impl PedestrianType {
    pub fn outfit(&self, is_winter: bool) -> &BodyOptions {
        if is_winter { &self.winter } else { &self.summer }
    }

    /// Цвета человека с этими случайными числами.
    pub fn colors(&self, random: &impl Fn(f64) -> f64, is_winter: bool) -> PedestrianColors {
        let [top, pants, hair, shoes, thing, bag] = self.colors.each_ref().map(|shade| self.muted(shade.color(random, is_winter)));
        PedestrianColors { top, pants, hair, shoes, thing, bag, skin: self.skin.map(|skin| self.muted(skin)) }
    }

    /// Одежда толпы приглушена, у курьера почти нет.
    fn muted(&self, color: u32) -> u32 {
        let (saturation, brightness) = if self.kind == PedestrianKind::Courier { (0.95, 1.0) } else { (0.66, 0.88) };
        let channels = [color >> 16, (color >> 8) & 255, color & 255].map(f64::from);
        let gray = (channels[0] + channels[1] * 2.0 + channels[2]) / 4.0;
        channels.iter().fold(0, |packed, channel| (packed << 8) + round((gray + (channel - gray) * saturation) * brightness) as u32)
    }
}

const DARK_HAIR: &[u32] = &[0x2a1a10, 0x3a2a1e, 0x1b1512, 0x4e3624, 0x6e5238, 0x14100e];
const HAIR: &[u32] = &[0x2a1a10, 0x4a3020, 0x6e4c32, 0x8f6f4a, 0xb99c70, 0x5e3020, 0x17120f];
const GREY_HAIR: &[u32] = &[0xa8a49c, 0xc4c0b8, 0x86827a];
const JEANS: &[u32] = &[0x33415c, 0x26324a, 0x4a5f82, 0x1c2433, 0x5a6d8c];
const DARK_TROUSERS: &[u32] = &[0x23262e, 0x17181c, 0x2d2f36, 0x3a3a3e];
const BRIGHT: &[u32] = &[0xb8862e, 0x9a3428, 0x2f6a78, 0x2f5a8a, 0x3d6b52, 0x7a3a55, 0xa8603c, 0x5a4c78];
const MUTED: &[u32] = &[0x4b5a3a, 0x33415c, 0x5a4a35, 0x6b7078, 0x22252e, 0x7a5a42, 0x8a8f96, 0x2f4a44];
const PALE: &[u32] = &[0xd8d2c2, 0xc9ced2, 0xdcdcd8, 0xbfae88, 0xa4b8c8];
const EVERYDAY: &[u32] =
    &[0x1c1d21, 0x2b2d33, 0x3f434a, 0x6b7078, 0x8a8f96, 0x4b5a3a, 0x5a4a35, 0x33415c, 0xb0a080, 0xcfcabd, 0x22303f, 0x5c6652];
const COATS: &[u32] = &[0xa5845c, 0x1f2126, 0x5a4a3a, 0x5e2530, 0x7c8188, 0x2b3548, 0xb8a88c, 0x3d4a3a, 0x17181b];

/// Телефон и зонт есть в каждой сетке: их показывают по случаю.
const CROWD: BodyOptions = BodyOptions { is_for_crowd: true, has_phone: true, has_umbrella: true, ..BodyOptions::PLAIN };

/// Типажи прохожих, по порядку `PedestrianKind`.
pub static PEDESTRIANS: [PedestrianType; 20] = [
    PedestrianType {
        kind: PedestrianKind::Student,
        is_female: true,
        weight: 12.0,
        height_range: [1.6, 1.74],
        walk_clips: &[Clip::StrapWalk, Clip::PhoneWalk, Clip::FemaleWalk],
        stand_clips: &[Clip::StrapStand, Clip::PhoneStand, Clip::TextStand, Clip::Stand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 2368.0 / 9973.0,
            is_female: true,
            has_hood: true,
            leg_fit: LegFit::Wide,
            has_long_hair: true,
            has_backpack: true,
            has_headphones: true,
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 8660.0 / 9973.0,
            is_female: true,
            wear: Wear::Puff,
            has_long_hair: true,
            has_backpack: true,
            hat: Some(Hat::Beanie),
            scarf: Scarf::Hanging,
            shoe: Shoe::Boot,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::EverydayTop,
            Shade::Pick(&[JEANS], 2.0),
            Shade::Pick(&[HAIR], 3.0),
            Shade::Fixed(0xe6e4de),
            Shade::Pick(&[MUTED, PALE], 4.0),
            Shade::Pick(&[MUTED, BRIGHT], 5.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::OldMan,
        is_female: false,
        weight: 6.0,
        height_range: [1.62, 1.76],
        walk_clips: &[Clip::StickWalk],
        stand_clips: &[Clip::OldStand],
        speed_factor: 0.62,
        summer: BodyOptions {
            face_seed: 7155.0 / 9973.0,
            wear: Wear::Coat,
            has_mustache: true,
            hat: Some(Hat::FlatCap),
            shoe: Shoe::Shoe,
            has_stick: true,
            glasses: Glasses::Clear,
            is_old: true,
            fat: 0.3,
            pants_material: Some(Material::Suit),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 9891.0 / 9973.0,
            wear: Wear::Coat,
            coat: CoatLength::Hip,
            has_mustache: true,
            is_old: true,
            fat: 0.3,
            pants_material: Some(Material::Suit),
            hat: Some(Hat::Ushanka),
            shoe: Shoe::Boot,
            has_stick: true,
            scarf: Scarf::Tucked,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x5a5140, 0x6b7078, 0x4a4a42, 0x3a4252, 0x7a6a50]], 1.0),
            Shade::Pick(&[DARK_TROUSERS], 2.0),
            Shade::Pick(&[GREY_HAIR], 3.0),
            Shade::Fixed(0x1b1714),
            Shade::BySeason { winter: &[&[0x9a9084, 0x6a5a48, 0x5c5c60, 0xb8ab98]], summer: &[&[0x4a4238, 0x33363c, 0x5a5a52]], salt: 4.0 },
            Shade::Pick(&[&[0x5a3a20, 0x3a2a1e]], 5.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::OldWoman,
        is_female: true,
        weight: 6.0,
        height_range: [1.5, 1.6],
        walk_clips: &[Clip::CartWalk],
        stand_clips: &[Clip::CartStand],
        speed_factor: 0.58,
        summer: BodyOptions {
            face_seed: 6118.0 / 9973.0,
            is_female: true,
            wear: Wear::Knit,
            fat: 0.75,
            is_old: true,
            skirt: Skirt::Knee,
            hat: Some(Hat::Headscarf),
            has_cart: true,
            has_stockings: true,
            shoe: Shoe::Shoe,
            has_skirt_color: true,
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 9594.0 / 9973.0,
            is_female: true,
            wear: Wear::Coat,
            coat: CoatLength::Hip,
            fat: 0.8,
            is_old: true,
            skirt: Skirt::Knee,
            hat: Some(Hat::Headscarf),
            has_cart: true,
            has_stockings: true,
            shoe: Shoe::Boot,
            has_skirt_color: true,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x6a4a63, 0x7a2f3a, 0x4a5a6a, 0x8a6a42, 0x3d5a4a]], 1.0),
            Shade::Pick(&[&[0x4a4038, 0x3a3a46, 0x5a3a42]], 2.0),
            Shade::Pick(&[GREY_HAIR], 3.0),
            Shade::Fixed(0x2a2018),
            Shade::Pick(&[&[0x9a4a58, 0xc9c2b4, 0x4a6a80, 0xa8804a, 0x7a8458]], 4.0),
            Shade::Pick(&[&[0x1f4a8a, 0xa8322a, 0x2f6a4a]], 5.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Hipster,
        is_female: false,
        weight: 8.0,
        height_range: [1.72, 1.88],
        walk_clips: &[Clip::PocketWalk, Clip::Walk, Clip::PhoneWalk],
        stand_clips: &[Clip::PocketStand, Clip::PhoneStand, Clip::CrossedStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 9235.0 / 9973.0,
            wear: Wear::Plaid,
            style: Some(HairStyle::Bun),
            beard: Beard::Long,
            glasses: Glasses::Clear,
            leg_fit: LegFit::Roll,
            shoe: Shoe::Boot,
            bag: Bag::Shoulder,
            face_preset: Some(0),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 3896.0 / 9973.0,
            wear: Wear::Coat,
            coat: CoatLength::Hip,
            hat: Some(Hat::Beanie),
            beard: Beard::Long,
            glasses: Glasses::Clear,
            leg_fit: LegFit::Roll,
            shoe: Shoe::Boot,
            bag: Bag::Shoulder,
            scarf: Scarf::Hanging,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x8a3028, 0x3d5f4a, 0x33486a, 0xa0743a, 0x6a4a3a, 0x5a6068]], 1.0),
            Shade::Pick(&[JEANS, DARK_TROUSERS], 2.0),
            Shade::Pick(&[&[0x6a3a1e, 0x3a2a1e, 0x8a5a2a, 0x2a1a10]], 3.0),
            Shade::Pick(&[&[0x6a3a1a, 0x2a1a14]], 4.0),
            Shade::Pick(&[&[0xc8862a, 0x3d6b52, 0x7a2230, 0x4a5560]], 5.0),
            Shade::Pick(&[&[0xd8d0ba, 0x3a4a42, 0xc8b48a]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Courier,
        is_female: false,
        weight: 7.0,
        height_range: [1.7, 1.84],
        walk_clips: &[Clip::BriskWalk, Clip::PhoneWalk],
        stand_clips: &[Clip::PhoneStand],
        speed_factor: 1.25,
        summer: BodyOptions {
            face_seed: 585.0 / 9973.0,
            leg_fit: LegFit::Sport,
            has_delivery_box: true,
            hat: Some(Hat::Cap),
            face_preset: Some(3),
            pants_material: Some(Material::Tee),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 5049.0 / 9973.0,
            wear: Wear::Puff,
            leg_fit: LegFit::Sport,
            pants_material: Some(Material::Tee),
            face_preset: Some(3),
            has_delivery_box: true,
            hat: Some(Hat::Beanie),
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0xd9a90f, 0x1f7a55, 0xc9562c]], 1.0),
            Shade::Pick(&[DARK_TROUSERS], 2.0),
            Shade::Pick(&[DARK_HAIR], 3.0),
            Shade::Pick(&[&[0xe0ded8, 0x17181a, 0x2b2d33]], 4.0),
            Shade::Pick(&[&[0xd9a90f, 0x1f7a55, 0xc9562c]], 1.0),
            Shade::Pick(&[&[0xd9a90f, 0x1f7a55, 0xc9562c]], 1.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Mother,
        is_female: true,
        weight: 6.0,
        height_range: [1.62, 1.74],
        walk_clips: &[Clip::PramWalk],
        stand_clips: &[Clip::PramStand],
        speed_factor: 0.85,
        summer: BodyOptions {
            face_seed: 539.0 / 9973.0,
            is_female: true,
            wear: Wear::Knit,
            leg_fit: LegFit::Slim,
            style: Some(HairStyle::Knot),
            has_pram: true,
            face_preset: Some(0),
            fat: 0.15,
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 8530.0 / 9973.0,
            is_female: true,
            wear: Wear::Puff,
            leg_fit: LegFit::Slim,
            hat: Some(Hat::PomPom),
            has_pram: true,
            has_hood: true,
            has_fur_hood: true,
            shoe: Shoe::Boot,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0xa87c86, 0x6d8f86, 0x7c86a0, 0xd8d2c2, 0xa89060, 0x6b5a70, 0x8a8f96]], 1.0),
            Shade::Pick(&[JEANS, DARK_TROUSERS], 2.0),
            Shade::Pick(&[HAIR], 3.0),
            Shade::Pick(&[&[0xf0eeea, 0x2a1a14]], 4.0),
            Shade::Pick(&[BRIGHT], 5.0),
            Shade::Pick(&[&[0x33415c, 0x5e2a34, 0x3d5a4a, 0x6b7078, 0x2f5f6a]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::OfficeWorker,
        is_female: false,
        weight: 10.0,
        height_range: [1.72, 1.88],
        walk_clips: &[Clip::CaseWalk],
        stand_clips: &[Clip::CaseStand],
        speed_factor: 1.15,
        summer: BodyOptions {
            face_seed: 8844.0 / 9973.0,
            wear: Wear::Suit,
            style: Some(HairStyle::Side),
            shoe: Shoe::Shoe,
            bag: Bag::Briefcase,
            pants_material: Some(Material::Suit),
            face_preset: Some(1),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 7367.0 / 9973.0,
            wear: Wear::Coat,
            coat: CoatLength::Hip,
            style: Some(HairStyle::Side),
            pants_material: Some(Material::Suit),
            face_preset: Some(1),
            shoe: Shoe::Shoe,
            bag: Bag::Briefcase,
            scarf: Scarf::Hanging,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x1e2434, 0x26282d, 0x3c414a, 0x444e60, 0x4a4238]], 1.0),
            Shade::Pick(&[&[0x22283a, 0x2b2d33, 0x3a3d46]], 2.0),
            Shade::Pick(&[DARK_HAIR, &[0x86827a]], 3.0),
            Shade::Pick(&[&[0x1b1412, 0x3a2214]], 4.0),
            Shade::Pick(&[COATS], 5.0),
            Shade::Pick(&[&[0x4a2a1a, 0x1c1c20, 0x6a3a22]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Tourist,
        is_female: false,
        weight: 9.0,
        height_range: [1.62, 1.84],
        walk_clips: &[Clip::Walk, Clip::StrapWalk],
        stand_clips: &[Clip::Photo, Clip::LookUp, Clip::Point],
        speed_factor: 0.8,
        summer: BodyOptions {
            face_seed: 7967.0 / 9973.0,
            wear: Wear::Tee,
            sleeve: Sleeve::Short,
            has_shorts: true,
            pants_material: Some(Material::Tee),
            hat: Some(Hat::Panama),
            has_camera: true,
            has_backpack: true,
            glasses: Glasses::Dark,
            fat: 0.3,
            face_preset: Some(2),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 7428.0 / 9973.0,
            wear: Wear::Puff,
            hat: Some(Hat::PomPom),
            has_camera: true,
            has_backpack: true,
            scarf: Scarf::Hanging,
            shoe: Shoe::Boot,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[BRIGHT, PALE], 1.0),
            Shade::Pick(&[&[0xb3a482, 0x8a8a72, 0x33415c, 0x6a5a4a]], 2.0),
            Shade::Pick(&[DARK_HAIR, HAIR], 3.0),
            Shade::Fixed(0xe8e6e0),
            Shade::Pick(&[&[0xd8d2c2, 0xb8a680, 0x8a8f7a, 0x5a6a7a]], 4.0),
            Shade::Pick(&[BRIGHT, MUTED], 5.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Goth,
        is_female: true,
        weight: 4.0,
        height_range: [1.62, 1.76],
        walk_clips: &[Clip::HunchedWalk, Clip::PhoneWalk],
        stand_clips: &[Clip::PocketStand, Clip::PhoneStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 9393.0 / 9973.0,
            is_female: true,
            wear: Wear::Coat,
            coat: CoatLength::Long,
            is_goth: true,
            has_long_hair: true,
            has_bangs: true,
            leg_fit: LegFit::Tight,
            shoe: Shoe::High,
            has_headphones: true,
            face_preset: Some(1),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 1303.0 / 9973.0,
            is_female: true,
            wear: Wear::Coat,
            coat: CoatLength::Long,
            is_goth: true,
            has_long_hair: true,
            leg_fit: LegFit::Tight,
            shoe: Shoe::High,
            has_headphones: true,
            scarf: Scarf::Hanging,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Fixed(0x121216),
            Shade::Fixed(0x0e0e12),
            Shade::Pick(&[&[0x0c0b0f, 0x0c0b0f, 0x5a1236, 0x2a1a5a]], 3.0),
            Shade::Fixed(0x0d0d10),
            Shade::Fixed(0x121216),
            Shade::Pick(&[&[0x3a0f1a, 0x8a1a2a, 0x26262e]], 5.0),
        ],
        skin: Some(0xefd8cc),
    },
    PedestrianType {
        kind: PedestrianKind::DogOwner,
        is_female: false,
        weight: 6.0,
        height_range: [1.68, 1.84],
        walk_clips: &[Clip::DogWalk],
        stand_clips: &[Clip::DogStand],
        speed_factor: 0.9,
        summer: BodyOptions {
            face_seed: 4580.0 / 9973.0,
            has_hood: true,
            dog: Dog::Big,
            hat: Some(Hat::Cap),
            face_preset: Some(4),
            beard: Beard::Short,
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 5125.0 / 9973.0,
            wear: Wear::Puff,
            dog: Dog::Big,
            hat: Some(Hat::Beanie),
            shoe: Shoe::Boot,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[MUTED], 1.0),
            Shade::Pick(&[JEANS], 2.0),
            Shade::Pick(&[DARK_HAIR], 3.0),
            Shade::Pick(&[&[0xe8e6e0, 0x2a1a14]], 4.0),
            Shade::Pick(&[&[0xb5682e, 0x2a221c, 0xd8c8a8, 0x8a8478, 0x5a3a20]], 5.0),
            Shade::Pick(&[&[0xc4351f, 0x1f6fb5, 0xe0a81e]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Lady,
        is_female: true,
        weight: 10.0,
        height_range: [1.62, 1.76],
        walk_clips: &[Clip::FemaleWalk, Clip::FemaleWalk, Clip::PhoneWalk],
        stand_clips: &[Clip::Stand, Clip::PhoneStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 9191.0 / 9973.0,
            is_female: true,
            wear: Wear::Coat,
            coat: CoatLength::Hip,
            has_sash: true,
            skirt: Skirt::Knee,
            has_skirt_color: true,
            has_long_hair: true,
            bag: Bag::CrossBody,
            shoe: Shoe::Heel,
            face_preset: Some(3),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 6905.0 / 9973.0,
            is_female: true,
            wear: Wear::Coat,
            coat: CoatLength::Long,
            has_sash: true,
            face_preset: Some(3),
            has_long_hair: true,
            bag: Bag::CrossBody,
            shoe: Shoe::High,
            scarf: Scarf::Hanging,
            hat: Some(Hat::Beret),
            leg_fit: LegFit::Tight,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[COATS, &[0x8a2a26]], 1.0),
            Shade::Pick(&[DARK_TROUSERS], 2.0),
            Shade::Pick(&[HAIR], 3.0),
            Shade::Pick(&[&[0x1b1412, 0x7a2230, 0xc8b48a]], 4.0),
            Shade::Pick(&[&[0xa8262c, 0x22252e, 0xc9b79a, 0x5a6a4a]], 5.0),
            Shade::Pick(&[&[0x6a3a22, 0x1c1c20, 0xa8262c, 0xc8a050]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Guy,
        is_female: false,
        weight: 9.0,
        height_range: [1.68, 1.92],
        walk_clips: &[Clip::Walk, Clip::PocketWalk, Clip::BriskWalk],
        stand_clips: &[Clip::PocketStand, Clip::Stand, Clip::PhoneStand, Clip::TextStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 8467.0 / 9973.0,
            wear: Wear::Tee,
            sleeve: Sleeve::Short,
            style: Some(HairStyle::Short),
            face_preset: Some(4),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 9646.0 / 9973.0,
            wear: Wear::Puff,
            hat: Some(Hat::Beanie),
            shoe: Shoe::Boot,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::EverydayTop,
            Shade::Pick(&[JEANS, DARK_TROUSERS], 2.0),
            Shade::Pick(&[DARK_HAIR], 3.0),
            Shade::Pick(&[&[0xe0ded8, 0x17181a, 0x4a3426]], 4.0),
            Shade::Pick(&[MUTED], 5.0),
            Shade::Pick(&[MUTED], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::DressWoman,
        is_female: true,
        weight: 11.0,
        height_range: [1.58, 1.74],
        walk_clips: &[Clip::FemaleWalk, Clip::Walk],
        stand_clips: &[Clip::Stand, Clip::PhoneStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 2179.0 / 9973.0,
            is_female: true,
            wear: Wear::Shirt,
            sleeve: Sleeve::Short,
            skirt: Skirt::Long,
            style: Some(HairStyle::Bob),
            bag: Bag::CrossBody,
            is_tucked: true,
            face_preset: Some(2),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 2775.0 / 9973.0,
            is_female: true,
            wear: Wear::Puff,
            leg_fit: LegFit::Slim,
            style: Some(HairStyle::Bob),
            hat: Some(Hat::PomPom),
            scarf: Scarf::Hanging,
            bag: Bag::CrossBody,
            shoe: Shoe::Boot,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[BRIGHT, MUTED, &[0xa87c86, 0x7d978c, 0xc9bfa8]], 1.0),
            Shade::Pick(&[DARK_TROUSERS], 2.0),
            Shade::Pick(&[HAIR], 3.0),
            Shade::Pick(&[&[0xf0eeea, 0xc8b48a, 0x2a1a14]], 4.0),
            Shade::Pick(&[MUTED, PALE], 5.0),
            Shade::Pick(&[&[0x6a3a22, 0xa89470, 0x3a4a50]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Hoodie,
        is_female: false,
        weight: 9.0,
        height_range: [1.66, 1.86],
        walk_clips: &[Clip::PocketWalk, Clip::HunchedWalk, Clip::PhoneWalk],
        stand_clips: &[Clip::PocketStand, Clip::PhoneStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 8384.0 / 9973.0,
            hat: Some(Hat::Hood),
            leg_fit: LegFit::Sport,
            pants_material: Some(Material::Tee),
            face_preset: Some(3),
            fat: -0.3,
            ..CROWD
        },
        winter: BodyOptions { face_seed: 2000.0 / 9973.0, hat: Some(Hat::Hood), leg_fit: LegFit::Sport, scarf: Scarf::Tucked, ..CROWD },
        colors: [
            Shade::Pick(&[&[0x22252e, 0x4a4f5a, 0x5e2a34, 0x2f4a44, 0x8a8f96, 0x1c1d21, 0x6a6252]], 1.0),
            Shade::Pick(&[DARK_TROUSERS], 2.0),
            Shade::Pick(&[DARK_HAIR], 3.0),
            Shade::Pick(&[&[0xe0ded8, 0x8a3a30, 0x17181a]], 4.0),
            Shade::Pick(&[MUTED], 5.0),
            Shade::Pick(&[MUTED], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Fisher,
        is_female: false,
        weight: 0.0,
        height_range: [1.7, 1.82],
        walk_clips: &[Clip::Walk],
        stand_clips: &[Clip::Fish],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 1532.0 / 9973.0,
            wear: Wear::Coat,
            hat: Some(Hat::Panama),
            beard: Beard::Short,
            shoe: Shoe::High,
            has_rod: true,
            has_vest: true,
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 6196.0 / 9973.0,
            wear: Wear::Puff,
            hat: Some(Hat::Ushanka),
            beard: Beard::Short,
            shoe: Shoe::High,
            has_rod: true,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x4b5a3a, 0x5a5140, 0x3d4a3a]], 1.0),
            Shade::Pick(&[&[0x3a3a34, 0x33363c]], 2.0),
            Shade::Pick(&[DARK_HAIR, GREY_HAIR], 3.0),
            Shade::Fixed(0x2a2a22),
            Shade::Pick(&[&[0x6a6a4a, 0x5a5140]], 4.0),
            Shade::Pick(&[&[0x5a3a20, 0x3a2a1e]], 5.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Child,
        is_female: false,
        weight: 0.0,
        height_range: [1.0, 1.3],
        walk_clips: &[Clip::Run, Clip::Walk],
        stand_clips: &[Clip::Stand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 3136.0 / 9973.0,
            wear: Wear::Tee,
            sleeve: Sleeve::Short,
            has_shorts: true,
            pants_material: Some(Material::Tee),
            style: Some(HairStyle::Part),
            is_kid: true,
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 3559.0 / 9973.0,
            wear: Wear::Puff,
            is_kid: true,
            hat: Some(Hat::PomPom),
            scarf: Scarf::Hanging,
            shoe: Shoe::Boot,
            leg_fit: LegFit::Sport,
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::Pick(&[BRIGHT, PALE], 1.0),
            Shade::Pick(&[JEANS, MUTED], 2.0),
            Shade::Pick(&[DARK_HAIR, HAIR], 3.0),
            Shade::Pick(&[&[0xe0ded8, 0x9a3428, 0x2f5a8a]], 4.0),
            Shade::Pick(&[BRIGHT], 5.0),
            Shade::Pick(&[BRIGHT], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Uncle,
        is_female: false,
        weight: 6.0,
        height_range: [1.68, 1.82],
        walk_clips: &[Clip::Walk, Clip::PocketWalk],
        stand_clips: &[Clip::Stand, Clip::PocketStand],
        speed_factor: 0.86,
        summer: BodyOptions {
            face_seed: 5197.0 / 9973.0,
            fat: 0.95,
            hat: Some(Hat::Cap),
            pants_material: Some(Material::Suit),
            shoe: Shoe::Shoe,
            face_preset: Some(2),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 3898.0 / 9973.0,
            wear: Wear::Puff,
            fat: 0.9,
            hat: Some(Hat::Beanie),
            pants_material: Some(Material::Suit),
            shoe: Shoe::Boot,
            has_gloves: true,
            face_preset: Some(2),
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x5c6652, 0x4a4238, 0x3a4252, 0x6b7078, 0x8a7c62]], 1.0),
            Shade::Pick(&[DARK_TROUSERS], 2.0),
            Shade::Pick(&[GREY_HAIR, DARK_HAIR], 3.0),
            Shade::Pick(&[&[0x1b1714, 0x3a2a1e]], 4.0),
            Shade::Pick(&[MUTED], 5.0),
            Shade::Pick(&[MUTED], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Teenager,
        is_female: false,
        weight: 6.0,
        height_range: [1.52, 1.7],
        walk_clips: &[Clip::Walk, Clip::PhoneWalk, Clip::PocketWalk],
        stand_clips: &[Clip::PhoneStand, Clip::Stand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 8004.0 / 9973.0,
            wear: Wear::Tee,
            sleeve: Sleeve::Short,
            leg_fit: LegFit::Wide,
            style: Some(HairStyle::Part),
            has_backpack: true,
            has_headphones: true,
            fat: -0.55,
            face_preset: Some(5),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 9483.0 / 9973.0,
            wear: Wear::Puff,
            leg_fit: LegFit::Sport,
            pants_material: Some(Material::Tee),
            hat: Some(Hat::Beanie),
            has_backpack: true,
            fat: -0.4,
            face_preset: Some(5),
            has_gloves: true,
            ..CROWD
        },
        colors: [
            Shade::EverydayTop,
            Shade::Pick(&[JEANS, DARK_TROUSERS], 2.0),
            Shade::Pick(&[DARK_HAIR], 3.0),
            Shade::Pick(&[&[0xe0ded8, 0x17181a]], 4.0),
            Shade::Pick(&[MUTED], 5.0),
            Shade::Pick(&[MUTED, BRIGHT], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Woman,
        is_female: true,
        weight: 9.0,
        height_range: [1.56, 1.7],
        walk_clips: &[Clip::FemaleWalk, Clip::Walk],
        stand_clips: &[Clip::Stand, Clip::PhoneStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 6445.0 / 9973.0,
            is_female: true,
            wear: Wear::Knit,
            style: Some(HairStyle::Bob),
            has_bangs: true,
            bag: Bag::Shoulder,
            shoe: Shoe::Shoe,
            fat: 0.4,
            face_preset: Some(3),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 4481.0 / 9973.0,
            is_female: true,
            wear: Wear::Puff,
            coat: CoatLength::Hip,
            style: Some(HairStyle::Bob),
            hat: Some(Hat::Beanie),
            scarf: Scarf::Hanging,
            bag: Bag::Shoulder,
            shoe: Shoe::Boot,
            has_gloves: true,
            fat: 0.3,
            face_preset: Some(3),
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x6b5a5e, 0x4a5a6a, 0x8a7a66, 0x3d5a4a, 0xa89888, 0x5e2a34, 0x2b2d33]], 1.0),
            Shade::Pick(&[JEANS, DARK_TROUSERS], 2.0),
            Shade::Pick(&[HAIR, &[0x86827a]], 3.0),
            Shade::Pick(&[&[0x1b1412, 0x4a3426, 0xc9c2b4]], 4.0),
            Shade::Pick(&[MUTED, PALE], 5.0),
            Shade::Pick(&[&[0x4a2a1a, 0x1c1c20, 0x5a6250, 0xa89470]], 6.0),
        ],
        skin: None,
    },
    PedestrianType {
        kind: PedestrianKind::Bomber,
        is_female: false,
        weight: 9.0,
        height_range: [1.7, 1.9],
        walk_clips: &[Clip::Walk, Clip::BriskWalk, Clip::PocketWalk],
        stand_clips: &[Clip::PocketStand, Clip::Stand, Clip::PhoneStand],
        speed_factor: 1.0,
        summer: BodyOptions {
            face_seed: 1267.0 / 9973.0,
            leg_fit: LegFit::Slim,
            style: Some(HairStyle::Crop),
            beard: Beard::Short,
            face_preset: Some(1),
            ..CROWD
        },
        winter: BodyOptions {
            face_seed: 7910.0 / 9973.0,
            wear: Wear::Coat,
            coat: CoatLength::Hip,
            hat: Some(Hat::Beanie),
            leg_fit: LegFit::Slim,
            beard: Beard::Short,
            scarf: Scarf::Hanging,
            shoe: Shoe::Boot,
            has_gloves: true,
            face_preset: Some(1),
            ..CROWD
        },
        colors: [
            Shade::Pick(&[&[0x1c1d21, 0x2e3a34, 0x33415c, 0x4b4a3a, 0x5e2a34, 0x3f434a]], 1.0),
            Shade::Pick(&[JEANS, DARK_TROUSERS], 2.0),
            Shade::Pick(&[DARK_HAIR], 3.0),
            Shade::Pick(&[&[0xe0ded8, 0x17181a, 0x3a2a1e]], 4.0),
            Shade::Pick(&[MUTED], 5.0),
            Shade::Pick(&[MUTED], 6.0),
        ],
        skin: None,
    },
];
