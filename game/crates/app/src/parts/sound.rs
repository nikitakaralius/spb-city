use crate::part::{Part, Setup};

/// Всё, что слышно.
pub struct Sound;

impl Sound {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Sound {}
