use super::Paint;
use crate::js;
use crate::random::Random;

pub const GOODS_COLORS: [&str; 8] = ["#7a3b2e", "#2f4b5e", "#b08d4a", "#4c5a3a", "#8c8577", "#5b2f45", "#c9bda0", "#33393f"];
pub const BLOSSOM_COLORS: [&str; 7] = ["#d8404a", "#f2c14e", "#f3f0ea", "#c46ac8", "#e88a3a", "#e86a9a", "#6a8ad8"];

/// Случай витрин: одно зерно даёт один рисунок.
#[derive(Clone, Debug)]
pub struct ShopArtRandom {
    seed: f64,
}

impl ShopArtRandom {
    pub const fn new(seed: f64) -> Self {
        Self { seed }
    }

    pub fn pick<'a, Item: ?Sized>(&mut self, list: &[&'a Item]) -> &'a Item {
        list[(self.unit() * list.len() as f64) as usize]
    }
}

impl Random for ShopArtRandom {
    fn unit(&mut self) -> f64 {
        const MODULUS: f64 = 2_147_483_647.0;
        self.seed = self.seed * 16807.0 % MODULUS;
        self.seed / MODULUS
    }
}

pub fn paint_rect(canvas: &mut impl Paint, color: &str, x: f64, y: f64, width: f64, height: f64) {
    canvas.set_fill_style(color);
    canvas.fill_rect(x, y, width, height);
}

pub fn paint_ellipse(canvas: &mut impl Paint, color: &str, x: f64, y: f64, radius_x: f64, radius_y: f64) {
    canvas.set_fill_style(color);
    canvas.begin_path();
    canvas.ellipse(x, y, radius_x, radius_y, 0.0, 0.0, 7.0);
    canvas.fill();
}

/// Шкаф с корешками книг.
pub fn paint_bookshelves(canvas: &mut impl Paint, random: &mut ShopArtRandom, [x, y]: [f64; 2], [width, height]: [f64; 2], shelves: u32) {
    paint_rect(canvas, "#4a2f1c", x, y, width, height);
    let shelf_height = height / f64::from(shelves);
    for shelf in 0..shelves {
        let shelf_y = y + f64::from(shelf) * shelf_height;
        paint_rect(canvas, "#1d120b", x + 2.0, shelf_y + 2.0, width - 4.0, shelf_height - 3.0);
        let mut book_x = x + 3.0;
        while book_x < x + width - 5.0 {
            let book_width = 2.0 + random.unit() * 3.0;
            let book_height = shelf_height * (0.55 + 0.3 * random.unit());
            if random.unit() < 0.88 {
                paint_rect(canvas, random.pick(&GOODS_COLORS), book_x, shelf_y + shelf_height - 1.0 - book_height, book_width, book_height);
            }
            book_x += book_width + 0.4;
        }
    }
}

pub fn paint_dress(canvas: &mut impl Paint, x: f64, y: f64, height: f64, color: &str) {
    canvas.set_fill_style(color);
    canvas.begin_path();
    canvas.add_outline(&[
        [x - height * 0.12, y],
        [x + height * 0.12, y],
        [x + height * 0.09, y + height * 0.35],
        [x + height * 0.24, y + height],
        [x - height * 0.24, y + height],
        [x - height * 0.09, y + height * 0.35],
    ]);
    canvas.fill();
}

pub fn paint_bouquet(canvas: &mut impl Paint, random: &mut ShopArtRandom, x: f64, y: f64, radius: f64, color: &str) {
    for blossom in 0..14 {
        let angle = random.unit() * 6.3;
        let distance = radius * random.unit().sqrt();
        let color = if blossom % 4 == 0 { "#4a7a3a" } else { color };
        let size = radius * 0.24;
        paint_ellipse(canvas, color, x + js::cos(angle) * distance, y + js::sin(angle) * distance * 0.8, size, size);
    }
}

fn paint_cafe_table(canvas: &mut impl Paint, x: f64) {
    paint_rect(canvas, "#5c3a1f", x - 22.0, 88.0, 44.0, 4.0);
    paint_rect(canvas, "#2a2a2a", x - 2.0, 90.0, 4.0, 36.0);
    paint_ellipse(canvas, "#f3f0ea", x - 8.0, 86.0, 5.0, 2.5);
    paint_ellipse(canvas, "#ffd9a0", x + 6.0, 82.0, 3.0, 5.0);
}

