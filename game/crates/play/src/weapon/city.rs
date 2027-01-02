//! Что оружие берёт у города и чем ему отвечает.

use shared::math::{Mat4, Vec3};
use shared::motion::PlayerMode;
use shared::random::Random;
use shared::view::CameraMatrices;

use super::crates::{Cell, Streets};
use super::lean::Footing;
use super::light::SkyColors;
use super::names::{GunStep, WeaponName};
use super::pack::Pack;
use super::pose::Looker;
use super::projection::Size;
use crate::shots::Aftermath;

/// Звук оружия. Из каких записей он собран, знает ящик звука.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub step: GunStep,
    pub weapon: Option<WeaponName>,
    pub loudness: f64,
    /// От -1 слева до 1 справа.
    pub pan: f64,
    /// Верхняя частота, герцы.
    pub tone: Option<f64>,
    /// Через сколько секунд он дойдёт.
    pub delay: f64,
}

impl Heard {
    pub const fn new(step: GunStep, weapon: Option<WeaponName>) -> Self {
        Self { step, weapon, loudness: 1.0, pan: 0.0, tone: None, delay: 0.0 }
    }

    /// Насколько выстрел приглушает город: с глушителем вдвое меньше.
    pub fn duck(&self) -> Option<f64> {
        match self.step {
            GunStep::Shot => Some(self.loudness),
            GunStep::Quiet => Some(self.loudness * 0.5),
            _ => None,
        }
    }
}

/// Город целиком, каким его видит оружие.
pub trait City: Aftermath + Streets {
    /// Звучит прямо сейчас: выбор записи и высоты берёт числа из того же случая.
    fn gun_sound(&mut self, heard: Heard, random: &mut dyn Random);

    /// Пуля просвистела у уха.
    fn whizz(&mut self, closeness: f64, pan: f64);

    /// Просит сервер открыть ящик города. `false`: сервера нет, ящик достаётся сразу.
    fn ask_crate(&mut self, _cell: Cell) -> bool {
        false
    }

    /// Просит у сервера вещи из рюкзака или ящика боя, `left`: оружие взамен. `false`: сервера нет.
    fn ask_things(&mut self, _number: u32, _pack: &Pack, _left: Option<WeaponName>) -> bool {
        false
    }
}

/// Игрок с оружием. Отдача и меню поворачивают его взгляд.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearer {
    pub look: Looker,
    /// Высота ног.
    pub feet: f64,
    /// Фаза шага.
    pub phase: f64,
    pub velocity: [f64; 2],
    pub is_airborne: bool,
    pub mode: PlayerMode,
    pub footing: Footing,
    /// Открыт экран или карта, игрок ранен насмерть: руки заняты не оружием.
    pub is_occupied: bool,
}

/// Чем и на что смотрит игрок.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub camera: CameraMatrices,
    pub screen: Size,
    /// Откуда светит солнце.
    pub sun: Vec3,
    pub sky: SkyColors,
    /// Играют пальцем: крестовины и списка оружия нет.
    pub is_touch: bool,
    /// Мышь отдана игре.
    pub is_pointer_locked: bool,
}

impl Sight {
    pub fn eye(&self) -> Vec3 {
        self.camera.world.position()
    }

    /// Насколько приближает проекция.
    pub fn zoom(&self) -> f64 {
        let Mat4 { elements } = &self.camera.projection;
        elements[5]
    }
}

/// Всё, что нужно оружию в один миг.
pub struct Moment<'a> {
    pub city: &'a mut dyn City,
    pub random: &'a mut dyn Random,
    pub player: &'a mut Bearer,
    pub sight: &'a Sight,
    /// Часы игры, мс.
    pub now: f64,
}

impl Moment<'_> {
    pub fn hear(&mut self, step: GunStep, weapon: Option<WeaponName>) {
        self.city.gun_sound(Heard::new(step, weapon), self.random);
    }

    pub(super) fn place(&self) -> [f64; 2] {
        [self.player.look.x, self.player.look.y]
    }
}
