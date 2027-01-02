use crate::materials::MaterialOptions;
use crate::scene::Scene;
use crate::water::{Sea, SeaMap};
use canvas::Studio;
use gpu::scene::{Attribute, Geometry, PixelFormat, Pixels, Sampling, Texture, Uniforms};
use gpu::shaders::engine::page::shaders::{FAR_CITY_VERT, FAR_GROUND_FRAG};
use shared::city::{CITY_MIN_X, CITY_MIN_Y, City, TILE_COLUMNS, TILE_ROWS, TILE_SIZE};
use shared::js;
use shared::math::Vec4;

const WIDTH: usize = TILE_COLUMNS * 20;
const HEIGHT: usize = TILE_ROWS * 20;
/// Точек карты на метр.
const SCALE: f64 = 0.04;
const TOP: f64 = CITY_MIN_Y + TILE_ROWS as f64 * TILE_SIZE;

/// Карта города, где вода белая: одна точка на 25 метров. Строки с севера на юг.
#[derive(Clone, Debug, PartialEq)]
pub struct WaterMask(Vec<u8>);

impl WaterMask {
    pub fn new(studio: &Studio, city: &City) -> Self {
        let mut canvas = studio.canvas(WIDTH as u32, HEIGHT as u32);
        canvas.set_transform(SCALE, 0.0, 0.0, -SCALE, -CITY_MIN_X * SCALE, TOP * SCALE);
        canvas.set_fill_style("#f00");
        for shape in city.water.values() {
            canvas.begin_path();
            for polygon in shape {
                let mut points = polygon.outline.as_chunks::<2>().0.iter().map(|point| point.map(f64::from));
                if let Some([x, y]) = points.next() {
                    canvas.move_to(x, y);
                }
                points.for_each(|[x, y]| canvas.line_to(x, y));
                canvas.close_path();
            }
            canvas.fill_even_odd();
        }
        Self(canvas.image_data().data.iter().step_by(4).copied().collect())
    }

    pub fn pixels(&self) -> &[u8] {
        &self.0
    }

    /// Вода здесь или в двух точках карты отсюда. За западным краем карты залив.
    pub fn is_water(&self, x: f64, y: f64) -> bool {
        let (column, row) = (js::int32((x - CITY_MIN_X) * SCALE), js::int32((TOP - y) * SCALE));
        let is_white = |column: i32, row: i32| {
            let (Ok(column), Ok(row)) = (usize::try_from(column), usize::try_from(row)) else { return false };
            column < WIDTH && row < HEIGHT && self.0[row * WIDTH + column] > 127
        };
        [(0, 0), (2, 0), (-2, 0), (0, 2), (0, -2)].iter().any(|(right, down)| is_white(column + right, row + down)) || x < -9000.0
    }

    /// Простор и течение на этой воде.
    pub fn sea_map(&self, city: &City) -> SeaMap {
        let lines: Vec<&[f64]> = city.water_lines.iter().map(|line| line.points.as_slice()).collect();
        SeaMap::new(&self.0, WIDTH, &lines)
    }
}

/// Дальняя земля и вода за пределами построенных плиток. Заодно отдаёт карту течения воде и шейдерам.
pub fn add_far_ground(scene: &mut Scene, sea: &mut Sea, studio: &Studio, city: &City) -> WaterMask {
    const HALF_SIDE: f32 = 60000.0;
    const DEPTH: f32 = -0.4;
    let mask = WaterMask::new(studio, city);
    let linear = |width: usize, height: usize, format, pixels: &[u8]| {
        Texture::new(width as u32, height as u32, format, Pixels::Bytes(pixels.to_vec())).with_sampling(Sampling::LINEAR)
    };
    let map = mask.sea_map(city);
    let picture = scene.store.add_texture(linear(WIDTH / 2, HEIGHT / 2, PixelFormat::Rgba8, map.pixels()));
    scene.shared.sea.set(Some(picture));
    sea.map = Some(map);

    let picture = scene.store.add_texture(linear(WIDTH, HEIGHT, PixelFormat::R8, mask.pixels()));
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let places: Vec<f32> = corners.iter().flat_map(|[x, z]| [x * HALF_SIDE, DEPTH, z * HALF_SIDE]).collect();
    let ground = Geometry::new().with("position", Attribute::vertices(places, 3)).with_index(vec![0u16, 2, 1, 0, 3, 2]);
    let ground = scene.store.add_geometry(ground);
    let (width, height) = (TILE_COLUMNS as f64 * TILE_SIZE, TILE_ROWS as f64 * TILE_SIZE);
    let uniforms = Uniforms::new().with("uMask", Some(picture)).with("uMB", Vec4::new(CITY_MIN_X, TOP, width, height));
    let options = MaterialOptions { casts_shadow: false, is_reflected: false, ..MaterialOptions::default() };
    scene.add_mesh(ground, (FAR_CITY_VERT, FAR_GROUND_FRAG), &uniforms, &options);
    mask
}
