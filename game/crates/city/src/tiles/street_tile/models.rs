use indexmap::IndexMap;
use shared::driving::posts::PostKind;
use shared::geometry::FacadeTrim;

use super::site::Site;
use crate::tiles::is_on_bridge_approach;

/// Готовая модель, которую плитка только расставляет.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, wincode::SchemaRead, wincode::SchemaWrite)]
pub enum StreetModel {
    PanelBalcony,
    GlazedBalcony,
    IronBalcony,
    Porch,
    BusStop,
    MetroPavilion,
    MetroDoors,
    MetroStairs,
    Statue,
    Bust,
    Bench,
    Playground,
    Swing,
    /// Светофор или знак.
    Post(PostKind),
    Trim(FacadeTrim),
}

impl StreetModel {
    /// Имя, под которым модель знала старая игра.
    pub fn name(self) -> &'static str {
        match self {
            Self::PanelBalcony => "panelBalcony",
            Self::GlazedBalcony => "glazedBalcony",
            Self::IronBalcony => "ironBalcony",
            Self::Porch => "porch",
            Self::BusStop => "stop",
            Self::MetroPavilion => "metro",
            Self::MetroDoors => "mdoor",
            Self::MetroStairs => "metroStairs",
            Self::Statue => "stat",
            Self::Bust => "bust",
            Self::Bench => "bench",
            Self::Playground => "play",
            Self::Swing => "swing",
            Self::Post(kind) => kind.name(),
            Self::Trim(FacadeTrim::StraightPediment) => "straightPediment",
            Self::Trim(FacadeTrim::TriangularPediment) => "triangularPediment",
            Self::Trim(FacadeTrim::CurvedPediment) => "curvedPediment",
            Self::Trim(FacadeTrim::WindowSill) => "windowSill",
            Self::Trim(FacadeTrim::Keystone) => "keystone",
            Self::Trim(FacadeTrim::Mascaron) => "mascaron",
        }
    }
}

/// Один предмет модели.
#[derive(Clone, Copy, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct Instance {
    /// Восток, высота, юг от угла плитки.
    pub at: [f64; 3],
    pub angle: f64,
    pub scale: [f64; 3],
    /// Случайное число, фаза светофора или цвет лепнины.
    pub extra: f64,
}

impl Instance {
    /// Точка города.
    pub fn place(&self, [left, bottom]: [f64; 2]) -> [f64; 2] {
        [self.at[0] + left, bottom - self.at[2]]
    }

    pub fn packed(&self) -> [f64; 8] {
        let ([x, y, z], [sx, sy, sz]) = (self.at, self.scale);
        [x, y, z, self.angle, sx, sy, sz, self.extra]
    }
}

/// Модели, которые бывают на любой плитке, в порядке старой игры. Остальные знаки идут следом, как встретятся.
const USUAL: [StreetModel; 21] = [
    StreetModel::PanelBalcony,
    StreetModel::GlazedBalcony,
    StreetModel::Porch,
    StreetModel::IronBalcony,
    StreetModel::Post(PostKind::TrafficLight),
    StreetModel::BusStop,
    StreetModel::MetroPavilion,
    StreetModel::Statue,
    StreetModel::Bust,
    StreetModel::Bench,
    StreetModel::Post(PostKind::CrossingSign),
    StreetModel::Playground,
    StreetModel::Swing,
    StreetModel::MetroDoors,
    StreetModel::MetroStairs,
    StreetModel::Trim(FacadeTrim::StraightPediment),
    StreetModel::Trim(FacadeTrim::TriangularPediment),
    StreetModel::Trim(FacadeTrim::CurvedPediment),
    StreetModel::Trim(FacadeTrim::WindowSill),
    StreetModel::Trim(FacadeTrim::Keystone),
    StreetModel::Trim(FacadeTrim::Mascaron),
];

/// Предметы плитки по моделям.
#[derive(Clone, Debug, PartialEq, wincode::SchemaRead, wincode::SchemaWrite)]
pub struct StreetModels(IndexMap<StreetModel, Vec<Instance>>);

impl Default for StreetModels {
    fn default() -> Self {
        Self(USUAL.into_iter().map(|model| (model, Vec::new())).collect())
    }
}

impl StreetModels {
    pub fn get(&self, model: StreetModel) -> &[Instance] {
        self.0.get(&model).map_or(&[], Vec::as_slice)
    }

    /// Модели, у которых есть хоть один предмет.
    pub fn iter(&self) -> impl Iterator<Item = (StreetModel, &[Instance])> {
        self.0.iter().filter(|(_, items)| !items.is_empty()).map(|(&model, items)| (model, items.as_slice()))
    }

    pub(super) fn add(&mut self, site: &Site<'_>, model: StreetModel, at: [f64; 2], height: f64, angle: f64, extra: f64) {
        self.add_scaled(site, model, at, height, angle, [1.0; 3], extra);
    }

    /// Ставит предмет. На съезд моста низкие предметы не попадают.
    #[expect(clippy::too_many_arguments, reason = "место, размер и вид предмета")]
    pub(super) fn add_scaled(
        &mut self,
        site: &Site<'_>,
        model: StreetModel,
        at: [f64; 2],
        height: f64,
        angle: f64,
        scale: [f64; 3],
        extra: f64,
    ) {
        if height < 0.6 && is_on_bridge_approach(at, 0.5) {
            return;
        }
        self.0.entry(model).or_default().push(Instance { at: site.local(at, height), angle, scale, extra });
    }

    pub(super) fn retain(&mut self, model: StreetModel, is_kept: impl Fn(&Instance) -> bool) {
        if let Some(items) = self.0.get_mut(&model) {
            items.retain(is_kept);
        }
    }
}
