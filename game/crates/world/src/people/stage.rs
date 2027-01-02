//! Площадка с фигурами: люди стоят на ней в позах, которые им дают, с вещами в руках. Сама ходит за игроком.

pub mod mesh;
pub mod screen;

use std::f64::consts::PI;

use render::post::WalkerTrack;
use shared::geometry::PropMesh;
use shared::js::{cos, hypot, max, sin};
use shared::math::{Euler, EulerOrder, Mat4, Quat, Vec3};
use shared::people::Pose;

use super::arm_reach::{BONE_COUNT, DEGREE, Side};
use super::looks::PersonLook;
use super::poses::RELAXED;
use super::skeleton::Figure;
use mesh::{Panel, StageMesh};

/// Здесь ждут фигуры, которых сейчас не видно.
pub const UNDERGROUND: f64 = -60.0;

/// Положение в метрах, поворот в градусах.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placement {
    pub place: [f64; 3],
    /// Курс, наклон и крен.
    pub heading: f64,
    pub pitch: f64,
    pub roll: f64,
}

impl From<Placement> for Mat4 {
    fn from(Placement { place: [x, y, z], heading, pitch, roll }: Placement) -> Self {
        let turn = Quat::from(Euler::new(pitch * DEGREE, -heading * DEGREE, roll * DEGREE, EulerOrder::YXZ));
        Self::compose(Vec3::new(x, y, z), turn, Vec3::ONE)
    }
}

/// Куда поставить фигуру: место в городе, курс в радианах, высота земли.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub height: f64,
}

/// Номер кости площадки.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StageBone(usize);

/// Человек на площадке. Место меняется, когда она перешла за игроком: прежний человек больше не вернётся.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StagePersonId {
    pub slot: usize,
    visit: u32,
}

impl StagePersonId {
    /// Номер одним числом, в нём заняты 62 бита.
    pub const fn to_number(self) -> u64 {
        ((self.visit & 0x3fff_ffff) as u64) << 32 | self.slot as u64
    }

    pub const fn from_number(number: u64) -> Self {
        Self { slot: number as u32 as usize, visit: (number >> 32) as u32 & 0x3fff_ffff }
    }
}

#[derive(Clone, Debug)]
pub struct StagePerson {
    pub figure: Figure,
    pub pose: Pose,
    /// Его держат в своей позе: упал.
    is_held: bool,
    first_bone: usize,
    track: WalkerTrack,
}

/// Насколько далеко ходит игрок, пока площадка стоит на месте.
const FAR: f64 = 250.0;
/// Фигуры видны дальше, чем ходит игрок, на столько метров.
const BEYOND: f64 = 300.0;
/// Поворот площадки: зритель смотрит на неё с юга.
const TURN: f64 = PI;
/// Дальше от игрока движение фигуры не сглаживают.
const SMOOTHED: f64 = 12.0;

#[derive(Clone, Debug)]
pub struct Stage {
    x: f64,
    y: f64,
    base: f64,
    far: f64,
    is_called: bool,
    visit: u32,
    people: Vec<StagePerson>,
    bones: Vec<Mat4>,
    is_changed: bool,
    has_smoothed: bool,
    texels: Vec<f32>,
    pub mesh: StageMesh,
}

impl Default for Stage {
    fn default() -> Self {
        Self::new(FAR)
    }
}

