use std::f64::consts::PI;
use std::sync::LazyLock;

use shared::js::{max, min, or, pow};
use shared::math::{Euler, EulerOrder, Mat4, Vec3};
use shared::people::{Grip, Pose};

use super::arm_reach::Side;
use super::body::hand::{LEFT_FIST, LEFT_RELAXED, RIGHT_FIST, RIGHT_PHONE, RIGHT_POINTING, RIGHT_RELAXED};
use super::grips::{
    CAMERA_LEFT, CART, CROSSED_LEFT, CROSSED_RIGHT, EYES, JACKET_POCKET, KNEE, LAP, PHONE_THUMB, POCKET, PRAM_BAR, STRAP, UMBRELLA,
    camera_right, chest_grip, facing, handle, mirrored, phone_in_two_hands, phone_reading, shifted,
};
use super::poses::{SITTING, SITTING_RELAXED, WalkStyle, holding, idle_pose, run_pose, sin_turns};
use super::skeleton::{Figure, MODEL_HEIGHT};

/// Сколько костей у толпы: человек, собака и кисти.
pub const CLIP_BONES: usize = 22;

/// На какой высоте рука несёт предмет или держит чужую руку.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HoldLevel {
    /// Ребёнок тянется к руке взрослого.
    Child,
    /// Взрослый ведёт ребёнка.
    Parent,
    /// Идут вдвоём за руку.
    Couple,
}

/// Движение прохожего.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clip {
    Walk,
    FemaleWalk,
    OldWalk,
    BriskWalk,
    PocketWalk,
    JacketWalk,
    HunchedWalk,
    PhoneWalk,
    PramWalk,
    CartWalk,
    UmbrellaWalk,
    StrapWalk,
    DogWalk,
    CaseWalk,
    Run,
    StickWalk,
    Stand,
    OldStand,
    PhoneStand,
    TextStand,
    PocketStand,
    JacketStand,
    HunchedStand,
    CrossedStand,
    CaseStand,
    PramStand,
    UmbrellaStand,
    StrapStand,
    DogStand,
    CartStand,
    Talk,
    Laugh,
    Photo,
    LookUp,
    Point,
    Fear,
    Wave,
    Sit,
    SitPhone,
    SitTalk,
    Feed,
    Stair,
    StairPhone,
    StairTalk,
    IceFish,
    Fish,
    HoldWalk(HoldLevel, HandSide),
    HoldStand(HoldLevel, HandSide),
}

/// Какая рука держит.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HandSide {
    Left,
    Right,
}

const HOLD_CLIPS: usize = 12;
const PLAIN_CLIPS: [Clip; 46] = [
    Clip::Walk,
    Clip::FemaleWalk,
    Clip::OldWalk,
    Clip::BriskWalk,
    Clip::PocketWalk,
    Clip::JacketWalk,
    Clip::HunchedWalk,
    Clip::PhoneWalk,
    Clip::PramWalk,
    Clip::CartWalk,
    Clip::UmbrellaWalk,
    Clip::StrapWalk,
    Clip::DogWalk,
    Clip::CaseWalk,
    Clip::Run,
    Clip::StickWalk,
    Clip::Stand,
    Clip::OldStand,
    Clip::PhoneStand,
    Clip::TextStand,
    Clip::PocketStand,
    Clip::JacketStand,
    Clip::HunchedStand,
    Clip::CrossedStand,
    Clip::CaseStand,
    Clip::PramStand,
    Clip::UmbrellaStand,
    Clip::StrapStand,
    Clip::DogStand,
    Clip::CartStand,
    Clip::Talk,
    Clip::Laugh,
    Clip::Photo,
    Clip::LookUp,
    Clip::Point,
    Clip::Fear,
    Clip::Wave,
    Clip::Sit,
    Clip::SitPhone,
    Clip::SitTalk,
    Clip::Feed,
    Clip::Stair,
    Clip::StairPhone,
    Clip::StairTalk,
    Clip::IceFish,
    Clip::Fish,
];

/// Покачивание собаки рядом с хозяином.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DogMotion {
    Trot,
    Wait,
}

