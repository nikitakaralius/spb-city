//! Тень под нарисованным: размытая и подкрашенная прозрачность самой панели.

/// Тень, как `text-shadow` и `drop-shadow`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub down: f64,
    pub blur: f64,
    pub strength: f64,
}

impl Shadow {
    pub const TEXT: Self = Self { down: 1.0, blur: 4.0, strength: 0.7 };
    pub const PANEL: Self = Self { down: 8.0, blur: 30.0, strength: 0.35 };

    /// Насколько тень вылезает за панель.
    pub fn reach(&self) -> f64 {
        self.blur + self.down.abs()
    }
}

/// Умножает цвет на прозрачность: так картинка не темнеет по краям, когда её поворачивают.
pub fn premultiply(pixels: &mut [u8]) {
    for dot in pixels.as_chunks_mut::<4>().0 {
        let alpha = u32::from(dot[3]);
        for value in &mut dot[..3] {
            *value = ((u32::from(*value) * alpha + 127) / 255) as u8;
        }
    }
}

/// Размывает строки, а на выходе меняет их со столбцами: второй такой же проход возвращает всё на место.
fn blur_turned(from: &[f32], width: usize, radius: usize) -> Vec<f32> {
    let height = from.len() / width;
    let share = 1.0 / (radius * 2 + 1) as f32;
    let mut to = vec![0.0; from.len()];
    for (y, row) in from.chunks_exact(width).enumerate() {
        let mut sum: f32 = row[..radius.min(width)].iter().sum();
        for x in 0..width {
            sum += row.get(x + radius).copied().unwrap_or(0.0);
            to[x * height + y] = sum * share;
            sum -= if x >= radius { row[x - radius] } else { 0.0 };
        }
    }
    to
}

/// Подкладывает тень под точки, уже умноженные на прозрачность.
pub fn cast(pixels: &mut [u8], width: usize, shadow: &Shadow, ratio: f64) {
    let height = pixels.len() / 4 / width;
    let mut alpha: Vec<f32> = pixels.as_chunks::<4>().0.iter().map(|dot| f32::from(dot[3])).collect();
    // два прохода ящиком ширины, равной половине размытия, почти неотличимы от гауссова пятна
    let radius = (shadow.blur * ratio / 4.0).round().max(1.0) as usize;
    for _ in 0..2 {
        alpha = blur_turned(&blur_turned(&alpha, width, radius), height, radius);
    }
    let down = (shadow.down * ratio).round().max(0.0) as usize;
    for (at, dot) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let under = at.checked_sub(down * width).map_or(0.0, |from| alpha[from] * shadow.strength as f32);
        let seen = under * (1.0 - f32::from(dot[3]) / 255.0);
        dot[3] = (f32::from(dot[3]) + seen).round().min(255.0) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_lone_dot_leaves_darkness_below_and_keeps_dot() {
        // Arrange
        let (width, center) = (21, 10 * 21 + 10);
        let mut pixels = vec![0; width * width * 4];
        pixels[center * 4..center * 4 + 4].copy_from_slice(&[255, 200, 100, 255]);

        // Act
        cast(&mut pixels, width, &Shadow { down: 2.0, blur: 4.0, strength: 1.0 }, 1.0);

        // Assert
        let alpha = |at: usize| pixels[at * 4 + 3];
        assert_eq!(pixels[center * 4..center * 4 + 4], [255, 200, 100, 255]);
        assert!(alpha(center + 2 * width) > alpha(center - width));
        assert_eq!(pixels[(center + 2 * width) * 4..][..3], [0, 0, 0]);
    }
}
