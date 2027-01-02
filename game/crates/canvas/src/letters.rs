use tiny_skia::{FillRule, IntRect, Mask, Path, Pixmap, PixmapPaint, PremultipliedColorU8, Transform};

use crate::style::Rgba;

/// Во сколько раз мельче точки картинки сетка, по которой считается край буквы.
const FINE: u32 = 2;

/// Заливает буквы цветом так, как их рисует Chrome на маке: светлые буквы по краю плотнее.
pub fn fill(pixels: &mut Pixmap, path: &Path, color: Rgba, paint: &PixmapPaint, clip: Option<&Mask>) {
    let Some(place) = place_on(pixels, path) else { return };
    let Some(ink) = ink(path, place, color) else { return };
    pixels.draw_pixmap(place.x(), place.y(), ink.as_ref(), paint, Transform::identity(), clip);
}

/// Прямоугольник букв на холсте, `None`, если они целиком за краем.
fn place_on(pixels: &Pixmap, path: &Path) -> Option<IntRect> {
    let bounds = path.bounds();
    let left = bounds.left().floor().max(0.0);
    let top = bounds.top().floor().max(0.0);
    let right = bounds.right().ceil().min(pixels.width() as f32);
    let bottom = bounds.bottom().ceil().min(pixels.height() as f32);
    IntRect::from_ltrb(left as i32, top as i32, right as i32, bottom as i32)
}

/// Насколько утолщается с каждой стороны буква такой высоты: замерено в Chrome на маке от 8 до 200 точек.
pub fn swell(size: f64) -> f64 {
    (size * 0.0057).min(0.3)
}

/// Плотность края по яркости цвета, замерена там же: Skia различает четыре ступени.
fn density(color: Rgba) -> f32 {
    match color.r * 0.2126 + color.g * 0.7152 + color.b * 0.0722 {
        ..0.25 => 1.0,
        ..0.5 => 1.27,
        ..0.75 => 1.6,
        _ => 1.98,
    }
}

fn ink(path: &Path, place: IntRect, color: Rgba) -> Option<Pixmap> {
    let mut fine = Mask::new(place.width() * FINE, place.height() * FINE)?;
    let zoom = Transform::from_translate(-place.x() as f32, -place.y() as f32).post_scale(FINE as f32, FINE as f32);
    fine.fill_path(path, FillRule::Winding, true, zoom);
    let density = density(color);
    let shades: Vec<f32> = (0..=255).map(|cover| (1.0 - libm::powf(1.0 - cover as f32 / 255.0, density)) * 255.0 * color.a).collect();
    let mut ink = Pixmap::new(place.width(), place.height())?;
    let row = (place.width() * FINE) as usize;
    let fine_steps = FINE as usize;
    for (i, pixel) in ink.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (i % place.width() as usize, i / place.width() as usize);
        let sum: u32 = (0..fine_steps)
            .map(|down| {
                let from = (y * fine_steps + down) * row + x * fine_steps;
                fine.data()[from..from + fine_steps].iter().map(|&cover| u32::from(cover)).sum::<u32>()
            })
            .sum();
        if sum > 0 {
            let cover = shades[(sum / (FINE * FINE)) as usize];
            let channel = |value: f32| (value * cover + 0.5) as u8;
            *pixel = PremultipliedColorU8::from_rgba(channel(color.r), channel(color.g), channel(color.b), (cover + 0.5) as u8)?;
        }
    }
    Some(ink)
}
