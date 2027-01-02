//! Кабина: крыша, стёкла, стойки, дворники, зеркала.

use std::f64::consts::PI;

use shared::js::{max, min, pow, sin};
use shared::math::{clamp, lerp};

use super::car_body::{CarBody, SIDES};
use super::kit::{CHROME, CLADDING, Color, Detail, Finish, GLASS_SEAL, Point, Sheet, SuperEllipsoid, UNDERBODY, steps};

/// Окно: z переднего края внизу и вверху, z заднего внизу и вверху.
pub type Window = [f64; 4];

/// Кабина: точки парами z и y, остальное в метрах и долях.
#[derive(Clone, Copy, Debug)]
pub struct Cab {
    pub hood_base: [f64; 2],
    pub roof_front: [f64; 2],
    pub roof_rear: [f64; 2],
    pub trunk_base: [f64; 2],
    pub belt_half_width: f64,
    pub roof_half_width: f64,
    pub front_pillar: [f64; 2],
    pub rear_pillar: [f64; 2],
    /// Где сидит водитель и где крыша, их видно сквозь стекло.
    pub seat_z: f64,
    pub top: f64,
    pub interior: f64,
    pub side_rounding: f64,
    pub arc: f64,
    pub bow: f64,
    pub crown: f64,
    pub windshield_width: f64,
    pub rear_screen_width: f64,
    pub rear_glass: [f64; 2],
    /// Сзади глухая стенка.
    pub is_blind: bool,
    pub glass_bottom: f64,
    pub glass_top: f64,
    pub windows: &'static [Window],
    /// Окна для дальней модели.
    pub merged_windows: &'static [Window],
    /// Резиновые рамы, `None`: одна рама вокруг всех окон.
    pub window_frames: Option<&'static [Window]>,
    pub has_chrome: bool,
    pub wipers: [[f64; 2]; 2],
    pub mirror: Mirror,
    /// Вместо стёкол проёмы: так строится салон игрока.
    pub has_clear_panes: bool,
}

/// Наружное зеркало, место по умолчанию считается от кабины.
#[derive(Clone, Copy, Debug)]
pub struct Mirror {
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
    pub scale: f64,
    /// `None`: в цвет кузова.
    pub paint: Option<Color>,
}

impl Mirror {
    pub(super) const BASE: Self = Self { x: None, y: None, z: None, scale: 1.0, paint: None };
}

impl Cab {
    pub(super) const BASE: Self = Self {
        hood_base: [0.0; 2],
        roof_front: [0.0; 2],
        roof_rear: [0.0; 2],
        trunk_base: [0.0; 2],
        belt_half_width: 0.0,
        roof_half_width: 0.0,
        front_pillar: [0.2, 0.12],
        rear_pillar: [0.16, 0.12],
        seat_z: 0.0,
        top: 0.0,
        interior: 0.0,
        side_rounding: 0.03,
        arc: 0.035,
        bow: 0.02,
        crown: 0.045,
        windshield_width: 0.9,
        rear_screen_width: 0.87,
        rear_glass: [0.05, 0.96],
        is_blind: false,
        glass_bottom: 0.13,
        glass_top: 0.84,
        windows: &[],
        merged_windows: &[],
        window_frames: None,
        has_chrome: false,
        wipers: [[-0.62, 0.05], [-0.02, 0.72]],
        mirror: Mirror::BASE,
        has_clear_panes: false,
    };
}

/// Насколько рейка крыши ниже самой крыши.
const ROOF_DROP: f64 = 0.035;

/// Поверхности кабины: `along` от лобового стекла к заднему, `up` от окон к крыше.
#[derive(Clone, Copy, Debug)]
pub struct Cabin {
    cab: Cab,
    belt_height: f64,
}

/// Лобовое или заднее стекло.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Windshield,
    Rear,
}

impl Cabin {
    pub fn new(cab: Cab) -> Self {
        Self { cab, belt_height: (cab.hood_base[1] + cab.trunk_base[1]) / 2.0 - 0.05 }
    }

