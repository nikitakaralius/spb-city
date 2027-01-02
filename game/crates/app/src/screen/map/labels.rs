//! Имена памятников над городом: видны в полёте, с крыши и с колоннады.

use shared::js::{clamp, round};
use shared::motion::PlayerMode;
use shared::view::CameraMatrices;
use world::sights::labels::{LabelView, Labels, ShownLabel};

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, WHITE};
use crate::screen::hud::label::Plate;
use crate::screen::layer::{Face, Place};

const INK: Ink = Ink::new(13.0, 600, WHITE);
/// Миллисекунды, за которые имя проявляется и гаснет.
const FADE: f64 = 250.0;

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

/// Подпись, которую видно сейчас или было видно только что.
struct Fading {
    label: ShownLabel,
    opacity: f64,
    is_shown: bool,
}

/// Проявляет и гасит подписи.
#[derive(Default)]
pub struct LandmarkLabels {
    fading: Vec<Fading>,
    seen_at: f64,
}

impl LandmarkLabels {
    fn accept(&mut self, shown: Vec<ShownLabel>) {
        self.fading.iter_mut().for_each(|fading| fading.is_shown = false);
        for label in shown {
            match self.fading.iter_mut().find(|fading| fading.label.label == label.label) {
                Some(fading) => (fading.label, fading.is_shown) = (label, true),
                None => self.fading.push(Fading { label, opacity: 0.0, is_shown: true }),
            }
        }
    }

    /// Расставляет имена без наложений. `is_on`: игрок включил подписи.
    pub fn show(&mut self, desk: &mut Desk, labels: &mut Labels, camera: &CameraMatrices, mode: PlayerMode, is_on: bool) {
        let dt = clamp(desk.now - self.seen_at, 0.0, 100.0);
        self.seen_at = desk.now;
        let is_high = matches!(mode, PlayerMode::Top | PlayerMode::Fly | PlayerMode::Roof);
        let shown = if is_on && is_high {
            let eye = camera.world.position();
            let view = LabelView {
                to_screen: camera.projection * camera.world.inverse(),
                eye: [eye.x, eye.z],
                window: [desk.width(), desk.height()],
                menu_bottom: 0.0,
                is_on_colonnade: mode == PlayerMode::Top,
            };
            labels.arrange(&view, |text| desk.ruler().width_of(text, &INK) / 2.0 + 14.0)
        } else {
            vec![]
        };
        self.accept(shown);
        for Fading { opacity, is_shown, .. } in &mut self.fading {
            *opacity = clamp(*opacity + if *is_shown { dt } else { -dt } / FADE, 0.0, 1.0);
        }
        self.fading.retain(|fading| fading.is_shown || fading.opacity > 0.0);
        for Fading { label: ShownLabel { label, text, at: [x, y], shift, stem }, opacity, .. } in &self.fading {
            desk.put_one("landmark-stem", *label, Stem(round(*stem)), Place::new(x - 0.5, *y, [0.0, 1.0]).faded(*opacity));
            let plate = Plate { text: text.clone(), ink: INK, ground: "rgba(18,21,25,.78)", padding: [9.0, 4.0], radius: 7.0 };
            desk.put_one("landmark", *label, plate, Place::new(x + shift, y - stem, [0.5, 1.0]).faded(*opacity));
        }
    }
}
