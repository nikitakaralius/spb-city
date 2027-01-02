//! Где на дороге лежат разделители полос. Расстояния считаются по всей ломаной, поэтому разрыв может занять несколько отрезков.

use super::rules::{CenterLine, LaneLines, RoadRules};
use super::track::RoadTrack;
use crate::city::Road;
use crate::js::{self, max, min};

/// Почему разметка прервана. Больший разрыв поглощает меньший.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    Crossing = 1,
    Junction = 2,
}

/// Открытый кусок разметки и разрывы по краям.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoadRun {
    pub from: f64,
    pub to: f64,
    pub before: Option<Gap>,
    pub after: Option<Gap>,
}

/// Какой это разделитель.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripRole {
    Center,
    SharedDouble,
    SharedSingle,
    /// Обычный разделитель, который шейдеру рисовать нельзя.
    Lane,
    Edge,
    Approach,
    /// Из прямых запретов перестроения.
    Change,
}

/// Полоса краски до обрезки: четыре угла, восток, север, высота.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stripe {
    pub quad: [[f64; 3]; 4],
    pub is_dashed: bool,
    pub role: StripRole,
    /// Ось, если разделитель двойной: обе половины режутся вместе.
    pub axis: Option<[[f64; 3]; 2]>,
}

/// Открытые куски разметки между перекрёстками и переходами. `crossings`: место и радиус.
pub(super) fn open_runs(road: &Road, track: &RoadTrack, is_junction: &dyn Fn(f64, f64) -> bool, crossings: &[[f64; 3]]) -> Vec<RoadRun> {
    let distances = &track.distances;
    let length = track.length();
    let rules = road.rules.as_ref();
    let setback_of = |[x, y]: [f64; 2]| {
        let node = rules?.nodes.iter().find(|node| node.x == x && node.y == y)?;
        rules?.lines.as_ref()?.gaps.get(&node.id).copied()
    };
    let mut gaps: Vec<(f64, f64, Gap)> = vec![];
    for (i, &at) in distances.iter().enumerate() {
        let point = road.point(i);
        if is_junction(point[0], point[1]) {
            let radius = max(road.width / 2.0 + 3.0, setback_of(point).unwrap_or(0.0));
            gaps.push((at - radius, at + radius, Gap::Junction));
        }
    }
    for &[x, y, radius] in crossings {
        for i in 1..distances.len() {
            let (a, b) = (road.point(i - 1), road.point(i));
            let (dx, dy, len) = (b[0] - a[0], b[1] - a[1], distances[i] - distances[i - 1]);
            if len == 0.0 {
                continue;
            }
            let u = (x - a[0]) * dx / len + (y - a[1]) * dy / len;
            if u < -radius || u > len + radius || ((x - a[0]) * dy - (y - a[1]) * dx).abs() > 1.5 * len {
                continue;
            }
            let at = distances[i - 1] + u;
            gaps.push((at - radius, at + radius, Gap::Crossing));
        }
    }
    gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
    // сначала разрывы сливаются: карман для поворота начинается только у перекрёстка, зебра просто режет линию
    let mut merged: Vec<(f64, f64, Gap)> = vec![];
    for gap in gaps {
        match merged.last_mut() {
            Some(last) if gap.0 <= last.1 => {
                last.1 = max(last.1, gap.1);
                last.2 = last.2.max(gap.2);
            }
            _ => merged.push(gap),
        }
    }
    let (mut start, mut before) = (0.0, None);
    let mut runs = vec![];
    for (low, high, kind) in merged {
        if low > start {
            runs.push(RoadRun { from: start, to: min(length, low), before, after: Some(kind) });
        }
        start = max(start, high);
        before = Some(kind);
    }
    if start < length {
        runs.push(RoadRun { from: start, to: length, before, after: None });
    }
    runs
}

