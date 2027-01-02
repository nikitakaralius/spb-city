//! Имена памятников над городом: видны в полёте, с крыши и с колоннады.

use std::f64::consts::PI;

use shared::city::project_lon_lat;
use shared::js::{clamp, cos, round, sin};
use shared::math::{Vec3, length2, lerp};
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, WHITE};
use crate::screen::hud::label::Plate;
use crate::screen::layer::{Face, Place};
use crate::screen::source::{Literal, read};

const SOURCE: &str = include_str!("../../../../../../client/src/engine/page/ui/landmark-labels.ts");
const ISAAC: [f64; 2] = [-538.5, -552.3];
const INK: Ink = Ink::new(13.0, 600, WHITE);
/// Миллисекунды, за которые имя проявляется и гаснет.
const FADE: f64 = 250.0;
const ROW: f64 = 32.0;
const MOST_ROWS: usize = 7;

/// Памятник с подписью.
#[derive(Clone, Debug)]
struct Landmark {
    title: String,
    at: [f64; 2],
    top: f64,
    /// Ряд, в котором висит подпись: чем выше, тем больше.
    row: f64,
    opacity: f64,
    is_shown: bool,
    place: [f64; 2],
    text: String,
}

/// Ножка подписи своей длины.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stem(f64);

impl Face for Stem {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [1.0, self.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, 1.0, self.0), 0.0, "rgba(255,255,255,.85)");
    }
}

pub struct LandmarkLabels {
    landmarks: Vec<Landmark>,
    columns: Vec<[f64; 2]>,
    towers: Vec<[f64; 2]>,
    seen_at: f64,
}

impl Default for LandmarkLabels {
    fn default() -> Self {
        let number = |value: &Literal, isaac: f64| match value {
            Literal::Number(number) => *number,
            _ => isaac,
        };
        let read_one = |row: &Literal| {
            let row = row.list();
            let title = row[0].text().to_owned();
            let at = match title.as_str() {
                "Лахта Центр" => project_lon_lat(30.1781, 59.98703),
                "Медный всадник" => project_lon_lat(30.30223, 59.93641),
                _ => [number(&row[1], ISAAC[0]), number(&row[2], ISAAC[1])],
            };
            let top = row.get(4).map_or(0.0, Literal::number);
            Landmark { title, at, top, row: 0.0, opacity: 0.0, is_shown: false, place: [0.0; 2], text: String::new() }
        };
        let column = |index: i32| {
            let angle = (f64::from(index) * 15.0 - 36.6) * PI / 180.0;
            [ISAAC[0] + cos(angle) * 16.9, ISAAC[1] - sin(angle) * 16.9]
        };
        let (turn_cos, turn_sin) = (cos(0.6388), sin(0.6388));
        let tower =
            |[along, across]: [f64; 2]| [ISAAC[0] + along * turn_cos + across * turn_sin, ISAAC[1] + along * turn_sin - across * turn_cos];
        Self {
            landmarks: read(SOURCE, "landmarkLabels = (").list().iter().map(read_one).collect(),
            columns: (0..24).map(column).collect(),
            towers: [[25.0, 17.0], [25.0, -17.0], [-25.0, 17.0], [-25.0, -17.0]].map(tower).to_vec(),
            seen_at: 0.0,
        }
    }
}

fn distance_text(distance: f64) -> String {
    if distance < 950.0 {
        format!("{} м", round(distance / 50.0) * 50.0)
    } else {
        format!("{:.1} км", distance / 1000.0).replace('.', ",")
    }
}

impl LandmarkLabels {
    /// Не заслоняет ли памятник сам собор, если смотрят с его колоннады.
    fn is_hidden_by_cathedral(&self, title: &str, eye: [f64; 2], way: [f64; 2]) -> bool {
        let is_blocked = |[x, y]: [f64; 2], radius: f64| {
            let to = [x - eye[0], y - eye[1]];
            to[0] * way[0] + to[1] * way[1] > 0.0 && (to[0] * way[1] - to[1] * way[0]).abs() < radius
        };
        is_blocked(ISAAC, 13.5)
            || self.columns.iter().any(|&column| is_blocked(column, 0.85))
            || title != "Лахта Центр" && self.towers.iter().any(|&tower| is_blocked(tower, 4.9))
    }

