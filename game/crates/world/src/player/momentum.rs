use shared::js::{hypot, max, min};

/// Толчок ногами с места, насколько он слабеет на каждый м/с и самый слабый, м/с².
const PUSH: [f64; 3] = [30.0, 3.0, 9.0];
const BRAKE: f64 = 22.0;
const TURN: f64 = 32.0;
/// Без опоры под ногами можно только немного подправить полёт.
const AIR: f64 = 7.0;
const SOFT_LANDING: f64 = 3.0;
const LANDING_COST: f64 = 0.04;
const MOST_LANDING_COST: f64 = 0.5;

/// Чем быстрее бежит, тем слабее каждый толчок.
fn push_at(speed: f64) -> f64 {
    let [standing, fading, least] = PUSH;
    max(least, standing - fading * speed)
}

fn towards([vx, vy]: [f64; 2], [dx, dy]: [f64; 2], share: f64) -> [f64; 2] {
    [vx + dx * share, vy + dy * share]
}

/// Скорость через `dt`: ноги отталкиваются, тормозят и поворачивают не сильнее, чем держит земля.
pub fn run(velocity: [f64; 2], wanted: [f64; 2], dt: f64) -> [f64; 2] {
    let speed = hypot(&velocity);
    let change = [wanted[0] - velocity[0], wanted[1] - velocity[1]];
    let size = hypot(&change);
    if size == 0.0 {
        return velocity;
    }
    let ahead = if speed == 0.0 { size } else { (change[0] * velocity[0] + change[1] * velocity[1]) / speed };
    let aside = max(0.0, size * size - ahead * ahead).sqrt();
    let hold = if ahead > 0.0 { push_at(speed) } else { BRAKE };
    let effort = hypot(&[ahead / hold, aside / TURN]);
    towards(velocity, change, min(1.0, dt / effort))
}

/// Скорость в прыжке: без клавиш летит как летел.
pub fn drift(velocity: [f64; 2], wanted: [f64; 2], dt: f64) -> [f64; 2] {
    let change = [wanted[0] - velocity[0], wanted[1] - velocity[1]];
    let size = hypot(&change);
    if hypot(&wanted) == 0.0 || size == 0.0 {
        return velocity;
    }
    towards(velocity, change, min(1.0, AIR * dt / size))
}

/// Какая доля скорости останется после удара о землю.
pub fn kept_after_landing(impact: f64) -> f64 {
    1.0 - min(MOST_LANDING_COST, max(0.0, impact - SOFT_LANDING) * LANDING_COST)
}
