//! Капли, фонтаны, буруны катера, прибой и мусор в наводнение.

mod bow_wave;
mod debris;
mod drops;
mod fountains;
mod points;
mod surf;

pub use drops::{Burst, Drop, Drops};
pub use surf::FloodedCity;

use super::{PierWake, Sea, ShipWakes, WaterViewer};
use crate::scene::Scene;
use bow_wave::BowWave;
use debris::Debris;
use fountains::Fountains;
use gpu::scene::Store;
use shared::random::Random;
use surf::Surf;

/// Кадр глазами брызг.
#[derive(Clone, Copy)]
pub struct Moment<'a> {
    pub dt: f64,
    /// уровень воды
    pub level: f64,
    pub sea: &'a Sea,
    pub viewer: &'a WaterViewer,
    pub city: &'a dyn FloodedCity,
}

/// Всё, что брызжет и плавает.
#[derive(Debug)]
pub struct WaterSpray {
    pub drops: Drops,
    fountains: Fountains,
    has_fountains_on: bool,
    bow_wave: BowWave,
    debris: Debris,
    surf: Surf,
    flood_frame: usize,
}

impl WaterSpray {
    pub fn new(scene: &mut Scene) -> Self {
        Self {
            drops: Drops::new(scene),
            fountains: Fountains::new(scene),
            has_fountains_on: false,
            bow_wave: BowWave::new(scene),
            debris: Debris::new(scene),
            surf: Surf::default(),
            flood_frame: 0,
        }
    }

    /// Показывает брызги в проходе игрока: в отражении их нет.
    pub fn show(&self, store: &mut Store, is_shown: bool) {
        let [drops, fountains, bow] = [self.drops.is_on, self.has_fountains_on, self.bow_wave.is_on].map(|is_on| is_on && is_shown);
        store[self.drops.node].is_visible = drops;
        store[self.fountains.jets_node].is_visible = fountains;
        store[self.fountains.pools_node].is_visible = fountains;
        store[self.bow_wave.node].is_visible = bow;
    }

    /// Шаг кадра. Всё прячется до [`WaterSpray::show`]. boat_speed: скорость катера игрока, None: он не на катере.
    pub fn step(
        &mut self,
        scene: &mut Scene,
        now: &Moment,
        boat_speed: Option<f64>,
        wakes: &mut ShipWakes,
        piers: &[PierWake],
        random: &mut dyn Random,
    ) {
        let &Moment { sea, viewer, .. } = now;
        let winter = scene.shared.winter.number();
        self.drops.set_time(sea.time());
        self.show(&mut scene.store, false);
        self.has_fountains_on = false;
        if winter < 0.6 && sea.flood < 0.5 && viewer.eye_height < 200.0 {
            self.fountains.refresh(&mut scene.store, viewer, random);
            self.has_fountains_on = self.fountains.has_jets;
        }
        let is_flooded = sea.flood > 0.75 && viewer.eye_height < 60.0;
        self.drops.is_on = self.drops.are_flying();
        if is_flooded {
            self.flood_frame += 1;
            self.debris.step(scene, now, self.flood_frame, random);
            if self.flood_frame % 40 == 1 {
                self.surf.find_walls(now);
            }
            self.surf.splash_walls(now, &mut self.drops, wakes, random);
        } else {
            self.debris.hide(scene);
        }
        let sailing = boat_speed.filter(|&speed| speed > 2.5 && sea.wave_strength > 0.3);
        self.bow_wave.is_on = sailing.is_some();
        match sailing {
            Some(speed) => self.bow_wave.sail(now, speed, &mut self.drops, random),
            None => self.bow_wave.rest(viewer),
        }
        if !is_flooded {
            self.surf.splash_piers(now, winter, piers, &mut self.drops, random);
        }
        self.drops.upload();
    }
}