    pub fn center(&self) -> Point {
        [0.0, self.cab.hood_base[1] + 0.1, (self.cab.hood_base[0] + self.cab.trunk_base[0]) / 2.0]
    }

    pub fn glass(&self) -> Color {
        [(self.cab.seat_z + 3.0) / 6.0, self.cab.top / 3.0, self.cab.interior, 0.3]
    }

    fn rail(&self, along: f64) -> Point {
        let cab = &self.cab;
        [
            cab.roof_half_width,
            lerp(cab.roof_front[1], cab.roof_rear[1], along) - ROOF_DROP + cab.arc * (1.0 - pow(2.0 * along - 1.0, 2.0)),
            lerp(cab.roof_front[0] - cab.front_pillar[1], cab.roof_rear[0] + cab.rear_pillar[1], along),
        ]
    }

    /// Точка бока кабины.
    pub fn side(&self, along: f64, up: f64) -> Point {
        let cab = &self.cab;
        let rail = self.rail(along);
        let base_z = lerp(cab.hood_base[0] - cab.front_pillar[0], cab.trunk_base[0] + cab.rear_pillar[0], along);
        let base_y = lerp(min(cab.hood_base[1], self.belt_height + 0.05), min(cab.trunk_base[1], self.belt_height + 0.08), along) - 0.03;
        let top_round = max(0.0, up - 0.84) / 0.16;
        [
            lerp(cab.belt_half_width, rail[0], up) + cab.bow * sin(up * PI) - cab.side_rounding * top_round * top_round,
            lerp(base_y, rail[1], up),
            lerp(base_z, rail[2], up),
        ]
    }

    /// Точка стекла: x от -1 до 1, t снизу вверх.
    pub fn screen(&self, screen: Screen, x: f64, t: f64) -> Point {
        let (along, lower, upper) = match screen {
            Screen::Windshield => (0.0, self.cab.hood_base, self.cab.roof_front),
            Screen::Rear => (1.0, self.cab.trunk_base, self.cab.roof_rear),
        };
        let edge = self.side(along, t);
        let y = lerp(lower[1], upper[1], t);
        let z = lerp(lower[0], upper[0], t);
        let x2 = x * x;
        [x * edge[0], lerp(y, edge[1], x2), lerp(z, edge[2], x2)]
    }

    /// Какой доле длины кабины отвечает z на этой высоте.
    pub fn along_for(&self, z: f64, up: f64) -> f64 {
        let (front, rear) = (self.side(0.0, up)[2], self.side(1.0, up)[2]);
        clamp((z - front) / (rear - front), 0.0, 1.0)
    }

    pub fn roof_y(&self, z: f64) -> f64 {
        let along = clamp((self.cab.roof_front[0] - z) / (self.cab.roof_front[0] - self.cab.roof_rear[0]), 0.0, 1.0);
        self.rail(along)[1] + ROOF_DROP + self.cab.crown * (4.0 * along * (1.0 - along)).sqrt()
    }
}

/// Полоса стекла или рамы вдоль бока: низ, верх, толщина и число шагов.
struct Glazing {
    finish: Finish,
    from: f64,
    to: f64,
    inflate: f64,
    segments: u32,
}

impl CarBody {
    pub(super) fn add_cabin(&mut self) {
        let cab = self.shape.spec.cab;
        self.add_screen(Screen::Windshield, cab.windshield_width, [0.0, 0.965], false);
        self.add_screen(Screen::Rear, cab.rear_screen_width, cab.rear_glass, cab.is_blind);
        let detail = self.detail();
        let side_rows = detail.pick(steps(0.0, 1.0, 10), steps(0.0, 1.0, 6), vec![0.0, 1.0]);
        if !cab.has_clear_panes {
            for side in SIDES {
                self.add_cabin_side(side, &side_rows, self.pillar_rows(&[0.0, 0.86, 1.0]));
            }
        }
        self.add_roof();
        if cab.has_clear_panes {
            self.add_open_sides(&side_rows);
        }
        self.add_windows();
        if !detail.is_low() {
            self.add_cowl_and_wipers();
        }
        self.add_mirrors();
    }

