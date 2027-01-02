//! Подписи памятников, когда смотришь сверху: что видно, на какой строке и сколько до него.

use city::landmarks::core_scene::LandmarkTag;
use shared::city::project_lon_lat;
use shared::js;
use shared::math::{Mat4, Vec4, length2};

/// Исаакиевский собор: с его колоннады смотрят на город.
pub const ISAAC_CENTER: [f64; 2] = [-538.5, -552.3];

const LABELS: [(&str, [f64; 2], f64); 25] = [
    ("Лахта Центр", [0.0, 0.0], 60.0),
    ("Петропавловский собор", [37.0, 1241.0], 60.0),
    ("Адмиралтейство", [-399.0, -176.0], 30.0),
    ("Спас на Крови", [728.0, 112.0], 45.0),
    ("Смольный собор", [4438.0, 1098.0], 60.0),
    ("Казанский собор", [489.0, -538.0], 40.0),
    ("Александровская колонна", [0.0, 0.0], 9.0),
    ("Троицкий собор", [-555.0, -2516.0], 50.0),
    ("Никольский собор", [-875.0, -1843.0], 45.0),
    ("Телебашня", [287.0, 4177.0], 50.0),
    ("Кунсткамера", [-644.0, 291.0], 40.0),
    ("Михайловский замок", [1167.0, 133.0], 60.0),
    ("«Газпром Арена»", [-5312.0, 3781.0], 200.0),
    ("Соборная мечеть", [455.0, 1792.0], 45.0),
    ("Биржа", [-624.0, 494.0], 50.0),
    ("Зимний дворец", [20.0, 125.0], 20.0),
    ("Медный всадник", [0.0, 0.0], 9.0),
    ("Памятник Николаю I", [-410.0, -774.0], 9.0),
    ("Башня Думы", [769.0, -484.0], 15.0),
    ("Владимирский собор", [1823.0, -1151.0], 30.0),
    ("Преображенский собор", [2046.0, 443.0], 40.0),
    ("Витебский вокзал", [716.0, -2113.0], 60.0),
    ("Академия художеств", [-1415.0, -190.0], 50.0),
    ("Мариинский театр", [-1081.0, -1487.0], 60.0),
    ("Исаакиевский собор", ISAAC_CENTER, 30.0),
];
const LAKHTA: usize = 0;

/// Памятник с подписью.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub title: &'static str,
    /// место памятника на карте
    pub at: [f64; 2],
    /// радиус самого памятника
    pub radius: f64,
    /// над чем висит подпись: x и z сцены и высота верхушки
    pub place: [f64; 2],
    pub top: f64,
    is_on: bool,
    smooth_row: f64,
}

/// Подпись на экране. Точки окна.
#[derive(Clone, Debug, PartialEq)]
pub struct ShownLabel {
    /// номер в `Labels::all`
    pub label: usize,
    pub text: String,
    /// куда указывает ножка
    pub at: [f64; 2],
    /// сдвиг таблички вбок, чтобы не вылезла за край
    pub shift: f64,
    /// длина ножки: на столько табличка выше точки
    pub stem: f64,
}

/// Что подписям надо знать о кадре.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LabelView {
    /// из сцены на экран: `Camera::to_screen`
    pub to_screen: Mat4,
    /// место камеры: x и z сцены
    pub eye: [f64; 2],
    /// ширина и высота окна
    pub window: [f64; 2],
    /// докуда сверху занято меню
    pub menu_bottom: f64,
    /// смотрят с колоннады Исаакия: её столбы закрывают вид
    pub is_on_colonnade: bool,
}

#[derive(Clone, Debug)]
pub struct Labels {
    pub all: Vec<Label>,
    drum_columns: Vec<[f64; 2]>,
    bell_towers: [[f64; 2]; 4],
}

struct Candidate {
    label: usize,
    at: [f64; 2],
    distance: f64,
}

struct PlacedLabel {
    x: f64,
    half_width: f64,
    y: f64,
}

