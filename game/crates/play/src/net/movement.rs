use shared::motion::{PlayerMode, Stance as SharedStance};

use super::protocol::{Mode, Motion, Stance, Weapon};
use super::wire::Angle;
use crate::weapon::names::WeaponName;

/// Где игрок, как движется и что держит: то же, что `Motion`, но в числах игры.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Movement {
    /// Время по часам сервера, мс.
    pub at: f64,
    pub mode: Mode,
    pub stance: Stance,
    pub weapon: Weapon,
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub vx: f64,
    pub vy: f64,
    pub spin: f64,
}

impl Movement {
    /// Стоит на месте пешком, без оружия.
    pub const STILL: Self = Self {
        at: 0.0,
        mode: Mode::Walk,
        stance: Stance::Stand,
        weapon: Weapon::Empty,
        x: 0.0,
        y: 0.0,
        height: 0.0,
        yaw: 0.0,
        pitch: 0.0,
        vx: 0.0,
        vy: 0.0,
        spin: 0.0,
    };
}

impl From<&Motion> for Movement {
    fn from(motion: &Motion) -> Self {
        Self {
            at: motion.at,
            mode: motion.mode,
            stance: motion.stance,
            weapon: motion.weapon,
            x: motion.x.into(),
            y: motion.y.into(),
            height: motion.height.into(),
            yaw: motion.yaw.0,
            pitch: motion.pitch.0,
            vx: motion.vx.into(),
            vy: motion.vy.into(),
            spin: motion.spin.into(),
        }
    }
}

impl From<&Movement> for Motion {
    fn from(movement: &Movement) -> Self {
        Self {
            at: movement.at,
            mode: movement.mode,
            stance: movement.stance,
            weapon: movement.weapon,
            x: movement.x as f32,
            y: movement.y as f32,
            height: movement.height as f32,
            yaw: Angle(movement.yaw),
            pitch: Angle(movement.pitch),
            vx: movement.vx as f32,
            vy: movement.vy as f32,
            spin: movement.spin as f32,
        }
    }
}

/// Каким режим игрока видят другие. Крыша и заставка для них это ходьба.
impl From<PlayerMode> for Mode {
    fn from(mode: PlayerMode) -> Self {
        match mode {
            PlayerMode::Intro | PlayerMode::Walk | PlayerMode::Top | PlayerMode::Roof => Self::Walk,
            PlayerMode::Fly => Self::Fly,
            PlayerMode::Boat => Self::Boat,
            PlayerMode::Car => Self::Car,
            PlayerMode::Tram => Self::Tram,
            PlayerMode::Sub => Self::Sub,
            PlayerMode::Plane => Self::Plane,
            PlayerMode::Glide => Self::Glide,
            PlayerMode::Fall => Self::Fall,
            PlayerMode::Jet => Self::Jet,
        }
    }
}

impl From<Mode> for PlayerMode {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Walk => Self::Walk,
            Mode::Car => Self::Car,
            Mode::Boat => Self::Boat,
            Mode::Tram => Self::Tram,
            Mode::Fly => Self::Fly,
            Mode::Sub => Self::Sub,
            Mode::Plane => Self::Plane,
            Mode::Glide => Self::Glide,
            Mode::Fall => Self::Fall,
            Mode::Jet => Self::Jet,
        }
    }
}

impl From<SharedStance> for Stance {
    fn from(stance: SharedStance) -> Self {
        match stance {
            SharedStance::Stand => Self::Stand,
            SharedStance::Crouch => Self::Crouch,
            SharedStance::Slide => Self::Slide,
            SharedStance::Ride => Self::Ride,
        }
    }
}

impl From<Option<WeaponName>> for Weapon {
    fn from(name: Option<WeaponName>) -> Self {
        name.map_or(Self::Empty, |name| Self::ALL[name as usize + 1])
    }
}

impl Weapon {
    /// Какое это оружие или ничего, если руки пустые.
    pub fn name(self) -> Option<WeaponName> {
        (self as usize).checked_sub(1).map(|index| WeaponName::ALL[index])
    }
}
