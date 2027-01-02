use std::sync::Arc;

use canvas::{Canvas, Studio};

use super::CityPlan;
use super::building_tile::{self, BuildingTile};
use super::street_tile::{self, Canvases, StreetTile};
use crate::props::Fences;
use crate::props::signs::SIGN_SHEET;

const FAR_MASK: u32 = 256;
const NEAR_MASK: u32 = 1024;

/// Строит плитки города по одной. Данные города общие, у каждого потока свой генератор: см. [`CityGenerator::fork`].
pub struct CityGenerator {
    plan: Arc<CityPlan>,
    fences: Arc<Fences>,
    studio: Studio,
    far_mask: Canvas,
    near_mask: Canvas,
    signs: Canvas,
}

impl CityGenerator {
    pub fn new(plan: Arc<CityPlan>, studio: Studio) -> Self {
        let fences = Arc::new(Fences::new(&plan));
        Self::with_fences(plan, fences, studio)
    }

    fn with_fences(plan: Arc<CityPlan>, fences: Arc<Fences>, studio: Studio) -> Self {
        let [far_mask, near_mask, signs] = [FAR_MASK, NEAR_MASK, SIGN_SHEET].map(|side| studio.canvas(side, side));
        Self { plan, fences, studio, far_mask, near_mask, signs }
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

    /// Улица плитки, её видно только вблизи.
    pub fn street_tile(&mut self, tile: usize) -> StreetTile {
        street_tile::build(&self.plan, Canvases { mask: &mut self.near_mask, signs: &mut self.signs }, tile)
    }
}
