//! Превращает мышь и клавиши в команды оружия.

use super::city::Moment;
use super::gun::Gun;
use super::names::WeaponName;
use super::sprint::ShiftKey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Fire,
    Aim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Место в списке оружия, с нуля.
    Slot(usize),
    Reload,
    Take,
    Inspect,
    Shift(ShiftKey),
}

const WHEEL_PAUSE: f64 = 160.0;
const WHEEL_STEP: f64 = 4.0;

impl Key {
    /// По коду клавиши, как его называет браузер и `winit`: `KeyR`, `Digit1`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "KeyR" => Some(Self::Reload),
            "KeyE" => Some(Self::Take),
            "KeyX" => Some(Self::Inspect),
            "ShiftLeft" => Some(Self::Shift(ShiftKey::Left)),
            "ShiftRight" => Some(Self::Shift(ShiftKey::Right)),
            _ => code
                .strip_prefix("Digit")?
                .parse()
                .ok()
                .filter(|number| (1..=9).contains(number))
                .map(|number: usize| Self::Slot(number - 1)),
        }
    }
}

/// Нажатие клавиши.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyPress {
    pub key: Key,
    pub is_repeat: bool,
    /// Печатают в поле или зажаты Ctrl, Alt, Meta.
    pub is_typed: bool,
    /// Открыто меню игры.
    pub is_menu_open: bool,
}

impl KeyPress {
    pub const fn new(key: Key) -> Self {
        Self { key, is_repeat: false, is_typed: false, is_menu_open: false }
    }
}

impl Gun {
    /// Кнопки мыши сейчас принадлежат оружию или меню рюкзака.
    pub fn owns_mouse(&self, moment: &Moment) -> bool {
        moment.sight.is_pointer_locked && (self.is_armed(moment.player) || self.is_searching())
    }

    pub fn button_down(&mut self, moment: &mut Moment, button: Button) {
        if !self.owns_mouse(moment) {
            return;
        }
        match button {
            Button::Fire => self.pull(moment),
            Button::Aim => self.set_aim(true, moment.player),
        }
    }

    pub fn button_up(&mut self, moment: &Moment, button: Button) {
        match button {
            Button::Fire => self.release(moment.player),
            Button::Aim => self.set_aim(false, moment.player),
        }
    }

    /// `true`: клавиша сработала здесь, остальной игре её не отдавать.
    pub fn key_down(&mut self, moment: &mut Moment, press: KeyPress) -> bool {
        let KeyPress { key, is_repeat, is_typed, is_menu_open } = press;
        if let Key::Shift(key) = key {
            if !is_repeat {
                self.taps.press(key, moment.now);
            }
            return false;
        }
        if is_typed {
            return false;
        }
        let is_armed = self.is_armed(moment.player) && !is_menu_open;
        match key {
            Key::Slot(index) => {
                let name = self.arsenal.slots().get(index).copied().flatten();
                if let Some(name) = name.filter(|_| !is_repeat && moment.player.can_use_hands()) {
                    self.select(moment, name);
                }
                false
            }
            Key::Reload if is_armed => {
                if !is_repeat {
                    self.reload(moment.player);
                }
                true
            }
            Key::Take => !is_repeat && !is_menu_open && self.take(moment),
            Key::Inspect => {
                if is_armed && !is_repeat {
                    self.inspect(moment);
                }
                false
            }
            Key::Reload | Key::Shift(_) => false,
        }
    }

    pub fn key_up(&mut self, moment: &mut Moment, key: Key) {
        match key {
            Key::Take => self.release_loot(moment),
            Key::Inspect => self.bench.lift(moment.now),
            Key::Shift(key) => self.taps.release(key, moment.now),
            Key::Slot(_) | Key::Reload => {}
        }
    }

    /// Окно потеряло ввод.
    pub fn blur(&mut self) {
        self.taps.blur();
        self.let_go();
    }

    /// Мышь сдвинули: она водит курсор открытого меню.
    pub fn move_pointer(&mut self, moment: &Moment, by: [f64; 2]) {
        self.bench.move_pointer(by, moment.sight.screen);
        if !moment.sight.is_touch {
            self.search.move_pointer(by);
        }
    }

    /// Плитки меню рюкзака коснулись пальцем, место в точках меню.
    pub fn touch_menu(&mut self, moment: &mut Moment, at: [f64; 2]) {
        if self.search.touch(at) {
            self.choose(moment);
        }
    }

    /// Колесо мыши листает оружие.
    pub fn wheel(&mut self, moment: &mut Moment, delta: f64) {
        let is_idle = !moment.sight.is_pointer_locked || !moment.player.can_use_hands();
        if is_idle || delta.abs() < WHEEL_STEP || moment.now - self.scrolled_at < WHEEL_PAUSE {
            return;
        }
        self.scrolled_at = moment.now;
        let names: Vec<WeaponName> = self.arsenal.owned();
        if names.is_empty() {
            return;
        }
        let current = names.iter().position(|name| Some(*name) == self.name()).map_or(-1, |index| index as isize);
        let next = names[(current + if delta > 0.0 { 1 } else { -1 }).rem_euclid(names.len() as isize) as usize];
        if Some(next) != self.name() {
            self.select(moment, next);
        }
    }
}
