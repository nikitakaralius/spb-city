use shared::js::{pow, to_text};

use super::body::build_person;
use super::body::cloth::Wear;
use super::body::outfit::{Bag, Beard, BodyOptions, CoatLength, Fingers, Glasses, HairStyle, Hat, LegFit, Scarf, Shoe, Skirt, Sleeve};
use super::mesh_builder::{PersonMesh, SLOT_COUNT, Slot};

/// Человек, каким его описывают: сложение, одежда, вещи и цвета.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PersonLook {
    pub height: Option<f64>,
    pub is_female: bool,
    pub fat: f64,
    /// Отличает одинаково одетых людей.
    pub number: f64,
    pub skin: Option<u32>,
    pub top: Option<u32>,
    pub pants: Option<u32>,
    pub hair: Option<u32>,
    pub shoes: Option<u32>,
    pub hat_color: Option<u32>,
    pub thing_color: Option<u32>,
    pub vest: Option<u32>,
    pub stripe: Option<u32>,
    pub belt: Option<u32>,
    pub gloves: Option<u32>,
    pub band: Option<u32>,
    pub stockings: Option<u32>,
    pub skirt_color: Option<u32>,
    pub wear: Option<Wear>,
    pub coat: CoatLength,
    pub skirt: Skirt,
    pub has_bare_arms: bool,
    pub has_shorts: bool,
    pub leg_fit: Option<LegFit>,
    pub shoe: Option<Shoe>,
    pub hat: Option<Hat>,
    pub style: Option<HairStyle>,
    pub has_long_hair: bool,
    pub is_bald: bool,
    pub has_beard: bool,
    pub has_mustache: bool,
    pub glasses: Glasses,
    pub scarf: Scarf,
    pub bag: Bag,
    pub has_backpack: bool,
    pub has_headphones: bool,
    pub has_camera: bool,
    pub has_delivery_box: bool,
    pub has_stick: bool,
    pub has_umbrella: bool,
    pub has_phone: bool,
    pub right_hand: Option<Fingers>,
    pub left_hand: Option<Fingers>,
}

impl PersonLook {
    pub const PLAIN: Self = Self {
        height: None,
        is_female: false,
        fat: 0.0,
        number: 0.0,
        skin: None,
        top: None,
        pants: None,
        hair: None,
        shoes: None,
        hat_color: None,
        thing_color: None,
        vest: None,
        stripe: None,
        belt: None,
        gloves: None,
        band: None,
        stockings: None,
        skirt_color: None,
        wear: None,
        coat: CoatLength::None,
        skirt: Skirt::None,
        has_bare_arms: false,
        has_shorts: false,
        leg_fit: None,
        shoe: None,
        hat: None,
        style: None,
        has_long_hair: false,
        is_bald: false,
        has_beard: false,
        has_mustache: false,
        glasses: Glasses::None,
        scarf: Scarf::None,
        bag: Bag::None,
        has_backpack: false,
        has_headphones: false,
        has_camera: false,
        has_delivery_box: false,
        has_stick: false,
        has_umbrella: false,
        has_phone: false,
        right_hand: None,
        left_hand: None,
    };
}

impl Default for PersonLook {
    fn default() -> Self {
        Self::PLAIN
    }
}

const fn player(height: f64, is_female: bool, top: u32, pants: u32, hair: u32, skin: Option<u32>) -> PersonLook {
    PersonLook { height: Some(height), is_female, top: Some(top), pants: Some(pants), hair: Some(hair), skin, ..PersonLook::PLAIN }
}

/// Внешность игроков по номеру.
pub const PLAYER_LOOKS: [PersonLook; 8] = [
    player(1.8, false, 0xc8452f, 0x23262d, 0x3a2a1e, None),
    player(1.7, true, 0x2f7d6b, 0x1d2433, 0x7a5530, None),
    player(1.84, false, 0xe0b43c, 0x39414f, 0x1c1a19, None),
    player(1.74, false, 0x3f5fb0, 0x5a4a3a, 0x6a4a2a, Some(0xe0b592)),
    player(1.68, true, 0x8b4a9c, 0x22252b, 0xc79a5b, None),
    player(1.78, false, 0xe8e4da, 0x2f4a63, 0x4a3626, None),
    player(1.86, false, 0x26292f, 0x6b6f78, 0xa8703c, None),
    player(1.72, true, 0xd97a3a, 0x2b2f3a, 0x2a1d16, None),
];

