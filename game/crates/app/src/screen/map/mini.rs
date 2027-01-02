//! Миникарта: круг города вокруг игрока, повёрнутый по его взгляду.

use std::f64::consts::PI;
use std::rc::Rc;

use canvas::{Canvas, LineJoin, Studio, TextAlign, TextBaseline};
use shared::js::{cos, max, round, sin};
use shared::math::length2;
use shared::motion::PlayerMode;
use world::physics::ground::CityGround;

use super::paint::{BATTLE, CITY, PIXELS_PER_METER, paint_around};
use super::pins::{Find, paint_badge};
use crate::screen::desk::Desk;
use crate::screen::draw::{Brush, Frame, Shadow};
use crate::screen::layer::{Face, Place};

const CITY_WIDTH: f64 = 132.0;
const BATTLE_WIDTH: f64 = 200.0;
/// Точек холста на точку страницы: в этих точках заданы размеры меток.
const DOTS: f64 = 2.24;
const CITY_BACK: f64 = 520.0;
/// Столько миллисекунд между перерисовками.
const CITY_PAUSE: f64 = 220.0;
const BATTLE_PAUSE: f64 = 50.0;
/// С этой высоты карту видно шире.
const SKY: f64 = 200.0;
const HIGH: f64 = 60.0;
const ARROW: [[f64; 2]; 4] = [[0.0, -13.0], [9.0, 10.0], [0.0, 5.0], [-9.0, 10.0]];

/// Чьими глазами видна миникарта.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniView<'a> {
    pub at: [f64; 2],
    pub yaw: f64,
    pub height: f64,
    pub mode: PlayerMode,
    /// Полиция ищет игрока: карта ближе.
    pub is_wanted: bool,
    pub is_flooded: bool,
    pub is_battle: bool,
    pub finds: &'a [Find],
}

impl MiniView<'_> {
    /// Точек холста в метре.
    fn scale(&self, size: f64) -> f64 {
        if self.is_battle {
            let reach = match self.mode {
                _ if self.height > HIGH => 320.0,
                PlayerMode::Car => 170.0,
                _ => 110.0,
            };
            return size / 2.0 / reach;
        }
        let closer = match self.mode {
            _ if self.height > SKY => 0.4,
            PlayerMode::Car if self.is_wanted => 1.5,
            _ if self.is_wanted => 2.4,
            _ => 1.0,
        };
        1.6 * closer * 2.0 * PIXELS_PER_METER
    }
}

/// Картинка города вокруг места. Пока игрок рядом, её только поворачивают.
struct Back {
    canvas: Canvas,
    at: [f64; 2],
    scale: f64,
}

/// Рисунок, готовый к показу. Новый рисунок получает новый номер.
struct Picture {
    canvas: Rc<Canvas>,
    number: u64,
    width: f64,
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        (self.number, self.width) == (other.number, other.width)
    }
}

impl Face for Picture {
    const SHADOW: Option<Shadow> = Some(Shadow { down: 4.0, blur: 18.0, strength: 0.35 });

    fn size(&self, _: &mut Brush) -> [f64; 2] {
        [self.width + 4.0; 2]
    }

    fn paint(&self, brush: &mut Brush) {
        let frame = Frame::new(2.0, 2.0, self.width, self.width);
        brush.disc([self.width / 2.0 + 2.0; 2], self.width / 2.0 + 2.0, "rgba(255,255,255,.22)");
        brush.clip(frame, self.width / 2.0);
        brush.canvas.draw_image_scaled(&self.canvas, 2.0, 2.0, self.width, self.width);
        brush.canvas.restore();
    }
}

/// Что соседи рисуют поверх карты: холст с серединой в игроке, точек в метре и радиус, за который метки не уходят.
pub type Marks<'a> = &'a mut dyn FnMut(&mut Canvas, f64, f64);

#[derive(Default)]
pub struct MiniMap {
    back: Option<Back>,
    shown: Option<Rc<Canvas>>,
    spare: Option<Canvas>,
    number: u64,
    painted_at: f64,
}

impl MiniMap {
    /// Сколько места занимает миникарта.
    pub const fn width(view: &MiniView) -> f64 {
        if view.is_battle { BATTLE_WIDTH } else { CITY_WIDTH }
    }

    fn back(&mut self, studio: &Studio, ground: &CityGround, view: &MiniView, size: f64, scale: f64) -> &Back {
        let side = if view.is_battle { round(size * 1.6) } else { CITY_BACK };
        let is_fit = self.back.as_ref().is_some_and(|back| {
            let moved = max((view.at[0] - back.at[0]).abs(), (view.at[1] - back.at[1]).abs());
            back.scale == scale && f64::from(back.canvas.width()) == side && moved <= (side - size) / 2.0 / scale
        });
        if !is_fit {
            let mut canvas = self
                .back
                .take()
                .map(|back| back.canvas)
                .filter(|canvas| f64::from(canvas.width()) == side)
                .unwrap_or_else(|| studio.canvas(side as u32, side as u32));
            paint_around(&mut canvas, ground, view.at, scale, if view.is_battle { &BATTLE } else { &CITY });
            self.back = Some(Back { canvas, at: view.at, scale });
        }
        self.back.as_ref().expect("только что нарисована")
    }

