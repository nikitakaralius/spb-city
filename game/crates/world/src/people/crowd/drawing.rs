use std::f64::consts::PI;
use std::sync::Arc;

use shared::js::{cos, max, min, round, sin};
use shared::math::clamp;
use shared::random::Random;

use super::appearance::Appearance;
use super::breath::{BREATH_LIMIT, Breath, breath_of};
use super::combined_person::build_combined_person;
use super::gait::update_gait;
use super::pedestrians::{PEDESTRIANS, PedestrianKind};
use super::person::{Act, People, Person, PersonId};
use super::person_geometry::{PERSON_NUMBERS, PersonGeometry};
use super::reactions::{Reactions, Viewer};
use super::stance::{Frames, Stance, choose_frames, choose_stance};
use crate::people::accessories::Thing;
use crate::people::body::build_person;
use crate::people::clips::Clip;
use crate::people::far_person::build_far_person;

/// Модель, которой рисуют человека: общая по удалению или своя у типажа.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PersonModelKind {
    /// Общая, со всеми вещами, и крупными тоже.
    Bulky,
    /// Общая, без коробов, колясок и собак.
    Plain,
    Far,
    Pedestrian(PedestrianKind, bool),
}

impl PersonModelKind {
    /// Сколько человек помещается в один вызов.
    pub const fn capacity(self) -> usize {
        match self {
            Self::Bulky => 60,
            Self::Plain => 160,
            Self::Far => 260,
            Self::Pedestrian(..) => 48,
        }
    }

    pub fn build(self) -> PersonGeometry {
        match self {
            Self::Bulky => PersonGeometry::new(&build_combined_person(true), false),
            Self::Plain => PersonGeometry::new(&build_combined_person(false), false),
            Self::Far => PersonGeometry::new(&build_far_person(), false),
            Self::Pedestrian(kind, is_winter) => {
                let outfit = kind.pedestrian().outfit(is_winter);
                PersonGeometry::new(&build_person(outfit, true), outfit.is_kid)
            }
        }
    }
}

/// Люди одной модели на этот кадр.
#[derive(Clone, Debug)]
pub struct CrowdBatch {
    pub kind: PersonModelKind,
    pub geometry: Arc<PersonGeometry>,
    /// По `PERSON_NUMBERS` чисел на человека.
    pub instances: Vec<f32>,
    /// Сколько индексов рисовать: без дождя зонты пропускаются.
    pub index_count: usize,
}

impl CrowdBatch {
    fn new(kind: PersonModelKind) -> Self {
        let geometry = Arc::new(kind.build());
        let index_count = geometry.indices.len();
        Self { kind, geometry, instances: Vec::with_capacity(kind.capacity() * PERSON_NUMBERS), index_count }
    }

    pub fn count(&self) -> usize {
        self.instances.len() / PERSON_NUMBERS
    }

    fn is_full(&self) -> bool {
        self.count() >= self.kind.capacity()
    }
}

/// Идущий рядом: куда и как быстро сдвигать его между расчётами толпы.
#[derive(Clone, Copy, Debug)]
pub struct Mover {
    pub person: PersonId,
    batch: usize,
    offset: usize,
    velocity: [f64; 2],
    frames_per_second: f64,
    last_frame: f64,
}

/// Что толпе нужно знать о кадре.
pub struct CrowdMoment<'a> {
    pub viewer: Viewer,
    /// Начало координат сетки: от него отсчитаны места.
    pub origin: [f64; 2],
    pub now: f64,
    pub is_winter: bool,
    /// От 0 до 1.
    pub rain: f64,
    pub night: f64,
    /// Уровень качества от 0 до 3.
    pub quality: usize,
    /// Экономный режим: подробных людей меньше.
    pub is_lean: bool,
    /// Под крышей пара изо рта нет.
    pub has_breath: bool,
    /// Можно ли сейчас строить новую сетку.
    pub can_build: &'a mut dyn FnMut() -> bool,
    /// Номер следа человека для сглаживания, ноль: следа нет.
    pub track: Option<&'a mut dyn FnMut(PersonId, [f64; 3]) -> f64>,
}

