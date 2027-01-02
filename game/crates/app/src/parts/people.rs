use crate::part::{Part, Setup};

/// Прохожие, сидящие и те, кто попал под огонь.
pub struct People;

impl People {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for People {}