/// Граница между поворотными полосами и проездом прямо: номер справа, 0: её нет.
fn turn_pocket(rules: &RoadRules, lines: &LaneLines, count: i32) -> i32 {
    let is_forward = rules.direction.unwrap_or(0) > 0;
    let turns = if is_forward { &rules.turn_forward } else { &rules.turn_backward };
    let Some(turns) = turns.as_deref().filter(|turns| !turns.is_empty()) else {
        // у отдельной автобусной полосы справа граница остаётся
        let reserved = if is_forward { rules.bus_forward } else { rules.bus_backward };
        let is_kept = reserved == 1 && count >= 4 && !lines.has_inner_edge && !lines.is_partial_pair && lines.inset.is_none();
        return i32::from(is_kept);
    };
    let lanes: Vec<Vec<&str>> = turns.split('|').map(|lane| lane.split(';').map(str::trim).collect()).collect();
    if lanes.len() as i32 != count {
        return 0;
    }
    for (side, step) in [("left", 1), ("right", -1)] {
        let is_turn =
            |turn: &&str| *turn == side || turn.strip_prefix("slight_") == Some(side) || turn.strip_prefix("sharp_") == Some(side);
        let lane_at = |i: i32| usize::try_from(i).ok().and_then(|i| lanes.get(i));
        let mut i = if step > 0 { 0 } else { count - 1 };
        while lane_at(i).is_some_and(|lane| lane.iter().all(&is_turn)) {
            i += step;
        }
        if !lane_at(i).is_some_and(|lane| lane.contains(&"through")) {
            continue;
        }
        let boundary = if step > 0 { i } else { i + 1 };
        if boundary > 0 && boundary < count {
            return count - boundary;
        }
    }
    0
}

/// Точка ломаной, отодвинутая от оси по общей нормали: соседние отрезки сходятся без щели.
fn edge(road: &Road, track: &RoadTrack, i: usize, offset: f64) -> [f64; 3] {
    let distances = &track.distances;
    let direction = |k: usize| {
        let n = js::or(distances[k + 1] - distances[k], 1.0);
        let (a, b) = (road.point(k), road.point(k + 1));
        [(b[0] - a[0]) / n, (b[1] - a[1]) / n]
    };
    let [a, b] = direction(i.saturating_sub(1));
    let [c, d] = direction(i.min(distances.len() - 2));
    let scale = offset / max(0.7, 1.0 + a * c + b * d);
    let point = road.point(i);
    [point[0] - (b + d) * scale, point[1] + (a + c) * scale, road.height(i)]
}

/// Шов с соседней дорогой: сдвиг от оси по расстоянию.
struct SharedSeam<'a> {
    is_double: bool,
    shift_at: &'a dyn Fn(f64) -> f64,
}

struct Style {
    is_dashed: bool,
    half: f64,
    role: StripRole,
}

const fn solid(half: f64, role: StripRole) -> Style {
    Style { is_dashed: false, half, role }
}

const fn dashed(role: StripRole) -> Style {
    Style { is_dashed: true, half: 0.075, role }
}

struct LinePainter<'a> {
    road: &'a Road,
    track: &'a RoadTrack,
    /// Осевая, если она двойная.
    double_center: Option<f64>,
    paint: &'a mut dyn FnMut(Stripe),
}