/// Поза собаки: подъём, голова и четыре лапы.
struct DogPose {
    lift: f64,
    head_pitch: f64,
    head_yaw: f64,
    legs: [f64; 4],
}

impl DogMotion {
    fn at(self, t: f64) -> DogPose {
        match self {
            Self::Trot => DogPose {
                lift: 0.012 * sin_turns(t * 2.0),
                head_pitch: 4.0 * sin_turns(t * 2.0 + 0.2),
                head_yaw: 0.0,
                legs: [0.0, 0.5, 0.55, 0.05].map(|shift| 34.0 * sin_turns(t + shift)),
            },
            Self::Wait => {
                DogPose { lift: 0.003 * sin_turns(t), head_pitch: 14.0 * sin_turns(t), head_yaw: 24.0 * sin_turns(t * 2.0), legs: [0.0; 4] }
            }
        }
    }
}

/// Стоит на месте: наклон спины и головы, хваты.
fn standing(t: f64, torso: [f64; 3], head: [f64; 3], amount: f64) -> Pose {
    idle_pose(t, &Pose { torso: Some(torso), head: Some(head), ..Pose::default() }, amount)
}

const ZERO: [f64; 3] = [0.0; 3];
const SLIGHT: f64 = 0.004;

/// Жестикулирует правой рукой сидя.
fn talking_hand(t: f64) -> Grip {
    let raise = 0.5 + 0.5 * sin_turns(t * 3.0);
    chest_grip(
        [-0.19, 1.03 + 0.12 * raise, 0.27 + 0.05 * raise],
        [0.4, 0.2 + 0.4 * raise, 0.85],
        [0.7, 0.6, -0.3 * raise],
        [-0.45, -1.0, -0.3],
    )
}

fn sitting_talk(t: f64, base: Pose, lean: f64) -> Pose {
    let pose = Pose { torso: Some([lean, -6.0 + 4.0 * sin_turns(t), 0.0]), head: Some([3.0 * sin_turns(t * 3.0), -12.0, 0.0]), ..base };
    holding(t, pose, Some(talking_hand(t)), Some(mirrored(&LAP)), 0.0)
}

impl Clip {
    /// Все клипы в том порядке, в каком лежат их кадры.
    pub fn all() -> impl Iterator<Item = Self> {
        let holds = [HoldLevel::Couple, HoldLevel::Parent, HoldLevel::Child].into_iter().flat_map(|level| {
            [HandSide::Left, HandSide::Right].into_iter().flat_map(move |side| [Self::HoldWalk(level, side), Self::HoldStand(level, side)])
        });
        PLAIN_CLIPS.into_iter().chain(holds)
    }

    fn index(self) -> usize {
        let hold = |level: HoldLevel, side: HandSide| {
            let row = match level {
                HoldLevel::Couple => 0,
                HoldLevel::Parent => 4,
                HoldLevel::Child => 8,
            };
            PLAIN_CLIPS.len() + row + if side == HandSide::Left { 0 } else { 2 }
        };
        match self {
            Self::HoldWalk(level, side) => hold(level, side),
            Self::HoldStand(level, side) => hold(level, side) + 1,
            plain => PLAIN_CLIPS.iter().position(|&clip| clip == plain).unwrap_or(0),
        }
    }

    pub fn frame_count(self) -> usize {
        match self {
            Self::Run => 14,
            Self::DogStand => 16,
            Self::Wave => 12,
            Self::Talk | Self::Laugh | Self::SitTalk | Self::Feed | Self::StairTalk | Self::IceFish | Self::Fish => 24,
            other if other.period() == 0.0 => 16,
            _ => 8,
        }
    }

