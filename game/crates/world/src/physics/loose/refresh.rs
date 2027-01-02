//! Раздаёт предметы местам вокруг игрока и забирает их у дальних.

use shared::math::length2;

use super::groups::{GROUPS, PropKind, Season};
use super::stock::{PropStock, SpotState, UnitId};
use super::street::{PropTile, Spot, SpotKind, StreetFrame};

/// Слабым устройствам предметы видны ближе.
const LITE_SHARE: f64 = 0.75;

/// При каких условиях места раздавали в прошлый раз.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Scan {
    at: [f64; 2],
    is_winter: bool,
    is_rich: bool,
    /// Меняется, когда плитка приехала или уехала.
    tiles_mark: usize,
}

/// Третья коробка в ряду ложится сверху на две предыдущие.
fn stack_lift(spots: &[Spot], index: usize) -> f64 {
    let Some([first, second, top]) = index.checked_sub(2).map(|first| [spots[first], spots[first + 1], spots[index]]) else { return 0.0 };
    let are_boxes = [first, second, top].iter().all(|spot| spot.kind == SpotKind::Prop(PropKind::Cardboard));
    let middle = |axis: usize| (second.at[axis] + first.at[axis]) / 2.0 - top.at[axis];
    if are_boxes && length2(middle(0), middle(1)) < 0.05 { 0.4 } else { 0.0 }
}

fn share(is_rich: bool) -> f64 {
    if is_rich { 1.0 } else { LITE_SHARE }
}

impl PropStock {
    fn release_far(&mut self, frame: &StreetFrame, is_reset: bool) {
        for (group, spec) in GROUPS.iter().enumerate() {
            for index in 0..self.groups[group].len() {
                let unit = &self.groups[group][index];
                if !unit.is_present {
                    continue;
                }
                let place = self.physics.bodies[unit.bodies.start].place;
                let (dx, dy) = (place.x - frame.player.x, -place.z - frame.player.y);
                let distance_sq = dx * dx + dy * dy;
                let is_far = match spec.kind {
                    PropKind::Litter => distance_sq > 10000.0 || is_reset,
                    PropKind::Bag => distance_sq > 3600.0 || is_reset || frame.is_winter(),
                    _ => {
                        let keep = (spec.show_radius + 12.0) * share(frame.is_rich);
                        let is_tile_here = |(key, _)| frame.tiles.iter().any(|tile| tile.key() == key);
                        is_reset || distance_sq > keep * keep || !unit.spot.is_some_and(is_tile_here)
                    }
                };
                if is_far || (!frame.is_rich && !unit.is_lite) {
                    self.release((group, index));
                }
            }
        }
    }

    /// Свободный предмет той же чётности, что место: так соседние чередуют окраску.
    fn choose(&self, kind: PropKind, spot: usize, is_rich: bool) -> Option<UnitId> {
        let group = kind.group();
        let free = || self.groups[group].iter().enumerate().filter(|(_, unit)| !unit.is_present && (is_rich || unit.is_lite));
        let same = free().find(|(_, unit)| unit.variant % 2 == spot % 2);
        same.or_else(|| free().next()).map(|(index, _)| (group, index))
    }

    fn fill_spots(&mut self, tile: &PropTile, radius_share: f64, frame: &StreetFrame) {
        for (index, spot) in tile.spots.iter().enumerate() {
            let SpotKind::Prop(kind) = spot.kind else { continue };
            if kind == PropKind::Bag || self.tile_spots[&tile.key()][index] != SpotState::Empty {
                continue;
            }
            let spec = &GROUPS[kind.group()];
            let radius = spec.show_radius * radius_share * share(frame.is_rich);
            let (dx, dy) = (spot.at[0] - frame.player.x, spot.at[1] - frame.player.y);
            let is_off_season = spec.season == if frame.is_winter() { Season::Summer } else { Season::Winter };
            if dx * dx + dy * dy > radius * radius || is_off_season {
                continue;
            }
            if let Some(unit) = self.choose(kind, index, frame.is_rich)
                && self.place(unit, spot.at, spot.yaw, stack_lift(&tile.spots, index), frame.street, frame.water_state())
            {
                let unit = &mut self.groups[unit.0][unit.1];
                unit.spot = Some((tile.key(), index));
                let state = SpotState::Taken(unit.variant);
                self.tile_spots.entry(tile.key()).and_modify(|spots| spots[index] = state);
            }
        }
    }

    /// Когда места раздавать заново: новая точка обхода и сколько до прошлой.
    fn next_scan(last: Option<Scan>, frame: &StreetFrame) -> Option<(Scan, f64)> {
        let [x, y] = [frame.player.x, frame.player.y];
        let now = Scan {
            at: [x, y],
            is_winter: frame.is_winter(),
            is_rich: frame.is_rich,
            tiles_mark: frame.tiles.iter().map(|tile| tile.index + 1).sum(),
        };
        let moved = last.map_or(f64::INFINITY, |last| (x - last.at[0]).abs() + (y - last.at[1]).abs());
        let is_same = last.is_some_and(|last| Scan { at: now.at, ..last } == now);
        (moved >= 3.0 || !is_same).then_some((now, moved))
    }

    pub fn wants_refresh(last: Option<Scan>, frame: &StreetFrame) -> bool {
        Self::next_scan(last, frame).is_some()
    }

    /// Раздаёт места заново, если игрок отошёл или поменялись время года, настройка и плитки.
    pub fn refresh(&mut self, last: &mut Option<Scan>, frame: &StreetFrame) {
        if !frame.may_rescan {
            return;
        }
        let Some((now, moved)) = Self::next_scan(*last, frame) else { return };
        let [x, y] = now.at;
        let is_reset = moved > 200.0 || last.is_none_or(|last| last.is_winter != now.is_winter);
        *last = Some(now);
        self.release_far(frame, is_reset);
        self.tile_spots.retain(|key, _| frame.tiles.iter().any(|tile| tile.key() == *key));
        if frame.player.eyes > 60.0 {
            return;
        }
        for tile in frame.tiles {
            self.tile_spots.entry(tile.key()).or_insert_with(|| vec![SpotState::Empty; tile.spots.len()]);
        }
        for radius_share in [0.18, 0.42, 1.0] {
            for tile in frame.tiles.iter().filter(|tile| tile.is_near([x, y], 340.0)) {
                self.fill_spots(tile, radius_share, frame);
            }
        }
    }
}
