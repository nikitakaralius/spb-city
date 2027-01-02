use crate::part::{Part, Setup};

/// Королевская битва, истребитель и парашюты.
pub struct Battle;

impl Battle {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Battle {}
