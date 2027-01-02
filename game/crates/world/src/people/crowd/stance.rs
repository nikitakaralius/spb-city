use shared::math::clamp;

use super::appearance::Appearance;
use super::gait::stand_frame_at;
use super::pedestrians::PedestrianKind;
use super::person::Person;
use crate::people::accessories::Thing;
use crate::people::body::hand::RIGHT_FIST;
use crate::people::clips::{Clip, HandSide, HoldLevel, RIGHT_HANDS};
use crate::people::poses::TAU;

/// Походка, при которой руки заняты вещью.
pub fn has_busy_hands(walk: Clip) -> bool {
    matches!(walk, Clip::PramWalk | Clip::CartWalk | Clip::DogWalk | Clip::StickWalk | Clip::CaseWalk | Clip::Run)
}

/// Движения и вещи человека на этот кадр.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    pub walk_clip: Clip,
    pub stand_clip: Clip,
    /// Вещи и формы кистей, по биту на каждую.
    pub parts: u32,
    pub carries_closed_umbrella: bool,
}

/// Кадры движений и доля стойки.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frames {
    pub walk: f64,
    pub stand: f64,
    pub stand_weight: f64,
}

/// Как человек идёт и стоит и что у него в руках: зонт в дождь, руки в карманах, ребёнок за руку, телефон.
pub fn choose_stance(person: &mut Person, look: &Appearance, is_winter: bool, rain: f64) -> Stance {
    let seed = person.seed;
    let act = person.act.map(|act| act.clip);
    let mut walk = look.walk_clip;
    let mut stand = match act {
        _ if person.is_sitting => act.unwrap_or(Clip::Sit),
        Some(clip) if !look.kind.is_busy() || clip == Clip::Fear => clip,
        _ => look.stand_clip,
    };
    let mut things = look.things;
    let has_free_hands = !has_busy_hands(walk) && !person.is_sitting && person.hand.is_none();
    let umbrella_roll = (seed * 7.7) % 1.0;
    let uses_umbrella = has_free_hands && rain > 0.1 + 0.4 * ((seed * 5.3) % 1.0) && umbrella_roll < 0.72;
    let carries_closed_umbrella = !uses_umbrella && has_free_hands && !is_winter && umbrella_roll < 0.05 && things & look.briefcase == 0;
    if uses_umbrella {
        (walk, stand) = (Clip::UmbrellaWalk, Clip::UmbrellaStand);
        things |= Thing::Umbrella.bit();
    } else if carries_closed_umbrella && act.is_none() {
        (walk, stand) = (Clip::CaseWalk, Clip::CaseStand);
        things |= Thing::Umbrella.bit();
    } else if is_winter && matches!(walk, Clip::Walk | Clip::FemaleWalk) && (seed * 13.3) % 1.0 < 0.7 {
        walk = Clip::HunchedWalk;
        if act.is_none() {
            stand = Clip::HunchedStand;
        }
    }
    if let Some(side) = person.hand.filter(|_| !uses_umbrella) {
        let level = if look.kind == PedestrianKind::Child {
            HoldLevel::Child
        } else if person.leads_child {
            HoldLevel::Parent
        } else {
            HoldLevel::Couple
        };
        walk = Clip::HoldWalk(level, side);
        if act.is_none() {
            stand = Clip::HoldStand(level, side);
        }
    }
    if look.has_jacket {
        if walk == Clip::PocketWalk {
            walk = Clip::JacketWalk;
        }
        if stand == Clip::PocketStand {
            stand = Clip::JacketStand;
        }
    }
    if stand != Clip::OldStand {
        things &= !Thing::Stick.bit();
    }
    let is_walking = person.steps.amount > 0.5;
    let shows_phone = matches!(stand, Clip::PhoneStand | Clip::TextStand | Clip::SitPhone | Clip::StairPhone | Clip::Photo);
    if shows_phone || (walk == Clip::PhoneWalk && is_walking) {
        things |= Thing::Phone.bit();
    }
    person.steps.walk_clip = Some(walk);
    let hands = if carries_closed_umbrella && walk == Clip::CaseWalk {
        Clip::UmbrellaWalk.hands()
    } else if is_walking {
        walk.hands()
    } else {
        stand.hands()
    };
    let mut parts = things + hands;
    if parts & look.briefcase != 0 && parts & Thing::Phone.bit() == 0 {
        parts = (parts & !RIGHT_HANDS) + (1 << RIGHT_FIST);
    }
    Stance { walk_clip: walk, stand_clip: stand, parts, carries_closed_umbrella }
}

/// Кадры движения и доля стойки: стойка меняется плавно.
pub fn choose_frames(person: &mut Person, now: f64, stance: &Stance) -> Frames {
    let steps = &mut person.steps;
    if steps.stand_clip != Some(stance.stand_clip) {
        steps.previous_clip = steps.stand_clip;
        steps.stand_clip = Some(stance.stand_clip);
        steps.blend_start = now;
    }
    let blend = clamp((now - steps.blend_start) / 0.4, 0.0, 1.0);
    let track = stance.walk_clip.track();
    let phase = steps.phase.unwrap_or(0.0);
    let stand = stand_frame_at(stance.stand_clip, now, person.seed);
    if let Some(previous) = steps.previous_clip.filter(|_| steps.amount < 0.1 && blend < 1.0) {
        let walk = stand_frame_at(previous, now, person.seed);
        return Frames { walk, stand, stand_weight: blend * blend * (3.0 - 2.0 * blend) };
    }
    Frames {
        walk: track.first_frame as f64 + (phase / TAU) * track.frame_count as f64,
        stand,
        stand_weight: 1.0 - clamp(steps.amount, 0.0, 1.0),
    }
}

impl HandSide {
    pub const fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}