impl Default for Labels {
    fn default() -> Self {
        let lon_lat_of = |title: &str| match title {
            "Лахта Центр" => Some([30.1781, 59.98703]),
            "Медный всадник" => Some([30.30223, 59.93641]),
            _ => None,
        };
        let label = |(title, at, radius): (&'static str, [f64; 2], f64)| {
            let at = lon_lat_of(title).map_or(at, |[lon, lat]| project_lon_lat(lon, lat));
            let top = match title {
                "Зимний дворец" => 26.0,
                "Башня Думы" => 46.0,
                _ => 0.0,
            };
            Label { title, at, radius, place: [at[0], -at[1]], top, is_on: false, smooth_row: 0.0 }
        };
        let [x, y] = ISAAC_CENTER;
        let drum_columns = (0..24).map(|column| {
            let angle = ((f64::from(column * 15) - 36.6) * std::f64::consts::PI) / 180.0;
            [x + js::cos(angle) * 16.9, y - js::sin(angle) * 16.9]
        });
        let (sin, cos) = (js::sin(0.6388), js::cos(0.6388));
        let tower = |[along, across]: [f64; 2]| [x + along * cos + across * sin, y + along * sin - across * cos];
        Self {
            all: LABELS.into_iter().map(label).collect(),
            drum_columns: drum_columns.collect(),
            bell_towers: [[25.0, 17.0], [25.0, -17.0], [-25.0, 17.0], [-25.0, -17.0]].map(tower),
        }
    }
}

impl Labels {
    /// Где строителю искать верхушки.
    pub fn tags(&self) -> Vec<LandmarkTag> {
        self.all
            .iter()
            .map(|label| LandmarkTag { x: label.at[0], y: label.at[1], radius: label.radius, lowest_top: label.top, top: None })
            .collect()
    }

    /// Поднимает подписи на верхушки, которые нашёл строитель.
    pub fn lift(&mut self, tags: &[LandmarkTag]) {
        for (label, tag) in self.all.iter_mut().zip(tags) {
            if let Some([x, height, z]) = tag.top.map(|top| top.map(f64::from)) {
                (label.place, label.top) = ([x, z], height);
            }
        }
    }

    /// Расставляет подписи без наложений, ближние первыми. `half_width`: половина ширины таблички с таким текстом.
    pub fn arrange(&mut self, view: &LabelView, mut half_width: impl FnMut(&str) -> f64) -> Vec<ShownLabel> {
        const ROWS: u32 = 7;
        const ROW_HEIGHT: f64 = 32.0;
        let mut candidates: Vec<Candidate> = (0..self.all.len()).filter_map(|label| self.find_on_screen(label, view)).collect();
        candidates.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        let was_on: Vec<bool> = self.all.iter_mut().map(|label| std::mem::take(&mut label.is_on)).collect();
        let mut placed: Vec<PlacedLabel> = Vec::new();
        let mut shown = Vec::new();
        for Candidate { label, at: [x, y], distance } in candidates {
            let text = format!("{}, {}", self.all[label].title, distance_text(distance));
            let half_width = half_width(&text);
            let height_of = |row: u32| y - 24.0 - f64::from(row) * ROW_HEIGHT;
            let is_taken = |row: u32| {
                let is_over =
                    |other: &PlacedLabel| (other.x - x).abs() < other.half_width + half_width && (other.y - height_of(row)).abs() < 31.0;
                placed.iter().any(is_over)
            };
            let mut row = 0;
            while row < ROWS && height_of(row + 1) > view.menu_bottom + 14.0 && is_taken(row) {
                row += 1;
            }
            if is_taken(row) {
                continue;
            }
            placed.push(PlacedLabel { x, half_width, y: height_of(row) });
            let goal = f64::from(row);
            let entry = &mut self.all[label];
            entry.smooth_row = if was_on[label] { shared::math::lerp(entry.smooth_row, goal, 0.18) } else { goal };
            entry.is_on = true;
            shown.push(ShownLabel {
                label,
                text,
                at: [x, y],
                shift: js::clamp(x, half_width + 6.0, view.window[0] - half_width - 6.0) - x,
                stem: 12.0 + entry.smooth_row * ROW_HEIGHT,
            });
        }
        shown
    }

