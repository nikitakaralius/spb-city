use std::collections::{HashMap, VecDeque};
use std::f64::consts::PI;

use shared::js;
use shared::math::length2;

use super::street::{PlayerBody, Street};
use crate::physics::ground::WallSegment;
use crate::physics::rigid::{RigidBody, Wall};

const CELL_SIZE: f64 = 8.0;
const MAX_BODY_WALLS: usize = 14;
const REMEMBERED: usize = 14;

type Tile = Option<usize>;
/// Отрезки стен по клеткам 8 на 8 метров.
type WallGrid = HashMap<i64, Vec<[f64; 4]>>;

/// Стены плиток вокруг игрока, разложенные по клеткам. За кадр готовится не больше одной плитки.
#[derive(Clone, Debug, Default)]
pub struct WallGrids {
    ready: VecDeque<(Tile, WallGrid)>,
    job: Option<Tile>,
    wanted: Option<Tile>,
}

fn cell_key(x: f64, y: f64) -> i64 {
    (x / CELL_SIZE).floor() as i64 * 8191 + (y / CELL_SIZE).floor() as i64
}

fn build(walls: &[WallSegment]) -> WallGrid {
    let mut grid = WallGrid::new();
    for &WallSegment { from, to, .. } in walls {
        let steps = (length2(to[0] - from[0], to[1] - from[1]) / 6.0).ceil().max(1.0);
        let mut last = None;
        for k in 0..=steps as usize {
            let k = k as f64;
            let key = cell_key(from[0] + ((to[0] - from[0]) * k) / steps, from[1] + ((to[1] - from[1]) * k) / steps);
            if last.replace(key) != Some(key) {
                grid.entry(key).or_default().push([from[0], from[1], to[0], to[1]]);
            }
        }
    }
    grid
}

/// Добавляет телу стены из клеток вокруг него.
fn add_walls(body: &mut RigidBody, grid: &WallGrid) {
    let (x, y) = (body.place.x, -body.place.z);
    let reach = body.kind.bounding_radius + 0.7;
    let (column, row) = ((x / CELL_SIZE).floor() as i64, (y / CELL_SIZE).floor() as i64);
    let walls = &mut body.around.walls;
    for j in -1..2 {
        for i in -1..2 {
            for &[x0, y0, x1, y1] in grid.get(&((column + i) * 8191 + row + j)).into_iter().flatten() {
                if walls.len() >= MAX_BODY_WALLS {
                    break;
                }
                let is_far = x0.min(x1) > x + reach || x0.max(x1) < x - reach || y0.min(y1) > y + reach || y0.max(y1) < y - reach;
                let wall: Wall = [x0, -y0, x1, -y1];
                if !is_far && !walls.iter().any(|known| known[..3] == wall[..3]) {
                    walls.push(wall);
                }
            }
        }
    }
}

impl WallGrids {
    fn get(&self, tile: Tile) -> Option<&WallGrid> {
        self.ready.iter().find(|(known, _)| *known == tile).map(|(_, grid)| grid)
    }

    fn request(&mut self, tile: Tile) {
        if self.job.is_some() {
            self.wanted = Some(tile);
        } else {
            self.job = Some(tile);
        }
    }

    /// Готовит следующую плитку вокруг игрока.
    pub fn pump(&mut self, player: &PlayerBody, street: &dyn Street) {
        if self.job.is_none()
            && let Some(wanted) = self.wanted.take()
            && self.get(wanted).is_none()
        {
            self.job = Some(wanted);
        }
        if let Some(tile) = self.job.take() {
            let grid = build(street.walls(tile));
            if self.ready.len() > REMEMBERED {
                self.ready.pop_front();
            }
            match self.ready.iter_mut().find(|(known, _)| *known == tile) {
                Some(known) => known.1 = grid,
                None => self.ready.push_back((tile, grid)),
            }
            return;
        }
        for i in 0..9 {
            let radius = if i == 0 { 0.0 } else { 85.0 };
            let angle = (f64::from(i) * PI) / 4.0;
            let tile = street.tile_of(player.x + js::sin(angle) * radius, player.y + js::cos(angle) * radius);
            if self.get(tile).is_none() {
                self.job = Some(tile);
                return;
            }
        }
    }

    /// Собирает стены вокруг тела. false: своя плитка ещё не готова, тело останется без стен и спросит снова.
    pub fn collect(&mut self, body: &mut RigidBody, street: &dyn Street) -> bool {
        let (x, y) = (body.place.x, -body.place.z);
        let own = street.tile_of(x, y);
        body.around.walls.clear();
        let Some(grid) = self.get(own) else {
            self.request(own);
            body.survey_again();
            return false;
        };
        add_walls(body, grid);
        for [dx, dy] in [[60.0, 0.0], [-60.0, 0.0], [0.0, 60.0], [0.0, -60.0]] {
            let tile = street.tile_of(x + dx, y + dy);
            if tile != own
                && let Some(grid) = self.get(tile)
            {
                add_walls(body, grid);
            }
        }
        true
    }
}