/// Границы подробности на этот кадр, в квадратах метров.
struct Ranges {
    near: f64,
    middle: f64,
    height: f64,
}

/// Раскладывает прохожих по моделям и пишет их позы.
#[derive(Clone, Debug, Default)]
pub struct CrowdDrawing {
    batches: Vec<CrowdBatch>,
    breath: Vec<Breath>,
    movers: Vec<Mover>,
    frame_counter: u32,
    is_build_deferred: bool,
    warm_step: usize,
    origin: [f64; 2],
}

const BULKY_THINGS: u32 = Thing::DeliveryBox.bit() | Thing::Cart.bit() | Thing::Pram.bit() | Thing::Dog.bit();

/// Человек, готовый к рисованию.
struct Posed<'a> {
    id: PersonId,
    person: &'a Person,
    look: &'a Appearance,
    stance: Stance,
    frames: Frames,
    distance_sq: f64,
}

/// Сидящему без дела находит занятие.
fn seat_act(seed: f64, sits_in_pair: bool) -> Act {
    let clip = if sits_in_pair {
        if seed < 0.5 { Clip::SitTalk } else { Clip::SitPhone }
    } else {
        [Clip::Sit, Clip::SitPhone, Clip::Feed][(seed * 3.0).floor() as usize % 3]
    };
    Act::forever(clip)
}

impl CrowdDrawing {
    pub fn batches(&self) -> &[CrowdBatch] {
        &self.batches
    }

    pub fn breath(&self) -> &[Breath] {
        &self.breath
    }

    pub fn movers(&self) -> &[Mover] {
        &self.movers
    }

    /// Начало координат последнего расчёта: места отсчитаны от него и тогда, когда люди только скользят.
    pub fn origin(&self) -> [f64; 2] {
        self.origin
    }

    /// Где на карте сейчас нарисованы идущие рядом.
    pub fn places(&self) -> impl Iterator<Item = (PersonId, [f64; 2])> {
        self.movers.iter().map(|mover| {
            let place = &self.batches[mover.batch].instances[mover.offset..];
            (mover.person, [self.origin[0] + f64::from(place[0]), self.origin[1] - f64::from(place[2])])
        })
    }

    pub fn triangle_count(&self) -> usize {
        self.batches.iter().map(|batch| batch.count() * batch.geometry.triangle_count()).sum()
    }

    /// Никого не рисовать.
    pub fn hide(&mut self) {
        self.batches.iter_mut().for_each(|batch| batch.instances.clear());
        self.breath.clear();
        self.movers.clear();
    }

    fn find(&self, kind: PersonModelKind) -> Option<usize> {
        self.batches.iter().position(|batch| batch.kind == kind)
    }

    fn get_or_build(&mut self, kind: PersonModelKind) -> usize {
        self.find(kind).unwrap_or_else(|| {
            self.batches.push(CrowdBatch::new(kind));
            self.batches.len() - 1
        })
    }

    /// Строит модели заранее, по одной за вызов: общие, потом самых частых типажей.
    pub fn warm(&mut self, is_winter: bool) {
        match self.warm_step {
            step @ 0..3 => {
                self.get_or_build([PersonModelKind::Far, PersonModelKind::Plain, PersonModelKind::Bulky][step]);
            }
            step @ 3..9 => {
                let mut order: Vec<_> = PEDESTRIANS.iter().collect();
                order.sort_by(|a, b| b.weight.total_cmp(&a.weight));
                self.get_or_build(PersonModelKind::Pedestrian(order[step - 3].kind, is_winter));
            }
            _ => {}
        }
        self.warm_step += 1;
    }

    fn allows_build(&mut self, moment: &mut CrowdMoment<'_>) -> bool {
        let is_allowed = (moment.can_build)();
        self.is_build_deferred = !is_allowed;
        is_allowed
    }

