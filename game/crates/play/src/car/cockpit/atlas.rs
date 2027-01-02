//! Картинка со шкалами, магнитолой и запиской, которую наклеивают на детали салона.

use std::f64::consts::PI;

use canvas::{Canvas, Studio, TextAlign, TextBaseline};
use shared::js::{clamped_u8, cos, max, sin, to_text};

pub(super) const ATLAS_WIDTH: f64 = 1024.0;
pub(super) const ATLAS_HEIGHT: f64 = 512.0;

/// Что нарисовано в атласе.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    Speedometer,
    Tachometer,
    FuelGauge,
    TemperatureGauge,
    Clock,
    Voltmeter,
    Radio,
    HeaterPanel,
    StickyNote,
    Switches,
    Badge,
    AirVent,
    GearKnob,
}

impl Sign {
    /// Угол, ширина и высота в точках атласа.
    pub fn place(self) -> [f64; 4] {
        match self {
            Self::Speedometer => [0.0, 0.0, 256.0, 256.0],
            Self::Tachometer => [256.0, 0.0, 256.0, 256.0],
            Self::FuelGauge => [512.0, 0.0, 128.0, 128.0],
            Self::TemperatureGauge => [640.0, 0.0, 128.0, 128.0],
            Self::Clock => [768.0, 0.0, 128.0, 128.0],
            Self::Voltmeter => [896.0, 0.0, 128.0, 128.0],
            Self::Radio => [0.0, 256.0, 384.0, 128.0],
            Self::HeaterPanel => [384.0, 256.0, 384.0, 128.0],
            Self::StickyNote => [768.0, 128.0, 256.0, 192.0],
            Self::Switches => [512.0, 128.0, 256.0, 64.0],
            Self::Badge => [512.0, 192.0, 256.0, 64.0],
            Self::AirVent => [768.0, 320.0, 256.0, 96.0],
            Self::GearKnob => [0.0, 384.0, 128.0, 128.0],
        }
    }

    fn contains(self, x: f64, y: f64) -> bool {
        let [left, top, width, height] = self.place();
        x >= left && x < left + width && y >= top && y < top + height
    }
}

/// Время на часах в салоне.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WallClock {
    pub hours: u32,
    pub minutes: u32,
}

fn in_region(canvas: &mut Canvas, sign: Sign, draw: impl FnOnce(&mut Canvas, f64, f64)) {
    let [x, y, width, height] = sign.place();
    canvas.save();
    canvas.begin_path();
    canvas.rect(x, y, width, height);
    canvas.clip();
    canvas.translate(x, y);
    draw(canvas, width, height);
    canvas.restore();
}

struct Label<'a> {
    text: &'a str,
    at: [f64; 2],
    size: f64,
    color: &'a str,
    style: &'a str,
}

fn label(text: &str, x: f64, y: f64, size: f64) -> Label<'_> {
    Label { text, at: [x, y], size, color: "#fff", style: "" }
}

impl Label<'_> {
    fn draw(&self, canvas: &mut Canvas) {
        canvas.set_fill_style(self.color);
        canvas.set_font(&format!("{} {}px \"Arial Narrow\",Arial,sans-serif", self.style, self.size));
        canvas.set_text_align(TextAlign::Center);
        canvas.set_text_baseline(TextBaseline::Middle);
        canvas.fill_text(self.text, self.at[0], self.at[1]);
    }
}

fn fill_rect(canvas: &mut Canvas, color: &str, [x, y, width, height]: [f64; 4]) {
    canvas.set_fill_style(color);
    canvas.fill_rect(x, y, width, height);
}

fn stroke_line(canvas: &mut Canvas, from: [f64; 2], to: [f64; 2]) {
    canvas.begin_path();
    canvas.move_to(from[0], from[1]);
    canvas.line_to(to[0], to[1]);
    canvas.stroke();
}

fn fill_circle(canvas: &mut Canvas, color: &str, [x, y]: [f64; 2], radius: f64) {
    canvas.set_fill_style(color);
    canvas.begin_path();
    canvas.arc(x, y, radius, 0.0, 7.0);
    canvas.fill();
}