    /// Какие памятники видны: номер, место на странице и расстояние, ближние первыми.
    fn visible(&self, page: [f64; 2], camera: &CameraMatrices, mode: PlayerMode) -> Vec<(usize, [f64; 2], f64)> {
        let eye = camera.world.position();
        let eye = [eye.x, -eye.z];
        let is_on_colonnade = mode == PlayerMode::Top;
        let mut visible = Vec::new();
        for (index, landmark) in self.landmarks.iter().enumerate() {
            let way = [landmark.at[0] - eye[0], landmark.at[1] - eye[1]];
            let distance = length2(way[0], way[1]);
            let clip = camera.to_clip(Vec3::new(landmark.at[0], landmark.top + 2.0, -landmark.at[1]));
            let [x, y] = [clip.x / clip.w, clip.y / clip.w];
            let is_in_sight = clip.w > 0.1 && x.abs() < 0.94 && y > -0.7 && y < 0.8;
            if !is_in_sight || distance <= 60.0 || distance >= 16000.0 || is_on_colonnade && distance < 150.0 {
                continue;
            }
            if is_on_colonnade && self.is_hidden_by_cathedral(&landmark.title, eye, way.map(|side| side / distance)) {
                continue;
            }
            let at = [(x + 1.0) * page[0] / 2.0, (1.0 - y) * page[1] / 2.0];
            if at[1] >= 30.0 {
                visible.push((index, at, distance));
            }
        }
        visible.sort_by(|a, b| a.2.total_cmp(&b.2));
        visible
    }

    /// Расставляет имена без наложений. `is_on`: игрок включил подписи.
    pub fn show(&mut self, desk: &mut Desk, camera: &CameraMatrices, mode: PlayerMode, is_on: bool) {
        let dt = clamp(desk.now - self.seen_at, 0.0, 100.0);
        self.seen_at = desk.now;
        let page = [desk.width(), desk.height()];
        let is_high = matches!(mode, PlayerMode::Top | PlayerMode::Fly | PlayerMode::Roof);
        let visible = if is_on && is_high { self.visible(page, camera, mode) } else { vec![] };
        let mut placed: Vec<[f64; 3]> = Vec::new();
        let mut shown = vec![false; self.landmarks.len()];
        for (index, [x, y], distance) in visible {
            let landmark = &mut self.landmarks[index];
            landmark.text = format!("{}, {}", landmark.title, distance_text(distance));
            let half = desk.ruler().width_of(&landmark.text, &INK) / 2.0 + 14.0;
            let height = |row: usize| y - 24.0 - row as f64 * ROW;
            let is_taken =
                |row: usize| placed.iter().any(|[at, width, middle]| (at - x).abs() < width + half && (middle - height(row)).abs() < 31.0);
            let mut row = 0;
            while row < MOST_ROWS && height(row + 1) > 14.0 && is_taken(row) {
                row += 1;
            }
            if is_taken(row) {
                continue;
            }
            placed.push([x, half, height(row)]);
            landmark.row = if landmark.is_shown { lerp(landmark.row, row as f64, 0.18) } else { row as f64 };
            landmark.place = [x, y];
            shown[index] = true;
        }
        for (index, landmark) in self.landmarks.iter_mut().enumerate() {
            landmark.is_shown = shown[index];
            let step = if landmark.is_shown { dt } else { -dt } / FADE;
            landmark.opacity = clamp(landmark.opacity + step, 0.0, 1.0);
            if landmark.opacity == 0.0 {
                continue;
            }
            let [x, y] = landmark.place;
            let lift = 12.0 + landmark.row * ROW;
            let half = desk.ruler().width_of(&landmark.text, &INK) / 2.0 + 14.0;
            desk.put_one("landmark-stem", index, Stem(round(lift)), Place::new(x - 0.5, y, [0.0, 1.0]).faded(landmark.opacity));
            let plate = Plate { text: landmark.text.clone(), ink: INK, ground: "rgba(18,21,25,.78)", padding: [9.0, 4.0], radius: 7.0 };
            let middle = clamp(x, half + 6.0, page[0] - half - 6.0);
            desk.put_one("landmark", index, plate, Place::new(middle, y - lift, [0.5, 1.0]).faded(landmark.opacity));
        }
    }
}
