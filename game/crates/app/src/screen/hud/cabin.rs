//! Места в машине: кнопки «Сменить место» и «Выйти» внизу экрана, под ними открывается список мест.

use play::net::cabin::{CabinKey, SeatPanel};

use crate::screen::command::Command;
use crate::screen::controls::{Button, Spots, put_button};
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Ink};
use crate::screen::layer::{Face, Place};
use crate::screen::pages::Hit;

const TEXT: Ink = Ink::new(14.0, 600, "#eef6fa");
const DARK: Ink = Ink::new(14.0, 600, "#10212c");
const TAKEN: Ink = Ink::new(14.0, 600, "rgba(238,246,250,.55)");
const PLAIN: &str = "#253643";
const TAKEN_GROUND: &str = "rgba(37,54,67,.55)";
const BRIGHT: &str = "#c3f598";
const PADDING: f64 = 10.0;
const SIDES: f64 = 24.0;
const HEIGHT: f64 = 40.0;
const GAP: f64 = 5.0;
const LIST_GAP: f64 = 8.0;
const RISE: f64 = 86.0;
const LEAVE: &str = "Выйти · F";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Plank {
    size: [f64; 2],
}

impl Face for Plank {
    fn size(&self, _: &mut Brush) -> [f64; 2] {
        self.size
    }

    fn paint(&self, brush: &mut Brush) {
        let [width, height] = self.size;
        brush.fill(Frame::new(0.0, 0.0, width, height), 16.0, "rgba(255,255,255,.2)");
        brush.fill(Frame::new(1.0, 1.0, width - 2.0, height - 2.0), 15.0, "#101a24");
    }
}

fn hit(key: CabinKey) -> Option<Hit> {
    Some(Hit::Do(Command::Cabin(key)))
}

fn button(frame: Frame, text: &str, is_bright: bool, is_taken: bool) -> Button {
    let (ink, ground) = match (is_bright, is_taken) {
        (true, _) => (DARK, BRIGHT),
        (false, true) => (TAKEN, TAKEN_GROUND),
        (false, false) => (TEXT, PLAIN),
    };
    Button { ground: Some(ground), radius: 10.0, ..Button::plain([frame.width, frame.height], text, ink) }
}

pub fn show(desk: &mut Desk, spots: &mut Spots<Hit>, panel: &SeatPanel) {
    let mut width = |text: &str| desk.ruler().width_of(text, &TEXT).ceil() + SIDES;
    let caption = width(&panel.caption);
    let leave = if panel.has_exit { width(LEAVE) } else { 0.0 };
    let seats = panel.seats.as_deref().unwrap_or_default();
    let column = seats.iter().map(|seat| width(&seat.text)).fold(0.0, f64::max);
    let inner = (caption + leave).max(if seats.is_empty() { 0.0 } else { column * 2.0 + GAP });
    let column = (inner - GAP) / 2.0;
    let rows = seats.len().div_ceil(2) as f64;
    let list = if seats.is_empty() { 0.0 } else { LIST_GAP + rows * HEIGHT + (rows - 1.0) * GAP };
    let size = [inner + PADDING * 2.0, PADDING * 2.0 + HEIGHT + list];
    let corner = [(desk.width() - size[0]) / 2.0, desk.height() - RISE - size[1]];
    desk.put("cabin", Plank { size }, Place::new(corner[0], corner[1], [0.0, 0.0]));

    let (left, top) = (corner[0] + PADDING, corner[1] + PADDING);
    let frame = Frame::new(left, top, caption, HEIGHT);
    put_button(desk, spots, ("cabin-button", 0), frame, hit(CabinKey::Toggle), |_| button(frame, &panel.caption, true, false));
    if panel.has_exit {
        let frame = Frame::new(left + caption, top, leave, HEIGHT);
        put_button(desk, spots, ("cabin-button", 1), frame, hit(CabinKey::Leave), |_| button(frame, LEAVE, false, false));
    }
    for (index, seat) in seats.iter().enumerate() {
        let (across, down) = ((index % 2) as f64, (index / 2) as f64);
        let y = top + HEIGHT + LIST_GAP + down * (HEIGHT + GAP);
        let frame = Frame::new(left + across * (column + GAP), y, column, HEIGHT);
        let key = if seat.is_taken { None } else { hit(CabinKey::Seat(seat.seat)) };
        put_button(desk, spots, ("cabin-seat", index), frame, key, |_| {
            button(frame, &seat.text, seat.is_own || index == 0, seat.is_taken)
        });
    }
}