    /// Сколько секунд длится круг. У походки ноль: её ведёт путь.
    pub fn period(self) -> f64 {
        match self {
            Self::Stand | Self::TextStand | Self::CrossedStand | Self::CaseStand | Self::UmbrellaStand | Self::LookUp => 7.0,
            Self::Sit | Self::SitPhone | Self::Stair | Self::StairPhone => 7.0,
            Self::OldStand | Self::PhoneStand | Self::CartStand => 8.0,
            Self::PocketStand | Self::JacketStand | Self::StrapStand | Self::Photo | Self::SitTalk | Self::StairTalk => 6.0,
            Self::HoldStand(..) => 6.0,
            Self::HunchedStand => 3.0,
            Self::PramStand | Self::Laugh | Self::Point => 5.0,
            Self::DogStand => 4.0,
            Self::Talk => 6.5,
            Self::Fear => 0.6,
            Self::Wave => 2.4,
            Self::Feed => 4.5,
            Self::IceFish => 9.0,
            Self::Fish => 14.0,
            _ => 0.0,
        }
    }

    pub fn track(self) -> ClipTrack {
        CLIP_SHEET.tracks[self.index()]
    }

    /// Какие кисти показать: бит на каждую форму руки.
    pub fn hands(self) -> u32 {
        let (right, left) = match self {
            Self::PhoneWalk | Self::PhoneStand | Self::TextStand | Self::SitPhone | Self::StairPhone | Self::Photo => {
                (RIGHT_PHONE, LEFT_RELAXED)
            }
            Self::PramWalk | Self::PramStand | Self::StrapWalk | Self::StrapStand | Self::Fish => (RIGHT_FIST, LEFT_FIST),
            Self::CartWalk | Self::CartStand | Self::HoldWalk(_, HandSide::Left) | Self::HoldStand(_, HandSide::Left) => {
                (RIGHT_RELAXED, LEFT_FIST)
            }
            Self::UmbrellaWalk
            | Self::UmbrellaStand
            | Self::DogWalk
            | Self::DogStand
            | Self::StickWalk
            | Self::OldStand
            | Self::IceFish => (RIGHT_FIST, LEFT_RELAXED),
            Self::HoldWalk(..) | Self::HoldStand(..) => (RIGHT_FIST, LEFT_RELAXED),
            Self::Point => (RIGHT_POINTING, LEFT_RELAXED),
            _ => (RIGHT_RELAXED, LEFT_RELAXED),
        };
        (1 << right) + (1 << left)
    }

    fn dog(self) -> Option<DogMotion> {
        match self {
            Self::DogWalk => Some(DogMotion::Trot),
            Self::DogStand => Some(DogMotion::Wait),
            _ => None,
        }
    }

    fn walk_style(self) -> WalkStyle {
        let plain = WalkStyle::PLAIN;
        let arms = |arm: [f64; 4], swing: Option<f64>, style: WalkStyle| WalkStyle {
            left_arm: Some(arm),
            right_arm: Some(arm),
            left_swing: swing,
            right_swing: swing,
            ..style
        };
        match self {
            Self::FemaleWalk => {
                let style = WalkStyle { stride: 0.94, hips: Some(2.2), torso_twist: 1.2, lean: 1.0, head: -2.0, ..plain };
                arms([-2.0, 8.0, 0.0, 15.0], Some(0.9), style)
            }
            Self::OldWalk => {
                let style = WalkStyle { stride: 0.62, lean: 15.0, head: -13.0, knee_bend: 9.0, torso_twist: 0.6, ..plain };
                arms([8.0, 8.0, 0.0, 24.0], Some(0.6), style)
            }
            Self::BriskWalk => arms([0.0, 6.0, 0.0, 24.0], Some(1.3), WalkStyle { stride: 1.1, lean: 5.0, torso_twist: 1.3, ..plain }),
            Self::PocketWalk => WalkStyle { lean: 4.0, head: 3.0, torso_twist: 0.7, ..plain },
            Self::JacketWalk => WalkStyle { lean: 4.0, head: 2.0, torso_twist: 0.7, ..plain },
            Self::HunchedWalk => WalkStyle { stride: 0.96, lean: 10.0, head: 9.0, torso_twist: 0.5, ..plain },
            Self::PhoneWalk => WalkStyle { stride: 0.84, lean: 3.0, head: 22.0, torso_twist: 0.45, ..plain },
            Self::PramWalk => WalkStyle { stride: 0.92, lean: 5.0, head: 4.0, torso_twist: 0.3, ..plain },
            Self::CartWalk => WalkStyle { stride: 0.62, lean: 14.0, head: -10.0, knee_bend: 7.0, torso_twist: 0.4, ..plain },
            Self::UmbrellaWalk => WalkStyle {
                stride: 0.82,
                lean: 1.0,
                torso_twist: 0.2,
                left_arm: Some([1.0, 5.0, 0.0, 13.0]),
                left_swing: Some(0.42),
                ..plain
            },
            Self::StrapWalk => WalkStyle { lean: 6.0, head: -3.0, torso_twist: 0.6, ..plain },
            Self::DogWalk => WalkStyle { right_arm: Some([13.0, 11.0, 0.0, 30.0]), right_swing: Some(0.2), lean: 1.0, ..plain },
            Self::CaseWalk => WalkStyle { right_arm: Some([0.0, 7.0, 0.0, 7.0]), right_swing: Some(0.3), stride: 1.03, lean: 3.0, ..plain },
            Self::StickWalk => WalkStyle {
                stride: 0.6,
                lean: 14.0,
                head: -12.0,
                knee_bend: 9.0,
                torso_twist: 0.5,
                left_arm: Some([8.0, 8.0, 0.0, 24.0]),
                left_swing: Some(0.6),
                right_arm: Some([9.0, 9.0, 0.0, 8.0]),
                right_swing: Some(0.45),
                ..plain
            },
            _ => plain,
        }
    }

