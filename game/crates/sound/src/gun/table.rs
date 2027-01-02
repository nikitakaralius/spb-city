use indexmap::IndexMap;

/// Записи одного звука: из `files` берут случайную.
#[derive(Clone, Debug, PartialEq)]
pub struct GunClip {
    pub files: Vec<String>,
    pub level: f64,
    pub rate: f64,
}

/// Что делает оружие.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GunStep {
    Shot,
    /// Выстрел с глушителем.
    Quiet,
    MagazineOut,
    MagazineIn,
    Bolt,
    Raise,
    Casing,
    Shell,
    Pump,
    Dry,
    Pickup,
    /// Знак убийства.
    Kill,
}

impl GunStep {
    /// Имя в таблице и в планах перезарядки.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Shot => "shot",
            Self::Quiet => "quiet",
            Self::MagazineOut => "magazineOut",
            Self::MagazineIn => "magazineIn",
            Self::Bolt => "bolt",
            Self::Raise => "raise",
            Self::Casing => "casing",
            Self::Shell => "shell",
            Self::Pump => "pump",
            Self::Dry => "dry",
            Self::Pickup => "pickup",
            Self::Kill => "kill",
        }
    }
}

const BRASS: &[&str] = &["casing-1", "casing-2", "casing-3", "casing-4"];
const SHELLS: &[&str] = &["shotgun-casing-1", "shotgun-casing-2"];

pub type GunTable = IndexMap<String, GunClip>;

#[derive(Default)]
struct Draft(GunTable);

impl Draft {
    fn add(&mut self, name: &str, files: &[&str], level: f64, rate: f64) {
        self.0.insert(name.to_owned(), GunClip { files: files.iter().map(|&file| file.to_owned()).collect(), level, rate });
    }

    /// Дубли под номерами: `<имя>-1`, `<имя>-2`.
    fn takes(&mut self, name: &str, count: usize, level: f64) {
        let files = (1..=count).map(|number| format!("{name}-{number}")).collect();
        self.0.insert(name.to_owned(), GunClip { files, level, rate: 1.0 });
    }

    /// Щелчки приставного магазина и затвора: у каждого оружия те же записи звучат на своей высоте.
    fn handling(&mut self, name: &str, rate: f64, heft: f64) {
        self.add(&format!("{name}-magazineOut"), &["rifle-magazineOut"], 0.32 * heft, rate);
        self.add(&format!("{name}-magazineIn"), &["rifle-magazineIn"], 0.45 * heft, rate);
        self.add(&format!("{name}-bolt"), &["rifle-bolt"], 0.45 * heft, rate);
        self.add(&format!("{name}-raise"), &["rifle-magazineOut"], 0.13 * heft, rate * 0.9);
    }

    /// Звонкое железо: магазин щёлкает зацепом и защёлкой. Ниже 0.9 записи не замедлять, иначе лязг глохнет.
    fn clanking(&mut self, name: &str, rate: f64, bolt: &str) {
        self.add(&format!("{name}-magazineOut"), &["ak-magazineOut"], 0.42, rate);
        self.add(&format!("{name}-magazineIn"), &["ak-magazineIn"], 0.5, rate);
        self.add(&format!("{name}-bolt"), &[bolt], 0.5, rate);
        self.add(&format!("{name}-raise"), &["ak-magazineOut"], 0.14, rate);
    }
}

