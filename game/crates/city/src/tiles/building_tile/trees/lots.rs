use shared::city::{Lot, TILE_SIZE, hash01};
use shared::js::{cos, int32, round, sin};
use shared::math::length2;

use super::Planting;

/// Вид площадки: детская.
const PLAYGROUND: u8 = 1;

impl Planting<'_> {
    /// Живая изгородь у размеченных площадок и кусты вдоль размеченных проездов.
    pub(super) fn plant_around_lots(&mut self) {
        let plan = self.plan;
        let lots: Vec<&Lot> = plan.lots.in_tile(self.tile).filter(|item| item.is_extra).map(|item| &item.lot).collect();
        let [left, bottom] = self.origin;
        self.plants.retain(|plant| {
            !lots.iter().any(|lot| {
                let (dx, dy) = (plant.x + left - lot.x, bottom - plant.z - lot.y);
                let (c, s) = (cos(lot.angle), sin(lot.angle));
                (dx * c + dy * s).abs() < lot.length / 2.0 + 0.8 && (dy * c - dx * s).abs() < lot.width / 2.0 + 0.8
            })
        });
        for lot in lots.into_iter().filter(|lot| lot.kind == PLAYGROUND) {
            let (c, s) = (cos(lot.angle), sin(lot.angle));
            let side = if hash01(round(lot.x), 7.0) < 0.5 { 1.0 } else { -1.0 };
            let mut along = -lot.length / 2.0;
            while along <= lot.length / 2.0 {
                if hash01(round(along * 4.0), round(lot.y)) > 0.2 {
                    let out = lot.width / 2.0 + 2.0;
                    self.plant_shrub([lot.x + c * along - s * side * out, lot.y + s * along + c * side * out]);
                }
                along += 1.7;
            }
        }
        for path in plan.paths.in_tile(self.tile).filter(|path| path.is_extra) {
            let points = path.points.as_chunks::<2>().0;
            let (from, to) = (points[0], points[3]);
            let span = length2(to[0] - from[0], to[1] - from[1]);
            let (dx, dy) = ((to[0] - from[0]) / span, (to[1] - from[1]) / span);
            if span <= 22.0 {
                continue;
            }
            for k in 0..6 {
                let roll = hash01(round(from[0]) + f64::from(k), round(from[1]));
                let along = span * (0.3 + 0.4 * roll);
                let offset = if k % 2 == 1 { 1.0 } else { -1.0 } * (3.0 + ((roll * 47.0) % 1.0) * 3.5);
                self.plant_shrub([from[0] + dx * along - dy * offset, from[1] + dy * along + dx * offset]);
            }
        }
    }

    /// Куст, если под ним и вокруг трава.
    fn plant_shrub(&mut self, [x, y]: [f64; 2]) {
        let [left, bottom] = self.origin;
        if x <= left || y <= bottom || x >= left + TILE_SIZE || y >= bottom + TILE_SIZE {
            return;
        }
        let cell = |v: f64| int32((v / TILE_SIZE) * 256.0);
        let is_grass = [[0.0, 0.0], [1.2, 1.2], [-1.2, -1.2], [1.2, -1.2], [-1.2, 1.2]].into_iter().all(|[dx, dy]| {
            let (column, row) = (cell(x + dx - left), 255 - cell(y + dy - bottom));
            let is_on_mask = (0..256).contains(&column) && (0..256).contains(&row);
            is_on_mask && self.mask[(row * 256 + column) as usize * 4] >= 200
        });
        if is_grass {
            let height = 1.5 + hash01(round(x * 3.0), round(y * 3.0)) * 0.9;
            self.plant([x, y], height, 0.075 + hash01(round(x), round(y)) * 0.05);
        }
    }
}