const SKIN: u32 = 0xd8a888;
const HAIR: u32 = 0x3a2a1e;

/// Цвета сетки человека, в линейных долях.
pub type Palette = [[f64; 3]; SLOT_COUNT];

/// Готовый человек: сетка, цвета и число, по которому шейдер различает людей.
#[derive(Clone, Debug)]
pub struct PersonModel {
    pub mesh: PersonMesh,
    pub palette: Palette,
    pub style_code: f64,
}

fn linear(color: u32) -> [f64; 3] {
    [color >> 16, (color >> 8) & 255, color & 255].map(|channel| pow(f64::from(channel) / 255.0, 2.2))
}

fn hash_of(text: &str) -> f64 {
    f64::from(text.bytes().fold(7, |hash, byte| (hash * 31 + u32::from(byte)) % 9973)) / 9973.0
}

fn color_text(color: Option<u32>) -> String {
    color.map_or_else(String::new, |color| format!("#{color:06x}"))
}

/// Единица, если есть, иначе пусто: так признаки попадали в строку, из которой брали лицо.
fn flag(is_set: bool) -> String {
    if is_set { "1".to_owned() } else { String::new() }
}

fn number(value: u8) -> String {
    if value == 0 { String::new() } else { value.to_string() }
}

fn truth(is_set: bool) -> String {
    is_set.to_string()
}

fn wear_name(wear: Wear) -> &'static str {
    match wear {
        Wear::Tee => "tee",
        Wear::Shirt => "shirt",
        Wear::Knit => "knit",
        Wear::Zip => "zip",
        Wear::Suit => "suit",
        Wear::Coat => "coat",
        Wear::Puff => "puff",
        Wear::Plaid => "plaid",
        Wear::Skin => "skin",
    }
}

fn leg_name(fit: LegFit) -> &'static str {
    match fit {
        LegFit::Regular => "reg",
        LegFit::Wide => "wide",
        LegFit::Slim => "slim",
        LegFit::Tight => "tight",
        LegFit::Sport => "sport",
        LegFit::Roll => "roll",
    }
}

fn style_name(style: HairStyle) -> &'static str {
    match style {
        HairStyle::Bald => "bald",
        HairStyle::Bob => "bob",
        HairStyle::Braid => "braid",
        HairStyle::Bun => "bun",
        HairStyle::Crop => "crop",
        HairStyle::Curly => "curly",
        HairStyle::Knot => "knot",
        HairStyle::Long => "long",
        HairStyle::Part => "part",
        HairStyle::Short => "short",
        HairStyle::Side => "side",
        HairStyle::Tail => "tail",
        HairStyle::Top => "top",
    }
}

fn hat_name(hat: Hat) -> &'static str {
    match hat {
        Hat::Hidden => "hidden",
        Hat::Beanie => "beanie",
        Hat::PomPom => "pom",
        Hat::Cap => "cap",
        Hat::FlatCap => "kepka",
        Hat::Ushanka => "ushanka",
        Hat::Headscarf => "platok",
        Hat::Hood => "hood",
        Hat::Beret => "beret",
        Hat::Panama => "panama",
        Hat::Brim => "brim",
        Hat::Police => "police",
        Hat::TopHat => "top",
        Hat::Helmet => "helmet",
    }
}

fn shoe_name(shoe: Shoe) -> &'static str {
    match shoe {
        Shoe::Sneaker => "sneak",
        Shoe::Shoe => "shoe",
        Shoe::Boot => "boot",
        Shoe::High => "high",
        Shoe::Army => "kir",
        Shoe::Heel => "heel",
    }
}

fn fingers_number(fingers: Option<Fingers>) -> String {
    fingers.map_or_else(String::new, |fingers| (fingers as u8).to_string())
}

