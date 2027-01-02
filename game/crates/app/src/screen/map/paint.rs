//! Рисует дома, воду и дороги города на холсте, как их видно на карте.

use canvas::Canvas;
use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, Road, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
use shared::js::{max, min};
use world::physics::ground::CityGround;

/// Сторона карты всего города в точках.
pub const MAP_WIDTH: f64 = 4096.0;
pub const PIXELS_PER_METER: f64 = MAP_WIDTH / (TILE_COLUMNS as f64 * TILE_SIZE);
pub const MAP_HEIGHT: f64 = TILE_ROWS as f64 * TILE_SIZE * PIXELS_PER_METER;

/// Этажи, которые висят над землёй: карте они не нужны, четверти метра.
const HANGING: u16 = 9;
/// Дальше от центра на карте всего города рисуется каждый второй дом.
const DENSE_CENTRE: f64 = 5000.0;

/// Цвета и ширина дорог на карте, дороги от дворов до проспектов.
#[derive(Debug)]
pub struct Palette {
    pub ground: &'static str,
    buildings: &'static str,
    /// Обводка домов, с ней видны и дворы.
    outline: Option<&'static str>,
    water: &'static str,
    roads: [(&'static str, f64); 4],
}

pub const CITY: Palette = Palette {
    ground: "#23262a",
    buildings: "#34383d",
    outline: None,
    water: "#41698a",
    roads: [("#5b5e62", 7.0), ("#8d8877", 11.0), ("#d8c9a0", 16.0), ("#d9a441", 22.0)],
};

/// Дома светлее улиц, а яркие цвета остаются меткам.
pub const BATTLE: Palette = Palette {
    ground: "#2a2e33",
    buildings: "#69717a",
    outline: Some("#1d2024"),
    water: "#1f4a63",
    roads: [("#3b4147", 5.0), ("#434a51", 8.0), ("#4c535b", 12.0), ("#4c535b", 16.0)],
};

/// Место города в точку карты всего города.
pub fn to_map([x, y]: [f64; 2]) -> [f64; 2] {
    [(x - CITY_MIN_X) * PIXELS_PER_METER, (CITY_MIN_Y + TILE_ROWS as f64 * TILE_SIZE - y) * PIXELS_PER_METER]
}

pub fn from_map([x, y]: [f64; 2]) -> [f64; 2] {
    [x / PIXELS_PER_METER + CITY_MIN_X, CITY_MIN_Y + TILE_ROWS as f64 * TILE_SIZE - y / PIXELS_PER_METER]
}

/// Плитки внутри прямоугольника: столбцы и строки от и до включительно.
#[derive(Clone, Copy, Debug)]
struct Tiles {
    columns: [f64; 2],
    rows: [f64; 2],
}

impl Tiles {
    fn around([x, y]: [f64; 2], half: f64) -> Self {
        let tile = |place: f64, start: f64| ((place - start) / TILE_SIZE).floor();
        Self {
            columns: [tile(x - half, CITY_MIN_X), tile(x + half, CITY_MIN_X)],
            rows: [tile(y - half, CITY_MIN_Y), tile(y + half, CITY_MIN_Y)],
        }
    }

    const fn wider(self) -> Self {
        let Self { columns: [left, right], rows: [low, high] } = self;
        Self { columns: [left - 1.0, right + 1.0], rows: [low - 1.0, high + 1.0] }
    }

    fn each(self, mut visit: impl FnMut(usize)) {
        let clip = |[from, to]: [f64; 2], count: usize| (max(0.0, from) as usize, min(count as f64 - 1.0, to));
        let (first_row, last_row) = clip(self.rows, TILE_ROWS);
        let (first_column, last_column) = clip(self.columns, TILE_COLUMNS);
        let mut row = first_row;
        while row as f64 <= last_row {
            let mut column = first_column;
            while column as f64 <= last_column {
                visit(row * TILE_COLUMNS + column);
                column += 1;
            }
            row += 1;
        }
    }
}

fn trace(canvas: &mut Canvas, mut points: impl Iterator<Item = [f64; 2]>) {
    if let Some([x, y]) = points.next() {
        canvas.move_to(x, y);
        points.for_each(|[x, y]| canvas.line_to(x, y));
    }
}

fn paint_houses(canvas: &mut Canvas, city: &City, tiles: Tiles, palette: &Palette, is_whole_city: bool) {
    let buildings = &city.buildings;
    canvas.set_fill_style(palette.buildings);
    canvas.begin_path();
    tiles.each(|tile| {
        for building in buildings.in_tile(Some(tile)) {
            let outline = buildings.outline_of(building);
            if !(is_whole_city && buildings.point(outline.start)[0].abs() > DENSE_CENTRE && building % 2 == 1) {
                trace(canvas, outline.map(|index| buildings.point(index)));
            }
        }
    });
    canvas.fill();
}

/// Дома с дворами и обводкой. Дом записан в одной плитке, а стоять может и в соседней.
fn paint_courtyard_houses(canvas: &mut Canvas, city: &City, tiles: Tiles, palette: &Palette, outline: &str) {
    let buildings = &city.buildings;
    canvas.set_fill_style(palette.buildings);
    canvas.set_stroke_style(outline);
    canvas.set_line_width(1.0);
    tiles.wider().each(|tile| {
        for building in buildings.in_tile(Some(tile)).filter(|&building| buildings.base_height_quarters[building] <= HANGING) {
            canvas.begin_path();
            for ring in buildings.rings_of(building) {
                trace(canvas, buildings.points_of_ring(ring).map(|index| buildings.point(index)));
                canvas.close_path();
            }
            canvas.fill_even_odd();
            canvas.stroke();
        }
    });
}

fn paint_water(canvas: &mut Canvas, city: &City, tiles: Tiles, palette: &Palette) {
    canvas.set_fill_style(palette.water);
    canvas.set_stroke_style(palette.water);
    canvas.set_line_width(2.0);
    tiles.each(|tile| {
        let Some(polygons) = city.water.get(&tile) else { return };
        canvas.begin_path();
        for polygon in polygons {
            trace(canvas, polygon.outline.as_chunks::<2>().0.iter().map(|point| [f64::from(point[0]), f64::from(point[1])]));
            canvas.close_path();
        }
        canvas.fill_even_odd();
        canvas.stroke();
    });
}

fn paint_roads<'a>(canvas: &mut Canvas, roads: impl Iterator<Item = &'a Road> + Clone, palette: &Palette) {
    for (class, (color, width)) in palette.roads.iter().enumerate().rev() {
        canvas.set_stroke_style(*color);
        canvas.set_line_width(*width);
        canvas.begin_path();
        for road in roads.clone().filter(|road| road.class as usize == class) {
            trace(canvas, (0..road.point_count()).map(|index| road.point(index)));
        }
        canvas.stroke();
    }
}

fn fill_ground(canvas: &mut Canvas, palette: &Palette) {
    let [width, height] = [canvas.width(), canvas.height()].map(f64::from);
    canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    canvas.set_fill_style(palette.ground);
    canvas.fill_rect(0.0, 0.0, width, height);
}

/// Весь город на холсте шириной [`MAP_WIDTH`].
pub fn paint_city(canvas: &mut Canvas, city: &City) {
    fill_ground(canvas, &CITY);
    let scale = f64::from(canvas.width()) / (TILE_COLUMNS as f64 * TILE_SIZE);
    let top = CITY_MIN_Y + TILE_ROWS as f64 * TILE_SIZE;
    canvas.set_transform(scale, 0.0, 0.0, -scale, -CITY_MIN_X * scale, top * scale);
    let tiles = Tiles { columns: [0.0, TILE_COLUMNS as f64 - 1.0], rows: [0.0, TILE_ROWS as f64 - 1.0] };
    paint_houses(canvas, city, tiles, &CITY, true);
    paint_water(canvas, city, tiles, &CITY);
    paint_roads(canvas, city.roads.iter(), &CITY);
    canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
}

/// Окрестности места: оно в середине холста, `scale` точек в метре, север сверху.
pub fn paint_around(canvas: &mut Canvas, ground: &CityGround, [x, y]: [f64; 2], scale: f64, palette: &Palette) {
    fill_ground(canvas, palette);
    let middle = f64::from(canvas.width()) / 2.0;
    canvas.set_transform(scale, 0.0, 0.0, -scale, middle - x * scale, middle + y * scale);
    let tiles = Tiles::around([x, y], middle / scale);
    match palette.outline {
        Some(outline) => paint_courtyard_houses(canvas, &ground.city, tiles, palette, outline),
        None => paint_houses(canvas, &ground.city, tiles, palette, false),
    }
    paint_water(canvas, &ground.city, tiles, palette);
    let mut roads: Vec<usize> = Vec::new();
    tiles.each(|tile| {
        let [column, row] = [tile % TILE_COLUMNS, tile / TILE_COLUMNS].map(|index| (index as f64 + 0.5) * TILE_SIZE);
        roads.extend_from_slice(ground.roads_at(CITY_MIN_X + column, CITY_MIN_Y + row));
    });
    roads.sort_unstable();
    roads.dedup();
    paint_roads(canvas, roads.iter().map(|&road| &ground.city.roads[road]), palette);
    canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
}