/// Круглая шкала: делений, каждое четвёртое с числом, красные с `red_from`.
fn draw_dial(canvas: &mut Canvas, ticks: u32, value_of: impl Fn(f64) -> f64, size: f64, red_from: Option<u32>) {
    canvas.translate(128.0, 128.0);
    for tick in 0..=ticks {
        let angle = -2.25 + (4.5 * f64::from(tick)) / f64::from(ticks);
        let is_major = tick % 4 == 0;
        let (x, y) = (sin(angle), -cos(angle));
        let is_red = red_from.is_some_and(|from| tick >= from);
        canvas.set_stroke_style(if is_red { "#ff4a2c" } else { "#f4f4ea" });
        canvas.set_line_width(if is_major { 5.0 } else { 2.4 });
        let inner = if is_major { 97.0 } else { 106.0 };
        stroke_line(canvas, [x * 118.0, y * 118.0], [x * inner, y * inner]);
        if is_major {
            let text = to_text(value_of(f64::from(tick)));
            let color = if is_red { "#ff6a4c" } else { "#f6f6ee" };
            Label { text: &text, at: [x * 77.0, y * 77.0], size, color, style: "700" }.draw(canvas);
        }
    }
}

fn draw_speedometer(canvas: &mut Canvas, _: f64, _: f64) {
    draw_dial(canvas, 36, |tick| tick * 5.0, 25.0, None);
    label("км/ч", 0.0, 46.0, 20.0).draw(canvas);
    fill_rect(canvas, "#e9e9e0", [-42.0, 62.0, 84.0, 22.0]);
    Label { color: "#141414", style: "700", ..label("052 703", 0.0, 74.0, 20.0) }.draw(canvas);
}

fn draw_tachometer(canvas: &mut Canvas, _: f64, _: f64) {
    draw_dial(canvas, 32, |tick| tick / 4.0, 30.0, Some(26));
    label("об/мин", 0.0, 44.0, 17.0).draw(canvas);
    label("x1000", 0.0, 64.0, 17.0).draw(canvas);
}

/// Малая шкала: крайние числа, подпись, её размер и красный край.
fn draw_small_gauge(canvas: &mut Canvas, [low, high]: [&str; 2], (unit, size): (&str, f64), red: [f64; 2]) {
    canvas.translate(64.0, 70.0);
    canvas.set_line_width(5.0);
    for (color, [from, to]) in [("#f4f4ea", [1.1, 1.9]), ("#ff4a2c", red)] {
        canvas.set_stroke_style(color);
        canvas.begin_path();
        canvas.arc(0.0, 0.0, 48.0, PI * from, PI * to);
        canvas.stroke();
    }
    Label { style: "700", ..label(low, -40.0, 8.0, 18.0) }.draw(canvas);
    Label { style: "700", ..label(high, 40.0, 8.0, 18.0) }.draw(canvas);
    label(unit, 0.0, 34.0, size).draw(canvas);
}

fn draw_clock(canvas: &mut Canvas, time: WallClock) {
    canvas.translate(64.0, 64.0);
    for hour in 0..12 {
        canvas.save();
        canvas.rotate((f64::from(hour) * PI) / 6.0);
        fill_rect(canvas, "#fff", [-2.5, -56.0, 5.0, if hour % 3 == 0 { 16.0 } else { 9.0 }]);
        canvas.restore();
    }
    let minutes = f64::from(time.minutes);
    let hours = f64::from(time.hours % 12) + minutes / 60.0;
    for (angle, length, width) in [((hours / 12.0) * 2.0 * PI, 30.0, 6.0), ((minutes / 60.0) * 2.0 * PI, 46.0, 4.0)] {
        canvas.save();
        canvas.rotate(angle);
        fill_rect(canvas, "#fff", [-width / 2.0, -length, width, length + 6.0]);
        canvas.restore();
    }
}

fn draw_radio(canvas: &mut Canvas, width: f64, height: f64) {
    fill_rect(canvas, "#19191b", [0.0, 0.0, width, height]);
    fill_rect(canvas, "#26302a", [70.0, 16.0, 244.0, 50.0]);
    canvas.set_stroke_style("#cfe8d8");
    canvas.set_line_width(2.0);
    for tick in 0..25 {
        let x = 82.0 + f64::from(tick) * 9.2;
        stroke_line(canvas, [x, 60.0], [x, if tick % 4 == 0 { 47.0 } else { 54.0 }]);
    }
    for (place, frequency) in (0..).zip(["64", "70", "76", "88", "100", "108"]) {
        Label { color: "#e9fff2", style: "700", ..label(frequency, 88.0 + f64::from(place) * 42.0, 32.0, 17.0) }.draw(canvas);
    }
    fill_rect(canvas, "#ff5a30", [214.0, 18.0, 4.0, 46.0]);
    for (place, band) in (0..).zip(["ДВ", "СВ", "УКВ", "1", "2"]) {
        let left = f64::from(place) * 48.0;
        fill_rect(canvas, "#39393d", [74.0 + left, 80.0, 42.0, 30.0]);
        fill_rect(canvas, "#d6d6d0", [74.0 + left, 80.0, 42.0, 3.0]);
        Label { color: "#f0f0ea", ..label(band, 95.0 + left, 98.0, 16.0) }.draw(canvas);
    }
    for x in [35.0, 349.0] {
        fill_circle(canvas, "#8d8d90", [x, 64.0], 27.0);
        fill_circle(canvas, "#202022", [x, 64.0], 21.0);
        fill_rect(canvas, "#e8e8e4", [x - 1.5, 45.0, 3.0, 12.0]);
    }
}

