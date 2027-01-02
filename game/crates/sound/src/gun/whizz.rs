use shared::js;

const HEARD: f64 = 2.5;

/// Прошла ли пуля мимо уха: 1 вплотную, 0 дальше двух с половиной метров или если она до игрока не долетела.
pub fn closeness_of(from: [f64; 3], to: [f64; 3], ear: [f64; 3]) -> f64 {
    let way = [0, 1, 2].map(|i: usize| to[i] - from[i]);
    let length = way.iter().fold(0.0, |sum, value| sum + value * value);
    let share = (0..3).fold(0.0, |sum, i| sum + way[i] * (ear[i] - from[i])) / length;
    if !(share > 0.05 && share < 1.0) {
        return 0.0;
    }
    let gap = js::hypot(&[0, 1, 2].map(|i: usize| from[i] + way[i] * share - ear[i]));
    js::max(0.0, 1.0 - gap / HEARD)
}
