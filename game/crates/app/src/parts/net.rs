use crate::part::{Part, Setup};

/// Другие игроки и сервер.
pub struct Net;

impl Net {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Net {}