impl LinePainter<'_> {
    fn stripe(&mut self, offset: f64, low: f64, high: f64, style: Style, shared: Option<&SharedSeam>) {
        if high - low < 0.05 {
            return;
        }
        let (road, track) = (self.road, self.track);
        let s = &track.distances;
        let axis_offset = match shared {
            Some(seam) => seam.is_double.then_some(0.0),
            None => self.double_center.filter(|_| style.role == StripRole::Center),
        };
        for i in 1..s.len() {
            if s[i - 1] >= high {
                break;
            }
            let (a, b) = (max(s[i - 1], low), min(s[i], high));
            if b <= a {
                continue;
            }
            let side = |off: f64| {
                let at = |i| edge(road, track, i, if shared.is_some() { 1.0 } else { off });
                let (x, y) = (at(i - 1), at(i));
                move |pos: f64| {
                    let t = (pos - s[i - 1]) / (s[i] - s[i - 1]);
                    let mut point: [f64; 3] = std::array::from_fn(|k| x[k] + (y[k] - x[k]) * t);
                    if let Some(seam) = shared {
                        // сдвиг берётся в самом месте обрезки, за концы соседней дороги он не продолжается
                        let delta = off + (seam.shift_at)(pos);
                        let (from, to) = (road.point(i - 1), road.point(i));
                        for k in 0..2 {
                            let axis = from[k] + (to[k] - from[k]) * t;
                            point[k] = axis + (point[k] - axis) * delta;
                        }
                    }
                    point
                }
            };
            let (left, right, axis) = (side(offset - style.half), side(offset + style.half), axis_offset.map(side));
            let mut quad = |u: f64, v: f64| {
                (self.paint)(Stripe {
                    quad: [left(u), left(v), right(v), right(u)],
                    is_dashed: style.is_dashed,
                    role: style.role,
                    axis: axis.as_ref().map(|axis| [axis(u), axis(v)]),
                });
            };
            if style.is_dashed {
                // фаза штрихов общая для всей дороги: на изгибах и у соседней плитки она не сбивается
                let mut k = (a / 12.0).floor() * 12.0;
                while k < b {
                    if k + 4.0 > a && min(high, k + 4.0) - max(low, k) >= 0.75 {
                        quad(max(a, k), min(b, k + 4.0));
                    }
                    k += 12.0;
                }
                continue;
            }
            // куски отсчитываются от начала отрезка: плитка по одну сторону шва режет их так же, как по другую
            let base = s[i - 1];
            let length = s[i] - base;
            let step = length / (length / if road.is_bridge { 2.2 } else { 16.0 }).ceil();
            let mut j = ((a - base) / step).floor();
            while base + j * step < b {
                let (u, v) = (max(a, base + j * step), min(b, base + (j + 1.0) * step));
                if v - u > 0.001 {
                    quad(u, v);
                }
                j += 1.0;
            }
        }
    }
}