impl PersonLook {
    fn top(&self) -> u32 {
        self.top.unwrap_or(0x33415c)
    }

    fn pants(&self) -> u32 {
        self.pants.unwrap_or(0x23262e)
    }

    fn skin(&self) -> u32 {
        self.skin.unwrap_or(SKIN)
    }

    /// Число человека от 0 до 1: из него выбираются одежда и причёска.
    fn seed(&self) -> f64 {
        let colors = [Some(self.top()), Some(self.pants()), self.hair, Some(self.skin()), self.hat_color].map(color_text);
        hash_of(&format!("{}{}{}", colors.concat(), to_text(self.number), to_text(self.height.unwrap_or(0.0))))
    }

    fn chosen_wear(&self, roll: f64) -> Wear {
        if let Some(wear) = self.wear {
            return wear;
        }
        if self.top() == self.skin() {
            return Wear::Skin;
        }
        if self.coat != CoatLength::None {
            return Wear::Coat;
        }
        if self.vest.is_some() {
            return Wear::Zip;
        }
        if self.has_bare_arms {
            return Wear::Tee;
        }
        match (self.is_female, roll) {
            (true, ..0.45) => Wear::Knit,
            (true, ..0.75) => Wear::Zip,
            (true, _) => Wear::Shirt,
            (false, ..0.4) => Wear::Zip,
            (false, ..0.7) => Wear::Knit,
            (false, ..0.85) => Wear::Plaid,
            (false, _) => Wear::Tee,
        }
    }

    fn chosen_style(&self, roll: f64) -> HairStyle {
        const MALE: [HairStyle; 5] = [HairStyle::Short, HairStyle::Side, HairStyle::Short, HairStyle::Top, HairStyle::Curly];
        if let Some(style) = self.style {
            return style;
        }
        if self.is_bald {
            return HairStyle::Bald;
        }
        if !self.is_female {
            return MALE[(roll * 5.0) as usize];
        }
        match roll {
            _ if self.has_long_hair => HairStyle::Long,
            ..0.4 => HairStyle::Bob,
            ..0.75 => HairStyle::Tail,
            _ => HairStyle::Knot,
        }
    }

    /// Строка, из которой берётся лицо: признаки идут в том же порядке, что в старой игре.
    fn face_text(&self, options: &BodyOptions) -> String {
        let is_dressed_tee = options.wear == Wear::Tee && !self.has_bare_arms && self.vest.is_none();
        let has_skirt = self.skirt != Skirt::None;
        let skirt_color = match (self.skirt_color, has_skirt) {
            (None, false) => String::new(),
            (Some(color), false) if color == self.top() => String::new(),
            _ => truth(options.has_skirt_color),
        };
        [
            u8::from(self.is_female).to_string(),
            wear_name(options.wear).to_owned(),
            to_text(self.fat),
            (self.coat as u8).to_string(),
            truth(self.has_bare_arms),
            if is_dressed_tee { "2".to_owned() } else { String::new() },
            truth(options.has_hood),
            (self.skirt as u8).to_string(),
            skirt_color,
            truth(options.has_skin_pants),
            color_text(self.stockings),
            leg_name(options.leg_fit).to_owned(),
            flag(self.has_shorts),
            u8::from(self.has_beard).to_string(),
            flag(self.has_mustache),
            flag(self.is_bald),
            options.style.map_or("", style_name).to_owned(),
            flag(self.has_long_hair),
            self.hat.map_or("0", hat_name).to_owned(),
            color_text(self.hat_color),
            self.belt.map_or_else(String::new, |_| truth(!has_skirt)),
            color_text(self.vest),
            color_text(self.stripe),
            color_text(self.gloves),
            number(self.glasses as u8),
            number(self.scarf as u8),
            flag(self.has_backpack),
            flag(self.has_headphones),
            number(self.bag as u8),
            flag(self.has_camera),
            flag(self.has_delivery_box),
            flag(self.has_stick),
            flag(self.has_umbrella),
            flag(self.has_phone),
            fingers_number(self.right_hand),
            fingers_number(self.left_hand),
            shoe_name(options.shoe).to_owned(),
            "0".to_owned(),
        ]
        .join(",")
    }

