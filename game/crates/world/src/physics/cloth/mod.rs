//! Ткань на ветру: бельё во дворах, растяжки поперёк улиц и зонты над столиками.

mod art;
mod hanging;
mod mesh;
mod mounts;
mod parts;
mod simulation;
mod umbrellas;
mod write;

use std::collections::HashMap;

use shared::js;
use shared::math::Vec3;
use shared::motion::PlayerMode;
use shared::random::Random;

pub use art::{ATLAS_SIZE, SheetArt};
pub use mesh::{ClothChanges, ClothMesh};
pub use parts::{Installation, Mount, Sheet, Umbrella};

use super::loose::{PlayerBody, PropTile, Street, TileKey};
use super::rigid::RigidBody;
use crate::weather::Gust;

const STEP: f64 = 1.0 / 60.0;

/// Столик, из которого торчит зонт.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UmbrellaStand {
    pub variant: usize,
    pub place: Vec3,
    pub rotation: [f64; 9],
}

/// Хлопнул купол: где в сцене и как сильно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flap {
    pub at: Vec3,
    pub strength: f64,
}

/// Улица глазами ткани в этом кадре.
pub struct ClothFrame<'a> {
    pub dt: f64,
    pub time: f64,
    pub mode: PlayerMode,
    pub is_rich: bool,
    pub winter: f64,
    pub wetness: f64,
    pub player: PlayerBody,
    pub street: &'a dyn Street,
    pub tiles: &'a [&'a PropTile],
    /// Летящие предметы толкают ткань.
    pub bodies: &'a [RigidBody],
    pub stands: &'a [UmbrellaStand],
}

impl ClothFrame<'_> {
    fn is_winter(&self) -> bool {
        self.winter > 0.5
    }
}

/// При каких условиях в прошлый раз искали места.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scan {
    at: [f64; 2],
    is_rich: bool,
    is_winter: bool,
}

/// Вся ткань города. Мест немного, их занимает то, что ближе к игроку.
#[derive(Clone, Debug)]
pub struct Cloth {
    pub installations: Vec<Installation>,
    pub umbrellas: Vec<Umbrella>,
    pub mesh: ClothMesh,
    mounts: HashMap<(TileKey, usize), Option<Mount>>,
    /// Ветер, который спрашивали последним: им качает верёвки, пока полотна стоят.
    breeze: Gust,
    is_atlas_ready: bool,
    is_visible: bool,
    rescan_timer: f64,
    scan: Option<Scan>,
    skipped_scans: u32,
    accumulator: f64,
}

impl Default for Cloth {
    fn default() -> Self {
        let (blueprint, installations, umbrellas) = parts::create_parts();
        Self {
            installations,
            umbrellas,
            mesh: ClothMesh::new(blueprint),
            mounts: HashMap::new(),
            breeze: Gust::default(),
            is_atlas_ready: false,
            is_visible: false,
            rescan_timer: 0.0,
            scan: None,
            skipped_scans: 0,
            accumulator: 0.0,
        }
    }
}

impl Cloth {
    /// Рисовать ли сетку в этом кадре.
    pub fn is_visible(&self) -> bool {
        self.is_visible
    }

    /// Атлас нарисован, сетку можно отдавать видеокарте.
    pub fn is_atlas_ready(&self) -> bool {
        self.is_atlas_ready
    }

    fn rescan(&mut self, frame: &ClothFrame) {
        self.rescan_timer -= frame.dt;
        if self.rescan_timer >= 0.0 {
            return;
        }
        let now = Scan { at: [frame.player.x, frame.player.y], is_rich: frame.is_rich, is_winter: frame.is_winter() };
        let is_same = self.scan.is_some_and(|last| {
            (now.at[0] - last.at[0]).abs() + (now.at[1] - last.at[1]).abs() <= 4.0
                && now.is_rich == last.is_rich
                && now.is_winter == last.is_winter
        });
        if is_same {
            self.skipped_scans += 1;
            if !self.skipped_scans.is_multiple_of(4) {
                return;
            }
        }
        self.rescan_timer = 0.4;
        let is_season_changed = self.scan.is_none_or(|last| last.is_winter != now.is_winter);
        self.scan = Some(now);
        self.rehang(frame, is_season_changed);
    }

    /// Двигает висящее на `steps` шагов. false: ничего не висит.
    fn step_installations(&mut self, frame: &ClothFrame, steps: u32) -> bool {
        let colliders = simulation::colliders(frame);
        let player = &frame.player;
        let mut is_any_hung = false;
        for installation in &mut self.installations {
            let (Some(spot), Some(mount)) = (installation.spot, installation.mount) else { continue };
            is_any_hung = true;
            let (dx, dy) = (spot.at[0] - player.x, spot.at[1] - player.y);
            let is_far = dx * dx + dy * dy > 1600.0;
            if is_far {
                installation.skips_frame = !installation.skips_frame;
                if installation.skips_frame && installation.was_simulated {
                    continue;
                }
            }
            installation.was_simulated = true;
            if let Mount::Banner { from, to, .. } = mount {
                let is_mirrored = (player.x - from[0]) * (to[1] - from[1]) - (player.y - from[1]) * (to[0] - from[0]) < 0.0;
                if installation.is_mirrored.replace(is_mirrored) != Some(is_mirrored) {
                    self.mesh.set_art(&installation.sheets[0], installation.banner, is_mirrored);
                }
            }
            for sheet in &mut installation.sheets {
                for step in 0..if is_far { steps.min(1) } else { steps } {
                    let time = frame.time - (f64::from(steps) - 1.0 - f64::from(step)) / 60.0;
                    self.breeze = simulation::step_sheet(sheet, mount, frame, time, &colliders);
                }
                self.mesh.write_sheet(sheet);
            }
            self.mesh.write_rods(installation, mount, self.breeze);
        }
        is_any_hung
    }

    /// Кадр ткани. `paint_atlas` рисует следующую часть картинок и отвечает true, когда атлас готов;
    /// зовётся раз в кадр, пока есть что показать. Возвращает хлопки зонтов.
    pub fn step(&mut self, frame: &ClothFrame, paint_atlas: &mut dyn FnMut() -> bool, random: &mut dyn Random) -> Vec<Flap> {
        let mut flaps = Vec::new();
        if matches!(frame.mode, PlayerMode::Sub | PlayerMode::Intro) || frame.player.eyes >= 70.0 {
            self.is_visible = false;
            return flaps;
        }
        self.rescan(frame);
        self.mesh.move_origin_to(frame.player.x, -frame.player.y);
        self.accumulator = js::min(self.accumulator + frame.dt, 0.05);
        let mut steps = 0;
        while self.accumulator >= STEP {
            self.accumulator -= STEP;
            steps += 1;
        }
        let is_any_hung = self.step_installations(frame, steps);
        let is_any_umbrella = self.step_umbrellas(frame, random, &mut flaps);
        if !self.is_atlas_ready {
            self.is_atlas_ready = (is_any_hung || is_any_umbrella) && paint_atlas();
        }
        if self.is_atlas_ready {
            let sheets = self.installations.iter().flat_map(|installation| installation.sheets.iter().map(|sheet| &sheet.part));
            let rods = self.installations.iter().flat_map(|installation| installation.rods.iter().map(|rod| &rod.part));
            let umbrellas = self.umbrellas.iter().map(|umbrella| &umbrella.part);
            self.mesh.reindex(sheets.chain(rods).chain(umbrellas));
            self.is_visible = self.mesh.triangle_count() > 0;
        }
        flaps
    }
}
