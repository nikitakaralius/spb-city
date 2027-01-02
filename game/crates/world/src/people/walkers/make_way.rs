use shared::js::{cos, min, sin};
use shared::math::length2;

use crate::people::crowd::person::Person;
use crate::people::street::StreetWorld;

/// Мимо кого и как проходит пешеход.
#[derive(Clone, Copy, Debug)]
pub struct MakeWay {
    pub player: [f64; 2],
    /// Высота, на которой игрок стоит.
    pub player_height: f64,
    pub is_on_foot: bool,
    /// Пешеход идёт, а не стоит.
    pub is_walking: bool,
    pub dt: f64,
    /// Где пешеход был до шага: туда он отступит, если обойти нельзя.
    pub previous: Option<[f64; 2]>,
}

/// Пешеход обходит игрока и не толкает его. `is_on_bridge`: над водой идти можно.
pub fn make_way_for_player(person: &mut Person, world: &dyn StreetWorld, is_on_bridge: bool, way: MakeWay) {
    let [player_x, player_y] = way.player;
    let (dx, dy) = (person.x - player_x, person.y - player_y);
    if !way.is_on_foot || dx * dx + dy * dy > 7.3 || (person.z - way.player_height).abs() > 2.0 {
        return;
    }
    let is_free = |x: f64, y: f64| !world.is_inside_building(x, y) && (!world.is_water(x, y) || is_on_bridge);
    let (yaw_sin, yaw_cos) = (sin(person.heading()), cos(person.heading()));
    let ahead = -dx * yaw_sin - dy * yaw_cos;
    let sideways = dx * yaw_cos - dy * yaw_sin;
    if way.is_walking && ahead > -0.45 && sideways.abs() < 1.0 {
        if person.player_pass_side == 0.0 || sideways.abs() > 0.3 {
            person.player_pass_side = if sideways < 0.0 { -1.0 } else { 1.0 };
        }
        let mut is_stuck = true;
        for _ in 0..2 {
            let side = person.player_pass_side;
            let step = side * min(1.0 - side * sideways, way.dt * 2.6);
            let (x, y) = (person.x + yaw_cos * step, person.y - yaw_sin * step);
            if is_free(x + yaw_cos * side * 0.25, y - yaw_sin * side * 0.25) {
                (person.x, person.y) = (x, y);
                is_stuck = false;
                break;
            }
            person.player_pass_side = -side;
        }
        if let Some([x, y]) = way.previous.filter(|_| is_stuck && ahead > 0.0 && ahead < 1.1) {
            (person.x, person.y) = (x, y);
            person.speed = 0.0;
        }
    }
    let (away_x, away_y) = (person.x - player_x, person.y - player_y);
    let distance = length2(away_x, away_y);
    if distance < 0.55 {
        let push = min(0.55 - distance, way.dt * 4.0);
        let [x, y] = if distance > 0.01 { [away_x / distance, away_y / distance] } else { [yaw_cos, -yaw_sin] };
        let free = [[x, y], [-y, x], [y, -x]].into_iter().find(|[x, y]| is_free(person.x + x * (push + 0.2), person.y + y * (push + 0.2)));
        if let Some([x, y]) = free {
            person.x += x * push;
            person.y += y * push;
        }
    }
}
