use crate::people::mesh_builder::Material;

/// Верхняя одежда.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wear {
    Tee,
    Shirt,
    Knit,
    #[default]
    Zip,
    Suit,
    Coat,
    Puff,
    Plaid,
    /// Голый торс.
    Skin,
}

impl Wear {
    /// Толщина ткани поверх тела.
    pub const fn thickness(self) -> f64 {
        match self {
            Self::Tee => 0.006,
            Self::Shirt => 0.007,
            Self::Knit => 0.014,
            Self::Zip => 0.017,
            Self::Suit => 0.016,
            Self::Coat => 0.024,
            Self::Puff => 0.034,
            Self::Plaid => 0.011,
            Self::Skin => 0.0,
        }
    }

    pub const fn material(self) -> Material {
        match self {
            Self::Tee => Material::Tee,
            Self::Shirt => Material::Silk,
            Self::Knit => Material::Knit,
            Self::Zip => Material::Zip,
            Self::Suit => Material::Suit,
            Self::Coat => Material::Coat,
            Self::Puff => Material::Puff,
            Self::Plaid => Material::Plaid,
            Self::Skin => Material::Skin,
        }
    }

    /// Насколько ткань свисает с груди.
    pub const fn drape(self) -> f64 {
        match self {
            Self::Tee | Self::Plaid => 0.75,
            Self::Shirt => 0.2,
            Self::Knit => 0.6,
            Self::Zip => 0.7,
            Self::Suit => 0.3,
            Self::Coat => 0.45,
            Self::Puff => 0.8,
            Self::Skin => 0.0,
        }
    }

    /// Насколько ткань мнётся.
    pub const fn wrinkliness(self) -> f64 {
        match self {
            Self::Tee | Self::Zip | Self::Plaid => 1.0,
            Self::Shirt => 0.7,
            Self::Knit => 0.8,
            Self::Suit => 0.35,
            Self::Coat => 0.45,
            Self::Puff => 0.25,
            Self::Skin => 0.0,
        }
    }
}
