/// Рисунок на полотне.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetArt {
    NewYearBanner,
    WhiteNightsBanner,
    WindBanner,
    Shirt,
    Jeans,
    BedSheet,
    Towel,
    Sock,
}

/// Ширина и высота атласа в пикселях.
pub const ATLAS_SIZE: [u32; 2] = [1024, 512];

impl SheetArt {
    /// Где в атласе рисунок: x, y, ширина, высота.
    pub const fn rect(self) -> [f64; 4] {
        match self {
            Self::NewYearBanner => [0.0, 136.0, 1024.0, 112.0],
            Self::WhiteNightsBanner => [0.0, 252.0, 1024.0, 112.0],
            Self::WindBanner => [0.0, 368.0, 1024.0, 112.0],
            Self::Shirt => [400.0, 0.0, 128.0, 128.0],
            Self::Jeans => [532.0, 0.0, 96.0, 128.0],
            Self::BedSheet => [632.0, 0.0, 128.0, 128.0],
            Self::Towel => [764.0, 0.0, 90.0, 128.0],
            Self::Sock => [858.0, 0.0, 120.0, 128.0],
        }
    }
}