    /// Хваты идущего и насколько дрожат руки.
    fn walk_grips(self) -> (Option<Grip>, Option<Grip>, f64) {
        match self {
            Self::PocketWalk => (Some(POCKET), Some(mirrored(&POCKET)), 0.006),
            Self::JacketWalk | Self::HunchedWalk => (Some(JACKET_POCKET), Some(mirrored(&JACKET_POCKET)), 0.005),
            Self::PhoneWalk => (Some(phone_reading()), None, 0.006),
            Self::PramWalk => (Some(PRAM_BAR), Some(mirrored(&PRAM_BAR)), 0.0),
            Self::CartWalk => (None, Some(CART), 0.0),
            Self::UmbrellaWalk => (Some(UMBRELLA), None, 0.0015),
            Self::StrapWalk => (Some(STRAP), Some(mirrored(&STRAP)), 0.0),
            Self::HoldWalk(level, side) => {
                let (right, left) = held_hand(level, side);
                (right, left, SLIGHT)
            }
            _ => (None, None, 0.0),
        }
    }

    /// Поза в доле круга от 0 до 1.
    pub fn pose(self, t: f64) -> Pose {
        if self == Self::Run {
            return run_pose(t);
        }
        if self.period() == 0.0 {
            let (right, left, jitter) = self.walk_grips();
            return holding(t, self.walk_style().pose(t), right, left, jitter);
        }
        self.still_pose(t)
    }

