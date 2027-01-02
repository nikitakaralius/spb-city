//! Из чего собрано оружие: какие файлы, какие кости и куда их сдвинуть.

use shared::math::Vec3;

use super::Rgb;
use crate::weapon::catalog::v;
use crate::weapon::names::Part;

/// Один сдвиг точек модели.
#[derive(Clone, Copy, Debug)]
pub enum Move {
    Shift(Vec3),
    /// Ствол другой длины: всё, что впереди точки `from`, уезжает, а трубка тянется следом.
    Push {
        from: f64,
        by: f64,
    },
    /// Размер меняется вокруг точки `around`.
    Grow {
        around: Vec3,
        times: Vec3,
    },
    /// Мушка AA-12 ниже кольца целика: вытягиваем её до линии прицела.
    TallPost,
    /// Ствол длиннее: вытянута только часть впереди цевья.
    Longer,
    /// В исходнике РПК-16 лежит вдоль другой оси.
    Turned,
}

impl Move {
    fn apply(self, point: Vec3) -> Vec3 {
        let Vec3 { x, y, z } = point;
        match self {
            Self::Shift(by) => point + by,
            Self::Push { from, by } => v(x, y, if z < from { z + by } else { z }),
            Self::Grow { around, times } => {
                let grown = |value: f64, around: f64, times: f64| around + (value - around) * times;
                v(grown(x, around.x, times.x), grown(y, around.y, times.y), grown(z, around.z, times.z))
            }
            Self::TallPost => v(x, if z < -0.3 && y > 0.113 { 0.113 + (y - 0.113) * 1.4 } else { y }, z),
            Self::Longer => v(x, y, if z < -0.3 { -0.3 + (z + 0.3) * 2.8 } else { z }),
            Self::Turned => v(z, y, -x),
        }
    }
}

/// Какая кость модели к какой части оружия относится. `None`: выбросить, не названа: рама.
#[derive(Clone, Debug, Default)]
pub struct Bones(Vec<(&'static str, Option<Part>)>);

impl Bones {
    pub fn new(known: &[(&'static str, Part)]) -> Self {
        Self(known.iter().map(|&(bone, part)| (bone, Some(part))).collect())
    }

    /// Лишние детали: внутренности оружия, которых не видно, и то, что стало сменным модулем.
    #[must_use]
    pub fn without(mut self, bones: &[&'static str]) -> Self {
        self.0.extend(bones.iter().map(|&bone| (bone, None)));
        self
    }

    fn part(&self, bone: &str) -> Option<Part> {
        self.0.iter().rfind(|(name, _)| *name == bone).map_or(Some(Part::Frame), |(_, part)| *part)
    }

    pub fn keeps(&self, bone: &str) -> bool {
        self.part(bone).is_some()
    }
}

/// Цвета материалов. Поздние важнее ранних.
pub type Colors = Vec<(&'static str, Rgb)>;

#[derive(Clone, Debug)]
pub struct Piece {
    pub file: &'static str,
    pub moves: Vec<Move>,
    pub colors: Colors,
    /// Весь кусок это одна деталь.
    pub part: Option<Part>,
    /// Только эти кости.
    pub only: Option<Vec<&'static str>>,
    /// Только то, что между этими точками вдоль ствола, уже на месте.
    pub slice: Option<[f64; 2]>,
    /// Без нарисованной точки прицела.
    pub drops_dot: bool,
}

impl Piece {
    pub fn new(file: &'static str, moves: &[Move], colors: &[(&'static str, Rgb)]) -> Self {
        Self { file, moves: moves.to_vec(), colors: colors.to_vec(), part: None, only: None, slice: None, drops_dot: false }
    }

    #[must_use]
    pub fn only(self, bones: &[&'static str]) -> Self {
        Self { only: Some(bones.to_vec()), ..self }
    }

    #[must_use]
    pub fn sliced(self, from: f64, to: f64) -> Self {
        Self { slice: Some([from, to]), ..self }
    }

    pub fn place(&self, point: Vec3) -> Vec3 {
        self.moves.iter().fold(point, |point, step| step.apply(point))
    }

    pub fn color(&self, material: &str) -> Option<Rgb> {
        self.colors.iter().rfind(|(name, _)| *name == material).map(|(_, color)| *color)
    }

    /// К какой детали относится треугольник с этой костью. `None`: не нужен.
    pub fn part_of(&self, bone: Option<&str>, bones: &Bones) -> Option<Part> {
        if let (Some(only), Some(bone)) = (&self.only, bone)
            && !only.contains(&bone)
        {
            return None;
        }
        match (self.part, bone) {
            (Some(part), _) => Some(part),
            (None, None | Some("")) => Some(Part::Frame),
            (None, Some(bone)) => bones.part(bone),
        }
    }
}

pub struct GunSource {
    pub bones: Bones,
    pub pieces: Vec<Piece>,
    /// Где кончается сама коробка: спереди сменный ствол, сзади сменный приклад.
    pub trim: Option<[f64; 2]>,
    /// Свои сменные детали.
    pub modules: Vec<(Part, Vec<Piece>)>,
}