    fn body_options(&self, seed: f64) -> BodyOptions {
        let roll = |factor: f64| (seed * factor) % 1.0;
        let has_skirt = self.skirt != Skirt::None;
        let wear = self.chosen_wear(roll(13.0));
        let shoe = if self.coat == CoatLength::None { Shoe::Sneaker } else { Shoe::Shoe };
        let leg_fit = if self.is_female && roll(17.0) < 0.5 { LegFit::Slim } else { LegFit::Regular };
        let options = BodyOptions {
            is_female: self.is_female,
            wear,
            fat: self.fat,
            coat: self.coat,
            sleeve: if self.has_bare_arms { Sleeve::Bare } else { Sleeve::Long },
            has_hood: wear == Wear::Zip && self.vest.is_none() && roll(7.0) > 0.5,
            skirt: self.skirt,
            has_skirt_color: self.skirt_color.is_some_and(|color| color != self.top()) || has_skirt && self.top() == self.skin(),
            has_skin_pants: self.pants() == self.skin(),
            has_stockings: self.stockings.is_some(),
            leg_fit: self.leg_fit.unwrap_or(leg_fit),
            has_shorts: self.has_shorts,
            beard: if self.has_beard { Beard::Short } else { Beard::None },
            has_mustache: self.has_mustache,
            is_bald: self.is_bald,
            style: Some(self.chosen_style(roll(23.0))),
            has_long_hair: self.has_long_hair,
            hat: self.hat,
            has_hat_color: self.hat_color.is_some(),
            has_belt: self.belt.is_some() && !has_skirt,
            has_vest: self.vest.is_some(),
            has_stripe: self.stripe.is_some(),
            has_gloves: self.gloves.is_some(),
            glasses: self.glasses,
            scarf: self.scarf,
            has_backpack: self.has_backpack,
            has_headphones: self.has_headphones,
            bag: self.bag,
            has_camera: self.has_camera,
            has_delivery_box: self.has_delivery_box,
            has_stick: self.has_stick,
            has_umbrella: self.has_umbrella,
            has_phone: self.has_phone,
            right_hand: self.right_hand,
            left_hand: self.left_hand,
            shoe: self.shoe.unwrap_or(shoe),
            ..BodyOptions::PLAIN
        };
        BodyOptions { face_seed: hash_of(&self.face_text(&options)), ..options }
    }

    fn palette(&self) -> Palette {
        let (skin, top, hair) = (self.skin(), self.top(), self.hair.unwrap_or(HAIR));
        let skirt = self.skirt_color.unwrap_or(top);
        let mut palette = Palette::default();
        for (slot, color) in [
            (Slot::Skin, skin),
            (Slot::Top, top),
            (Slot::Pants, self.pants()),
            (Slot::Hair, hair),
            (Slot::Shoes, self.shoes.unwrap_or(0x17181a)),
            (Slot::Hat, self.hat_color.unwrap_or(hair)),
            (Slot::Accessory, self.thing_color.unwrap_or(0x7a2230)),
            (Slot::Dark, 0x141416),
            (Slot::Light, 0xdcdcd6),
            (Slot::Vest, self.vest.unwrap_or(top)),
            (Slot::Stripe, self.stripe.unwrap_or(0xe8e8e0)),
            (Slot::Belt, if self.skirt == Skirt::None { self.belt.unwrap_or(top) } else { skirt }),
            (Slot::Legs, self.stockings.unwrap_or(skin)),
            (Slot::Glove, self.gloves.unwrap_or(skin)),
            (Slot::Band, self.band.unwrap_or(0x8c1c1c)),
        ] {
            palette[slot as usize] = linear(color);
        }
        palette
    }

    /// Собирает человека: сетку, цвета и его число.
    pub fn model(&self, is_detailed: bool) -> PersonModel {
        let seed = self.seed();
        PersonModel {
            mesh: build_person(&self.body_options(seed), is_detailed),
            palette: self.palette(),
            style_code: seed * 0.98 + if self.is_female { 2.0 } else { 0.0 },
        }
    }
}
