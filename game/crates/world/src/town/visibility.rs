use render::frame_view::FrameView;
use render::meshes::{Blocks, MeshKey};
use render::quality::Graphics;
use render::scene::Scene;
use render::settings::Setting;
use render::tiles::TileLayer;
use shared::city::TILE_SIZE;
use shared::js;
use shared::math::length3;

use super::kit::TownKit;
use super::levels::LevelSight;
use super::tile::{LimitedMesh, TownStreet, TownTile};

const HALF: f64 = TILE_SIZE / 2.0;
/// На среднем устройстве видимость считают не чаще, мс.
const MIDDLING_PAUSE: f64 = 120.0;
/// Ночью и днём земля с такой сыростью уже мокрая.
const WET: f64 = 0.004;
const LEAN_SCALE: f64 = 0.5;

/// С чем видимость считали в прошлый раз.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    place: [f64; 3],
    version: u64,
    level: usize,
    is_light: bool,
    is_wet: bool,
}

/// Когда пересчитывать видимость.
#[derive(Debug, Default)]
pub(super) struct Visibility {
    last: Option<Look>,
    updated_at: f64,
    is_lean: bool,
}

/// Откуда и чем смотрят: одно на все плитки.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sight {
    x: f64,
    y: f64,
    eye_height: f64,
    level: usize,
    requested: usize,
    is_light: bool,
    is_lean: bool,
    is_mobile: bool,
    is_weak: bool,
    is_wet: bool,
    is_winter: bool,
}

impl Visibility {
    /// Пересчитать при первом же взгляде.
    pub fn forget(&mut self) {
        self.last = None;
    }

    /// true: плоскую сцену включили или выключили.
    pub fn switch_lean(&mut self, is_lean: bool) -> bool {
        std::mem::replace(&mut self.is_lean, is_lean) != is_lean
    }

    /// Взгляд, с которым видимость пора пересчитать. `None`: ещё не пора.
    pub fn look(&mut self, scene: &Scene, view: &FrameView, version: u64, now: f64) -> Option<Sight> {
        let graphics = &scene.graphics;
        let (is_light, is_wet) = (graphics.is_light_desktop(), scene.shared.wet.number() > WET);
        let eye = view.eye_height;
        let look = Look { place: [view.x, view.y, eye], version, level: graphics.level(), is_light, is_wet };
        if let Some(last) = self.last {
            let moved: f64 = last.place.iter().zip(look.place).map(|(old, new)| (new - old).abs()).sum();
            let step = js::clamp(eye * if graphics.requested > 0 { 0.04 } else { 0.12 }, 0.7, 12.0);
            if moved < step && (Look { place: last.place, ..look }) == last {
                return None;
            }
            let is_calm = graphics.care.is_middling && !view.is_veiled && !view.is_jumping;
            let is_same_level = (look.level, look.is_light) == (last.level, last.is_light);
            if is_calm && now - self.updated_at < MIDDLING_PAUSE && is_same_level && moved < 6.0 {
                return None;
            }
        }
        self.updated_at = now;
        self.last = Some(look);
        Some(Sight::new(graphics, view, is_wet))
    }
}

/// Сколько метров от игрока до края плитки по земле и по высоте.
fn distance_to([x, y]: [f64; 2], half: f64, sight: &Sight, height: f64) -> f64 {
    length3(js::max(0.0, (x - sight.x).abs() - half), js::max(0.0, (y - sight.y).abs() - half), height)
}

fn middle(origin: [f64; 2]) -> [f64; 2] {
    origin.map(|place| place + HALF)
}

/// Меняет основной материал и запасной местами.
fn swap(scene: &mut Scene, key: MeshKey, is_swapped: bool) {
    let mesh = &mut scene.meshes[key];
    if let Some(alternate) = mesh.alternate.filter(|_| mesh.is_swapped != is_swapped) {
        mesh.alternate = Some(mesh.main);
        mesh.main = alternate;
        mesh.is_swapped = is_swapped;
    }
}

impl Sight {
    fn new(graphics: &Graphics, view: &FrameView, is_wet: bool) -> Self {
        Self {
            x: view.x,
            y: view.y,
            eye_height: view.eye_height,
            level: graphics.level(),
            requested: graphics.requested,
            is_light: graphics.is_light_desktop(),
            is_lean: graphics.is_lean,
            is_mobile: graphics.device.is_mobile,
            is_weak: graphics.is_weak_and_low(),
            is_wet,
            is_winter: view.sky.winter > 0.4,
        }
    }

    fn for_levels(&self) -> LevelSight {
        LevelSight {
            x: self.x,
            y: self.y,
            eye_height: self.eye_height,
            quality: self.level,
            scale: if self.is_lean { LEAN_SCALE } else { 1.0 },
            is_weak: self.is_weak,
        }
    }

    /// Своё число на компьютере с упрощённой картинкой, иначе по уровню качества.
    fn pick(&self, light: f64, levels: [f64; 3]) -> f64 {
        if self.is_light { light } else { levels[self.level] }
    }