    fn still_pose(self, t: f64) -> Pose {
        let arms = |raise: f64, spread: [f64; 2], elbows: [f64; 2]| Pose {
            left_arm: Some([raise, spread[0], 0.0]),
            right_arm: Some([raise, spread[1], 0.0]),
            left_elbow: Some(elbows[0]),
            right_elbow: Some(elbows[1]),
            ..Pose::default()
        };
        let old_legs = |pose: Pose| Pose {
            left_knee: Some(9.0),
            right_knee: Some(9.0),
            left_leg: Some([6.0, 4.0]),
            right_leg: Some([4.0, 4.0]),
            ..pose
        };
        let pair = |grip: Grip| (Some(grip), Some(mirrored(&grip)));
        match self {
            Self::Stand => idle_pose(t, &arms(1.0, [7.0, 7.0], [15.0, 17.0]), 1.0),
            Self::OldStand => {
                let base = Pose { torso: Some([12.0, 0.0, 0.0]), head: Some([-9.0, 0.0, 0.0]), ..arms(8.0, [8.0, 8.0], [20.0, 18.0]) };
                idle_pose(t, &old_legs(base), 0.6)
            }
            Self::PhoneStand => holding(t, standing(t, [3.0, 0.0, 0.0], [24.0, 0.0, 0.0], 0.7), Some(phone_reading()), None, SLIGHT),
            Self::TextStand => {
                let pose = standing(t, [4.0, 0.0, 0.0], [25.0, 0.0, 0.0], 0.7);
                holding(t, pose, Some(phone_in_two_hands()), Some(PHONE_THUMB), SLIGHT)
            }
            Self::PocketStand | Self::JacketStand | Self::HunchedStand | Self::StrapStand => {
                let (grip, lean, head, amount) = match self {
                    Self::PocketStand => (POCKET, 2.0, 0.0, 1.0),
                    Self::JacketStand => (JACKET_POCKET, 2.0, 0.0, 1.0),
                    Self::HunchedStand => (JACKET_POCKET, 8.0, 8.0, 0.7),
                    _ => (STRAP, 4.0, 0.0, 1.0),
                };
                let (right, left) = pair(grip);
                holding(t, standing(t, [lean, 0.0, 0.0], [head, 0.0, 0.0], amount), right, left, SLIGHT)
            }
            Self::CrossedStand => {
                let pose = standing(t, [-3.0, 0.0, 0.0], [2.0, 0.0, 0.0], 1.0);
                holding(t, pose, Some(CROSSED_RIGHT), Some(CROSSED_LEFT), SLIGHT)
            }
            Self::CaseStand => idle_pose(t, &arms(1.0, [7.0, 8.0], [15.0, 7.0]), 1.0),
            Self::PramStand => {
                let (right, left) = pair(PRAM_BAR);
                holding(t, standing(t, [5.0, 0.0, 0.0], [12.0, 0.0, 0.0], 0.6), right, left, 0.0)
            }
            Self::UmbrellaStand => holding(t, standing(t, ZERO, ZERO, 1.0), Some(UMBRELLA), None, 0.0015),
            Self::DogStand => {
                let base =
                    Pose { right_arm: Some([13.0, 11.0, 0.0]), right_elbow: Some(30.0), head: Some([8.0, 0.0, 0.0]), ..Pose::default() };
                idle_pose(t, &base, 1.0)
            }
            Self::CartStand => {
                let base = Pose { torso: Some([13.0, 0.0, 0.0]), head: Some([-9.0, 0.0, 0.0]), ..Pose::default() };
                holding(t, idle_pose(t, &old_legs(base), 0.5), None, Some(CART), 0.0)
            }
            Self::HoldStand(level, side) => {
                let (right, left) = held_hand(level, side);
                holding(t, standing(t, ZERO, ZERO, 1.0), right, left, SLIGHT)
            }
            Self::Photo => {
                let pose = standing(t, [-2.0, 0.0, 0.0], [-3.0, 0.0, 0.0], 0.4);
                holding(t, pose, Some(camera_right()), Some(CAMERA_LEFT), 0.003)
            }
            Self::LookUp => {
                let base = Pose { torso: Some([-6.0, 0.0, 0.0]), head: Some([-22.0, 0.0, 0.0]), ..arms(2.0, [7.0, 7.0], [16.0, 14.0]) };
                idle_pose(t, &base, 1.0)
            }
            Self::Point => {
                let grip = chest_grip([-0.36, 1.52, 0.5], [-0.22, 0.12, 1.0], [0.25, -1.0, 0.15], [-0.5, -1.0, 0.0]);
                holding(t, standing(t, [-2.0, 6.0, 0.0], [-6.0, -10.0, 0.0], 0.6), Some(grip), None, SLIGHT)
            }
            Self::Talk | Self::Laugh | Self::Fear | Self::Wave => self.gesture_pose(t),
            _ => self.sitting_pose(t),
        }
    }

