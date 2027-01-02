use std::collections::HashMap;

use super::WallSegment;

const ROW: f64 = 4.0;

/// Стены памятников. Первые приехавшие замкнуты в контуры, по ним видно, внутри ли точка.
#[derive(Default)]
pub struct LandmarkWalls {
    pub segments: Vec<WallSegment>,
    /// контуры памятников как приехали: вдоль них ночью светлеет земля
    pub contours: Vec<[f64; 4]>,
    outlines: HashMap<i32, Vec<WallSegment>>,
}

impl LandmarkWalls {
    pub(super) fn add(&mut self, segments: impl IntoIterator<Item = WallSegment>) {
        self.segments.extend(segments);
    }

    /// Контуры памятников, внутрь которых точка не должна попадать.
    pub fn set_outlines(&mut self, outlines: &[WallSegment]) {
        self.outlines.clear();
        self.contours = outlines.iter().map(|WallSegment { from, to, .. }| [from[0], from[1], to[0], to[1]]).collect();
        for segment in outlines.iter().filter(|segment| segment.from[1] != segment.to[1]) {
            let (low, high) = (segment.from[1].min(segment.to[1]), segment.from[1].max(segment.to[1]));
            for row in (low / ROW).floor() as i32..=(high / ROW).floor() as i32 {
                self.outlines.entry(row).or_default().push(*segment);
            }
        }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        let (mut right, mut left) = (0, 0);
        for WallSegment { from, to, .. } in self.outlines.get(&((y / ROW).floor() as i32)).into_iter().flatten() {
            let ends_above = to[1] > y;
            if (from[1] > y) == ends_above {
                continue;
            }
            let turn = if ends_above { 1 } else { -1 };
            if ((to[0] - from[0]) * (y - from[1])) / (to[1] - from[1]) + from[0] > x {
                right += turn;
            } else {
                left += turn;
            }
        }
        right != 0 && left != 0
    }
}
