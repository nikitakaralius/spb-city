use super::WaterViewer;
use super::canvas::Canvas;
use super::surface::WaterStage;
use super::uniforms::WaterUniforms;
use super::wake_mesh::{MAX_RINGS, MAX_TRAILS, WAKE_POINTS, WakeMesh};
use gpu::scene::{MaterialKey, Store};
use shared::js;
use shared::math::{Vec4, length2};
use std::collections::VecDeque;

/// Сторона карты следов, м.
const SPAN: f64 = 300.0;
const PIXELS: u32 = 512;

/// Кто оставляет след.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Vessel {
    /// катер игрока
    Player,
    /// судно на маршруте, по номеру
    Ship(u32),
    /// корабль речного праздника
    Festival,
}

/// Где судно и какое оно.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VesselPose {
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub half_width: f64,
    pub length: f64,
    pub speed: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct WakePoint {
    pub place: [f32; 2],
    pub time: f32,
}

/// След судна: где был нос в последние секунды, свежее в начале.
#[derive(Clone, Debug)]
pub(super) struct WakeTrail {
    pub points: VecDeque<WakePoint>,
    pub half_width: f64,
    pub ship_length: f64,
    pub speed: f64,
    pub bow: [f64; 2],
    pub heading: f64,
    seen_at: u32,
}

/// Круг от всплеска.
#[derive(Clone, Copy, Debug)]
pub(super) struct SplashRing {
    pub place: [f64; 2],
    pub start: f64,
    pub strength: f64,
}

/// Следы судов и круги от всплесков, нарисованные на карте вокруг игрока.
#[derive(Debug)]
pub struct ShipWakes {
    canvas: Canvas,
    mesh: WakeMesh,
    trails: Vec<(Vessel, WakeTrail)>,
    rings: VecDeque<SplashRing>,
    /// телефон рисует карту не каждый кадр
    is_mobile: bool,
    /// сколько раз карту рисовали и сколько раз звали
    turn: u32,
    calls: u32,
}

impl WakeTrail {
    /// След нового судна: первые три точки за кормой.
    fn new(pose: &VesselPose, [x, y]: [f64; 2], now: f64) -> Self {
        let point = |i: u32| {
            let back = f64::from(i);
            let place = [
                (x - js::sin(pose.heading) * back * pose.length * 0.5) as f32,
                (y - js::cos(pose.heading) * back * pose.length * 0.5) as f32,
            ];
            WakePoint { place, time: (now - back) as f32 }
        };
        Self {
            points: (0..3).map(point).collect(),
            half_width: pose.half_width,
            ship_length: pose.length,
            speed: 0.0,
            bow: [x, y],
            heading: pose.heading,
            seen_at: 0,
        }
    }
}

impl ShipWakes {
    pub(super) fn new(store: &mut Store, material: MaterialKey, is_mobile: bool) -> Self {
        let mesh = WakeMesh::new();
        let mut canvas = Canvas::new(store, material, PIXELS);
        canvas.set_geometry(store, mesh.geometry());
        Self { canvas, mesh, trails: Vec::new(), rings: VecDeque::new(), is_mobile, turn: 0, calls: 0 }
    }

    /// Судно здесь в этом кадре. now: время волн.
    pub fn track(&mut self, vessel: Vessel, pose: &VesselPose, viewer: &WaterViewer, now: f64) {
        if (pose.x - viewer.x).abs() > 190.0 || (pose.y - viewer.y).abs() > 190.0 {
            return;
        }
        let bow = [pose.x + js::sin(pose.heading) * pose.length * 0.46, pose.y + js::cos(pose.heading) * pose.length * 0.46];
        let at = match self.trails.iter().position(|(known, _)| *known == vessel) {
            Some(at) => at,
            None if self.trails.len() >= MAX_TRAILS => return,
            None => {
                self.trails.push((vessel, WakeTrail::new(pose, bow, now)));
                self.trails.len() - 1
            }
        };
        let trail = &mut self.trails[at].1;
        trail.seen_at = self.turn;
        trail.speed += (pose.speed.abs() - trail.speed) * 0.1;
        (trail.bow, trail.heading) = (bow, pose.heading);
        let last = trail.points[0].place;
        if length2(bow[0] - f64::from(last[0]), bow[1] - f64::from(last[1])) > 1.4 + pose.length * 0.05 {
            trail.points.truncate(WAKE_POINTS - 1);
            trail.points.push_front(WakePoint { place: bow.map(|part| part as f32), time: now as f32 });
        }
    }

    /// По воде пойдёт круг.
    pub fn splash(&mut self, x: f64, y: f64, strength: f64, now: f64) {
        if self.rings.len() >= MAX_RINGS {
            self.rings.pop_front();
        }
        self.rings.push_back(SplashRing { place: [x, y], start: now, strength });
    }

    fn forget_old(&mut self, now: f64) {
        let turn = i64::from(self.turn);
        self.trails.retain_mut(|(_, trail)| {
            let seen_at = i64::from(trail.seen_at);
            if seen_at < turn - 1 {
                trail.speed *= 0.97;
            }
            seen_at >= turn - 400
        });
        self.rings.retain(|ring| now - ring.start <= 3.5 && now >= ring.start);
    }

    pub(super) fn step(&mut self, stage: &mut WaterStage, uniforms: &WaterUniforms, viewer: &WaterViewer) {
        self.calls += 1;
        if self.is_mobile && !self.calls.is_multiple_of(if viewer.eye_height > 30.0 { 4 } else { 2 }) {
            return;
        }
        let now = stage.sea.time();
        self.turn += 1;
        self.forget_old(now);
        self.mesh.clear();
        self.trails.iter().for_each(|(_, trail)| self.mesh.add_trail(trail, now));
        self.rings.iter().for_each(|ring| self.mesh.add_ring(ring, now));
        if !self.mesh.upload(stage.store, self.canvas.geometry()) {
            uniforms.wake_place.set(Vec4 { w: 0.0, ..uniforms.wake_place.vec4() });
            return;
        }
        let texel = SPAN / f64::from(PIXELS);
        let [x, y] = [viewer.x, viewer.y].map(|value| js::round(value / texel) * texel);
        uniforms.wake_place.set(Vec4::new(x, y, 1.0 / SPAN, 1.0 / f64::from(PIXELS)));
        let picture = self.canvas.draw(stage, true);
        uniforms.wakes.set(Some(picture));
    }
}
