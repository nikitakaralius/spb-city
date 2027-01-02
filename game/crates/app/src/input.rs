use std::collections::HashSet;

/// Кнопка мыши, номера как в браузере.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Middle,
    Right,
}

/// Ввод. Места и сдвиги в точках окна, не экрана.
#[derive(Clone, Debug, PartialEq)]
pub enum InputEvent {
    /// code как в браузере: `KeyW`, `Space`, `ShiftLeft`
    KeyDown {
        code: String,
        is_repeat: bool,
    },
    KeyUp {
        code: String,
    },
    /// набранный текст, для строки поиска
    Text(String),
    /// мышь сдвинулась, пока она захвачена игрой
    Look {
        dx: f64,
        dy: f64,
    },
    /// указатель на экране, пока мышь свободна
    Point {
        x: f64,
        y: f64,
    },
    MouseDown(MouseButton),
    MouseUp(MouseButton),
    /// на столько точек прокрутили, вниз больше нуля
    Wheel(f64),
    /// мышь захвачена или отпущена
    Captured(bool),
    /// окно стало или перестало быть главным
    Focused(bool),
    TouchDown {
        id: u64,
        x: f64,
        y: f64,
    },
    TouchMove {
        id: u64,
        x: f64,
        y: f64,
    },
    TouchUp {
        id: u64,
    },
}

impl InputEvent {
    /// Отпускание и потеря внимания касаются всех: забрать их себе нельзя.
    pub fn is_for_all(&self) -> bool {
        matches!(
            self,
            Self::KeyUp { .. } | Self::MouseUp(_) | Self::Point { .. } | Self::Captured(_) | Self::Focused(_) | Self::TouchUp { .. }
        )
    }
}

/// Что зажато сейчас.
#[derive(Clone, Debug, Default)]
pub struct Input {
    keys: HashSet<String>,
    buttons: HashSet<MouseButton>,
    /// мышь сейчас захвачена
    pub is_captured: bool,
    /// хочет ли игра держать мышь; окно исполняет
    pub wants_capture: bool,
    pub pointer: [f64; 2],
}

impl Input {
    pub fn is_down(&self, code: &str) -> bool {
        self.keys.contains(code)
    }

    pub fn is_any_down(&self, codes: &[&str]) -> bool {
        codes.iter().any(|code| self.is_down(code))
    }

    pub fn is_pressed(&self, button: MouseButton) -> bool {
        self.buttons.contains(&button)
    }

    /// Одна из клавиш минус одна из других: -1, 0 или 1.
    pub fn axis(&self, plus: &[&str], minus: &[&str]) -> f64 {
        f64::from(u8::from(self.is_any_down(plus))) - f64::from(u8::from(self.is_any_down(minus)))
    }

    /// Ни одной клавиши: игрок не занят.
    pub fn is_idle(&self) -> bool {
        self.keys.is_empty()
    }

    /// Отпускает всё: окно потеряло внимание или сменился способ двигаться.
    pub fn release_all(&mut self) {
        self.keys.clear();
        self.buttons.clear();
    }

    /// Отпускает эти клавиши, пока их не нажмут снова.
    pub fn release(&mut self, codes: &[&str]) {
        self.keys.retain(|key| !codes.contains(&key.as_str()));
    }

    /// is_taken: событие кто-то забрал себе, зажатым оно не считается.
    pub(crate) fn note(&mut self, event: &InputEvent, is_taken: bool) {
        match event {
            InputEvent::KeyDown { code, .. } if code == "Escape" => self.wants_capture = false,
            // щелчок по городу только захватывает мышь
            InputEvent::MouseDown(MouseButton::Left) if !is_taken && !self.is_captured => self.wants_capture = true,
            InputEvent::KeyDown { code, .. } if !is_taken => {
                self.keys.insert(code.clone());
            }
            InputEvent::KeyUp { code } => {
                self.keys.remove(code);
                // пока зажат Cmd, macOS не сообщает об отпускании других клавиш
                if code.starts_with("Meta") {
                    self.keys.clear();
                }
            }
            InputEvent::MouseDown(button) if !is_taken => {
                self.buttons.insert(*button);
            }
            InputEvent::MouseUp(button) => {
                self.buttons.remove(button);
            }
            InputEvent::Point { x, y } => self.pointer = [*x, *y],
            InputEvent::Captured(is_captured) => self.is_captured = *is_captured,
            InputEvent::Focused(false) => self.release_all(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_taken_key_does_not_count_as_held() {
        // Arrange
        let mut input = Input::default();
        let press = |code: &str| InputEvent::KeyDown { code: code.into(), is_repeat: false };

        // Act
        input.note(&press("KeyE"), true);
        input.note(&press("KeyW"), false);

        // Assert
        assert!(input.is_down("KeyW") && !input.is_down("KeyE"));
        assert_eq!(input.axis(&["KeyW", "ArrowUp"], &["KeyS"]), 1.);
    }

    #[test]
    fn note_click_on_city_asks_for_mouse_and_escape_returns_it() {
        // Arrange
        let mut input = Input::default();

        // Act
        input.note(&InputEvent::MouseDown(MouseButton::Left), false);
        let after_click = (input.wants_capture, input.is_pressed(MouseButton::Left));
        input.note(&InputEvent::KeyDown { code: "Escape".into(), is_repeat: false }, true);

        // Assert
        assert_eq!((after_click, input.wants_capture), ((true, false), false));
    }

    #[test]
    fn note_lost_focus_releases_everything() {
        // Arrange
        let mut input = Input { is_captured: true, ..Input::default() };
        input.note(&InputEvent::KeyDown { code: "KeyW".into(), is_repeat: false }, false);
        input.note(&InputEvent::MouseDown(MouseButton::Left), false);

        // Act
        input.note(&InputEvent::Focused(false), false);

        // Assert
        assert!(input.is_idle() && !input.is_pressed(MouseButton::Left));
    }
}
