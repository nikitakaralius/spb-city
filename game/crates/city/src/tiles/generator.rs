use std::sync::Arc;

use canvas::{Canvas, Studio};

use super::CityPlan;
use super::building_tile::{self, BuildingTile};
use crate::props::Fences;

const FAR_MASK: u32 = 256;

/// Строит плитки города по одной. Данные города общие, у каждого потока свой генератор: см. [`CityGenerator::fork`].
pub struct CityGenerator {
    plan: Arc<CityPlan>,
    fences: Arc<Fences>,
    studio: Studio,
    far_mask: Canvas,
}

impl CityGenerator {
    pub fn new(plan: Arc<CityPlan>, studio: Studio) -> Self {
        let fences = Arc::new(Fences::new(&plan));
        Self::with_fences(plan, fences, studio)
    }

    fn with_fences(plan: Arc<CityPlan>, fences: Arc<Fences>, studio: Studio) -> Self {
        let far_mask = studio.canvas(FAR_MASK, FAR_MASK);
        Self { plan, fences, studio, far_mask }
    }

    /// Такой же генератор для другого потока.
    pub fn fork(&self) -> Self {
        Self::with_fences(self.plan.clone(), self.fences.clone(), self.studio.clone())
    }

    pub fn plan(&self) -> &CityPlan {
        &self.plan
    }

    /// Дома и земля плитки.
    pub fn building_tile(&mut self, tile: usize) -> BuildingTile {
        building_tile::build(&self.plan, &self.fences, &mut self.far_mask, tile)
    }
}