    /// Готовит модели к новому расчёту: недостающие строятся по одной за кадр.
    fn start_frame(&mut self, moment: &mut CrowdMoment<'_>) -> bool {
        self.get_or_build(PersonModelKind::Far);
        self.frame_counter = (self.frame_counter + 1) & 3;
        let mut can_build = self.frame_counter == 0 || self.is_build_deferred;
        for kind in [PersonModelKind::Plain, PersonModelKind::Bulky] {
            if self.find(kind).is_none() && can_build && self.allows_build(moment) {
                self.get_or_build(kind);
                can_build = false;
            }
        }
        self.batches.iter_mut().for_each(|batch| batch.instances.clear());
        self.movers.clear();
        self.breath.clear();
        can_build
    }

    fn pick_batch(
        &mut self,
        look: &Appearance,
        parts: u32,
        distance_sq: f64,
        ranges: &Ranges,
        can_build: &mut bool,
        moment: &mut CrowdMoment<'_>,
    ) -> Option<usize> {
        let far = self.get_or_build(PersonModelKind::Far);
        let plain = self.find(PersonModelKind::Plain);
        let bulky = self.find(PersonModelKind::Bulky);
        let mut batch = far;
        if distance_sq + ranges.height < ranges.middle {
            batch = if parts & BULKY_THINGS != 0 { bulky } else { plain }.unwrap_or(far);
        }
        if distance_sq + ranges.height < ranges.near {
            let kind = PersonModelKind::Pedestrian(look.kind, moment.is_winter);
            if let Some(own) = self.find(kind) {
                batch = own;
            } else if *can_build && plain.is_some() && bulky.is_some() && self.allows_build(moment) {
                *can_build = false;
                batch = self.get_or_build(kind);
            }
        }
        if self.batches[batch].is_full() {
            batch = far;
        }
        (!self.batches[batch].is_full()).then_some(batch)
    }

    /// Записывает человека в кадр.
    fn write_person(&mut self, batch: usize, posed: Posed<'_>, moment: &mut CrowdMoment<'_>) {
        let Posed { id, person, look, stance, mut frames, distance_sq } = posed;
        let kind = self.batches[batch].kind;
        if kind == PersonModelKind::Far {
            frames.walk = round(frames.walk);
            frames.stand = round(frames.stand);
            frames.stand_weight = if frames.stand_weight < 0.5 { 0.0 } else { 1.0 };
        }
        let offset = self.batches[batch].instances.len();
        let steps = &person.steps;
        if let Some(speed) = steps.speed.filter(|&speed| distance_sq < 500.0 && steps.amount > 0.1 && speed > 0.1) {
            let track = stance.walk_clip.track();
            let speed = speed * person.height_scale;
            let leg_scale = if kind == PersonModelKind::Far { 0.0 } else { look.height_scale };
            let stride = leg_scale * track.stride_length * max(steps.amount, 0.45);
            self.movers.push(Mover {
                person: id,
                batch,
                offset,
                velocity: [sin(person.heading()) * speed, -cos(person.heading()) * speed],
                // вдали ноги между расчётами стоят
                frames_per_second: if leg_scale == 0.0 { 0.0 } else { (speed / stride) * track.frame_count as f64 },
                last_frame: (track.first_frame + track.frame_count) as f64,
            });
        }
        let is_general = !matches!(kind, PersonModelKind::Pedestrian(..));
        let height = person.z + person.hop_height;
        let track = match &mut moment.track {
            Some(track) if distance_sq < 900.0 => track(id, [person.x, person.y, height]) * 2.0,
            _ => 0.0,
        };
        let face = look.face + f64::from(u8::from(stance.carries_closed_umbrella)) + if is_general { look.cut } else { 0.0 };
        let [top, pants, hair, bag] = look.outfit_colors.map(f64::from);
        let [thing, shoes, skin] = look.detail_colors.map(f64::from);
        let numbers: [f64; PERSON_NUMBERS] = [
            person.x - moment.origin[0],
            height + 0.17,
            -(person.y - moment.origin[1]),
            PI - person.heading(),
            look.height_scale,
            look.width_scale * if is_general { look.build_scale } else { 1.0 } + track,
            person.gaze.yaw,
            person.gaze.pitch + 2.0 * round(person.fall),
            frames.walk,
            frames.stand,
            frames.stand_weight,
            face,
            top,
            pants,
            hair,
            bag,
            thing,
            shoes,
            skin,
            f64::from(stance.parts),
        ];
        self.batches[batch].instances.extend(numbers.map(|number| number as f32));
    }

