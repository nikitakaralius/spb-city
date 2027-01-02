use crate::meshes::{MeshKey, Meshes};
use gpu::scene::{GeometryKey, Store};

/// Вид памятника с одной подробностью.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LandmarkShape {
    /// такого вида нет
    #[default]
    Missing,
    /// ещё не приехал: вместо него берут следующий, грубее
    Loading,
    Ready(GeometryKey),
}

/// Памятник: одна сетка и до четырёх видов, от подробного к грубому.
#[derive(Clone, Debug)]
pub struct Landmark {
    pub mesh: MeshKey,
    pub shapes: Vec<LandmarkShape>,
    /// нужный вид по расстоянию
    pub level: usize,
    pub is_on: bool,
}

impl Landmark {
    /// Ставит вид не подробнее level. false: показать нечего.
    pub fn show(&self, store: &mut Store, meshes: &Meshes, level: usize) -> bool {
        let level = level.min(self.shapes.len().saturating_sub(1));
        let shape = self.shapes.iter().skip(level).find(|&&shape| shape != LandmarkShape::Loading);
        let Some(LandmarkShape::Ready(geometry)) = shape else { return false };
        store[meshes[self.mesh].node].set_geometry(*geometry);
        true
    }
}

/// Не даёт памятникам быть подробнее level; тех, у кого грубого вида нет, прячет из теней. None: всё как было.
pub(crate) fn limit_landmarks(landmarks: &[Landmark], store: &mut Store, meshes: &mut Meshes, level: Option<usize>) {
    for landmark in landmarks {
        let is_shown = landmark.show(store, meshes, landmark.level.max(level.unwrap_or(0)));
        meshes[landmark.mesh].is_hidden = level.is_some() && !is_shown;
    }
}
