use crate::part::{Part, Setup};

/// Розыск, патрули и погоня.
pub struct Police;

impl Police {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Police {}