impl Stage {
    /// `far`: когда игрок отошёл на столько метров, площадка переходит к нему.
    pub fn new(far: f64) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            base: 0.0,
            far,
            is_called: false,
            visit: 0,
            people: Vec::new(),
            bones: vec![Mat4::IDENTITY],
            is_changed: true,
            has_smoothed: false,
            texels: Vec::new(),
            mesh: StageMesh::default(),
        }
    }

    /// Высота площадки.
    pub fn base(&self) -> f64 {
        self.base
    }

    pub fn place(&self) -> [f64; 2] {
        [self.x, self.y]
    }

    /// В который раз площадку позвали: прежние люди на новом месте уже не стоят.
    pub fn visit(&self) -> u64 {
        self.visit.into()
    }

    /// Площадка стоит рядом с игроком.
    pub fn is_ready(&self) -> bool {
        self.is_called
    }

    /// Видны ли фигуры: с большой высоты их не рисуют.
    pub fn is_visible(&self, [x, y]: [f64; 2], eye_height: f64) -> bool {
        let above = eye_height - 1.7;
        let distance = hypot(&[self.x - x, self.y - y, if above > 2.0 { above } else { 0.0 }]);
        self.is_called && distance < (self.far + BEYOND) * 1.15
    }

    /// Из координат города в координаты площадки: вправо и к зрителю.
    pub fn at(&self, x: f64, y: f64) -> [f64; 2] {
        let (dx, dz) = (x - self.x, -(y - self.y));
        let (turn_cos, turn_sin) = (cos(TURN), sin(TURN));
        [dx * turn_cos - dz * turn_sin, dx * turn_sin + dz * turn_cos]
    }

    /// Из координат площадки в координаты города.
    pub fn world(&self, x: f64, z: f64) -> [f64; 2] {
        let (turn_cos, turn_sin) = (cos(TURN), sin(TURN));
        [self.x + x * turn_cos + z * turn_sin, self.y - (-x * turn_sin + z * turn_cos)]
    }

    /// Ставит на площадку человека, номер по порядку. Пока его не показали, он под землёй.
    pub fn add_person(&mut self, look: &PersonLook, is_detailed: bool) -> usize {
        let slot = self.people.len();
        let first_bone = self.bones.len();
        let height = look.height.unwrap_or(Figure::usual_height(look.is_female));
        let figure = Figure::new(slot as f64, UNDERGROUND, 0.0, height);
        self.bones.extend(figure.bones);
        self.mesh.add_person(&look.model(is_detailed), first_bone);
        self.people.push(StagePerson { figure, pose: RELAXED, is_held: false, first_bone, track: WalkerTrack::default() });
        self.is_changed = true;
        slot
    }

    /// Кость, за которую двигают предмет.
    pub fn add_bone(&mut self) -> StageBone {
        self.bones.push(Mat4::IDENTITY);
        self.is_changed = true;
        StageBone(self.bones.len() - 1)
    }

    pub fn set_bone(&mut self, bone: StageBone, placement: Placement) {
        self.bones[bone.0] = placement.into();
        self.is_changed = true;
    }

    /// Вешает предмет на кость.
    pub fn add_thing(&mut self, bone: StageBone, thing: &PropMesh) {
        self.mesh.add_thing(thing, bone.0, &Placement::default().into());
    }

    /// Вкладывает предмет человеку в правую руку.
    pub fn add_to_hand(&mut self, slot: usize, thing: &PropMesh) {
        let [x, y, z] = Side::Right.place([0.226, 0.83, 0.03]);
        let bone = self.people[slot].first_bone + Side::Right.hand_bone();
        self.mesh.add_thing(thing, bone, &(Mat4::translation(x, y, z) * Mat4::from(Placement::default())));
    }

    /// Крепит табличку человеку на туловище.
    pub fn add_to_chest(&mut self, slot: usize, panel: &Panel) {
        self.mesh.add_panel(panel, self.people[slot].first_bone + 1);
    }

    pub fn people(&self) -> &[StagePerson] {
        &self.people
    }

    pub fn person_id(&self, slot: usize) -> StagePersonId {
        StagePersonId { slot, visit: self.visit }
    }

    /// Пусто, если площадка с тех пор перешла или ушла.
    pub fn person(&self, id: StagePersonId) -> Option<&StagePerson> {
        self.people.get(id.slot).filter(|_| self.is_called && id.visit == self.visit)
    }

    /// Зовёт площадку к игроку. `ground`: высота земли под точкой, не выше заданной.
    pub fn call(&mut self, x: f64, y: f64, ground: impl Fn(f64, f64, f64) -> Option<f64>) {
        if self.is_called && hypot(&[x - self.x, self.y - y]) <= self.far {
            return;
        }
        (self.x, self.y) = (x, y);
        self.base = max(0.0, ground(x, y, 0.0).unwrap_or(0.0));
        self.is_called = true;
        self.visit += 1;
        for slot in 0..self.people.len() {
            self.release(slot);
            self.hide(slot);
        }
    }

    pub fn dismiss(&mut self) {
        self.is_called = false;
    }

    fn pose(&mut self, slot: usize, pose: &Pose) {
        let person = &mut self.people[slot];
        person.pose = *pose;
        person.figure.pose(pose);
        self.bones[person.first_bone..][..BONE_COUNT].copy_from_slice(&person.figure.bones);
        self.is_changed = true;
    }

    fn put(&mut self, slot: usize, [x, y, z]: [f64; 3], heading: f64) {
        let figure = &mut self.people[slot].figure;
        (figure.x, figure.y, figure.z, figure.heading) = (x, y, z, heading);
    }

    /// Убирает фигуру под землю.
    pub fn hide(&mut self, slot: usize) {
        if !self.people[slot].is_held {
            self.put(slot, [slot as f64, UNDERGROUND, 0.0], 0.0);
            self.pose(slot, &Pose::default());
        }
    }

    /// Ставит фигуру в город. Упавшая остаётся лежать, где лежит.
    pub fn show(&mut self, slot: usize, standing: Standing, pose: &Pose) {
        if self.people[slot].is_held {
            return;
        }
        let [x, z] = self.at(standing.x, standing.y);
        self.put(slot, [x, standing.height - self.base, z], (standing.yaw * 180.0) / PI);
        self.pose(slot, pose);
    }

    /// Человек упал: чужие просьбы больше не меняют его места и позы.
    pub fn hold(&mut self, slot: usize) {
        self.people[slot].is_held = true;
    }

    /// Кладёт упавшего.
    pub fn lay(&mut self, slot: usize, place: [f64; 3], heading: f64, pose: &Pose) {
        self.put(slot, place, heading);
        self.pose(slot, pose);
    }

    pub fn release(&mut self, slot: usize) {
        self.people[slot].is_held = false;
    }

    /// Правая рука человека в городе: x, y и высота.
    pub fn right_hand(&self, slot: usize) -> [f64; 3] {
        let hand = self.people[slot].figure.hand(Side::Right);
        let [x, y] = self.world(hand.x, hand.z);
        [x, y, hand.y + self.base]
    }

    /// Точка в осях туловища человека, переведённая в оси площадки.
    pub fn chest_point(&self, slot: usize, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let Vec3 { x, y, z } = self.people[slot].figure.bones[1].transform_point(Vec3::new(x, y, z));
        [x, y, z]
    }

    /// Кости всех фигур для видеокарты, если что-то изменилось. `smooth`: номер сдвига для сглаживания, 0, если его нет.
    pub fn bone_texels(&mut self, player: [f64; 2], mut smooth: impl FnMut(&mut WalkerTrack, Vec3) -> usize) -> Option<&[f32]> {
        if !self.is_changed && !self.has_smoothed {
            return None;
        }
        self.texels.resize(self.bones.len() * 16, 0.0);
        for (texels, bone) in self.texels.as_chunks_mut::<16>().0.iter_mut().zip(&self.bones) {
            *texels = bone.elements.map(|number| number as f32);
        }
        self.has_smoothed = false;
        if std::mem::take(&mut self.is_changed) {
            let [near_x, near_z] = self.at(player[0], player[1]);
            for slot in 0..self.people.len() {
                let first = self.people[slot].first_bone;
                let [x, y, z] = [12, 13, 14].map(|i| self.bones[first].elements[i]);
                if (x - near_x).abs() >= SMOOTHED || (z - near_z).abs() >= SMOOTHED {
                    continue;
                }
                let [world_x, world_y] = self.world(x, z);
                let shift = smooth(&mut self.people[slot].track, Vec3::new(world_x, world_y, self.base + y));
                if shift > 0 {
                    self.has_smoothed = true;
                    for bone in first..first + BONE_COUNT {
                        self.texels[bone * 16 + 7] = shift as f32;
                    }
                }
            }
        }
        Some(&self.texels)
    }

    /// Куда поставить всю площадку в осях сцены.
    pub fn transform(&self) -> Mat4 {
        Mat4::translation(self.x, self.base, -self.y) * Mat4::rotation_y(TURN)
    }

    pub fn bone_count(&self) -> usize {
        self.bones.len()
    }
}
