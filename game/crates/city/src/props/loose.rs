//! Свободные предметы: урны, самокаты, конусы, мячи. Их расставляет плитка, а сдвинуть может игрок.

/// Вид свободного предмета. Номер уходит на страницу.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum LooseKind {
    LitterBin = 0,
    Scooter = 1,
    Cone = 2,
    Chair = 3,
    Table = 4,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LooseProp {
    pub kind: LooseKind,
    /// Точка на карте.
    pub at: [f64; 2],
    pub yaw: f64,
    pub seed: f64,
}

pub type LooseProps = Vec<LooseProp>;