    fn gesture_pose(self, t: f64) -> Pose {
        match self {
            Self::Talk => {
                let raise = 0.5 + 0.5 * sin_turns(t * 3.0);
                let turn = 0.5 + 0.5 * sin_turns(t * 2.0 + 0.2);
                let grip = chest_grip(
                    [-0.17 - 0.05 * turn, 1.1 + 0.1 * raise, 0.24 + 0.07 * raise],
                    [0.35 + 0.2 * turn, 0.15 + 0.45 * raise, 0.85],
                    [0.75 - 0.5 * turn, 0.55 - 0.2 * raise, -0.35 * raise],
                    [-0.45, -1.0, -0.4],
                );
                let pose = Pose {
                    head: Some([3.0 * sin_turns(t * 4.0), 6.0 * sin_turns(t), 3.0 * sin_turns(t * 2.0)]),
                    torso: Some([2.0, 3.0 * sin_turns(t * 2.0), 0.0]),
                    ..standing(t, ZERO, ZERO, 1.0)
                };
                holding(t, pose, Some(grip), None, SLIGHT)
            }
            Self::Laugh => {
                let shake = sin_turns(t * 6.0);
                let pose = Pose {
                    torso: Some([7.0 + 5.0 * shake, 0.0, 0.0]),
                    head: Some([-9.0 + 5.0 * shake, 4.0 * sin_turns(t), 3.0]),
                    ..standing(t, ZERO, ZERO, 1.0)
                };
                let grip = chest_grip([0.03, 1.13 + 0.01 * shake, 0.165], [-0.95, 0.05, 0.1], [0.0, 0.05, -1.0], [0.7, -1.0, -0.1]);
                holding(t, pose, None, Some(grip), SLIGHT)
            }
            Self::Fear => {
                let pose = Pose {
                    torso: Some([-10.0 + 2.0 * sin_turns(t * 3.0), 0.0, 0.0]),
                    head: Some([4.0, 0.0, 0.0]),
                    left_leg: Some([14.0, 6.0]),
                    right_leg: Some([-12.0, 6.0]),
                    left_knee: Some(16.0),
                    right_knee: Some(20.0),
                    ..Pose::default()
                };
                let right = chest_grip([-0.17, 1.2, 0.27], [0.12, 0.97, 0.2], [0.05, -0.2, 1.0], [-0.6, -1.0, -0.3]);
                let left = chest_grip([0.15, 1.27, 0.3], [-0.12, 0.97, 0.2], [-0.05, -0.2, 1.0], [0.6, -1.0, -0.3]);
                holding(t, pose, Some(right), Some(left), SLIGHT)
            }
            _ => {
                let swing = sin_turns(t * 3.0);
                let grip = chest_grip([-0.36 + 0.09 * swing, 1.8, 0.2], [0.35 * swing, 1.0, 0.05], [0.0, 0.0, 1.0], [-1.0, -0.35, -0.1]);
                holding(t, standing(t, ZERO, ZERO, 1.0), Some(grip), None, SLIGHT)
            }
        }
    }

