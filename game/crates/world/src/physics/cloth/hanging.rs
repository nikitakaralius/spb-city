//! Кто где висит: верёвки и растяжки занимают места рядом с игроком и освобождают дальние.

use shared::js;
use shared::math::length2;

use super::art::SheetArt;
use super::mesh::ClothMesh;
use super::mounts::find_mount;
use super::parts::{Hanging, Installation, Mount, Pin, Sheet, TakenSpot};
use super::{Cloth, ClothFrame};
use crate::physics::loose::{PropTile, Spot, SpotKind};

/// Что висит на верёвке: рисунок, ширина, высота.
const LAUNDRY: [(SheetArt, f64, f64); 5] = [
    (SheetArt::BedSheet, 1.25, 1.2),
    (SheetArt::Shirt, 0.72, 0.72),
    (SheetArt::Jeans, 0.5, 0.95),
    (SheetArt::Towel, 0.5, 0.8),
    (SheetArt::Sock, 0.44, 0.42),
];

/// Расправляет полотно от угла `corner` вдоль `[x, z]` и вниз.
fn lay_out(sheet: &mut Sheet, corner: [f64; 3], [ux, uz]: [f64; 2], width: f64, height: f64) {
    sheet.column_spacing = width / (sheet.columns - 1) as f64;
    sheet.row_spacing = height / (sheet.rows - 1) as f64;
    let [x, y, z] = corner;
    for j in 0..sheet.rows {
        for i in 0..sheet.columns {
            let (along, down) = (sheet.column_spacing * i as f64, sheet.row_spacing * j as f64);
            sheet.rest[j * sheet.columns + i] = [(x + ux * along) as f32, (y - down) as f32, (z + uz * along) as f32];
        }
    }
    sheet.points.clone_from(&sheet.rest);
    sheet.previous.clone_from(&sheet.rest);
    sheet.pins.fill(Pin::Free);
}

fn hang_laundry(sheets: &mut [Sheet], [x, y]: [f64; 2], heading: f64, mesh: &mut ClothMesh) {
    let (sin, cos) = (js::sin(heading), js::cos(heading));
    let mut offset = -2.15;
    for (number, (sheet, (art, width, height))) in sheets.iter_mut().zip(LAUNDRY).enumerate() {
        lay_out(sheet, [x + sin * offset, 1.95, -(y + cos * offset)], [sin, -cos], width, height);
        for column in 0..sheet.columns {
            let is_corner = column == 0 || column == sheet.columns - 1;
            if number == 1 || number == 4 || is_corner || (number == 0 && column % 2 == 0) {
                sheet.pins[column] = Pin::Fixed;
            }
        }
        offset += width + 0.2;
        mesh.set_art(sheet, art, false);
    }
}

fn hang_banner(sheet: &mut Sheet, from: [f64; 2], to: [f64; 2], height: f64) {
    let span = length2(to[0] - from[0], to[1] - from[1]);
    let width = (span - 3.2).min(9.5);
    let direction = [(to[0] - from[0]) / span, (to[1] - from[1]) / span];
    let margin = (span - width) / 2.0;
    let corner = [from[0] + direction[0] * margin, height, -(from[1] + direction[1] * margin)];
    lay_out(sheet, corner, [direction[0], -direction[1]], width, width * 0.109);
    let last_row = (sheet.rows - 1) * sheet.columns;
    sheet.pins[..sheet.columns].fill(Pin::Fixed);
    sheet.pins[last_row] = Pin::Pulled;
    sheet.pins[last_row + sheet.columns - 1] = Pin::Pulled;
}

impl Installation {
    fn show(&mut self, is_shown: bool, mesh: &mut ClothMesh) {
        for sheet in &mut self.sheets {
            mesh.show(&mut sheet.part, is_shown);
        }
        for rod in &mut self.rods {
            mesh.show(&mut rod.part, is_shown);
        }
    }

    fn hang(&mut self, mount: Mount, seed: f64, is_winter: bool, mesh: &mut ClothMesh) {
        self.mount = Some(mount);
        self.show(true, mesh);
        match mount {
            Mount::Laundry { at, heading } => hang_laundry(&mut self.sheets, at, heading, mesh),
            Mount::Banner { from, to, height } => {
                hang_banner(&mut self.sheets[0], from, to, height);
                self.banner = if is_winter {
                    SheetArt::NewYearBanner
                } else if (seed * 53.0) % 1.0 < 0.5 {
                    SheetArt::WhiteNightsBanner
                } else {
                    SheetArt::WindBanner
                };
                self.is_mirrored = None;
            }
        }
    }
}

impl SpotKind {
    fn hanging(self) -> Option<Hanging> {
        match self {
            Self::Laundry => Some(Hanging::Laundry),
            Self::Banner => Some(Hanging::Banner),
            Self::Prop(_) => None,
        }
    }
}

impl Cloth {
    fn take_down_distant(&mut self, frame: &ClothFrame, is_season_changed: bool) {
        for installation in &mut self.installations {
            let Some(TakenSpot { tile, at: [x, y], .. }) = installation.spot else { continue };
            let (dx, dy) = (x - frame.player.x, y - frame.player.y);
            let is_laundry = installation.kind == Hanging::Laundry;
            if dx * dx + dy * dy > if is_laundry { 7200.0 } else { 12000.0 }
                || !frame.tiles.iter().any(|known| known.key() == tile)
                || (!frame.is_rich && !installation.is_lite)
                || is_season_changed
                || (is_laundry && frame.is_winter())
            {
                installation.spot = None;
                installation.show(false, &mut self.mesh);
            }
        }
    }

    fn take_spot(&mut self, frame: &ClothFrame, tile: &PropTile, index: usize, spot: &Spot, kind: Hanging) {
        let is_free = |slot: &&mut Installation| slot.kind == kind && slot.spot.is_none() && (frame.is_rich || slot.is_lite);
        let Some(installation) = self.installations.iter_mut().find(is_free) else { return };
        let mount = self.mounts.entry((tile.key(), index)).or_insert_with(|| find_mount(frame.street, kind, spot.at, spot.yaw));
        if let Some(mount) = *mount {
            installation.spot = Some(TakenSpot { tile: tile.key(), index, at: spot.at });
            installation.hang(mount, spot.seed, frame.is_winter(), &mut self.mesh);
        }
    }

    pub(super) fn rehang(&mut self, frame: &ClothFrame, is_season_changed: bool) {
        self.take_down_distant(frame, is_season_changed);
        self.mounts.retain(|(key, _), _| frame.tiles.iter().any(|tile| tile.key() == *key));
        for radius in [38.0, 72.0] {
            for tile in frame.tiles.iter().filter(|tile| tile.is_near([frame.player.x, frame.player.y], 340.0)) {
                for (index, spot) in tile.spots.iter().enumerate() {
                    let Some(kind) = spot.kind.hanging() else { continue };
                    if kind == Hanging::Laundry && frame.is_winter() {
                        continue;
                    }
                    let reach = if kind == Hanging::Banner { radius * 1.4 } else { radius };
                    let (dx, dy) = (spot.at[0] - frame.player.x, spot.at[1] - frame.player.y);
                    let is_taken = |taken: TakenSpot| taken.tile == tile.key() && taken.index == index;
                    if dx * dx + dy * dy <= reach * reach && !self.installations.iter().filter_map(|other| other.spot).any(is_taken) {
                        self.take_spot(frame, tile, index, spot, kind);
                    }
                }
            }
        }
    }
}
