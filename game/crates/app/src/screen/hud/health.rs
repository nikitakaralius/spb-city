//! Здоровье, силы, заряд самоката, красные края и экран гибели.

use play::battle::scooters::Charge;
use play::health::feet::Stamina;
use play::health::screen::HealthView;
use shared::js::hypot;

use super::meter::{Meter, MeterLook};
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Icon, Ink, WHITE};
use crate::screen::layer::{Face, Place};

const HEART: &str = "M12 21S3 15 3 8.700A4.900 4.900 0 0 1 12 6a4.900 4.900 0 0 1 9 2.700C21 15 12 21 12 21z";
const BOLT: &str = "M13.500 2 4.500 13.500h6L9 22l10-12.500h-6.500z";
const SCOOTER: &str = "M15 3h4v2h-2.400l1.900 9.100a3.500 3.500 0 1 1-2 .6l-.3-1.400A7 7 0 0 0 11.900 17H8.900a3.500 3.500 0 1 1 0-2h2a9 9 0 0 1 4.900-3.800z";
const ROW: f64 = 31.0;
const FULL: f64 = 0.995;
/// Гибель темнеет не сразу.
const DEATH_WAIT: f64 = 500.0;
const DEATH_TIME: f64 = 1100.0;

/// Дымка по краям: прозрачный круг в середине и цвет к углам.
#[derive(PartialEq)]
pub struct Edges {
    page: [f64; 2],
    /// Доля радиуса, цвет и прозрачность.
    stops: [(f64, [f64; 4]); 3],
}

impl Edges {
    pub const fn wound(page: [f64; 2]) -> Self {
        Self { page, stops: [(0.52, [150.0, 12.0, 8.0, 0.0]), (0.82, [150.0, 12.0, 8.0, 0.45]), (1.0, [110.0, 4.0, 4.0, 0.8])] }
    }

    /// Холод за кругом.
    pub const fn chill(page: [f64; 2]) -> Self {
        Self { page, stops: [(0.46, [60.0, 150.0, 235.0, 0.0]), (0.78, [60.0, 150.0, 235.0, 0.26]), (1.0, [120.0, 200.0, 255.0, 0.5])] }
    }

    fn color(&self, distance: f64) -> [f64; 4] {
        let after = self.stops.iter().position(|(at, _)| *at >= distance).unwrap_or(2);
        let Some(before) = after.checked_sub(1) else { return self.stops[0].1 };
        let ((from, low), (to, high)) = (self.stops[before], self.stops[after]);
        let part = ((distance - from) / (to - from)).clamp(0.0, 1.0);
        std::array::from_fn(|i| low[i] + (high[i] - low[i]) * part)
    }
}

impl Face for Edges {
    /// Плавной дымке хватает одной точки на восемь.
    const RATIO: Option<f64> = Some(0.125);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.page
    }

    fn paint(&self, brush: &mut Brush) {
        let mut image = brush.canvas.image_data();
        let half = [image.width, image.height].map(|side| f64::from(side) / 2.0);
        for (at, dot) in image.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (at % image.width as usize, at / image.width as usize);
            // эллипс градиента проходит через углы страницы
            let distance = hypot(&[(x as f64 + 0.5) / half[0] - 1.0, (y as f64 + 0.5) / half[1] - 1.0]) / 2f64.sqrt();
            let [r, g, b, a] = self.color(distance);
            *dot = [r, g, b, a * 255.0].map(|value| value.round() as u8);
        }
        brush.canvas.put_image_data(&image, 0, 0);
    }
}

#[derive(PartialEq)]
struct DeathFace {
    page: [f64; 2],
    cause: String,
}

impl Face for DeathFace {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.page
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.page;
        brush.fill(Frame::new(0.0, 0.0, width, height), 0.0, "#0b0c0e");
        brush.text("Вы погибли", width / 2.0, height / 2.0 - 15.0, &Ink::new(40.0, 700, WHITE).centered());
        brush.text(&self.cause, width / 2.0, height / 2.0 + 27.0, &Ink::new(16.0, 400, "rgba(255,255,255,.7)").centered());
    }
}

/// Полосы над названием улицы и всё, что бывает при ранении.
pub struct HealthPanel {
    health: Meter,
    breath: Meter,
    charge: Meter,
    dead_since: Option<f64>,
    cold: f64,
    last: f64,
}

/// Что показать о силах игрока.
#[derive(Clone, Copy, Debug)]
pub struct Body<'a> {
    pub health: HealthView<'a>,
    /// `None`: сейчас силы не нужны, например в машине.
    pub stamina: Option<Stamina>,
    pub charge: Option<Charge>,
    pub is_battle: bool,
    /// Вышел из круга.
    pub is_cold: bool,
}

fn meter(name: &'static str, path: &str, color: &'static str, shows_loss: bool) -> Meter {
    Meter::new(MeterLook { name, icon: Icon::path(path), color, width: 200.0, shows_loss })
}

impl Default for HealthPanel {
    fn default() -> Self {
        Self {
            health: meter("hp", HEART, "#ff5a45", true),
            breath: meter("breath", BOLT, "#ffce54", false),
            charge: meter("charge", SCOOTER, "#5fd9e6", false),
            dead_since: None,
            cold: 0.0,
            last: 0.0,
        }
    }
}

impl HealthPanel {
    /// Красные края и холод: под всеми панелями.
    pub fn show_edges(&mut self, desk: &mut Desk, body: &Body) {
        let page = [desk.width(), desk.height()];
        let passed = (desk.now - std::mem::replace(&mut self.last, desk.now)).clamp(0.0, 100.0);
        let target = if body.is_cold { 1.0 } else { 0.0 };
        self.cold += (target - self.cold).clamp(-passed / 900.0, passed / 900.0);
        let whole = Place::new(0.0, 0.0, [0.0, 0.0]);
        if self.cold > 0.0 {
            desk.put("chill", Edges::chill(page), whole.faded(self.cold));
        }
        if body.health.redness > 0.0 {
            desk.put("wound", Edges::wound(page), whole.faded(body.health.redness));
        }
    }

    /// Полосы снизу вверх от точки. Возвращает верх последней.
    pub fn show_bars(&mut self, desk: &mut Desk, [x, bottom]: [f64; 2], body: &Body) -> f64 {
        let mut y = bottom - ROW;
        if let Some(charge) = body.charge {
            if self.charge.show(desk, [x, y], charge.left, true, charge.is_low) {
                y -= ROW;
            }
        }
        if let Some(stamina) = body.stamina {
            let is_shown = body.is_battle || stamina.left < FULL;
            if self.breath.show(desk, [x, y], stamina.left, is_shown, false) {
                y -= ROW;
            }
        }
        let bar = body.health.bar;
        if self.health.show(desk, [x, y], bar.part, bar.is_shown, bar.is_low) {
            y -= ROW;
        }
        y + ROW
    }

    /// Экран гибели: поверх всех панелей.
    pub fn show_death(&mut self, desk: &mut Desk, cause: Option<&str>) {
        match cause {
            None => self.dead_since = None,
            Some(cause) => {
                let since = *self.dead_since.get_or_insert(desk.now);
                let part = ((desk.now - since - DEATH_WAIT) / DEATH_TIME).clamp(0.0, 1.0);
                let face = DeathFace { page: [desk.width(), desk.height()], cause: cause.to_owned() };
                desk.put("death", face, Place::new(0.0, 0.0, [0.0, 0.0]).faded(part * part * 0.94));
            }
        }
    }
}
