//! Осмотр оружия: игрок держит клавишу, оружие поворачивается вполоборота, вокруг крестовина с модулями.
//! Мышь водит курсор, нажатие ставит модуль. Короткое нажатие клавиши оставляет крестовину открытой.

mod layout;
mod motion;
mod picture;

use indexmap::IndexMap;
use shared::js::clamp;
use shared::math::Vec3;

pub use layout::{TILE, Tile, lay_out, nearest_tile, scale_for};
pub use motion::{BenchMotion, HAND};
pub use picture::{Face, ICON, Picture, Shown, draw_parts};

use super::models::MeshParts;
use super::modules::{ModulePart, Modules, Side, Stash};
use super::names::{OptionName, Part, Slot, WeaponName};
use super::projection::{Placing, Size};

const HOLD: f64 = 260.0;
const HEADING: f64 = 14.0;
const MISSING: &str = "ещё не найден";

#[derive(Clone, Debug)]
struct Open {
    name: WeaponName,
    /// Курсор, от середины экрана.
    pointer: [f64; 2],
    tiles: Vec<Tile>,
    screen: Size,
}

/// Плитка, какой её рисовать. Место от середины экрана.
#[derive(Clone, Debug, PartialEq)]
pub struct TileView {
    pub tile: Tile,
    pub title: &'static str,
    pub is_missing: bool,
    pub is_near: bool,
    pub is_fitted: bool,
    /// Ряд сейчас ни на что не влияет.
    pub is_idle: bool,
}

/// Ряд модулей: заголовок и линия к месту модуля на оружии.
#[derive(Clone, Debug, PartialEq)]
pub struct RowView {
    pub slot: Slot,
    pub title: &'static str,
    pub heading: [f64; 2],
    /// Прячется, если ряд ни на что не влияет.
    pub line: Option<[[f64; 2]; 2]>,
}

/// Крестовина целиком.
#[derive(Clone, Debug, PartialEq)]
pub struct BenchView {
    pub title: &'static str,
    pub scale: f64,
    pub pointer: [f64; 2],
    pub tiles: Vec<TileView>,
    pub rows: Vec<RowView>,
    /// Чем хорош и чем плох модуль под курсором.
    pub good: Vec<&'static str>,
    pub bad: Vec<&'static str>,
}

#[derive(Clone, Debug, Default)]
pub struct Bench {
    open: Option<Open>,
    pressed_at: f64,
    motion: BenchMotion,
}

/// Точка оружия на экране, от его середины.
fn seen(held: &Placing, point: Vec3, screen: Size) -> [f64; 2] {
    let lens = screen.gun_lens();
    let Vec3 { x, y, z } = held.point(point);
    [((x * lens[0]) / -z) * (screen.width / 2.0), ((-y * lens[1]) / -z) * (screen.height / 2.0)]
}

