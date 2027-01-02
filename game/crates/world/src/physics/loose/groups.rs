use super::{MANNEQUIN_PARTS, Thing};

/// Вид предмета на улице. Снеговик и манекен собраны из нескольких тел.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropKind {
    Urn,
    Scooter,
    Cone,
    Chair,
    Table,
    Ball,
    Cardboard,
    Bottle,
    Mannequin,
    Bag,
    Pin,
    BowlingBall,
    Goal,
    Clod,
    Snowman,
    Litter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Season {
    Any,
    Summer,
    Winter,
}

/// Сколько предметов вида заведено и докуда их видно.
#[derive(Clone, Copy, Debug)]
pub(super) struct PropGroup {
    pub kind: PropKind,
    pub lite_count: usize,
    pub full_count: usize,
    /// Ноль у тех, кого на места не ставят: пакетов и мусора.
    pub show_radius: f64,
    pub season: Season,
}

const fn group(kind: PropKind, [lite_count, full_count]: [usize; 2], show_radius: f64, season: Season) -> PropGroup {
    PropGroup { kind, lite_count, full_count, show_radius, season }
}

/// Порядок важен: в нём заводятся тела и слоты общей сетки.
pub(super) const GROUPS: [PropGroup; 16] = [
    group(PropKind::Urn, [20, 40], 80.0, Season::Any),
    group(PropKind::Scooter, [14, 34], 80.0, Season::Summer),
    group(PropKind::Cone, [12, 24], 70.0, Season::Any),
    group(PropKind::Chair, [12, 30], 55.0, Season::Summer),
    group(PropKind::Table, [4, 10], 60.0, Season::Summer),
    group(PropKind::Ball, [3, 7], 70.0, Season::Any),
    group(PropKind::Cardboard, [8, 20], 60.0, Season::Any),
    group(PropKind::Bottle, [6, 12], 28.0, Season::Any),
    group(PropKind::Mannequin, [1, 2], 60.0, Season::Any),
    group(PropKind::Bag, [1, 3], 0.0, Season::Any),
    group(PropKind::Pin, [10, 10], 60.0, Season::Any),
    group(PropKind::BowlingBall, [1, 1], 70.0, Season::Any),
    group(PropKind::Goal, [1, 1], 80.0, Season::Any),
    group(PropKind::Clod, [6, 14], 45.0, Season::Winter),
    group(PropKind::Snowman, [2, 5], 80.0, Season::Winter),
    group(PropKind::Litter, [8, 24], 0.0, Season::Any),
];

impl PropKind {
    pub(super) fn group(self) -> usize {
        GROUPS.iter().position(|group| group.kind == self).expect("у каждого вида есть группа")
    }

    pub(super) fn parts(self) -> Vec<Thing> {
        let one = match self {
            Self::Urn => Thing::Urn,
            Self::Scooter => Thing::Scooter,
            Self::Cone => Thing::Cone,
            Self::Chair => Thing::Chair,
            Self::Table => Thing::Table,
            Self::Ball => Thing::Ball,
            Self::Cardboard => Thing::Cardboard,
            Self::Bottle => Thing::Bottle,
            Self::Bag => Thing::Bag,
            Self::Pin => Thing::Pin,
            Self::BowlingBall => Thing::BowlingBall,
            Self::Goal => Thing::Goal,
            Self::Clod => Thing::Clod,
            Self::Litter => Thing::Litter,
            Self::Snowman => return vec![Thing::SnowmanBase, Thing::SnowmanTorso, Thing::SnowmanHead],
            Self::Mannequin => return (0..MANNEQUIN_PARTS).map(Thing::Mannequin).collect(),
        };
        vec![one]
    }

    /// Высота середины стоящего предмета над опорой. У составных она своя у каждой части.
    pub(super) fn rest_height(self) -> f64 {
        match self {
            Self::Urn => 0.385,
            Self::Scooter => 0.42,
            Self::Cone => 0.21,
            Self::Chair => 0.442,
            Self::Table => 0.367,
            Self::Ball => 0.115,
            Self::Cardboard | Self::BowlingBall => 0.2,
            Self::Bottle => 0.13,
            Self::Clod => 0.1,
            Self::Goal => 0.622,
            Self::Pin => 0.302,
            Self::Mannequin | Self::Snowman | Self::Bag | Self::Litter => 0.0,
        }
    }
}
