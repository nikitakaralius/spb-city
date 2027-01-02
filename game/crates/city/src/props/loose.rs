//! Свободные предметы: урны, самокаты, конусы, мячи. Их расставляет плитка, а сдвинуть может игрок.

/// Вид свободного предмета. Номер уходит на страницу.
#[derive(Clone, Copy, Debug, PartialEq, Eq, wincode::SchemaRead, wincode::SchemaWrite)]
#[repr(u8)]
pub enum LooseKind {
    LitterBin = 0,
    Scooter = 1,
    Cone = 2,
    Chair = 3,
    Table = 4,
    Ball = 5,
    Cardboard = 6,
    Bottle = 7,
    Mannequin = 8,
    Snowman = 9,
    /// Верёвка с бельём, ткань на ветру.
    ClothesLine = 11,
    /// Растяжка над улицей.
    Banner = 12,
    /// Ком снега.
    Clod = 13,
    Goal = 15,
    BowlingBall = 16,
    Pin = 17,
}

#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct LooseProp {
    pub kind: LooseKind,
    /// Точка на карте.
    pub at: [f64; 2],
    pub yaw: f64,
    pub seed: f64,
}

impl LooseProp {
    pub(crate) fn new(kind: LooseKind, at: [f64; 2], yaw: f64, seed: f64) -> Self {
        Self { kind, at, yaw, seed }
    }
}

pub type LooseProps = Vec<LooseProp>;
