//! Стены, столбы и машины вокруг кузова: куда из них вытолкнуть круг.

use shared::js;
use shared::math::clamp;

use super::standing::{CarId, ParkedSpot};

const MAX_WALLS: usize = 900;
const MAX_OBSTACLES: usize = 220;
pub const MAX_POSTS: usize = 1500;
const POST: f64 = 0.1;
const TOUCHING: f64 = 0.000001;

/// Чья машина мешает.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarOwner {
    Parked(ParkedSpot),
    /// Номер машины потока.
    Traffic(u32),
    Standing(CarId),
}

/// Во что упёрся круг.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hit {
    #[default]
    Nothing,
    Solid,
    /// Пусто: машина, которую не сдвинуть.
    Car(Option<CarOwner>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pressed {
    pub hit: Hit,
    /// Куда сдвинуть круг, чтобы он вышел.
    pub push: [f64; 2],
}

/// Круг, если `half_width` ноль, иначе коробка по курсу.
#[derive(Clone, Copy, Debug)]
struct Obstacle {
    x: f64,
    y: f64,
    sin: f64,
    cos: f64,
    half_length: f64,
    half_width: f64,
    hit: Hit,
}

/// Всё твёрдое рядом с машиной. Собирают заново на каждом шаге.
#[derive(Clone, Debug, Default)]
pub struct Contacts {
    /// Отрезки: x, y, x, y.
    walls: Vec<[f64; 4]>,
    posts: Vec<[f64; 2]>,
    obstacles: Vec<Obstacle>,
}

/// На сколько вынести круг, который задел коробку: вдоль неё и поперёк.
fn way_out(along: f64, across: f64, half_length: f64, half_width: f64, radius: f64) -> Option<[f64; 2]> {
    let away = [along - clamp(along, -half_length, half_length), across - clamp(across, -half_width, half_width)];
    let distance = (away[0] * away[0] + away[1] * away[1]).sqrt();
    if distance >= radius {
        return None;
    }
    let side = |value: f64| if value < 0.0 { -1.0 } else { 1.0 };
    Some(if distance > TOUCHING {
        away.map(|away| away * ((radius - distance) / distance))
    } else if half_width - across.abs() < half_length - along.abs() {
        [0.0, side(across) * (half_width - across.abs() + radius)]
    } else {
        [side(along) * (half_length - along.abs() + radius), 0.0]
    })
}

impl Contacts {
    pub fn clear(&mut self) {
        self.walls.clear();
        self.posts.clear();
        self.obstacles.clear();
    }

    pub fn are_walls_full(&self) -> bool {
        self.walls.len() >= MAX_WALLS
    }

    /// Перед вызовом проверяют `are_walls_full`.
    pub fn add_wall(&mut self, wall: [f64; 4]) {
        self.walls.push(wall);
    }

    /// Дерево или столб: точка радиусом десять сантиметров.
    pub fn add_post(&mut self, at: [f64; 2]) {
        if self.posts.len() < MAX_POSTS {
            self.posts.push(at);
        }
    }

    pub fn add_round(&mut self, [x, y]: [f64; 2], radius: f64) {
        self.add(Obstacle { x, y, sin: 0.0, cos: 1.0, half_length: radius, half_width: 0.0, hit: Hit::Solid });
    }

    /// Коробка: середина, курс, половины длины и ширины.
    pub fn add_box(&mut self, [x, y]: [f64; 2], heading: f64, [half_length, half_width]: [f64; 2], hit: Hit) {
        self.add(Obstacle { x, y, sin: js::sin(heading), cos: js::cos(heading), half_length, half_width, hit });
    }

    fn add(&mut self, obstacle: Obstacle) {
        if self.obstacles.len() < MAX_OBSTACLES {
            self.obstacles.push(obstacle);
        }
    }

    /// Выталкивает круг из стен, столбов и машин в два прохода.
    pub fn press(&self, x: f64, y: f64, radius: f64) -> Pressed {
        let mut at = [x, y];
        let mut hit = Hit::Nothing;
        for _ in 0..2 {
            let walls = self.leave_walls(&mut at, radius);
            let posts = self.leave_posts(&mut at, radius + POST);
            if walls || posts {
                hit = Hit::Solid;
            }
            let met = self.leave_obstacles(&mut at, radius);
            hit = met.unwrap_or(hit);
            if !walls && !posts && met.is_none() {
                break;
            }
        }
        Pressed { hit, push: [at[0] - x, at[1] - y] }
    }

    fn leave_walls(&self, at: &mut [f64; 2], radius: f64) -> bool {
        let mut is_pushed = false;
        for &[ax, ay, bx, by] in &self.walls {
            let (dx, dy) = (bx - ax, by - ay);
            let t = clamp(((at[0] - ax) * dx + (at[1] - ay) * dy) / (dx * dx + dy * dy + 1e-9), 0.0, 1.0);
            is_pushed |= leave_point(at, [at[0] - ax - dx * t, at[1] - ay - dy * t], radius);
        }
        is_pushed
    }

    fn leave_posts(&self, at: &mut [f64; 2], reach: f64) -> bool {
        let mut is_pushed = false;
        for &[x, y] in &self.posts {
            let away = [at[0] - x, at[1] - y];
            if away.iter().all(|away| away.abs() <= reach) {
                is_pushed |= leave_point(at, away, reach);
            }
        }
        is_pushed
    }

    /// Последнее, во что упёрлись.
    fn leave_obstacles(&self, at: &mut [f64; 2], radius: f64) -> Option<Hit> {
        let mut hit = None;
        for obstacle in &self.obstacles {
            let &Obstacle { x, y, sin, cos, half_length, half_width, .. } = obstacle;
            let [dx, dy] = [at[0] - x, at[1] - y];
            let reach = half_length + half_width + radius;
            if dx.abs() > reach || dy.abs() > reach {
                continue;
            }
            if half_width == 0.0 {
                if leave_point(at, [dx, dy], radius + half_length) {
                    hit = Some(Hit::Solid);
                }
                continue;
            }
            let (along, across) = (dx * sin + dy * cos, dx * cos - dy * sin);
            let Some([out, aside]) = way_out(along, across, half_length, half_width, radius) else { continue };
            at[0] += out * sin + aside * cos;
            at[1] += out * cos - aside * sin;
            hit = Some(obstacle.hit);
        }
        hit
    }
}

fn leave_point(at: &mut [f64; 2], [dx, dy]: [f64; 2], reach: f64) -> bool {
    let distance = (dx * dx + dy * dy).sqrt();
    if !(distance < reach && distance > TOUCHING) {
        return false;
    }
    at[0] += (dx / distance) * (reach - distance);
    at[1] += (dy / distance) * (reach - distance);
    true
}
