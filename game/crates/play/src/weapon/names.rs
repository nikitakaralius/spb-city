//! Имена оружия, его мест, модулей, деталей и находок. `key` пишется так же, как в старой игре.

macro_rules! names {
    ($(#[$meta:meta])* $name:ident { $($(#[$note:meta])* $item:ident = $key:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name {
            $($(#[$note])* $item,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$item),+];

            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$item => $key,)+
                }
            }

            pub fn from_key(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|one| one.key() == key)
            }
        }
    };
}

names! {
    /// Оружие. Порядок тот же, что у каталога старой игры.
    WeaponName {
        Rifle = "rifle",
        Pistol = "pistol",
        Shotgun = "shotgun",
        Beretta = "beretta",
        Mp9 = "mp9",
        Apc9 = "apc9",
        Scar = "scar",
        Aa12 = "aa12",
        Mrad = "mrad",
        Barrett = "barrett",
        Ak12 = "ak12",
        Akm = "akm",
        Vityaz = "vityaz",
        Pp2000 = "pp2000",
        Saiga = "saiga",
        Svch = "svch",
    }
}

names! {
    /// Патрон: свой или чужой.
    Caliber { Own = "own", Light = "light", Heavy = "heavy", Slug = "slug", Auto = "auto" }
}

names! {
    /// Длина ствола.
    Barrel { Usual = "usual", Short = "short", Long = "long" }
}

names! {
    /// Место модуля на оружии.
    Slot { Sight = "sight", Guard = "guard", Muzzle = "muzzle", Grip = "grip", Magazine = "magazine", Stock = "stock" }
}

names! {
    /// Модуль внутри своего ряда.
    OptionName {
        Irons = "irons",
        Holographic = "holographic",
        Collimator = "collimator",
        Reflex = "reflex",
        Magnifier = "magnifier",
        Scope = "scope",
        HeavyScope = "heavyScope",
        Guard = "guard",
        Light = "light",
        Compact = "compact",
        Marksman = "marksman",
        Silent = "silent",
        Hider = "hider",
        Suppressor = "suppressor",
        Compensator = "compensator",
        Choke = "choke",
        Empty = "none",
        Vertical = "vertical",
        Angled = "angled",
        Pointer = "pointer",
        Bipod = "bipod",
        Short = "short",
        Standard = "standard",
        Long = "long",
        Carrier = "carrier",
        Drum = "drum",
        Small = "small",
        Heavy = "heavy",
        Slug = "slug",
        Auto = "auto",
        Stock = "stock",
        Bare = "bare",
        Pdw = "pdw",
        Steady = "steady",
    }
}

names! {
    /// Деталь модели.
    Part {
        Frame = "frame",
        Slide = "slide",
        Magazine = "magazine",
        /// Левая рука.
        Hand = "hand",
        /// Правая рука отдельно от оружия: ей передёргивают затвор.
        Right = "right",
        OpenHand = "openHand",
        Irons = "irons",
        FlipIrons = "flipIrons",
        Bead = "bead",
        Holographic = "holographic",
        Collimator = "collimator",
        Reflex = "reflex",
        Magnifier = "magnifier",
        Scope = "scope",
        HeavyScope = "heavyScope",
        Guard = "guard",
        Classic = "classic",
        Hexagon = "hexagon",
        ShortBarrel = "shortBarrel",
        LongBarrel = "longBarrel",
        PdwBarrel = "pdwBarrel",
        Hider = "hider",
        Brake = "brake",
        Suppressor = "suppressor",
        OwnSuppressor = "ownSuppressor",
        Compensator = "compensator",
        Choke = "choke",
        Vertical = "vertical",
        Angled = "angled",
        Pointer = "pointer",
        Bipod = "bipod",
        ShortMagazine = "shortMagazine",
        LongMagazine = "longMagazine",
        DrumMagazine = "drumMagazine",
        SwiftMagazine = "swiftMagazine",
        HeavyMagazine = "heavyMagazine",
        AutoMagazine = "autoMagazine",
        LongTube = "longTube",
        Carrier = "carrier",
        Stock = "stock",
        NoStock = "noStock",
        PdwStock = "pdwStock",
        SteadyStock = "steadyStock",
    }
}

names! {
    /// Находка: модуль, который открывается сразу для всего оружия.
    Find {
        Dot = "dot",
        Holographic = "holographic",
        Magnifier = "magnifier",
        Scope = "scope",
        Suppressor = "suppressor",
        Compensator = "compensator",
        Vertical = "vertical",
        Angled = "angled",
        Pointer = "pointer",
        Standard = "standard",
        Long = "long",
        Light = "light",
        Compact = "compact",
        Marksman = "marksman",
        Silent = "silent",
        Folding = "folding",
        Steady = "steady",
        Drum = "drum",
        Small = "small",
        Heavy = "heavy",
    }
}

names! {
    /// Что слышно от оружия.
    GunStep {
        Shot = "shot",
        Quiet = "quiet",
        MagazineOut = "magazineOut",
        MagazineIn = "magazineIn",
        Bolt = "bolt",
        Pump = "pump",
        Shell = "shell",
        Dry = "dry",
        Raise = "raise",
        Casing = "casing",
        Pickup = "pickup",
    }
}
