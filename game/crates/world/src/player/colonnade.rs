use shared::js::{cos, max, min, sin};
use shared::math::{clamp, length2};
use shared::motion::PlayerMode;
use std::f64::consts::PI;
use std::sync::OnceLock;

use super::{Moment, Player, along_look};

/// Барабан Исаакиевского собора.
pub const COLONNADE_CENTER: [f64; 2] = [-538.5, -552.3];
const COLUMNS: usize = 24;
const COLUMN_RING: f64 = 16.9;
const INNER: f64 = 14.0;
const OUTER: f64 = 18.86;
/// Ближе к колонне не подойти.
const COLUMN: f64 = 1.22;
const FLOOR: f64 = 45.0;
const EYES: f64 = 46.72;
const SUBSTEP: f64 = 0.2;

/// Где стоят колонны барабана.
pub fn colonnade_columns() -> &'static [[f64; 2]; COLUMNS] {
    static RING: OnceLock<[[f64; 2]; COLUMNS]> = OnceLock::new();
    RING.get_or_init(|| {
        std::array::from_fn(|column| {
            let angle = (column as f64 * 15.0 - 36.6) * PI / 180.0;
            [COLONNADE_CENTER[0] + cos(angle) * COLUMN_RING, COLONNADE_CENTER[1] - sin(angle) * COLUMN_RING]
        })
    })
}

/// Ставит на колоннаду лицом наружу.
pub(super) fn climb(player: &mut Player, yaw_degrees: f64) {
    let yaw = yaw_degrees * (PI / 180.0);
    player.mode = PlayerMode::Top;
    (player.x, player.y) = (COLONNADE_CENTER[0] + sin(yaw) * 18.5, COLONNADE_CENTER[1] + cos(yaw) * 18.5);
    (player.yaw, player.pitch) = (yaw, -0.06);
    player.ground = FLOOR;
    (player.eye_height, player.camera_height) = (EYES, EYES);
    player.rise = 0.0;
}

/// Шаг по кольцу с обходом колонн.
fn move_by(player: &mut Player, [dx, dy]: [f64; 2]) {
    let [center_x, center_y] = COLONNADE_CENTER;
    let steps = max(1.0, (length2(dx, dy) / SUBSTEP).ceil());
    for _ in 0..steps as usize {
        let (mut x, mut y) = (player.x + dx / steps - center_x, player.y + dy / steps - center_y);
        for _ in 0..2 {
            let distance = shared::js::or(length2(x, y), 1.0);
            let scale = clamp(distance, INNER, OUTER) / distance;
            (x, y) = (x * scale, y * scale);
            for column in colonnade_columns() {
                let (away_x, away_y) = (x + center_x - column[0], y + center_y - column[1]);
                let gap = length2(away_x, away_y);
                if gap < COLUMN && gap > 0.001 {
                    x += away_x / gap * (COLUMN - gap);
                    y += away_y / gap * (COLUMN - gap);
                }
            }
        }
        (player.x, player.y) = (x + center_x, y + center_y);
    }
}

/// Кадр на колоннаде: пол всегда на одной высоте.
pub(super) fn walk(player: &mut Player, moment: &Moment<'_>) {
    let (dt, input) = (moment.dt, moment.input);
    let speed = if input.is_fast { 5.0 } else { 2.0 } / max(1.0, length2(input.forward, input.side));
    let before = [player.x, player.y];
    move_by(player, along_look(player.yaw, input.forward, input.side).map(|part| part * (speed * dt)));
    let walked = length2(player.x - before[0], player.y - before[1]);
    player.bob_phase += walked * 1.75;
    player.eye_height = EYES;
    player.camera_height = EYES + sin(player.bob_phase).abs() * 0.04 * min(1.0, walked / dt / 2.0);
}