/// Все звуки оружия: «оружие-действие» или просто действие.
pub fn gun_table() -> GunTable {
    let mut draft = Draft::default();
    // выстрел с глушителем сделан из выстрела самого оружия: тише и глуше, но лязг затвора остаётся
    for (name, count, level) in [
        ("rifle", 2, 0.4),
        ("pistol", 2, 0.32),
        ("beretta", 2, 0.35),
        ("mp9", 2, 0.21),
        ("apc9", 3, 0.27),
        ("scar", 2, 0.48),
        ("shotgun", 3, 0.45),
        ("aa12", 2, 0.44),
        ("mrad", 2, 0.85),
        ("barrett", 2, 0.58),
        ("ak12", 2, 0.4),
        ("akm", 2, 0.47),
        ("vityaz", 2, 0.26),
        ("pp2000", 2, 0.24),
        ("saiga", 2, 0.44),
        ("svch", 2, 0.7),
    ] {
        draft.takes(&format!("{name}-quiet"), count, level);
    }
    for (name, count, level) in [
        ("pistol", 2, 0.9),
        ("rifle", 2, 0.85),
        ("shotgun", 3, 1.4),
        ("beretta", 2, 1.0),
        ("mp9", 2, 0.42),
        ("apc9", 3, 0.75),
        ("scar", 2, 1.05),
        ("aa12", 2, 1.15),
        ("mrad", 2, 1.35),
        ("barrett", 2, 1.6),
        ("ak12", 3, 0.92),
        ("akm", 3, 1.25),
        ("vityaz", 3, 0.8),
        ("pp2000", 3, 0.8),
        ("saiga", 3, 1.45),
        ("svch", 3, 1.45),
    ] {
        draft.takes(&format!("{name}-shot"), count, level);
    }
    for (name, files, level, rate) in [
        ("pistol", BRASS, 0.3, 1.08),
        ("rifle", BRASS, 0.3, 0.92),
        ("shotgun", SHELLS, 0.3, 1.0),
        ("beretta", BRASS, 0.3, 1.04),
        ("mp9", BRASS, 0.3, 1.12),
        ("apc9", BRASS, 0.3, 1.1),
        ("scar", BRASS, 0.32, 0.86),
        ("aa12", SHELLS, 0.3, 1.0),
        ("mrad", BRASS, 0.34, 0.78),
        ("barrett", BRASS, 0.42, 0.64),
        ("ak12", BRASS, 0.3, 0.95),
        ("akm", BRASS, 0.31, 0.93),
        ("vityaz", BRASS, 0.3, 1.1),
        ("pp2000", BRASS, 0.3, 1.12),
        ("saiga", SHELLS, 0.3, 1.0),
        ("svch", BRASS, 0.33, 0.82),
    ] {
        draft.add(&format!("{name}-casing"), files, level, rate);
    }
    for (name, file, level, rate) in [
        ("kill", "kill-ring", 1.2, 1.0),
        ("pistol-magazineOut", "pistol-magazineOut", 0.4, 1.0),
        ("pistol-magazineIn", "pistol-magazineIn", 0.35, 1.0),
        ("pistol-bolt", "pistol-bolt", 0.28, 1.0),
        ("pistol-raise", "pistol-magazineOut", 0.25, 0.85),
        ("rifle-magazineOut", "rifle-magazineOut", 0.32, 1.0),
        ("rifle-magazineIn", "rifle-magazineIn", 0.45, 1.0),
        ("rifle-bolt", "rifle-bolt", 0.45, 1.0),
        ("rifle-raise", "rifle-magazineOut", 0.13, 0.9),
        ("shotgun-pump", "shotgun-pump", 0.26, 1.0),
        ("shotgun-raise", "rifle-magazineOut", 0.13, 0.75),
        ("beretta-magazineOut", "pistol-magazineOut", 0.4, 0.9),
        ("beretta-magazineIn", "pistol-magazineIn", 0.38, 0.9),
        ("beretta-bolt", "pistol-bolt", 0.32, 0.88),
        ("beretta-raise", "pistol-magazineOut", 0.25, 0.78),
        ("mrad-pump", "mrad-bolt", 0.42, 1.0),
        ("dry", "pistol-magazineOut", 0.4, 1.5),
        ("pickup", "shotgun-shell-2", 0.3, 0.9),
    ] {
        draft.add(name, &[file], level, rate);
    }
    draft.takes("shotgun-shell", 2, 0.28);
    draft.handling("mp9", 1.15, 0.9);
    draft.handling("apc9", 1.07, 1.0);
    for (name, rate, bolt) in [
        ("scar", 0.96, "ak-slam"),
        ("aa12", 0.91, "ak-slam"),
        ("mrad", 0.98, "ak-slam"),
        ("barrett", 0.9, "ak-slam"),
        ("ak12", 1.03, "ak-bolt"),
        ("akm", 0.97, "ak-bolt"),
        ("vityaz", 1.08, "ak-bolt"),
        ("pp2000", 1.1, "ak-slam"),
        ("saiga", 0.92, "ak-bolt"),
        ("svch", 0.94, "ak-slam"),
    ] {
        draft.clanking(name, rate, bolt);
    }
    draft.0
}