    fn repaint(&mut self, studio: &Studio, ground: &CityGround, view: &MiniView, width: f64, marks: Marks) {
        let size = round(width * DOTS);
        let scale = view.scale(size);
        let mut canvas =
            self.spare.take().filter(|canvas| f64::from(canvas.width()) == size).unwrap_or_else(|| studio.canvas(size as u32, size as u32));
        let middle = size / 2.0;
        let back = self.back(studio, ground, view, size, scale);
        let half = f64::from(back.canvas.width()) / 2.0;
        canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        canvas.set_fill_style("#1b1d20");
        canvas.fill_rect(0.0, 0.0, size, size);
        canvas.translate(middle, middle);
        canvas.rotate(-view.yaw);
        let shift = [(view.at[0] - back.at[0]) * scale, (view.at[1] - back.at[1]) * scale];
        canvas.draw_image(&back.canvas, -half - shift[0], -half + shift[1]);
        canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        if view.is_flooded {
            canvas.set_fill_style("rgba(52,110,160,.42)");
            canvas.fill_rect(0.0, 0.0, size, size);
        }
        canvas.translate(middle, middle);
        paint_finds(&mut canvas, view, scale, middle - 22.0);
        if view.is_battle {
            paint_north(&mut canvas, [-sin(view.yaw) * (middle - 18.0), -cos(view.yaw) * (middle - 18.0)]);
        }
        canvas.save();
        marks(&mut canvas, scale, middle - 14.0);
        canvas.restore();
        let colors = if view.is_battle { ["#fff", "#14171a"] } else { ["#ff5a3c", "#fff"] };
        paint_arrow(&mut canvas, if view.is_battle { 1.4 } else { 1.0 }, colors, 2.5);
        self.number += 1;
        self.spare = self.shown.replace(Rc::new(canvas)).and_then(Rc::into_inner);
    }

    /// Ставит миникарту левым нижним углом в точку. Возвращает её место: нажатие открывает карту города.
    pub fn show(&mut self, desk: &mut Desk, [x, bottom]: [f64; 2], ground: &CityGround, view: &MiniView, marks: Marks) -> Frame {
        let width = Self::width(view);
        let pause = if view.is_battle { BATTLE_PAUSE } else { CITY_PAUSE };
        if self.shown.is_none() || desk.now - self.painted_at > pause || desk.now < self.painted_at {
            self.painted_at = desk.now;
            let studio = desk.layer.studio().clone();
            self.repaint(&studio, ground, view, width, marks);
        }
        let canvas = Rc::clone(self.shown.as_ref().expect("только что нарисована"));
        let picture = Picture { canvas, number: self.number, width };
        desk.put("minimap", picture, Place::new(x - 2.0, bottom + 2.0, [0.0, 1.0])).shrunk(2.0)
    }
}

/// Находки на карте. Ближайшая ненайденная видна всегда, за краем она прижата к нему.
fn paint_finds(canvas: &mut Canvas, view: &MiniView, scale: f64, edge: f64) {
    let (s, c) = (sin(view.yaw), cos(view.yaw));
    let mut nearest: Option<([f64; 2], f64)> = None;
    for find in view.finds {
        let [dx, dy] = [(find.at[0] - view.at[0]) * scale, (view.at[1] - find.at[1]) * scale];
        let at = [dx * c + dy * s, dy * c - dx * s];
        let distance = length2(at[0], at[1]);
        if distance < edge {
            paint_badge(canvas, at, if find.is_found { 11.0 } else { 15.0 }, find.is_found);
        }
        if !find.is_found && nearest.is_none_or(|(_, least)| distance < least) {
            nearest = Some((at, distance));
        }
    }
    if let Some((at, distance)) = nearest.filter(|(_, distance)| *distance >= edge) {
        paint_badge(canvas, at.map(|side| side / distance * edge), 15.0, false);
    }
}

fn paint_north(canvas: &mut Canvas, [x, y]: [f64; 2]) {
    canvas.set_font("800 24px system-ui");
    canvas.set_text_align(TextAlign::Center);
    canvas.set_text_baseline(TextBaseline::Middle);
    canvas.set_stroke_style("#14171a");
    canvas.set_line_width(6.0);
    canvas.set_line_join(LineJoin::Round);
    canvas.stroke_text("С", x, y);
    canvas.set_fill_style("#fff");
    canvas.fill_text("С", x, y);
}

/// Стрелка игрока носом вверх, середина в начале координат.
pub fn paint_arrow(canvas: &mut Canvas, size: f64, [fill, edge]: [&str; 2], width: f64) {
    canvas.scale(size, size);
    canvas.set_fill_style(fill);
    canvas.set_stroke_style(edge);
    canvas.set_line_width(width);
    canvas.set_line_join(LineJoin::Miter);
    canvas.begin_path();
    canvas.move_to(ARROW[0][0], ARROW[0][1]);
    ARROW[1..].iter().for_each(|[x, y]| canvas.line_to(*x, *y));
    canvas.close_path();
    canvas.fill();
    canvas.stroke();
}

/// Круг на холсте меток.
pub fn paint_dot(canvas: &mut Canvas, [x, y]: [f64; 2], radius: f64) {
    canvas.begin_path();
    canvas.arc(x, y, radius, 0.0, PI * 2.0);
    canvas.fill();
}