impl Bench {
    pub const fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
    }

    /// Клавишу нажали. Отвечает, открылась ли крестовина.
    pub fn press(&mut self, name: WeaponName, now: f64, modules: &Modules, screen: Size) -> bool {
        self.pressed_at = now;
        self.open = match self.open {
            Some(_) => None,
            None => Some(Open { name, pointer: [0.0, 0.0], tiles: lay_out(modules.rack(name), screen), screen }),
        };
        self.is_open()
    }

    /// Клавишу держали: отпустили и осмотр закончен.
    pub fn lift(&mut self, now: f64) {
        if now - self.pressed_at > HOLD {
            self.close();
        }
    }

    /// Мышь сдвинули.
    pub fn move_pointer(&mut self, by: [f64; 2], screen: Size) {
        if let Some(open) = &mut self.open {
            let limits = [screen.width / 2.0, screen.height / 2.0];
            open.pointer = std::array::from_fn(|i| clamp(open.pointer[i] + by[i], -limits[i], limits[i]));
        }
    }

    /// Модуль под курсором.
    pub fn choice(&self) -> Option<(WeaponName, Slot, OptionName)> {
        let open = self.open.as_ref()?;
        nearest_tile(&open.tiles, open.pointer).map(|tile| (open.name, tile.slot, tile.option))
    }

    pub fn step(&mut self, dt: f64, screen: Size) {
        let pointer = self.open.as_ref().map_or([0.0, 0.0], |open| open.pointer);
        self.motion.step(dt, self.is_open(), [pointer[0] / (screen.width / 2.0), pointer[1] / (screen.height / 2.0)]);
    }

    /// Место оружия: `carried`, пока его не осматривают.
    pub fn place(&self, carried: Placing, away: f64) -> Placing {
        self.motion.place(carried, away)
    }

    pub fn view(&self, modules: &Modules, stash: &Stash, held: &Placing, screen: Size) -> Option<BenchView> {
        let Open { name, pointer, tiles, screen: opened } = self.open.as_ref()?;
        let (rack, fitted, built) = (modules.rack(*name), modules.fitted(*name), modules.of(*name));
        let scale = scale_for(*opened);
        let near = nearest_tile(tiles, *pointer);
        let about = |tile: &Tile| rack[&tile.slot].option(tile.option).expect("плитка собрана из этого ряда");
        let is_found = |tile: &Tile| stash.has(*name, tile.slot, tile.option);
        let shown = |tile: &Tile| {
            let is_idle = built.idle.contains(&tile.slot);
            TileView {
                tile: *tile,
                title: &about(tile).title,
                is_missing: !is_found(tile),
                is_near: near == Some(tile),
                is_fitted: fitted.get(&tile.slot) == Some(&tile.option) && !is_idle,
                is_idle,
            }
        };
        let rows = rack.iter().filter_map(|(&slot, row)| {
            let own: Vec<&Tile> = tiles.iter().filter(|tile| tile.slot == slot).collect();
            let (first, last) = (own.first()?, own.last()?);
            let middle = [(first.x + last.x) / 2.0, (first.y + last.y) / 2.0];
            let top = own.iter().map(|tile| tile.y).fold(f64::INFINITY, f64::min);
            let edge = match row.side {
                Side::Up => [0.0, 1.0],
                Side::Down | Side::Corner => [0.0, -1.0],
                Side::Left => [1.0, 0.0],
                Side::Right => [-1.0, 0.0],
            };
            let from = [middle[0] + (edge[0] * TILE.width * scale) / 2.0, middle[1] + (edge[1] * TILE.height * scale) / 2.0];
            Some(RowView {
                slot,
                title: row.title,
                heading: [middle[0], top - (TILE.height / 2.0) * scale - HEADING],
                line: (!built.idle.contains(&slot)).then(|| [from, seen(held, built.points[&slot], screen)]),
            })
        });
        let (good, bad) = match near {
            Some(tile) if is_found(tile) => (about(tile).good.clone(), about(tile).bad.clone()),
            Some(_) => (Vec::new(), vec![MISSING]),
            None => (Vec::new(), Vec::new()),
        };
        Some(BenchView {
            title: modules.title(*name),
            scale,
            pointer: *pointer,
            tiles: tiles.iter().map(shown).collect(),
            rows: rows.collect(),
            good,
            bad,
        })
    }
}

/// Какой деталью показать модуль. Часть самого оружия видна вместе с ним.
const fn pictured(part: ModulePart) -> Option<Part> {
    match part {
        ModulePart::BuiltIn => Some(Part::Frame),
        ModulePart::Nothing => None,
        ModulePart::Detail(part) => Some(part),
    }
}

/// Значки модулей крестовины: каждый ряд в своём масштабе. `None`: детали нет, вместо значка крестик.
pub fn bench_icons(name: WeaponName, modules: &Modules, meshes: &MeshParts) -> IndexMap<(Slot, OptionName), Option<Picture>> {
    let icons = modules.rack(name).iter().flat_map(|(&slot, row)| {
        let shown: Vec<Shown> = row
            .options
            .iter()
            .map(|option| Shown {
                mesh: option
                    .icon
                    .map(|icon| icon.part)
                    .or_else(|| pictured(option.part))
                    .and_then(|part| meshes.get(&part))
                    .map_or(&[][..], Vec::as_slice),
                tip: option.tip,
                above: option.icon.map(|icon| icon.above),
                is_behind: option.behind,
            })
            .collect();
        row.options.iter().map(move |option| (slot, option.name)).zip(draw_parts(&shown, ICON))
    });
    icons.collect()
}
