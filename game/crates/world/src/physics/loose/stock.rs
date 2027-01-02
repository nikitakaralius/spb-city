//! Все предметы улицы: тела, слоты в общей сетке и места, на которых они стоят.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::ops::Range;

use shared::geometry::PropMesh;
use shared::js;
use shared::math::Vec3;
use shared::random::Random;

use super::groups::{GROUPS, PropKind};
use super::kinds::{MANNEQUIN_JOINTS, MANNEQUIN_PARTS, MANNEQUIN_PLACES, body_type};
use super::shapes::{self, ShapeBuilder};
use super::slots::SlotMesh;
use super::street::{Street, TileKey};
use super::survey::{WaterState, is_on_road, survey};
use super::wall_grids::WallGrids;
use crate::physics::rigid::{Joint, PhysicsWorld, rotation_of};

const ROAD_HEIGHT: f64 = 0.03;

/// Номер предмета: группа и место в ней.
pub(super) type UnitId = (usize, usize);

/// Предмет целиком: тела, соединения и место на плитке, откуда он взят.
#[derive(Clone, Debug)]
pub struct PropUnit {
    pub kind: PropKind,
    pub variant: usize,
    pub is_present: bool,
    /// Плитка и номер места на ней.
    pub spot: Option<(TileKey, usize)>,
    pub bodies: Range<usize>,
    pub(super) joints: Range<usize>,
    /// Есть и на слабых устройствах.
    pub is_lite: bool,
    /// Урна уже рассыпала мусор.
    pub(super) is_spilled: bool,
}

/// Что помнят о теле сверх физики.
#[derive(Clone, Copy, Debug)]
pub(super) struct BodyNote {
    pub unit: UnitId,
    pub slot: usize,
    /// Где поставили, по x и z.
    pub home: [f64; 2],
    pub last_touch: f64,
    pub last_hit: f64,
    pub was_awake: bool,
}

/// Что стоит на месте плитки.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpotState {
    Empty,
    Taken(usize),
    /// Ком рассыпался, второго здесь не будет.
    Gone,
}

#[derive(Clone, Debug)]
pub(super) struct PropStock {
    pub physics: PhysicsWorld,
    pub mesh: SlotMesh,
    pub groups: Vec<Vec<PropUnit>>,
    pub notes: Vec<BodyNote>,
    pub grids: WallGrids,
    pub tile_spots: HashMap<TileKey, Vec<SpotState>>,
}

/// Чем рисуют предметы. В игре это [`PropMesh`], проверки подставляют своё.
pub type DrawShape<'a> = dyn FnMut(&mut dyn FnMut(&mut dyn ShapeBuilder)) -> PropMesh + 'a;

impl PropStock {
    pub fn new() -> Self {
        Self {
            physics: PhysicsWorld::new(),
            mesh: SlotMesh::new(),
            groups: GROUPS.iter().map(|_| Vec::new()).collect(),
            notes: Vec::new(),
            grids: WallGrids::default(),
            tile_spots: HashMap::new(),
        }
    }

    /// Заводит тела и слоты всех групп: набор для слабых устройств или добавку к нему.
    pub fn add_set(&mut self, is_lite: bool, draw: &mut DrawShape) {
        for (group, spec) in GROUPS.iter().enumerate() {
            let variants = if is_lite { 0..spec.lite_count } else { spec.lite_count..spec.full_count };
            for variant in variants {
                self.add_unit(group, spec.kind, variant, is_lite, draw);
            }
        }
    }

    fn add_unit(&mut self, group: usize, kind: PropKind, variant: usize, is_lite: bool, draw: &mut DrawShape) {
        let first_body = self.physics.bodies.len();
        let id = (group, self.groups[group].len());
        for thing in kind.parts() {
            self.physics.add(body_type(thing));
            let slot = self.mesh.append(&draw(&mut |builder| shapes::draw(thing, variant, builder)));
            self.notes.push(BodyNote { unit: id, slot, home: [0.0; 2], last_touch: 0.0, last_hit: 0.0, was_awake: false });
        }
        let first_joint = self.physics.joints.len();
        if kind == PropKind::Mannequin {
            self.physics.joints.extend(MANNEQUIN_JOINTS.map(|(a, b, [x, y, z], limit)| {
                let anchor = |part: usize| {
                    let [px, py, pz] = MANNEQUIN_PLACES[part];
                    Vec3::new(x - px, y - py, z - pz)
                };
                Joint {
                    a: first_body + a,
                    b: first_body + b,
                    anchor_a: anchor(a),
                    anchor_b: anchor(b),
                    min_alignment: Some(limit),
                    break_distance: None,
                    is_on: false,
                }
            }));
        }
        self.groups[group].push(PropUnit {
            kind,
            variant,
            is_present: false,
            spot: None,
            bodies: first_body..self.physics.bodies.len(),
            joints: first_joint..self.physics.joints.len(),
            is_lite,
            is_spilled: false,
        });
    }

    pub fn units_of(&self, kind: PropKind) -> &[PropUnit] {
        &self.groups[kind.group()]
    }

