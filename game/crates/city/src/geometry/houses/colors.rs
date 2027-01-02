use shared::city::hash01;
use shared::geometry::Rgb;
use shared::people::pick_at;

use super::{House, OutlineMetrics};
use crate::geometry::wall_colors::{ACCENTS_BY_SERIES, BRICK_WALLS, LIGHT_WALLS, MIXED_WALLS, MUTED_WALLS, WALLS_BY_KIND, WARM_WALLS};

const SHEDS: &[Rgb] = &[[150.0, 140.0, 128.0], [130.0, 120.0, 112.0], [160.0, 150.0, 130.0], [120.0, 128.0, 130.0]];

/// Цвета стен у разновидностей стиля. `None`: у разновидности своих цветов нет.
pub fn variant_palette(style: u8, variant: u8) -> Option<&'static [Rgb]> {
    Some(match (style, variant) {
        (4, 1) => &[
            [214.0, 216.0, 216.0],
            [198.0, 200.0, 202.0],
            [226.0, 220.0, 208.0],
            [150.0, 156.0, 162.0],
            [128.0, 134.0, 142.0],
            [206.0, 192.0, 170.0],
        ],
        (4, 2) => &[
            [112.0, 118.0, 124.0],
            [150.0, 160.0, 168.0],
            [206.0, 208.0, 206.0],
            [186.0, 172.0, 154.0],
            [104.0, 106.0, 108.0],
            [216.0, 208.0, 196.0],
        ],
        (4, 3) => &[[222.0, 216.0, 204.0], [206.0, 208.0, 206.0], [196.0, 162.0, 126.0], [168.0, 172.0, 176.0], [214.0, 196.0, 160.0]],
        (5, 1) => BRICK_WALLS,
        (5, 2) => &[[206.0, 210.0, 212.0], [188.0, 198.0, 206.0], [222.0, 222.0, 216.0], [164.0, 182.0, 198.0], [204.0, 194.0, 174.0]],
        (5, 3) => LIGHT_WALLS,
        (7, 0) => SHEDS,
        (7, 1) => &[[150.0, 140.0, 128.0], [130.0, 120.0, 112.0], [160.0, 150.0, 130.0], [120.0, 128.0, 130.0], [146.0, 120.0, 108.0]],
        (7, 2) => &[[206.0, 198.0, 180.0], [190.0, 186.0, 176.0], [170.0, 112.0, 90.0]],
        (7, 3) => &[[200.0, 202.0, 200.0], [112.0, 122.0, 132.0], [140.0, 90.0, 80.0], [104.0, 122.0, 108.0]],
        (7, 5) => &[[214.0, 220.0, 220.0]],
        (9, 1) => &[
            [176.0, 150.0, 104.0],
            [126.0, 142.0, 124.0],
            [120.0, 136.0, 148.0],
            [140.0, 98.0, 66.0],
            [196.0, 176.0, 120.0],
            [92.0, 70.0, 54.0],
        ],
        (9, 2) => &[[220.0, 208.0, 184.0], [206.0, 182.0, 140.0], [226.0, 222.0, 212.0], [196.0, 190.0, 178.0]],
        (9, 3) => &[[156.0, 112.0, 94.0], [178.0, 136.0, 108.0], [206.0, 186.0, 150.0]],
        _ => return None,
    })
}

impl OutlineMetrics {
    /// Разновидность стиля по размеру дома, 0: разновидностей нет.
    pub fn style_variant(&self, style: u8, height: f64, roll: f64, center_distance: f64, is_low_only: bool) -> u8 {
        match style {
            4 if !is_low_only && ((self.area > 1800.0 && height < 17.0 && self.width > 9.0) || (self.area > 7000.0 && height < 25.0)) => 1,
            4 if height >= 12.0 || is_low_only => 2,
            4 => 3,
            5 => {
                let share = if center_distance > 7000.0 {
                    0.25
                } else if center_distance > 3500.0 {
                    0.5
                } else {
                    0.8
                };
                if roll < share {
                    1
                } else if self.area > 1500.0 && roll < 0.8 {
                    2
                } else {
                    3
                }
            }
            9 => 1 + (roll * 2.99) as u8,
            _ => 0,
        }
    }
}

impl House<'_> {
    /// Цвет стен: из карты, по серии и району или по стилю.
    pub fn wall_color(&self, style: u8, roll: f64, is_new_build: bool) -> Rgb {
        if let Some(color) = self.tagged_wall_color() {
            return color;
        }
        let kind = self.facade_kind();
        if kind == 0 {
            return style_color(style, roll, is_new_build);
        }
        let series = if kind == 7 { self.series() } else { 0 };
        let color = if series > 0 {
            let [x, y] = self.first_point().map(|v| (v / 150.0).floor());
            *pick_at(ACCENTS_BY_SERIES[usize::from(series)], hash01(x + f64::from(series) * 9.0, y))
        } else {
            let roll = if is_new_build || roll < 0.55 { self.district_roll(2.0) } else { (roll * 7.0) % 1.0 };
            *pick_at(WALLS_BY_KIND[usize::from(kind)], roll)
        };
        if is_new_build {
            return color;
        }
        let shade = if kind == 7 { 0.92 } else { 0.87 } + 0.1 * self.roll(8.0);
        color.map(|channel| (channel * shade).min(250.0))
    }
}

fn style_color(style: u8, roll: f64, is_new_build: bool) -> Rgb {
    const WORKSHOPS: &[Rgb] =
        &[[150.0, 140.0, 128.0], [130.0, 120.0, 112.0], [160.0, 150.0, 130.0], [120.0, 128.0, 130.0], [170.0, 120.0, 96.0]];
    const COTTAGES: &[Rgb] =
        &[[200.0, 180.0, 140.0], [160.0, 110.0, 80.0], [210.0, 200.0, 184.0], [140.0, 150.0, 130.0], [184.0, 150.0, 110.0]];
    match style {
        6 if is_new_build => [224.0, 216.0, 196.0],
        0 | 6 => *pick_at(WARM_WALLS, roll),
        1 => *pick_at(MUTED_WALLS, roll),
        2 => *pick_at(LIGHT_WALLS, roll),
        3 => *pick_at(MIXED_WALLS, roll),
        5 => *pick_at(&[BRICK_WALLS, LIGHT_WALLS].concat(), roll),
        7 => *pick_at(WORKSHOPS, roll),
        8 => *pick_at(BRICK_WALLS, roll),
        9 => *pick_at(COTTAGES, roll),
        _ => [150.0, 160.0, 168.0],
    }
}