    fn sitting_pose(self, t: f64) -> Pose {
        let leaning = |base: Pose, lean: f64, nod: f64| {
            idle_pose(t, &Pose { torso: Some([lean, 0.0, 0.0]), head: Some([nod, 0.0, 0.0]), ..base }, 0.2)
        };
        let phone = |place: [f64; 3]| Some(facing(place, EYES, [-0.5, -1.0, -0.1]));
        let free_hand = Some(mirrored(&LAP));
        match self {
            Self::SitPhone => holding(t, leaning(SITTING, 9.0, 23.0), phone([-0.05, 1.17, 0.31]), free_hand, 0.0),
            Self::SitTalk => sitting_talk(t, SITTING, 3.0),
            Self::Feed => {
                let reach = pow(max(0.0, sin_turns(t)), 2.0);
                let pose = Pose { torso: Some([12.0 + 5.0 * reach, 0.0, 0.0]), head: Some([16.0, 8.0 * sin_turns(t), 0.0]), ..SITTING };
                let right = chest_grip(
                    [-0.1 - 0.12 * reach, 0.99 + 0.1 * reach, 0.25 + 0.23 * reach],
                    [0.5 - 0.4 * reach, -0.1 + 0.2 * reach, 0.85],
                    [0.3, 0.9 - 1.5 * reach, -0.1],
                    [-0.6, -1.0, -0.3],
                );
                let left = chest_grip([0.09, 0.985, 0.235], [-0.75, -0.1, 0.6], [0.0, 1.0, 0.1], [0.7, -1.0, -0.2]);
                holding(t, pose, Some(right), Some(left), 0.0)
            }
            Self::Stair => {
                let left = shifted(&mirrored(&KNEE), [0.0, -0.022, -0.03]);
                holding(t, leaning(SITTING_RELAXED, 15.0, -2.0), Some(KNEE), Some(left), 0.0)
            }
            Self::StairPhone => holding(t, leaning(SITTING_RELAXED, 14.0, 22.0), phone([-0.04, 1.16, 0.33]), free_hand, 0.0),
            Self::StairTalk => sitting_talk(t, SITTING_RELAXED, 9.0),
            Self::IceFish => {
                let jerk = pow(max(0.0, sin_turns(t * 2.0)), 8.0);
                let pose =
                    Pose { torso: Some([16.0 + 2.0 * sin_turns(t), 0.0, 0.0]), head: Some([18.0, 6.0 * sin_turns(t), 0.0]), ..SITTING };
                let grip =
                    chest_grip([-0.13, 1.04 + 0.1 * jerk, 0.3], [0.35, -0.95, 0.18 + 0.3 * jerk], [0.95, 0.35, 0.0], [-0.5, -1.0, -0.4]);
                holding(t, pose, Some(grip), free_hand, 0.0)
            }
            Self::Fish => {
                let jerk = pow(max(0.0, sin_turns(t)), 6.0);
                let pose = Pose {
                    torso: Some([3.0 - 6.0 * jerk, 0.0, 0.0]),
                    head: Some([14.0, 4.0 * sin_turns(t), 0.0]),
                    left_leg: Some([8.0, 8.0]),
                    right_leg: Some([-7.0, 8.0]),
                    ..standing(t, ZERO, ZERO, 1.0)
                };
                let right =
                    chest_grip([-0.13, 1.1 + 0.08 * jerk, 0.27], [0.15, -0.93 + 0.2 * jerk, 0.36], [0.98, 0.15, 0.0], [-0.5, -1.0, -0.4]);
                let left = chest_grip([-0.075, 1.215 + 0.11 * jerk, 0.5], [-0.35, -0.2, 0.4], [-0.1, 1.0, 0.2], [0.6, -1.0, -0.1]);
                holding(t, pose, Some(right), Some(left), 0.0)
            }
            _ => holding(t, idle_pose(t, &SITTING, 0.2), Some(LAP), free_hand, 0.0),
        }
    }
}

fn held_hand(level: HoldLevel, side: HandSide) -> (Option<Grip>, Option<Grip>) {
    let (x, y) = match level {
        HoldLevel::Couple => (0.3, 0.815),
        HoldLevel::Parent => (0.235, 0.83),
        HoldLevel::Child => (0.36, 1.27),
    };
    let grip = handle(-x, y);
    if side == HandSide::Right { (Some(grip), None) } else { (None, Some(mirrored(&grip))) }
}

/// Все формы правой кисти.
pub const RIGHT_HANDS: u32 = (1 << RIGHT_RELAXED) + (1 << RIGHT_FIST) + (1 << RIGHT_PHONE) + (1 << RIGHT_POINTING);

/// Где лежит клип и как он играется.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipTrack {
    pub first_frame: usize,
    pub frame_count: usize,
    /// Длительность круга в секундах, у походки ноль.
    pub period: f64,
    /// Длина круга шагов в метрах.
    pub stride_length: f64,
    /// На сколько рука не дотянулась до хвата, если заметно.
    pub miss: f64,
}

/// Матрицы костей всех клипов: строка на кадр, по три точки на кость.
pub struct ClipSheet {
    pub width: usize,
    pub height: usize,
    pub texels: Vec<f32>,
    tracks: Vec<ClipTrack>,
}

/// Кадры считаются один раз: они одни и те же у всех.
pub static CLIP_SHEET: LazyLock<ClipSheet> = LazyLock::new(ClipSheet::bake);

