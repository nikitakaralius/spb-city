//! Приборы истребителя и трос крюка.

use play::health::feet::grapple::RopeLine;
use play::jet::Panel;

use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink, Shadow, WHITE};
use crate::screen::hud::label::Plate;
use crate::screen::layer::{Face, Place};

const GREEN: &str = "#acffd2";
const KEYS: &str = "W/S тяга · A/D крен · Shift форсаж · ЛКМ огонь · I вид · Z катапульта";
const GLASS: Ink = Ink::new(13.0, 600, GREEN);

/// Линия горизонта на стекле, посередине разрыв.
#[derive(Clone, Copy, PartialEq)]
struct Horizon;

impl Face for Horizon {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [290.0, 2.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, 101.5, 2.0), 0.0, GREEN);
        brush.fill(Frame::new(188.5, 0.0, 101.5, 2.0), 0.0, GREEN);
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Reticle(&'static str);

impl Face for Reticle {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        [ruler.width_of("─ ⊙ ─", &Ink::new(24.0, 600, self.0)), 34.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.text("─ ⊙ ─", 0.0, 17.0, &Ink::new(24.0, 600, self.0));
    }
}

#[derive(Clone, PartialEq)]
struct Readout {
    text: String,
    /// Нагрев в сотых: мельче глазу не видно.
    heat: u32,
    heat_color: &'static str,
}

impl Face for Readout {
    fn size(&self, ruler: &mut Brush) -> [f64; 2] {
        let text = ruler.width_of(&self.text, &GLASS).max(ruler.width_of(KEYS, &GLASS));
        [text + 36.0, 73.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        brush.fill(Frame::new(0.0, 0.0, width, height), 12.0, "#031b21aa");
        brush.text(&self.text, width / 2.0, 19.0, &Ink { weight: 700, ..GLASS }.centered());
        brush.fill(Frame::new(18.0, 35.0, width - 36.0, 3.0), 0.0, "#ffffff35");
        brush.fill(Frame::new(18.0, 35.0, (width - 36.0) * f64::from(self.heat) / 100.0, 3.0), 0.0, self.heat_color);
        brush.text(KEYS, width / 2.0, 54.0, &GLASS.centered());
    }
}

pub fn show_jet(desk: &mut Desk, panel: &Panel) {
    let (page, [x, y]) = ([desk.width(), desk.height()], desk.center());
    if let Some([roll, shift]) = panel.horizon {
        // сдвиг идёт вдоль уже повёрнутой линии
        let at = [x - shift * shared::js::sin(roll), y + shift * shared::js::cos(roll)];
        desk.put("jet-horizon", Horizon, Place::new(at[0], at[1], [0.5, 0.5]).turned(roll).faded(0.72));
    }
    if let Some([across, down]) = panel.reticle {
        desk.put("jet-reticle", Reticle(panel.reticle_color), Place::new(across * page[0], down * page[1], [0.5, 0.5]));
    }
    let readout = Readout { text: panel.text.clone(), heat: (panel.heat * 100.0).round() as u32, heat_color: panel.heat_color };
    desk.put("jet-readout", readout, Place::new(page[0] * 0.97, page[1] * 0.96, [1.0, 1.0]));
}

/// Трос: сетка в точку, растянутая до зацепа.
#[derive(Clone, Copy, PartialEq)]
struct Rope(u32);

impl Face for Rope {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [f64::from(self.0), 5.0]
    }

    fn paint(&self, brush: &mut Brush) {
        brush.fill(Frame::new(0.0, 0.0, f64::from(self.0), 5.0), 0.0, "#201709");
        brush.fill(Frame::new(0.0, 1.0, f64::from(self.0), 3.0), 0.0, "#ffc56b");
    }
}

/// Длина картинки троса: её растягивают, чтобы не рисовать заново каждый кадр.
const ROPE: f64 = 64.0;

/// Трос и подпись под прицелом: сколько метров до зацепа или сколько ждать крюка.
pub fn show_grapple(desk: &mut Desk, rope: Option<RopeLine>, text: Option<&str>) {
    let page = [desk.width(), desk.height()];
    if let Some(RopeLine { length, turn }) = rope {
        use shared::math::Mat4;
        let tilt = Mat4::rotation_z(turn) * Mat4::scaling(length / ROPE, 1.0, 1.0);
        desk.put("rope", Rope(ROPE as u32), Place::new(page[0] * 0.65, page[1], [0.0, 0.5]).tilted(tilt));
    }
    if let Some(text) = text {
        let plate = Plate { text: text.to_owned(), ink: Ink::new(12.0, 700, WHITE), ground: "#132030aa", padding: [7.0, 3.0], radius: 6.0 };
        desk.put("grapple", plate, Place::new(page[0] / 2.0, page[1] * 0.55, [0.5, 0.0]));
    }
}
