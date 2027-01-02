use super::cloth::Wear;
use crate::people::head::Face;
use crate::people::mesh_builder::{Material, Slot};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegFit {
    #[default]
    Regular,
    Wide,
    Slim,
    Tight,
    Sport,
    Roll,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shoe {
    #[default]
    Sneaker,
    Shoe,
    Boot,
    /// Высокий сапог.
    High,
    /// Кирзовый сапог.
    Army,
    Heel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HairStyle {
    Bald,
    Bob,
    Braid,
    Bun,
    Crop,
    Curly,
    Knot,
    Long,
    Part,
    Short,
    Side,
    Tail,
    Top,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    /// Убор есть, но не рисуется: видны только волосы из-под него.
    Hidden,
    Beanie,
    PomPom,
    Cap,
    FlatCap,
    Ushanka,
    Headscarf,
    Hood,
    Beret,
    Panama,
    Brim,
    Police,
    TopHat,
    Helmet,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beard {
    #[default]
    None,
    Short,
    Long,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoatLength {
    #[default]
    None,
    /// До бедра.
    Hip,
    /// Ниже колена.
    Long,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skirt {
    #[default]
    None,
    /// До колена.
    Knee,
    Long,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glasses {
    #[default]
    None,
    Clear,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scarf {
    #[default]
    None,
    Hanging,
    /// Без свисающего конца.
    Tucked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bag {
    #[default]
    None,
    CrossBody,
    Shoulder,
    Briefcase,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dog {
    #[default]
    None,
    Big,
    Small,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sleeve {
    Bare,
    Short,
    #[default]
    Long,
}

/// Как сложены пальцы.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fingers {
    Relaxed,
    Fist,
    HoldPhone,
    Pointing,
}

/// Из чего строится сетка человека.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyOptions {
    /// Из этого числа выбираются черты лица, складки и пряди.
    pub face_seed: f64,
    /// Номер заготовки лица вместо случайной.
    pub face_preset: Option<usize>,
    pub is_female: bool,
    pub is_kid: bool,
    pub is_old: bool,
    pub is_goth: bool,
    /// Полнота: 0 обычный, меньше 0 худой.
    pub fat: f64,
    pub style: Option<HairStyle>,
    pub has_long_hair: bool,
    pub is_bald: bool,
    pub has_bangs: bool,
    pub beard: Beard,
    pub has_mustache: bool,
    pub hat: Option<Hat>,
    /// Капюшон своего цвета, а не цвета куртки.
    pub has_hat_color: bool,
    pub wear: Wear,
    pub coat: CoatLength,
    pub hem: Option<f64>,
    pub flare: Option<f64>,
    pub is_tucked: bool,
    pub has_sash: bool,
    pub has_hood: bool,
    pub has_fur_hood: bool,
    pub sleeve: Sleeve,
    pub skirt: Skirt,
    pub has_skirt_color: bool,
    pub skirt_flare: Option<f64>,
    pub skirt_material: Option<Material>,
    pub leg_fit: LegFit,
    pub has_shorts: bool,
    /// Штаны цвета кожи.
    pub has_skin_pants: bool,
    pub pants_material: Option<Material>,
    pub has_stockings: bool,
    pub has_belt: bool,
    pub has_vest: bool,
    pub has_stripe: bool,
    pub has_gloves: bool,
    pub shoe: Shoe,
    pub glasses: Glasses,
    pub scarf: Scarf,
    pub has_headphones: bool,
    pub has_umbrella: bool,
    pub has_phone: bool,
    pub has_backpack: bool,
    pub bag: Bag,
    pub has_camera: bool,
    pub has_delivery_box: bool,
    pub has_cart: bool,
    pub has_pram: bool,
    pub dog: Dog,
    pub has_stick: bool,
    pub has_rod: bool,
    pub right_hand: Option<Fingers>,
    pub left_hand: Option<Fingers>,
    /// Вершины вещей помечаются номером, чтобы толпа их прятала.
    pub is_for_crowd: bool,
}

impl BodyOptions {
    /// Мужчина в куртке и джинсах, без вещей.
    pub const PLAIN: Self = Self {
        face_seed: 0.0,
        face_preset: None,
        is_female: false,
        is_kid: false,
        is_old: false,
        is_goth: false,
        fat: 0.0,
        style: None,
        has_long_hair: false,
        is_bald: false,
        has_bangs: false,
        beard: Beard::None,
        has_mustache: false,
        hat: None,
        has_hat_color: false,
        wear: Wear::Zip,
        coat: CoatLength::None,
        hem: None,
        flare: None,
        is_tucked: false,
        has_sash: false,
        has_hood: false,
        has_fur_hood: false,
        sleeve: Sleeve::Long,
        skirt: Skirt::None,
        has_skirt_color: false,
        skirt_flare: None,
        skirt_material: None,
        leg_fit: LegFit::Regular,
        has_shorts: false,
        has_skin_pants: false,
        pants_material: None,
        has_stockings: false,
        has_belt: false,
        has_vest: false,
        has_stripe: false,
        has_gloves: false,
        shoe: Shoe::Sneaker,
        glasses: Glasses::None,
        scarf: Scarf::None,
        has_headphones: false,
        has_umbrella: false,
        has_phone: false,
        has_backpack: false,
        bag: Bag::None,
        has_camera: false,
        has_delivery_box: false,
        has_cart: false,
        has_pram: false,
        dog: Dog::None,
        has_stick: false,
        has_rod: false,
        right_hand: None,
        left_hand: None,
        is_for_crowd: false,
    };
}

impl Default for BodyOptions {
    fn default() -> Self {
        Self::PLAIN
    }
}

/// Что надето и как сидит: общие для всех частей тела величины.
pub struct Outfit<'a> {
    pub person: &'a BodyOptions,
    pub is_low_detail: bool,
    pub face: Face,
    pub sides: usize,
    pub fat_scale: f64,
    pub seed: f64,
    pub top_slot: Slot,
    pub has_rib_hem: bool,
    pub rib_top: f64,
    pub hem: f64,
    pub has_round_neck: bool,
}

/// Нижний край верхней одежды.
fn hem_of(person: &BodyOptions) -> f64 {
    match person.coat {
        CoatLength::Long => 0.36,
        CoatLength::Hip => 0.6,
        CoatLength::None => person.hem.unwrap_or(match person.wear {
            Wear::Tee => 0.855,
            Wear::Shirt => 0.86,
            Wear::Puff => 0.875,
            Wear::Suit | Wear::Coat => 0.8,
            Wear::Plaid => 0.835,
            Wear::Skin => 0.92,
            Wear::Knit | Wear::Zip => 0.885,
        }),
    }
}

impl<'a> Outfit<'a> {
    pub fn new(person: &'a BodyOptions, is_low_detail: bool) -> Self {
        let face = Face::of(person);
        let wear = person.wear;
        let has_rib_hem = person.coat == CoatLength::None && matches!(wear, Wear::Zip | Wear::Knit) && !person.has_vest;
        let hem = hem_of(person);
        Self {
            person,
            is_low_detail,
            face,
            sides: if is_low_detail { 10 } else { 22 },
            fat_scale: (1.0 + 0.45 * person.fat).sqrt(),
            seed: face.seed * 50.0,
            top_slot: if wear == Wear::Skin { Slot::Skin } else { Slot::Top },
            has_rib_hem,
            rib_top: if has_rib_hem { hem + 0.046 } else { hem },
            hem,
            has_round_neck: matches!(wear, Wear::Tee | Wear::Knit | Wear::Shirt),
        }
    }

    pub fn has_coat(&self) -> bool {
        self.person.coat != CoatLength::None
    }

    pub fn has_skirt(&self) -> bool {
        self.person.skirt != Skirt::None
    }
}
