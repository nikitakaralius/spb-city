use std::f64::consts::PI;

use canvas::{Canvas, LineJoin};
use shared::js::{cos, max, sin};

use super::ZoneView;
use crate::battle::round::{Ring, plane_at};
use crate::net::protocol::Flight;

const EDGE: &str = "#4db8ff";
const NEXT: &str = "#fff";
const OUTSIDE: &str = "rgba(38,120,220,.27)";
const WHOLE: f64 = PI * 2.0;
/// Крылья, корпус и хвост самолёта на карте.
const PLANE: [[f64; 4]; 3] = [[-1.2, -9.0, 2.4, 17.0], [-10.0, -4.5, 20.0, 3.6], [-4.0, 5.2, 8.0, 2.4]];

struct Stroke<'a> {
    color: &'a str,
    width: f64,
    dash: &'a [f64],
}

impl<'a> Stroke<'a> {
    const fn solid(color: &'a str, width: f64) -> Self {
        Self { color, width, dash: &[] }
    }

    fn draw(&self, canvas: &mut Canvas) {
        canvas.set_line_dash(self.dash);
        canvas.set_stroke_style(self.color);
        canvas.set_line_width(self.width);
        canvas.stroke();
        canvas.set_line_dash(&[]);
    }
}

fn draw_ring(canvas: &mut Canvas, [x, y]: [f64; 2], radius: f64, stroke: &Stroke) {
    canvas.begin_path();
    canvas.arc(x, y, radius, 0.0, WHOLE);
    stroke.draw(canvas);
}

fn draw_line(canvas: &mut Canvas, from: [f64; 2], to: [f64; 2], stroke: &Stroke) {
    canvas.begin_path();
    canvas.move_to(from[0], from[1]);
    canvas.line_to(to[0], to[1]);
    stroke.draw(canvas);
}

fn shade_outside(canvas: &mut Canvas, [x, y]: [f64; 2], radius: f64, [left, top, width, height]: [f64; 4]) {
    canvas.begin_path();
    canvas.rect(left, top, width, height);
    canvas.arc_counterclockwise(x, y, radius, 0.0, WHOLE);
    canvas.set_fill_style(OUTSIDE);
    canvas.fill_even_odd();
}

/// Переводит место в городе в точку миникарты без прижимания к краю: круг больше самой миникарты.
pub fn mini_place(player: [f64; 2], yaw: f64, scale: f64, [x, y]: [f64; 2]) -> [f64; 2] {
    let (s, c) = (sin(yaw), cos(yaw));
    let (dx, dy) = ((x - player[0]) * scale, (player[1] - y) * scale);
    [dx * c + dy * s, dy * c - dx * s]
}

/// Начало и конец пути самолёта.
pub fn flight_ends(flight: &Flight) -> [[f64; 2]; 2] {
    [flight.since, flight.until].map(|time| {
        let place = plane_at(flight, time);
        [place.x, place.y]
    })
}

pub fn draw_mini(canvas: &mut Canvas, view: &ZoneView, scale: f64, edge: f64) {
    let place = |at: [f64; 2]| mini_place(view.player, view.yaw, scale, at);
    let reach = edge * 1.6;
    let ring = |canvas: &mut Canvas, ring: &Ring, stroke| draw_ring(canvas, place(ring.center()), ring.radius * scale, &stroke);
    canvas.save();
    shade_outside(canvas, place(view.circle.center()), view.circle.radius * scale, [-reach, -reach, reach * 2.0, reach * 2.0]);
    ring(canvas, &view.circle, Stroke::solid(EDGE, 5.0));
    if let Some(next) = &view.next {
        ring(canvas, next, Stroke::solid(NEXT, 2.5));
    }
    if let Some(way) = view.way {
        draw_line(canvas, [0.0, 0.0], place(way), &Stroke { color: NEXT, width: 3.0, dash: &[9.0, 7.0] });
    }
    canvas.restore();
}

/// Карта города во весь экран.
pub struct CityMap<'a> {
    pub canvas: &'a mut Canvas,
    /// Место города в точку холста.
    pub place: &'a dyn Fn([f64; 2]) -> [f64; 2],
    pub scale: f64,
    pub pixel_ratio: f64,
}

fn draw_plane(canvas: &mut Canvas, [x, y]: [f64; 2], yaw: f64, size: f64) {
    canvas.save();
    canvas.translate(x, y);
    canvas.rotate(yaw);
    canvas.scale(size, size);
    canvas.begin_path();
    for [left, top, width, height] in PLANE {
        canvas.rect(left, top, width, height);
    }
    canvas.set_fill_style("#fff");
    canvas.set_stroke_style("#14171a");
    canvas.set_line_width(2.4 / size);
    canvas.set_line_join(LineJoin::Round);
    canvas.stroke();
    canvas.fill();
    canvas.restore();
}

pub fn draw_big(map: CityMap, view: &ZoneView) {
    let CityMap { canvas, place, scale, pixel_ratio } = map;
    let dot = max(1.0, pixel_ratio);
    let (width, height) = (f64::from(canvas.width()), f64::from(canvas.height()));
    let circle = place(view.circle.center());
    canvas.save();
    canvas.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    shade_outside(canvas, circle, view.circle.radius * scale, [0.0, 0.0, width, height]);
    draw_ring(canvas, circle, view.circle.radius * scale, &Stroke::solid(EDGE, 3.0 * dot));
    if let Some(next) = &view.next {
        draw_ring(canvas, place(next.center()), next.radius * scale, &Stroke::solid(NEXT, 2.0 * dot));
    }
    if let Some(way) = view.way {
        let stroke = Stroke { color: NEXT, width: 2.0 * dot, dash: &[7.0 * dot, 6.0 * dot] };
        draw_line(canvas, place(view.player), place(way), &stroke);
    }
    if let Some((plane, [start, end])) = view.plane {
        let here = place([plane.x, plane.y]);
        draw_line(canvas, place(start), here, &Stroke::solid("rgba(255,255,255,.4)", 2.0 * dot));
        draw_line(canvas, here, place(end), &Stroke { color: "#ffce54", width: 3.0 * dot, dash: &[10.0 * dot, 7.0 * dot] });
        draw_plane(canvas, here, plane.yaw, 1.4 * dot);
    }
    canvas.restore();
}