    /// Показывает и упрощает сетки домов. `has_street`: рядом уже собрана подробная плитка с сетками.
    pub fn show_tile(&self, scene: &mut Scene, kit: &mut TownKit, tile: &mut TownTile, has_street: bool, has_full_walls: bool) {
        let distance = distance_to(middle(tile.origin), HALF, self, js::max(0.0, self.eye_height - 30.0) * 0.8);
        let number = tile.index as i32;
        let Scene { tiles, meshes, .. } = &mut *scene;
        for &key in tiles.city.get(&number).map_or(&[][..], |drawn| &drawn.meshes) {
            let mesh = &mut meshes[key];
            mesh.distance = distance;
            mesh.is_on |= !mesh.has_levels;
        }
        let look = &mut tile.look;
        if self.is_light {
            for key in [look.cornice, look.chimneys].into_iter().flatten() {
                scene.meshes[key].skips_far_reflection = true;
            }
        }
        if let Some(cornices) = &mut look.near_cornices {
            let radius = if self.is_light {
                140.0
            } else if self.is_lean {
                75.0
            } else {
                [190.0, 350.0, 500.0][self.level]
            };
            let place = [self.x - tile.origin[0], tile.origin[1] - self.y];
            cornices.update(scene, place, js::max(0.0, self.eye_height - 20.0), radius);
        } else if let Some(cornice) = look.cornice {
            scene.meshes[cornice].is_on = distance < [260.0, 500.0, 700.0][self.level];
        }
        if let Some(wall) = look.wall.filter(|_| has_full_walls) {
            let is_simple = if self.level > 0 {
                distance > [0.0, 350.0, 600.0, 1100.0][self.requested]
            } else {
                self.is_mobile || distance > if self.eye_height > 60.0 { 160.0 } else { 260.0 }
            };
            swap(scene, wall, is_simple);
        }
        if let Some(land) = look.land {
            let is_shown = !has_street;
            let roof = look.roof.filter(|&roof| scene.meshes[roof].alternate.is_some());
            let is_merged = is_shown && roof.is_some() && distance > 200.0 && !self.is_wet;
            scene.meshes[land].is_on = is_shown && !is_merged;
            if let Some(roof) = roof {
                swap(scene, roof, is_merged);
            }
        }
        look.props.update(scene, kit, TileLayer::City, tile.index, &self.for_levels());
        for &key in &look.short_range {
            scene.meshes[key].is_on = distance < self.pick(180.0, [260.0, 900.0, 900.0]);
        }
        if let Some(chimneys) = look.chimneys {
            scene.meshes[chimneys].is_on = distance < self.pick(380.0, [650.0, 1300.0, 2600.0]);
        }
    }

    pub fn show_street(&self, scene: &mut Scene, kit: &mut TownKit, street: &mut TownStreet) {
        street.look.props.update(scene, kit, TileLayer::Detail, street.index, &self.for_levels());
        let middle = middle(street.origin);
        let distance = distance_to(middle, HALF, self, 0.0);
        let Scene { tiles, meshes, .. } = scene;
        for &key in tiles.detail.get(&(street.index as i32)).map_or(&[][..], |drawn| &drawn.meshes) {
            meshes[key].distance = distance + 1.0;
        }
        let share = if self.is_lean && self.level == 0 {
            0.16
        } else if self.is_light {
            0.28
        } else if self.level > 0 {
            1.0
        } else {
            0.4
        };
        let height = js::max(0.0, self.eye_height - 30.0);
        for &LimitedMesh { key, reach, is_snow } in &street.look.limited {
            let mesh = &mut meshes[key];
            if let Some(blocks) = &mut mesh.blocks {
                mesh.last_shadow_cascade = Some(if self.level > 0 { 0 } else { -1 });
                self.show_blocks(blocks, reach * share, height);
                mesh.is_on = blocks.details.iter().any(|&detail| detail > 0);
            } else {
                mesh.is_on = distance_to(middle, HALF, self, height) < reach * share && (!is_snow || self.is_winter);
            }
        }
    }

    /// Дворовые предметы показывают квадратами по 125 м.
    fn show_blocks(&self, blocks: &mut Blocks, reach: f64, height: f64) {
        let reach = if self.level > 0 && !self.is_light {
            reach
        } else if self.is_lean && self.level == 0 {
            70.0
        } else if self.is_light {
            95.0
        } else {
            150.0
        };
        for (block, detail) in blocks.details.iter_mut().enumerate() {
            let (column, row) = ((block % 4) as f64, (block / 4) as f64);
            let center = [blocks.center[0] - 187.5 + column * 125.0, blocks.center[1] + 187.5 - row * 125.0];
            let distance = distance_to(center, 62.5, self, height);
            let is_close = self.level > 0 && distance < if self.is_light { 40.0 } else { 90.0 };
            *detail = if distance > reach { 0 } else { 1 + u8::from(is_close) };
        }
    }
}

/// Мокрые отражения и лужи: лужи сохнут медленнее, чем земля.
pub(super) fn set_wet_look(scene: &Scene, view: &FrameView) {
    let shared = &scene.shared;
    shared.screen_mirrors.set(if scene.graphics.settings[Setting::Mirrors] > 1.0 { 1.0 } else { 0.0 });
    let drying = 0.1 + (shared.puddles.number() - 0.1) * 0.9998;
    shared.puddles.set(js::max(view.sky.wetness, drying) * (1.0 - view.sky.winter));
}
