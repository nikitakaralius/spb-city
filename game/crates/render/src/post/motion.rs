use super::targets::Frame;
use super::uniforms::{MOVERS, PostUniforms, WALKERS, set_slot};
use shared::js;
use shared::math::{Mat4, Vec3, Vec4};

/// Где машина стояла в этом и в прошлом кадре. Лежит у самой машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleTrack {
    place: Vec3,
    heading: f64,
    seen: i64,
    previous: Vec3,
    previous_heading: f64,
    was_seen: bool,
}

impl Default for VehicleTrack {
    fn default() -> Self {
        Self { place: Vec3::ZERO, heading: 0., seen: -9, previous: Vec3::ZERO, previous_heading: 0., was_seen: false }
    }
}

/// Где человек стоял в прошлом кадре. Лежит у самого человека.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkerTrack {
    place: Vec3,
    seen: i64,
}

impl Default for WalkerTrack {
    fn default() -> Self {
        Self { place: Vec3::ZERO, seen: -9 }
    }
}

/// Половина ширины, половина длины и высота машины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleBox {
    pub half_width: f64,
    pub half_length: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug)]
struct Mover {
    track: VehicleTrack,
    size: VehicleBox,
    distance: f64,
}

/// Движение машин, прохожих и транспорта игрока с прошлого кадра, чтобы сглаживание не смазывало их.
#[derive(Debug, Default)]
pub struct Motion {
    movers: Vec<Mover>,
    walkers: usize,
    own_box: Vec4,
    own_previous: Option<Mat4>,
    own_extra: Option<Mat4>,
}

impl Motion {
    /// Место машины в этом кадре: x, y города и высота.
    pub fn track_vehicle(&mut self, frame: &Frame, track: &mut VehicleTrack, place: Vec3, heading: f64, size: VehicleBox, distance: f64) {
        if !frame.is_temporal {
            return;
        }
        let now = i64::from(frame.index);
        if track.seen != now {
            *track = VehicleTrack {
                place,
                heading,
                seen: now,
                previous: track.place,
                previous_heading: track.heading,
                was_seen: track.seen == now - 1,
            };
        }
        let moved = (place.x - track.previous.x).abs() + (place.y - track.previous.y).abs();
        if track.was_seen && (0.0005..=6.).contains(&moved) {
            self.movers.push(Mover { track: *track, size, distance });
        }
    }

    /// Номер сдвига для этого человека: его передают шейдеру. 0: человек стоит.
    pub fn track_walker(&mut self, frame: &Frame, uniforms: &PostUniforms, track: &mut WalkerTrack, place: Vec3) -> usize {
        if !frame.is_temporal {
            return 0;
        }
        let now = i64::from(frame.index);
        let old = std::mem::replace(track, WalkerTrack { place, seen: now });
        let moved = place - old.place;
        let squared = moved.length_squared();
        if old.seen != now - 1 || !(1e-8..=4.).contains(&squared) || self.walkers > WALKERS - 2 {
            return 0;
        }
        self.walkers += 1;
        set_slot(&uniforms.walkers, self.walkers, Vec4::new(moved.x, moved.z, -moved.y, 0.));
        self.walkers
    }

    /// Транспорт игрока: шар вокруг него и место в мире. `extra`: лишний поворот, которого в матрице нет.
    pub fn track_own(&mut self, uniforms: &PostUniforms, ball: Vec4, matrix: &Mat4, extra: Option<Mat4>) {
        self.own_extra = extra;
        uniforms.own_to_previous.set(self.own_previous.map_or(Mat4::IDENTITY, |previous| previous * matrix.inverse()));
        self.own_previous = Some(*matrix);
        self.own_box = ball;
    }

    pub(super) fn load_own(&mut self, frame: &Frame, uniforms: &PostUniforms, previous_screen: &Mat4, from_screen: &Mat4) {
        self.walkers = 0;
        if self.own_previous.is_some() && frame.reset == 0 {
            let moved = *previous_screen * uniforms.own_to_previous.mat4() * *from_screen;
            uniforms.own_to_previous.set(self.own_extra.map_or(moved, |extra| moved * extra));
        }
    }

    pub(super) fn load_movers(&mut self, frame: &Frame, uniforms: &PostUniforms) {
        self.movers.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        let count = if frame.reset > 0 { 0 } else { self.movers.len().min(MOVERS) };
        uniforms.mover_count.set(count as f64);
        for (slot, Mover { track, size, .. }) in self.movers.drain(..).take(count).enumerate() {
            let VehicleTrack { place, heading, previous, previous_heading, .. } = track;
            set_slot(&uniforms.mover_places, slot, Vec4::new(place.x, -place.y, place.z, size.height));
            set_slot(&uniforms.mover_sizes, slot, Vec4::new(js::sin(heading), js::cos(heading), size.half_width, size.half_length));
            set_slot(&uniforms.mover_previous, slot, Vec4::new(previous.x, -previous.y, previous.z - place.z, previous_heading));
        }
        let is_known = self.own_previous.is_some() && frame.reset == 0;
        uniforms.own_box.set(if is_known { self.own_box } else { Vec4 { w: 0., ..self.own_box } });
    }

    pub(super) fn end_frame(&mut self) {
        if self.own_box.w <= 0. {
            self.own_previous = None;
        }
        self.own_box.w = 0.;
    }
}