fn paint_seated_guest(canvas: &mut impl Paint, random: &mut ShopArtRandom, x: f64, shirt_color: &str, facing: f64) {
    paint_ellipse(canvas, "#b98a6a", x, 52.0, 7.0, 9.0);
    paint_ellipse(canvas, random.pick(&["#2a1d14", "#5a3a1f", "#c9a24a"]), x - facing, 46.0, 8.0, 6.0);
    canvas.set_fill_style(shirt_color);
    canvas.begin_path();
    canvas.round_rect(x - 11.0, 62.0, 22.0, 36.0, 7.0);
    canvas.fill();
    paint_rect(canvas, "#22252c", x - 9.0, 94.0, 18.0, 9.0);
    paint_rect(canvas, "#22252c", x + facing * 9.0 - 3.0, 100.0, 6.0, 26.0);
    paint_rect(canvas, "#5c3a1f", x - facing * 13.0 - 1.5, 70.0, 3.0, 56.0);
}

fn paint_cafe(canvas: &mut impl Paint, random: &mut ShopArtRandom, [left_shirt, right_shirt]: [&str; 2]) {
    paint_seated_guest(canvas, random, 26.0, left_shirt, 1.0);
    paint_seated_guest(canvas, random, 102.0, right_shirt, -1.0);
    paint_cafe_table(canvas, 64.0);
}

/// Что видно в витрине 128 на 128.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShopWindow {
    Books,
    Clothes,
    EveningCafe,
    DayCafe,
    Flowers,
    Counter,
    Fruit,
    GreenCafe,
}

impl ShopWindow {
    /// В порядке игры: по номеру в этом списке витрину и выбирают.
    pub const ALL: [Self; 8] =
        [Self::Books, Self::Clothes, Self::EveningCafe, Self::DayCafe, Self::Flowers, Self::Counter, Self::Fruit, Self::GreenCafe];

    pub fn paint(self, canvas: &mut impl Paint, random: &mut ShopArtRandom) {
        match self {
            Self::Books => {
                for shelf in 0..3 {
                    paint_rect(canvas, "#6b4527", 14.0, 72.0 + f64::from(shelf) * 18.0, 100.0, 3.0);
                }
                paint_bookshelves(canvas, random, [14.0, 60.0], [100.0, 66.0], 3);
            }
            Self::Clothes => {
                paint_rect(canvas, "#c9a54a", 10.0, 44.0, 108.0, 3.0);
                paint_rect(canvas, "#8a8a8a", 12.0, 44.0, 3.0, 82.0);
                paint_rect(canvas, "#8a8a8a", 113.0, 44.0, 3.0, 82.0);
                let colors = [GOODS_COLORS.as_slice(), &BLOSSOM_COLORS].concat();
                for hanger in 0..12 {
                    paint_dress(canvas, 20.0 + f64::from(hanger) * 8.0, 47.0, 50.0, random.pick(&colors));
                }
            }
            Self::EveningCafe => paint_cafe(canvas, random, ["#7c2f35", "#3b5168"]),
            Self::DayCafe => paint_cafe(canvas, random, ["#2a2d33", "#a8654a"]),
            Self::Flowers => {
                for pot in 0..3 {
                    let offset = pot as f64 * 36.0;
                    paint_rect(canvas, "#a5583a", 14.0 + offset, 98.0, 26.0, 28.0);
                    paint_bouquet(canvas, random, 27.0 + offset, 76.0, 22.0, BLOSSOM_COLORS[pot * 2]);
                }
            }
            Self::Counter => {
                paint_rect(canvas, "#8a5b32", 14.0, 84.0, 100.0, 5.0);
                paint_rect(canvas, "#5c3a1f", 20.0, 89.0, 88.0, 38.0);
                for item in 0..7 {
                    paint_ellipse(canvas, random.pick(&BLOSSOM_COLORS), 24.0 + f64::from(item) * 13.0, 77.0, 5.0, 7.0);
                }
            }
            Self::Fruit => {
                paint_rect(canvas, "#6b7a80", 10.0, 78.0, 108.0, 48.0);
                for fruit in 0..9 {
                    let color = random.pick(&["#d8404a", "#e88a3a", "#7aa03a", "#f2c14e"]);
                    paint_ellipse(canvas, color, 18.0 + f64::from(fruit) * 11.5, 74.0, 8.0, 8.0);
                }
            }
            Self::GreenCafe => paint_cafe(canvas, random, ["#40533c", "#c8bfae"]),
        }
    }
}