fn draw_heater_panel(canvas: &mut Canvas, width: f64, height: f64) {
    fill_rect(canvas, "#161618", [0.0, 0.0, width, height]);
    for (row, [right, left]) in (0..).zip([["#e8472c", "#4a86e8"], ["#ddd", "#666"], ["#ddd", "#666"]]) {
        let y = 26.0 + f64::from(row) * 38.0;
        let mut gradient = canvas.create_linear_gradient(60.0, 0.0, 320.0, 0.0);
        gradient.add_color_stop(0.0, left);
        gradient.add_color_stop(1.0, right);
        fill_rect(canvas, "#050505", [54.0, y - 7.0, 272.0, 14.0]);
        canvas.set_fill_style(&gradient);
        canvas.fill_rect(60.0, y - 13.0, 260.0, 3.0);
        fill_rect(canvas, "#d8d8d4", [120.0 + f64::from(row) * 70.0, y - 13.0, 15.0, 26.0]);
    }
    let labels = [
        ("хол", 30.0, 26.0, 16.0),
        ("тепл", 352.0, 26.0, 16.0),
        ("стекло", 30.0, 64.0, 13.0),
        ("ноги", 352.0, 64.0, 14.0),
        ("0", 34.0, 102.0, 17.0),
        ("3", 350.0, 102.0, 17.0),
    ];
    labels.into_iter().for_each(|(text, x, y, size)| label(text, x, y, size).draw(canvas));
}

/// Когда разводят мосты.
fn draw_sticky_note(canvas: &mut Canvas, width: f64, height: f64) {
    fill_rect(canvas, "#f3e06a", [0.0, 0.0, width, height]);
    fill_rect(canvas, "rgba(0,0,0,.06)", [0.0, 0.0, width, 30.0]);
    let lines = [
        ("Мосты!", 36.0, 33.0),
        ("Дворц.  1:10", 78.0, 27.0),
        ("Троицк. 1:20", 114.0, 27.0),
        ("Литейн. 1:40", 150.0, 27.0),
        ("не опоздать", 182.0, 20.0),
    ];
    for (text, y, size) in lines {
        canvas.set_fill_style("#23356e");
        canvas.set_font(&format!("italic 700 {size}px \"Segoe Print\",\"Comic Sans MS\",cursive"));
        canvas.set_text_align(TextAlign::Left);
        canvas.fill_text(text, 18.0, y);
    }
}

fn draw_switches(canvas: &mut Canvas, width: f64, height: f64) {
    fill_rect(canvas, "#0e0e10", [0.0, 0.0, width, height]);
    for switch in 0..4 {
        let left = f64::from(switch) * 64.0;
        fill_rect(canvas, "#2b2b2f", [6.0 + left, 6.0, 52.0, 52.0]);
        fill_rect(canvas, "#3c3c42", [6.0 + left, 6.0, 52.0, 18.0]);
        canvas.set_stroke_style("#eee");
        canvas.set_line_width(2.5);
        let (x, y) = (32.0 + left, 40.0);
        canvas.begin_path();
        match switch {
            0 => {
                canvas.arc(x - 4.0, y, 8.0, -1.57, 1.57);
                for offset in [-6.0, 0.0, 6.0] {
                    canvas.move_to(x + 8.0, y + offset);
                    canvas.line_to(x + 17.0, y + offset);
                }
            }
            1 => {
                canvas.move_to(x - 13.0, y + 8.0);
                canvas.line_to(x + 9.0, y - 9.0);
                canvas.move_to(x + 14.0, y + 8.0);
                canvas.arc_counterclockwise(x, y + 10.0, 15.0, -0.2, -2.9);
            }
            2 => {
                for offset in [-9.0, 0.0, 9.0] {
                    canvas.move_to(x + offset, y + 9.0);
                    canvas.quadratic_curve_to(x + offset + 6.0, y + 3.0, x + offset, y);
                    canvas.quadratic_curve_to(x + offset - 6.0, y - 4.0, x + offset, y - 9.0);
                }
            }
            _ => {
                canvas.move_to(x, y - 11.0);
                canvas.line_to(x + 13.0, y + 9.0);
                canvas.line_to(x - 13.0, y + 9.0);
                canvas.close_path();
            }
        }
        canvas.stroke();
    }
}