/// Кладёт все разделители дороги. `peer_runs`: открытые куски соседней дороги по её номеру.
pub(super) fn draw_lines(
    road: &Road,
    track: &RoadTrack,
    runs: &[RoadRun],
    peer_runs: &mut dyn FnMut(usize) -> Vec<RoadRun>,
    paint: &mut dyn FnMut(Stripe),
) {
    let Some(rules) = &road.rules else { return };
    let (Some(lines), Some(lanes)) = (&rules.lines, rules.lanes) else { return };
    if lines.is_unmarked {
        return;
    }
    let direction = f64::from(rules.direction.unwrap_or(0));
    let (forward, backward) = (lanes.forward as i32, lanes.backward as i32);
    let half_width = road.width / 2.0;
    let pitch = (road.width - lines.inset.unwrap_or(0.0)) / f64::from(forward + backward);
    let center = f64::from(forward) * pitch - half_width;
    let double_center = (lines.center == Some(CenterLine::Double)).then_some(center);
    let mut painter = LinePainter { road, track, double_center, paint };
    let has_masks = lines.forward.is_some() || lines.backward.is_some();

    let boundary = if lines.is_approach { turn_pocket(rules, lines, forward + backward) } else { 0 };
    let stop_of = |run: &RoadRun| {
        if direction > 0.0 {
            (run.after == Some(Gap::Junction)).then_some(run.to)
        } else {
            (run.before == Some(Gap::Junction)).then_some(run.from)
        }
    };
    let stops: Vec<f64> = if boundary != 0 { runs.iter().filter_map(stop_of).collect() } else { vec![] };

    // общий разделитель виден только там, где разметка открыта у обеих дорог
    for seam in &lines.seams {
        let (u, v) = (seam.from, seam.to);
        let local = |t: f64| u + (t - seam.peer_from) * (v - u) / (seam.peer_to - seam.peer_from);
        let shift_at = |t: f64| direction * (half_width - seam.low - (seam.high - seam.low) * (t - u) / (v - u));
        let shared = SharedSeam { is_double: seam.is_double, shift_at: &shift_at };
        for peer in peer_runs(seam.peer) {
            let (x, y) = (local(peer.from), local(peer.to));
            for run in runs {
                let low = max(max(run.from, u), min(x, y));
                let high = min(min(run.to, v), max(x, y));
                if high - low < 0.25 {
                    continue;
                }
                if seam.is_double {
                    painter.stripe(-0.17, low, high, solid(0.08, StripRole::SharedDouble), Some(&shared));
                    painter.stripe(0.17, low, high, solid(0.08, StripRole::SharedDouble), Some(&shared));
                } else {
                    painter.stripe(0.0, low, high, solid(0.1, StripRole::SharedSingle), Some(&shared));
                }
            }
        }
    }

    for run in runs {
        let (low, high) = (run.from, run.to);
        // обрывок между двумя перекрёстками не рисуется, если разметка только угадана
        if high - low < 5.0 && (lines.is_approach || lines.center == Some(CenterLine::Approach)) && !has_masks {
            continue;
        }
        match lines.center {
            Some(CenterLine::Double) => {
                painter.stripe(center - 0.17, low, high, solid(0.08, StripRole::Center), None);
                painter.stripe(center + 0.17, low, high, solid(0.08, StripRole::Center), None);
            }
            Some(CenterLine::NoPassing | CenterLine::Contraflow) => {
                painter.stripe(center, low, high, solid(0.1, StripRole::Center), None);
            }
            Some(CenterLine::Approach) => {
                let end_left = if run.before.is_some() { min(low + 20.0, high) } else { low };
                let start_right = if run.after.is_some() { max(end_left, high - 20.0) } else { high };
                painter.stripe(center, low, end_left, solid(0.1, StripRole::Center), None);
                painter.stripe(center, end_left, start_right, dashed(StripRole::Center), None);
                painter.stripe(center, start_right, high, solid(0.1, StripRole::Center), None);
            }
            None if forward != 0 && backward != 0 => painter.stripe(center, low, high, dashed(StripRole::Center), None),
            None => {}
        }

        if road.clips_dashes && !lines.is_approach && !has_masks {
            for k in (1..forward + backward).filter(|&k| k != forward) {
                painter.stripe(f64::from(k) * pitch - half_width, low, high, dashed(StripRole::Lane), None);
            }
        }
        if lines.has_inner_edge {
            painter.stripe(direction * (half_width - 0.2), low, high, solid(0.1, StripRole::Edge), None);
        }
        if lines.is_approach {
            // зебра может разорвать карман для поворота, но начать его не может
            let stop = if direction > 0.0 { stops.iter().find(|&&stop| stop >= high) } else { stops.iter().rfind(|&&stop| stop <= low) };
            let a = stop.filter(|_| direction < 0.0).map_or(low, |stop| max(low, min(stop + 25.0, high)));
            let b = stop.filter(|_| direction > 0.0).map_or(high, |stop| min(high, max(low, stop - 25.0)));
            for k in 1..forward + backward {
                let (offset, from_right) = if direction > 0.0 {
                    (f64::from(k) * pitch - half_width, k)
                } else {
                    (half_width - f64::from(backward - k) * pitch, backward - k)
                };
                if from_right != boundary {
                    painter.stripe(offset, low, high, dashed(StripRole::Center), None);
                    continue;
                }
                painter.stripe(offset, low, a, solid(0.1, StripRole::Approach), None);
                painter.stripe(offset, a, b, dashed(StripRole::Center), None);
                painter.stripe(offset, b, high, solid(0.1, StripRole::Approach), None);
            }
        }
        if !has_masks {
            continue;
        }
        for (d, flags, count) in [(1.0, &lines.forward, forward), (-1.0, &lines.backward, backward)] {
            for i in 0..count - 1 {
                let offset = d * (f64::from(i + 1) * pitch - half_width);
                let mask = flags.as_ref().and_then(|flags| flags.get(i as usize)).copied().unwrap_or(0);
                if mask == 1 || mask == 2 {
                    // при одностороннем запрете сплошная лежит со стороны запрета
                    let side = d * if mask == 1 { -0.17 } else { 0.17 };
                    painter.stripe(offset + side, low, high, solid(0.1, StripRole::Change), None);
                    painter.stripe(offset - side, low, high, dashed(StripRole::Change), None);
                } else {
                    let style = Style { is_dashed: mask == 0, half: if mask != 0 { 0.1 } else { 0.075 }, role: StripRole::Change };
                    painter.stripe(offset, low, high, style, None);
                }
            }
        }
    }
}
