use crate::part::{Part, Setup};

/// Приборы, меню, карта и подсказки.
pub struct Screen;

impl Screen {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Screen {}