/// Поворот собаки вокруг сустава.
fn dog_joint([x, y, z]: [f64; 3], pitch: f64, yaw: f64) -> Mat4 {
    let turn = Mat4::from(Euler::new((pitch * PI) / 180.0, (yaw * PI) / 180.0, 0.0, EulerOrder::YXZ));
    Mat4::translation(x, y, z) * turn * Mat4::translation(-x, -y, -z)
}

/// Ступни в кадре: высота нижней точки и место вдоль шага.
fn feet_of(figure: &Figure) -> [[f64; 2]; 2] {
    [(Side::Left, 11), (Side::Right, 12)].map(|(side, bone)| {
        let point = |z: f64| figure.bones[bone].transform_point(Vec3::from_slice(&side.place([0.1, 0.0, z])));
        [min(point(-0.07).y, point(0.18).y), point(0.06).z]
    })
}

impl ClipSheet {
    fn write(&mut self, frame: usize, bone: usize, matrix: &Mat4) {
        for row in 0..3 {
            let offset = (frame * self.width + bone * 3 + row) * 4;
            for column in 0..4 {
                self.texels[offset + column] = matrix.elements[row + column * 4] as f32;
            }
        }
    }

    fn write_dog(&mut self, frame: usize, pose: &DogPose) {
        let mut body = dog_joint([-0.62, 0.3, 0.42], 0.0, 0.0);
        body.elements[13] += pose.lift;
        self.write(frame, 14, &body);
        self.write(frame, 15, &(body * dog_joint([-0.62, 0.42, 0.42 + 0.24], pose.head_pitch, pose.head_yaw)));
        for (leg, &pitch) in pose.legs.iter().enumerate() {
            let along = 0.42 + if leg < 2 { 0.19 } else { -0.23 };
            self.write(frame, 16 + leg, &(body * dog_joint([-0.62, 0.4, along], pitch, 0.0)));
        }
    }

    fn bake() -> Self {
        let height = Clip::all().map(|clip| clip.frame_count() + 1).sum();
        let width = CLIP_BONES * 3;
        let mut sheet =
            Self { width, height, texels: vec![0.0; width * height * 4], tracks: Vec::with_capacity(PLAIN_CLIPS.len() + HOLD_CLIPS) };
        let mut figure = Figure::new(0.0, 0.0, 0.0, MODEL_HEIGHT);
        let mut first_frame = 0;
        for clip in Clip::all() {
            let track = sheet.bake_clip(clip, first_frame, &mut figure);
            sheet.tracks.push(track);
            first_frame += track.frame_count + 1;
        }
        sheet
    }

    fn bake_clip(&mut self, clip: Clip, first_frame: usize, figure: &mut Figure) -> ClipTrack {
        let frame_count = clip.frame_count();
        let mut track = ClipTrack { first_frame, frame_count, period: clip.period(), ..ClipTrack::default() };
        let mut stride_length = 0.0;
        let mut previous: Option<[[f64; 2]; 2]> = None;
        for i in 0..=frame_count {
            let (frame, t) = (first_frame + i, (i % frame_count) as f64 / frame_count as f64);
            figure.pose(&clip.pose(t));
            if figure.miss > 0.012 {
                track.miss = max(track.miss, figure.miss);
            }
            figure.miss = 0.0;
            for (bone, matrix) in figure.bones[..13].iter().enumerate() {
                self.write(frame, bone, matrix);
            }
            for bone in 13..20 {
                self.write(frame, bone, &Mat4::IDENTITY);
            }
            self.write(frame, 20, &figure.bones[13]);
            self.write(frame, 21, &figure.bones[14]);
            if track.period == 0.0 {
                let feet = feet_of(figure);
                if let Some(previous) = previous {
                    let support = usize::from(feet[0][0] + previous[0][0] >= feet[1][0] + previous[1][0]);
                    stride_length += previous[support][1] - feet[support][1];
                }
                previous = Some(feet);
            }
            if let Some(dog) = clip.dog() {
                self.write_dog(frame, &dog.at(t));
            }
        }
        track.stride_length = or(stride_length, 1.5);
        track
    }
}