fn draw_badge(canvas: &mut Canvas, width: f64, height: f64) {
    fill_rect(canvas, "#1b1b1d", [0.0, 0.0, width, height]);
    Label { color: "#d9d9d4", style: "italic 700", ..label("Жигули", width / 2.0, height / 2.0 + 2.0, 44.0) }.draw(canvas);
}

fn draw_air_vent(canvas: &mut Canvas, width: f64, height: f64) {
    fill_rect(canvas, "#060607", [0.0, 0.0, width, height]);
    for slat in 0..6 {
        let y = 6.0 + f64::from(slat) * 15.0;
        fill_rect(canvas, "#2f2f33", [6.0, y, width - 12.0, 8.0]);
        fill_rect(canvas, "#4a4a50", [6.0, y, width - 12.0, 2.0]);
    }
    fill_rect(canvas, "#55555a", [width / 2.0 - 9.0, 36.0, 18.0, 24.0]);
}

fn draw_gear_knob(canvas: &mut Canvas, _: f64, _: f64) {
    canvas.translate(64.0, 64.0);
    fill_circle(canvas, "#17171a", [0.0, 0.0], 62.0);
    canvas.set_stroke_style("#ddd");
    canvas.set_line_width(4.0);
    for (x, gear) in [(-34.0, "1"), (0.0, "2"), (34.0, "3")] {
        stroke_line(canvas, [x, -22.0], [x, 22.0]);
        label(gear, x - 9.0, -32.0, 17.0).draw(canvas);
    }
    stroke_line(canvas, [-34.0, 0.0], [34.0, 0.0]);
    for (x, gear) in [(-34.0, "4"), (0.0, "5")] {
        label(gear, x + 10.0, 34.0, 17.0).draw(canvas);
    }
}

pub(super) fn paint(canvas: &mut Canvas, time: WallClock) {
    fill_rect(canvas, "#0b0b0c", [0.0, 0.0, ATLAS_WIDTH, ATLAS_HEIGHT]);
    in_region(canvas, Sign::Speedometer, draw_speedometer);
    in_region(canvas, Sign::Tachometer, draw_tachometer);
    in_region(canvas, Sign::FuelGauge, |canvas, _, _| draw_small_gauge(canvas, ["0", "1"], ("бенз.", 16.0), [1.1, 1.2]));
    in_region(canvas, Sign::TemperatureGauge, |canvas, _, _| draw_small_gauge(canvas, ["50", "115"], ("°C", 20.0), [1.75, 1.9]));
    in_region(canvas, Sign::Voltmeter, |canvas, _, _| draw_small_gauge(canvas, ["8", "16"], ("V", 20.0), [1.1, 1.2]));
    in_region(canvas, Sign::Clock, |canvas, _, _| draw_clock(canvas, time));
    in_region(canvas, Sign::Radio, draw_radio);
    in_region(canvas, Sign::HeaterPanel, draw_heater_panel);
    in_region(canvas, Sign::StickyNote, draw_sticky_note);
    in_region(canvas, Sign::Switches, draw_switches);
    in_region(canvas, Sign::Badge, draw_badge);
    in_region(canvas, Sign::AirVent, draw_air_vent);
    in_region(canvas, Sign::GearKnob, draw_gear_knob);
}

/// В прозрачность кладёт, как ярко точка светится ночью: чёрное и записка почти никак, ручка и шильдик слабо.
pub(super) fn mark_glow(pixels: &mut [u8]) {
    for (index, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((index % ATLAS_WIDTH as usize) as f64, (index / ATLAS_WIDTH as usize) as f64);
        let is_dim = Sign::GearKnob.contains(x, y) || (y >= 320.0 && x >= 768.0) || Sign::Badge.contains(x, y);
        let brightness = f64::from(pixel[0].max(pixel[1]).max(pixel[2])) * if is_dim { 0.12 } else { 1.0 };
        pixel[3] = if Sign::StickyNote.contains(x, y) { 2 } else { clamped_u8(max(2.0, brightness)) };
    }
}

/// Точки атласа, по четыре числа, ширина 1024, высота 512.
pub fn dashboard_atlas(studio: &Studio, time: WallClock) -> Vec<u8> {
    let mut canvas = studio.canvas(ATLAS_WIDTH as u32, ATLAS_HEIGHT as u32);
    paint(&mut canvas, time);
    let mut pixels = canvas.image_data().data;
    mark_glow(&mut pixels);
    pixels
}
