use std::collections::HashMap;

use city::geometry::houses::{Dormer, RoofItem};
use city::tiles::{BuildingTile, Parapet, WaterStairs};
use shared::city::{TILE_SIZE, hash01};
use shared::js::{cos, fround, round, sin};

const CELL: f64 = 5.0;
/// Крыши выступают за край плитки.
const MARGIN: f64 = 30.0;
const CELLS_IN_ROW: i32 = ((TILE_SIZE + MARGIN * 2.0) / CELL) as i32;
/// Долей метра в одном шаге сетки.
const GRAIN: f64 = 20.0;
/// Круче этого не крыша, а стена.
const LEAST_NORMAL: u8 = 32;
/// Материал того, на чём не стоят.
const NOT_WALKABLE: i16 = 10;

/// Труба, надстройка или слуховое окно: коробка на крыше.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RoofBox {
    at: [f64; 2],
    angle: f64,
    half: [f64; 2],
    top: f64,
}

#[derive(Clone, Debug, Default)]
struct Cell {
    triangles: Vec<u32>,
    boxes: Vec<RoofBox>,
}

/// Плитка глазами игрока: парапеты, спуски к воде и крыши, по которым ходят.
#[derive(Clone, Debug, Default)]
pub struct TileShape {
    origin: [f64; 2],
    pub parapets: Vec<Parapet>,
    pub water_stairs: Vec<WaterStairs>,
    triangles: Vec<[[i16; 3]; 3]>,
    cells: HashMap<i32, Cell>,
}

fn cell_line(along: f64) -> i32 {
    ((along + MARGIN) / CELL).floor() as i32
}

/// Клетка по месту от угла плитки: x на восток, z на юг.
fn cell_at(x: f64, z: f64) -> i32 {
    cell_line(-z) * CELLS_IN_ROW + cell_line(x)
}

impl From<&Dormer> for RoofBox {
    fn from(&Dormer { at, angle, is_antenna }: &Dormer) -> Self {
        let ([x, y, z], angle) = (at.map(fround), fround(angle));
        if is_antenna {
            Self { at: [x, z], angle, half: [0.12; 2], top: y + 3.4 }
        } else {
            Self { at: [x - sin(angle) * 0.75, z - cos(angle) * 0.75], angle, half: [0.8, 0.9], top: y + 1.2 }
        }
    }
}

impl From<&RoofItem> for RoofBox {
    fn from(item: &RoofItem) -> Self {
        let ([x, y, z], packed) = (item.at.map(fround), fround(item.packed()));
        let kind = round(packed);
        let jitter = hash01(x * 9.0, z * 9.0);
        let [width, height, depth] = match kind as i32 {
            4 | 5 => [4.0 + jitter * 3.0, 2.4 + jitter, 3.2 + jitter * 2.0],
            1 => [1.9, 1.5 + jitter * 1.2, 0.7],
            ..=3 => [0.9, 1.5 + jitter * 1.2, 0.7],
            _ => [1.7, 1.3 + jitter * 0.5, 0.8],
        };
        let half = [width / 2.0 + 0.28, depth / 2.0 + 0.28];
        Self { at: [x, z], angle: (packed - kind) * 20.0, half, top: y + height * 1.08 }
    }
}

impl RoofBox {
    fn covers(&self, x: f64, z: f64) -> bool {
        let (dx, dz, cos, sin) = (x - self.at[0], z - self.at[1], cos(self.angle), sin(self.angle));
        (dx * cos - dz * sin).abs() < self.half[0] && (dx * sin + dz * cos).abs() < self.half[1]
    }
}

