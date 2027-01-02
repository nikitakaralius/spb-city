//! Плёнка: оттенок, подъём теней и тон кадра.

/// Вид плёнки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilmLook {
    pub title: &'static str,
    pub gain: [f64; 3],
    pub lift: [f64; 3],
    /// насыщенность, контраст, зерно, виньетка
    pub tone: [f64; 4],
}

const fn film(title: &'static str, gain: [f64; 3], lift: [f64; 3], tone: [f64; 4]) -> FilmLook {
    FilmLook { title, gain, lift, tone }
}

pub const FILM_LOOKS: [FilmLook; 8] = [
    film("Без плёнки", [1., 1., 1.], [0., 0., 0.], [1., 1., 0., 0.]),
    film("Слайд", [1.05, 1., 0.94], [0., 0.004, 0.014], [1.24, 1.1, 0.12, 0.2]),
    film("Осень", [1.1, 0.99, 0.82], [0.022, 0.01, 0.], [0.92, 1.04, 0.25, 0.3]),
    film("Невский лёд", [0.9, 1., 1.12], [0., 0.012, 0.03], [0.78, 1.08, 0.12, 0.25]),
    film("Открытка", [1.08, 1., 0.86], [0.055, 0.045, 0.05], [0.72, 0.88, 0.35, 0.15]),
    film("Проявка", [0.94, 1.05, 0.93], [0., 0.018, 0.022], [0.86, 1.12, 0.3, 0.35]),
    film("Чёрно-белая", [1., 1., 1.], [0.01, 0.01, 0.01], [0., 1.14, 0.4, 0.3]),
    film("Нуар", [1.04, 1.04, 1.04], [0., 0., 0.], [0., 1.45, 0.6, 0.65]),
];

impl Default for FilmLook {
    fn default() -> Self {
        FILM_LOOKS[0]
    }
}

impl FilmLook {
    /// Плёнка по номеру из меню, незнакомый номер это без плёнки.
    pub fn of(index: usize) -> Self {
        FILM_LOOKS.get(index).copied().unwrap_or_default()
    }
}