    /// Расчёт толпы: внешность, шаги, позы, раскладка по моделям.
    pub fn draw(
        &mut self,
        people: &mut People,
        shown: &[PersonId],
        reactions: &Reactions,
        moment: &mut CrowdMoment<'_>,
        random: &mut dyn Random,
    ) {
        let (viewer, now, is_winter) = (moment.viewer, moment.now, moment.is_winter);
        let near = if moment.is_lean { 4.0 } else { [8.0, 15.0, 24.0, 40.0][moment.quality] };
        let middle = if moment.is_lean { 9.0 } else { [20.0, 38.0, 60.0, 90.0][moment.quality] };
        let above = max(0.0, viewer.eye_height - 6.0);
        let ranges = Ranges { near: near * near, middle: middle * middle, height: above * above };
        self.origin = moment.origin;
        let mut can_build = self.start_frame(moment);
        let (yaw_sin, yaw_cos) = (sin(viewer.yaw), cos(viewer.yaw));
        let mut has_umbrella = false;
        for &id in shown {
            let Some(person) = people.get_mut(id).filter(|person| !person.is_hidden) else { continue };
            let (dx, dy) = (person.x - viewer.x, person.y - viewer.y);
            let distance_sq = dx * dx + dy * dy;
            let look = match person.look {
                Some(look) if look.is_winter == is_winter => look,
                _ => Appearance::describe(person, is_winter, moment.night),
            };
            if person.is_sitting && !person.is_playing {
                person.act = person.act.or_else(|| Some(seat_act(person.seed, person.sits_in_pair)));
                let dt = clamp(now - person.steps.counted_at.unwrap_or(now), 0.0, 0.1);
                if distance_sq < 200.0 {
                    reactions.update_person(people, id, &viewer, now, dt, random);
                }
            }
            let Some(person) = people.get_mut(id) else { continue };
            update_gait(person, now);
            if distance_sq > 64.0 && dx * yaw_sin + dy * yaw_cos < -0.1 * distance_sq.sqrt() - 4.0 {
                continue;
            }
            let stance = choose_stance(person, &look, is_winter, moment.rain);
            has_umbrella |= stance.parts & Thing::Umbrella.bit() != 0;
            let frames = choose_frames(person, now, &stance);
            if is_winter && moment.has_breath && distance_sq + ranges.height < 330.0 && self.breath.len() < BREATH_LIMIT {
                self.breath.push(breath_of(person, &look, moment.origin));
            }
            if let Some(batch) = self.pick_batch(&look, stance.parts, distance_sq, &ranges, &mut can_build, moment) {
                self.write_person(batch, Posed { id, person, look: &look, stance, frames, distance_sq }, moment);
            }
        }
        for batch in &mut self.batches {
            let full = batch.geometry.indices.len();
            batch.index_count = batch.geometry.dry.filter(|_| !has_umbrella).unwrap_or(full);
        }
    }

    /// Между расчётами толпы сдвигает идущих рядом.
    pub fn glide(&mut self, dt: f64) {
        for mover in &self.movers {
            let values = &mut self.batches[mover.batch].instances[mover.offset..];
            values[0] = (f64::from(values[0]) + mover.velocity[0] * dt) as f32;
            values[2] = (f64::from(values[2]) + mover.velocity[1] * dt) as f32;
            values[8] = min(mover.last_frame, f64::from(values[8]) + mover.frames_per_second * dt) as f32;
        }
    }
}