    fn find_on_screen(&self, index: usize, view: &LabelView) -> Option<Candidate> {
        let label = &self.all[index];
        let [x, z] = label.place;
        let Vec4 { x: screen_x, y: screen_y, w, .. } = view.to_screen * Vec4::new(x, label.top + 2.0, z, 1.0);
        let (screen_x, screen_y) = (screen_x / w, screen_y / w);
        let (dx, dz) = (x - view.eye[0], z - view.eye[1]);
        let distance = length2(dx, dz);
        let is_in_view = w > 0.0 && screen_x.abs() < 0.94 && screen_y > -0.7 && screen_y < 0.8 && distance > 60.0 && distance < 16000.0;
        if !is_in_view || (view.is_on_colonnade && (distance < 150.0 || self.is_blocked(index, [dx / distance, dz / distance], view.eye))) {
            return None;
        }
        let at = [((screen_x + 1.0) * view.window[0]) / 2.0, ((1.0 - screen_y) * view.window[1]) / 2.0];
        (at[1] >= view.menu_bottom + 30.0).then_some(Candidate { label: index, at, distance })
    }

    /// Закрывают ли вид барабан собора, его столбы и колокольни.
    fn is_blocked(&self, label: usize, [x, z]: [f64; 2], eye: [f64; 2]) -> bool {
        let is_behind = |place: &[f64; 2], radius: f64| {
            let (dx, dz) = (place[0] - eye[0], -place[1] - eye[1]);
            dx * x + dz * z > 0.0 && (dx * z - dz * x).abs() < radius
        };
        is_behind(&ISAAC_CENTER, 13.5)
            || self.drum_columns.iter().any(|column| is_behind(column, 0.85))
            || (label != LAKHTA && self.bell_towers.iter().any(|tower| is_behind(tower, 4.9)))
    }
}

fn distance_text(distance: f64) -> String {
    if distance < 950.0 {
        format!("{} м", js::round(distance / 50.0) * 50.0)
    } else {
        format!("{} км", js::to_fixed(distance / 1000.0, 1).replace('.', ","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view_from_above(menu_bottom: f64) -> LabelView {
        let eye = shared::math::Vec3::new(0.0, 900.0, 2000.0);
        let world = Mat4::look_at(eye, shared::math::Vec3::ZERO, shared::math::Vec3::Y).with_position(eye);
        let projection = Mat4::perspective([-1.6, 1.6, 0.9, -0.9], 1.0, 30000.0, shared::math::Depth::Unit);
        LabelView {
            to_screen: projection * world.inverse(),
            eye: [0.0, 2000.0],
            window: [1600.0, 900.0],
            menu_bottom,
            is_on_colonnade: false,
        }
    }

    #[test]
    fn arrange_crowded_center_labels_do_not_overlap() {
        // Arrange
        let mut labels = Labels::default();
        let width = |text: &str| text.chars().count() as f64 * 4.0 + 5.0;

        // Act
        let shown = labels.arrange(&view_from_above(0.0), width);

        // Assert
        assert!(shown.len() > 8, "{shown:?}");
        for (index, a) in shown.iter().enumerate() {
            for b in &shown[index + 1..] {
                let is_apart =
                    (a.at[0] - b.at[0]).abs() >= width(&a.text) + width(&b.text) || (a.at[1] - a.stem - b.at[1] + b.stem).abs() >= 31.0;
                assert!(is_apart, "{} и {}", a.text, b.text);
            }
        }
    }

    #[test]
    fn arrange_from_colonnade_hides_what_drum_covers() {
        // Arrange
        let mut labels = Labels::default();
        let [x, y] = ISAAC_CENTER;
        let eye = [x, -y + 18.5];
        let place = shared::math::Vec3::new(eye[0], 45.0, eye[1]);
        let world = Mat4::look_at(place, place - shared::math::Vec3::Z, shared::math::Vec3::Y).with_position(place);
        let projection = Mat4::perspective([-1.6, 1.6, 0.9, -0.9], 1.0, 30000.0, shared::math::Depth::Unit);
        let mut view =
            LabelView { to_screen: projection * world.inverse(), eye, window: [1600.0, 900.0], menu_bottom: 0.0, is_on_colonnade: false };
        let open = labels.arrange(&view, |_| 1.0).len();
        view.is_on_colonnade = true;

        // Act
        let covered = labels.arrange(&view, |_| 1.0);

        // Assert
        assert!(covered.len() < open);
        assert!(covered.iter().all(|shown| shown.text != "Кунсткамера"));
    }

    #[test]
    fn distance_text_near_and_far_is_rounded() {
        // Arrange
        let distances = [60.0, 949.0, 950.0, 12345.0];

        // Act
        let texts = distances.map(distance_text);

        // Assert
        assert_eq!(texts, ["50 м", "950 м", "0,9 км", "12,3 км"]);
    }
}
