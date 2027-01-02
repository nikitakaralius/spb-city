use std::iter::FusedIterator;

use shared::city::{CITY_MIN_X, CITY_MIN_Y, TILE_COLUMNS, TILE_COUNT, TILE_ROWS, TILE_SIZE};
use shared::js::{max, min};

/// Рамка вокруг точек: меньший угол и больший. У пустого списка рамка вывернута и не попадает ни в одну плитку.
pub fn bounds_of(points: impl IntoIterator<Item = [f64; 2]>) -> [f64; 4] {
    points.into_iter().fold([1e9, 1e9, -1e9, -1e9], |[x0, y0, x1, y1], [x, y]| [min(x0, x), min(y0, y), max(x1, x), max(y1, y)])
}

fn tiles_under([x0, y0, x1, y1]: [f64; 4], pad: f64) -> impl Iterator<Item = usize> {
    let first = |low: f64, origin: f64| max(0.0, ((low - pad - origin) / TILE_SIZE).floor()) as usize;
    let end = |high: f64, origin: f64, count: usize| {
        (min(count as f64 - 1.0, ((high + pad - origin) / TILE_SIZE).floor()) + 1.0).max(0.0) as usize
    };
    let columns = first(x0, CITY_MIN_X)..end(x1, CITY_MIN_X, TILE_COLUMNS);
    let rows = first(y0, CITY_MIN_Y)..end(y1, CITY_MIN_Y, TILE_ROWS);
    rows.flat_map(move |row| columns.clone().map(move |column| row * TILE_COLUMNS + column))
}

/// Какие номера лежат в каждой плитке, по возрастанию.
#[derive(Clone, Debug)]
pub struct TileIndex {
    starts: Vec<u32>,
    members: Vec<usize>,
}

impl TileIndex {
    /// `bounds`: рамка каждого предмета. Предмет попадает во все плитки, которых рамка с запасом `pad` касается.
    pub fn new(bounds: &[[f64; 4]], pad: f64) -> Self {
        let mut starts = vec![0u32; TILE_COUNT + 1];
        for &frame in bounds {
            for tile in tiles_under(frame, pad) {
                starts[tile + 1] += 1;
            }
        }
        for tile in 0..TILE_COUNT {
            starts[tile + 1] += starts[tile];
        }
        let mut members = vec![0; starts[TILE_COUNT] as usize];
        let mut cursors = starts.clone();
        for (number, &frame) in bounds.iter().enumerate() {
            for tile in tiles_under(frame, pad) {
                members[cursors[tile] as usize] = number;
                cursors[tile] += 1;
            }
        }
        Self { starts, members }
    }

    /// За краем города пусто.
    pub fn get(&self, tile: usize) -> &[usize] {
        if tile < TILE_COUNT { &self.members[self.starts[tile] as usize..self.starts[tile + 1] as usize] } else { &[] }
    }
}

/// Предметы города и указатель, в каких они плитках.
#[derive(Clone, Debug)]
pub struct Tiled<T> {
    pub items: Vec<T>,
    index: TileIndex,
}

impl<T> Tiled<T> {
    pub fn new<Points: IntoIterator<Item = [f64; 2]>>(items: Vec<T>, pad: f64, points: impl Fn(&T) -> Points) -> Self {
        let bounds: Vec<_> = items.iter().map(|item| bounds_of(points(item))).collect();
        Self { index: TileIndex::new(&bounds, pad), items }
    }

    pub fn in_tile(&self, tile: usize) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator + FusedIterator + Clone {
        self.index.get(tile).iter().map(|&number| &self.items[number])
    }
}