    fn pillar_rows(&self, low: &'static [f64]) -> &'static [f64] {
        self.detail().pick(&[0.0, 0.2, 0.4, 0.6, 0.8, 0.86, 0.92, 0.97, 1.0], &[0.0, 0.4, 0.84, 0.93, 1.0], low)
    }

    fn cabin_sheet<'a>(&self, us: &'a [f64], vs: &'a [f64], finish: Finish) -> Sheet<'a> {
        Sheet { us, vs, finish, center: self.cabin.center(), inflate: 0.0 }
    }

    fn add_cabin_side(&mut self, side: f64, along: &[f64], rows: &[f64]) {
        let cabin = self.cabin;
        let sheet = self.cabin_sheet(along, rows, self.paint().into());
        self.model.sheet(sheet, |along, up| {
            let [x, y, z] = cabin.side(along, up);
            [side * x, y, z]
        });
    }

    fn add_screen(&mut self, screen: Screen, glass_width: f64, [bottom, top]: [f64; 2], is_blind: bool) {
        let detail = self.detail();
        let cabin = self.cabin;
        let surface = |x: f64, t: f64| cabin.screen(screen, x, t);
        let paint = Finish::Plain(self.paint());
        let pillar_rows = self.pillar_rows(&[0.0, 1.0]);
        let columns = |half: f64| detail.pick(steps(-half, half, 8), steps(-half, half, 4), vec![-half, 0.0, half]);
        if is_blind {
            self.model.sheet(self.cabin_sheet(&columns(1.0), pillar_rows, paint), surface);
            return;
        }
        let rows = detail.pick(steps(0.0, 1.0, 4), vec![0.0, 0.5, 1.0], vec![0.0, 1.0]);
        let rows: Vec<f64> = rows.into_iter().map(|t| lerp(bottom, top, t)).collect();
        let glass_columns = columns(glass_width);
        self.model.sheet(self.cabin_sheet(&glass_columns, &rows, cabin.glass().into()), surface);
        for side in SIDES {
            let (inner, outer) = (glass_width * side, side);
            let middle = ((glass_width + 1.0) / 2.0) * side;
            let columns = if detail == Detail::Full { vec![inner, middle, outer] } else { vec![inner, outer] };
            self.model.sheet(self.cabin_sheet(&columns, pillar_rows, paint), surface);
        }
        let upper = if screen == Screen::Windshield { GLASS_SEAL.into() } else { paint };
        for (from, to, finish) in [(top, 1.0, upper), (0.0, bottom, paint)] {
            if to > from + 0.001 {
                self.model.sheet(self.cabin_sheet(&glass_columns, &[from, to], finish), surface);
            }
        }
        if detail.is_low() {
            return;
        }
        let seals = [
            ([glass_width + 0.004, glass_width - 0.03], [bottom, top]),
            ([-(glass_width + 0.004), -(glass_width - 0.03)], [bottom, top]),
            ([-glass_width, glass_width], [bottom, bottom + 0.05]),
            ([-glass_width, glass_width], [top - 0.045, top]),
        ];
        for ([x0, x1], [t0, t1]) in seals {
            let columns = if (x1 - x0).abs() > 0.2 { glass_columns.clone() } else { vec![x0, x1] };
            let rows = if detail == Detail::Full { steps(t0, t1, if t1 - t0 > 0.5 { 4 } else { 1 }) } else { vec![t0, t1] };
            let sheet = Sheet { inflate: 0.003, ..self.cabin_sheet(&columns, &rows, GLASS_SEAL.into()) };
            self.model.sheet(sheet, surface);
        }
    }

    fn add_roof(&mut self) {
        let detail = self.detail();
        let cabin = self.cabin;
        let crown = cabin.cab.crown;
        let columns: &[f64] = detail.pick(
            &[-1.0, -0.97, -0.9, -0.78, -0.55, -0.28, 0.0, 0.28, 0.55, 0.78, 0.9, 0.97, 1.0],
            &[-1.0, -0.93, -0.75, -0.4, 0.0, 0.4, 0.75, 0.93, 1.0],
            &[-1.0, -0.7, 0.0, 0.7, 1.0],
        );
        let sheet = Sheet {
            us: columns,
            vs: &detail.pick(steps(0.0, 1.0, 10), steps(0.0, 1.0, 6), vec![0.0, 0.5, 1.0]),
            finish: self.paint().into(),
            center: [0.0, cabin.cab.hood_base[1], cabin.center()[2]],
            inflate: 0.0,
        };
        self.model.sheet(sheet, |x, along| {
            let edge = cabin.side(along, 1.0);
            let bell = 4.0 * along * (1.0 - along);
            let rise = (ROOF_DROP + crown * max(0.0, bell).sqrt()) * (1.0 - pow(x.abs(), 2.0 + 0.8 * bell));
            let z = lerp(cabin.screen(Screen::Windshield, x, 1.0)[2], cabin.screen(Screen::Rear, x, 1.0)[2], along);
            [x * edge[0], edge[1] + rise, z]
        });
    }

    /// Двери с проёмами вместо стёкол: низ, верх и стойки между окнами.
    fn add_open_sides(&mut self, side_rows: &[f64]) {
        let (cab, cabin) = (self.cabin.cab, self.cabin);
        for [bottom, top] in [[0.0, cab.glass_bottom], [cab.glass_top, 1.0]] {
            for side in [-1.0, 1.0] {
                self.add_cabin_side(side, side_rows, &steps(bottom, top, 3));
            }
        }
        let edge = |along: f64| [cabin.side(along, cab.glass_bottom)[2], cabin.side(along, cab.glass_top)[2]];
        let pillar = |finish| Glazing { finish, from: cab.glass_bottom, to: cab.glass_top, inflate: 0.0, segments: 2 };
        let mut last = edge(0.0);
        for &[front_low, front_high, rear_low, rear_high] in cab.windows {
            self.add_window([last[0], last[1], front_low, front_high], pillar(GLASS_SEAL.into()));
            last = [rear_low, rear_high];
        }
        let rear = edge(1.0);
        self.add_window([last[0], last[1], rear[0], rear[1]], pillar(self.paint().into()));
    }

    fn add_window(&mut self, [front_low, front_high, rear_low, rear_high]: Window, glazing: Glazing) {
        let Glazing { finish, from, to, inflate, segments } = glazing;
        let cabin = self.cabin;
        let (bottom, top) = (cabin.cab.glass_bottom, cabin.cab.glass_top);
        let edge = |low: f64, high: f64, up: f64| lerp(low, high, clamp((up - bottom) / (top - bottom), -0.2, 1.2));
        let rows = match self.detail() {
            Detail::Low => vec![from, to],
            Detail::Medium => vec![from, (from + to) / 2.0, to],
            Detail::Full => {
                let mut rows = steps(from, to, 5);
                (rows[0], rows[5]) = (from, to);
                rows
            }
        };
        for side in SIDES {
            let columns = steps(0.0, 1.0, segments);
            let sheet = Sheet { inflate, ..self.cabin_sheet(&columns, &rows, finish) };
            self.model.sheet(sheet, |u, up| {
                let z = lerp(edge(front_low, front_high, up), edge(rear_low, rear_high, up), u);
                let point = cabin.side(cabin.along_for(z, up), up);
                [side * point[0], point[1], z]
            });
        }
    }

    fn add_windows(&mut self) {
        let cab = self.cabin.cab;
        let detail = self.detail();
        let glass = Finish::Plain(self.cabin.glass());
        let (bottom, top) = (cab.glass_bottom, cab.glass_top);
        let (Some(first), Some(last)) = (cab.windows.first(), cab.windows.last()) else { return };
        if detail.is_low() {
            let whole = [[first[0], first[1], last[2], last[3]]];
            for &window in if cab.merged_windows.is_empty() { &whole } else { cab.merged_windows } {
                self.add_window(window, Glazing { finish: glass, from: bottom, to: top, inflate: 0.012, segments: 1 });
            }
            return;
        }
        const FRAME: f64 = 0.022;
        let segments = detail.pick(8, 4, 1);
        if !cab.has_clear_panes {
            let around = [first[0] + FRAME * 1.5, first[1] + FRAME * 1.6, last[2] - FRAME, last[3] - FRAME];
            for &frame in cab.window_frames.unwrap_or(&[around]) {
                let finish = GLASS_SEAL.into();
                self.add_window(frame, Glazing { finish, from: bottom - 0.035, to: top + 0.035, inflate: 0.004, segments });
            }
        }
        if cab.has_chrome {
            for &line in cab.window_frames.unwrap_or(&[[first[0] + FRAME, first[1], last[2], last[3]]]) {
                let finish = CHROME.into();
                self.add_window(line, Glazing { finish, from: bottom - 0.05, to: bottom - 0.028, inflate: 0.007, segments });
            }
        }
        for &window in cab.windows {
            self.add_window(window, Glazing { finish: glass, from: bottom, to: top, inflate: 0.007, segments: detail.pick(4, 2, 1) });
        }
    }

    fn add_cowl_and_wipers(&mut self) {
        let (cab, cabin) = (self.cabin.cab, self.cabin);
        let windshield = |x: f64, t: f64| cabin.screen(Screen::Windshield, x, t);
        let sheet = Sheet {
            us: &steps(-0.9, 0.9, self.detail().pick(8, 4, 2)),
            vs: &[0.0, 1.0],
            finish: CLADDING.into(),
            center: [0.0, 0.3, cab.hood_base[0]],
            inflate: 0.0,
        };
        self.model.sheet(sheet, |x, t| {
            let point = windshield(x, 0.02);
            [point[0], point[1] + 0.012 - 0.012 * t, point[2] - 0.02 + 0.12 * t]
        });
        for [from, to] in cab.wipers {
            let arm = [from + (to - from) * 0.1, from + (to - from) * 0.55];
            for ([from, to], width, lift) in [([from, to], 0.012, 0.03), (arm, 0.02, 0.018)] {
                let slope = if width < 0.015 { 1.0 } else { 0.7 };
                let sheet = Sheet { inflate: lift, ..self.cabin_sheet(&[0.0, 1.0], &[0.0, 1.0], UNDERBODY.into()) };
                self.model.sheet(sheet, |u, t| windshield(lerp(from, to, u), 0.03 + 0.085 * u * slope + width * t));
            }
        }
    }

    fn add_mirrors(&mut self) {
        let cab = self.cabin.cab;
        let Mirror { x, y, z, scale, paint } = cab.mirror;
        let z = z.unwrap_or(cab.hood_base[0] - cab.front_pillar[0] - 0.12);
        let x = x.unwrap_or(cab.belt_half_width + 0.13);
        let y = y.unwrap_or(cab.hood_base[1] + 0.12);
        let paint = paint.unwrap_or(self.paint());
        let detail = self.detail();
        for side in SIDES {
            if detail.is_low() {
                self.model.block([side * x, y - 0.07 * scale, z], [0.2, 0.14 * scale, 0.1], paint);
                continue;
            }
            self.model.super_ellipsoid(SuperEllipsoid {
                center: [side * x, y, z],
                radii: [0.095, 0.064 * scale, 0.058],
                color: paint,
                segments: detail.pick([12, 6], [8, 4], [1, 1]),
                exponent: 0.55,
                shear: -0.012,
            });
            let glass = [
                [side * -0.078, -0.047 * scale],
                [side * 0.078, -0.047 * scale],
                [side * 0.078, 0.047 * scale],
                [side * -0.078, 0.047 * scale],
            ];
            self.model.quad(glass.map(|[dx, dy]| [side * x + dx, y + dy, z - 0.061]), [0.0, 0.0, -1.0], [0.62, 0.64, 0.68, 0.64]);
            self.model.block([side * (x - 0.13), y - 0.075 * scale, z + 0.005], [0.17, 0.035, 0.06], GLASS_SEAL);
            if !self.shape.spec.is_old {
                self.model.block([side * (x + 0.035), y - 0.012, z + 0.052], [0.12, 0.012, 0.012], [0.55, 0.24, 0.03, 0.5]);
            }
        }
    }
}
