//! Приборы машины, предложение сесть и метка своей машины.

use std::sync::LazyLock;

use play::car::Dash;
use play::car::Offer;
use shared::js::round;

use super::label::Beacon;
use super::prompt::Prompt;
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Icon, Ink, Shadow, WHITE, YELLOW};
use crate::screen::layer::{Face, Place};

const BOARD: f64 = 0.7;
const GEAR: Ink = Ink::new(46.0, 600, YELLOW);
const SPEED: Ink = Ink::new(46.0, 600, WHITE);
const UNIT: Ink = Ink::new(12.0, 600, "rgba(255,255,255,.75)");
const WIDTH: f64 = 150.0;

static CAR: LazyLock<Icon> = LazyLock::new(|| {
    Icon::path(
        "M3 16.500v-4.700L5.500 11 8 6h8l2.500 5 2.500.8v4.700h-2a2.500 2.500 0 0 1-5 0h-4a2.500 2.500 0 0 1-5 0zM7.900 10.500h8.200L14.800 8H9.200z",
    )
});

#[derive(PartialEq)]
struct DashFace(Dash);

impl Face for DashFace {
    const SHADOW: Option<Shadow> = Some(Shadow::TEXT);

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [if self.0.is_inside { 0.0 } else { WIDTH + 16.0 } + 34.0, 50.0]
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size(brush);
        let hot = self.0.is_hot;
        brush.text(&self.0.gear, width - 17.0, height - 18.0, &GEAR.centered().colored(if hot { "#ff6257" } else { YELLOW }));
        if self.0.is_inside {
            return;
        }
        let unit = brush.width_of("км/ч", &UNIT);
        brush.text("км/ч", WIDTH - unit, height - 18.5, &UNIT);
        brush.text(&self.0.speed.to_string(), WIDTH - unit - 6.0, height - 30.0, &SPEED.right().with_even_digits());
        let bar = Frame::new(0.0, height - 4.0, WIDTH, 4.0);
        brush.fill(bar, 2.0, "rgba(255,255,255,.28)");
        brush.clip(bar, 2.0);
        brush.fill(Frame { width: WIDTH * self.0.revs, ..bar }, 0.0, if hot { "#ff3b30" } else { WHITE });
        brush.canvas.restore();
    }
}

pub fn show_dash(desk: &mut Desk, dash: &Dash) {
    let revs = round(dash.revs * WIDTH) / WIDTH;
    let place = Place::new(desk.width() - 28.0, desk.height() - 28.0, [1.0, 1.0]);
    desk.put("dash", DashFace(Dash { revs, ..dash.clone() }), place);
}

pub fn show_offer(desk: &mut Desk, offer: &Offer) {
    match offer {
        Offer::Board => {
            Prompt::action("F", "Машина").colored(WHITE).put(desk, "board", BOARD);
        }
        Offer::Mark { at, distance, is_hurried } => {
            let at = [(at[0] + 1.0) / 2.0 * desk.width(), (1.0 - at[1]) / 2.0 * desk.height()];
            let color = if *is_hurried { YELLOW } else { WHITE };
            let face = Beacon { icon: CAR.clone(), height: 30.0, gap: 2.0, text: format!("{} м", distance), color };
            desk.put("carmark", face, Place::new(at[0], at[1], [0.5, 1.0]));
        }
    }
}