    /// Ставит слот тела между двумя шагами физики: `alpha` 1 означает точное место.
    pub fn pose(&mut self, body: usize, alpha: f64) {
        let slot = self.notes[body].slot;
        let body = &self.physics.bodies[body];
        if !body.is_present {
            self.mesh.hide(slot);
        } else if alpha >= 1.0 || !body.is_awake {
            self.mesh.set(slot, &body.rotation, body.place);
        } else {
            let (to, from) = (body.turn, body.previous.turn);
            let sign = if to[0] * from[0] + to[1] * from[1] + to[2] * from[2] + to[3] * from[3] < 0.0 { -1.0 } else { 1.0 };
            let turn = [0, 1, 2, 3].map(|i| from[i] * sign + (to[i] - from[i] * sign) * alpha);
            let scale = 1.0 / (turn[0] * turn[0] + turn[1] * turn[1] + turn[2] * turn[2] + turn[3] * turn[3]).sqrt();
            let start = body.previous.place;
            self.mesh.set(slot, &rotation_of(turn.map(|part| part * scale)), start + (body.place - start) * alpha);
        }
    }

    pub fn pose_moving(&mut self, alpha: f64) {
        for index in 0..self.notes.len() {
            let is_awake = self.physics.bodies[index].is_awake;
            if std::mem::replace(&mut self.notes[index].was_awake, is_awake) || is_awake {
                self.pose(index, if is_awake { alpha } else { 1.0 });
            }
        }
    }

    pub fn survey(&mut self, body: usize, street: &dyn Street, water: WaterState) {
        survey(&mut self.physics.bodies[body], &mut self.grids, street, water);
    }

    /// Убирает предмет с улицы и освобождает его место.
    pub fn release(&mut self, (group, index): UnitId) {
        let unit = &mut self.groups[group][index];
        if !std::mem::take(&mut unit.is_present) {
            return;
        }
        for body in unit.bodies.clone() {
            self.physics.bodies[body].is_present = false;
            self.physics.bodies[body].is_awake = false;
            self.mesh.hide(self.notes[body].slot);
        }
        for joint in &mut self.physics.joints[unit.joints.clone()] {
            joint.is_on = false;
        }
        if let Some((tile, spot)) = unit.spot.take()
            && let Some(spots) = self.tile_spots.get_mut(&tile)
        {
            spots[spot] = SpotState::Empty;
        }
    }

    /// Ставит предмет на землю. false: в этой точке вода.
    pub fn place(&mut self, (group, index): UnitId, [x, y]: [f64; 2], yaw: f64, lift: f64, street: &dyn Street, water: WaterState) -> bool {
        let Some(ground) = street.ground(x, y, 1.0) else { return false };
        let unit = &mut self.groups[group][index];
        unit.is_present = true;
        unit.is_spilled = false;
        let (kind, variant, bodies, joints) = (unit.kind, unit.variant, unit.bodies.clone(), unit.joints.clone());
        let base = if is_on_road(x, y, street) { ROAD_HEIGHT } else { ground };
        let heading = PI - yaw;
        for (part, body) in bodies.clone().enumerate() {
            let [place_x, place_y, place_z] = match kind {
                PropKind::Snowman => [x, base + [0.4, 1.05, 1.51][part], -y],
                PropKind::Mannequin => {
                    let (sin, cos) = (js::sin(heading), js::cos(heading));
                    let [px, py, pz] = MANNEQUIN_PLACES[part];
                    [x + px * cos + pz * sin, base + py + 0.02, -y - px * sin + pz * cos]
                }
                _ => [x, base + kind.rest_height() + lift, -y],
            };
            let body = &mut self.physics.bodies[body];
            body.face(heading, 0.0, 0.0).put(place_x, place_y, place_z);
            body.is_present = true;
            body.is_awake = false;
            body.is_shattered = false;
            body.collision_group = if kind == PropKind::Mannequin { variant as u32 + 1 } else { 0 };
        }
        for body in bodies {
            let place = self.physics.bodies[body].place;
            self.notes[body].home = [place.x, place.z];
            self.survey(body, street, water);
            self.pose(body, 1.0);
        }
        for joint in &mut self.physics.joints[joints] {
            joint.is_on = true;
        }
        true
    }

    /// Свободный предмет вида, а если все на улице, то самый старый из них.
    fn borrow(&mut self, kind: PropKind, is_rich: bool) -> UnitId {
        let group = kind.group();
        let mut oldest = (group, 0);
        let mut oldest_age = -1.0;
        for (index, unit) in self.groups[group].iter().enumerate().filter(|(_, unit)| is_rich || unit.is_lite) {
            if !unit.is_present {
                return (group, index);
            }
            let age = self.physics.bodies[unit.bodies.start].age;
            if age > oldest_age {
                (oldest, oldest_age) = ((group, index), age);
            }
        }
        self.release(oldest);
        oldest
    }

    /// Бросает предмет в сцену с этой скоростью. Возвращает номер тела.
    pub fn spawn(&mut self, kind: PropKind, place: Vec3, velocity: Vec3, is_rich: bool, random: &mut dyn Random) -> usize {
        let (group, index) = self.borrow(kind, is_rich);
        let unit = &mut self.groups[group][index];
        unit.is_present = true;
        unit.is_spilled = false;
        let index = unit.bodies.start;
        let body = &mut self.physics.bodies[index];
        body.face(random.unit() * 6.0, 0.0, 0.0).put(place.x, place.y, place.z);
        body.is_present = true;
        body.is_shattered = false;
        body.wake();
        body.velocity = velocity;
        index
    }
}

const _: () = assert!(MANNEQUIN_PARTS == MANNEQUIN_PLACES.len());