impl TileShape {
    pub fn new(tile: &BuildingTile) -> Self {
        let pair = |at: [f64; 2]| at.map(fround);
        let parapet = |parapet: &Parapet| Parapet {
            from: pair(parapet.from),
            to: pair(parapet.to),
            thickness: fround(parapet.thickness),
            height: fround(parapet.height),
            normal: pair(parapet.normal),
        };
        let mut shape = Self {
            origin: tile.origin,
            parapets: tile.parapets.iter().map(parapet).collect(),
            water_stairs: tile.water_stairs.iter().map(|stairs| WaterStairs { at: pair(stairs.at), normal: pair(stairs.normal) }).collect(),
            triangles: Vec::new(),
            cells: HashMap::new(),
        };
        shape.add_roofs(tile);
        for solid in tile.dormers.iter().map(RoofBox::from).chain(tile.roof_items.iter().map(RoofBox::from)) {
            shape.add_box(solid);
        }
        shape
    }

    fn add_roofs(&mut self, tile: &BuildingTile) {
        let Some(mesh) = &tile.mesh else { return };
        let start = tile.sizes.ground_details_end;
        for corners in mesh.indices[start..start + tile.building_index_count].as_chunks::<3>().0 {
            let [first, ..] = corners.map(|corner| corner as usize * 4);
            if mesh.normals[first + 1].unsigned_abs() < LEAST_NORMAL || mesh.positions[first + 3] == NOT_WALKABLE {
                continue;
            }
            self.add_triangle(corners.map(|corner| [0, 1, 2].map(|axis| mesh.positions[corner as usize * 4 + axis])));
        }
    }

    fn add_triangle(&mut self, triangle: [[i16; 3]; 3]) {
        let number = self.triangles.len() as u32;
        self.triangles.push(triangle);
        let span = |axis: usize| {
            let [a, b, c] = triangle.map(|corner| corner[axis]);
            [a.min(b).min(c), a.max(b).max(c)].map(|value| f64::from(value) / GRAIN)
        };
        let ([west, east], [north, south]) = (span(0), span(2));
        for row in cell_line(-south)..=cell_line(-north) {
            for column in cell_line(west)..=cell_line(east) {
                self.cells.entry(row * CELLS_IN_ROW + column).or_default().triangles.push(number);
            }
        }
    }

    fn add_box(&mut self, solid: RoofBox) {
        let home = cell_at(solid.at[0], solid.at[1]);
        for row in -1..2 {
            for column in -1..2 {
                self.cells.entry(home + row * CELLS_IN_ROW + column).or_default().boxes.push(solid);
            }
        }
    }

    /// Высота треугольника в точке от угла плитки, если точка в нём.
    fn height_in(&self, number: u32, x: f64, z: f64) -> Option<f64> {
        let [a, b, c] = self.triangles[number as usize].map(|corner| corner.map(f64::from));
        let [ax, az] = [a[0] / GRAIN, a[2] / GRAIN];
        let [abx, abz] = [b[0] / GRAIN - ax, b[2] / GRAIN - az];
        let [acx, acz] = [c[0] / GRAIN - ax, c[2] / GRAIN - az];
        let area = abx * acz - abz * acx;
        if area.abs() < 0.000001 {
            return None;
        }
        let u = ((x - ax) * acz - (z - az) * acx) / area;
        let v = ((z - az) * abx - (x - ax) * abz) / area;
        let is_inside = u >= -0.002 && v >= -0.002 && u + v <= 1.002;
        is_inside.then(|| (a[1] + (b[1] - a[1]) * u + (c[1] - a[1]) * v) / GRAIN)
    }

    /// Верх крыши вместе с трубами и окнами. Крыши нет: `None`.
    pub fn roof_height(&self, x: f64, y: f64) -> Option<f64> {
        let (x, z) = (x - self.origin[0], self.origin[1] - y);
        let cell = self.cells.get(&cell_at(x, z))?;
        let roofs = cell.triangles.iter().filter_map(|&number| self.height_in(number, x, z));
        let boxes = cell.boxes.iter().filter(|solid| solid.covers(x, z)).map(|solid| solid.top);
        roofs.chain(boxes).reduce(f64::max)
    }
}
