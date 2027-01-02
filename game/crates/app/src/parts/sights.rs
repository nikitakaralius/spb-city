use crate::part::{Part, Setup};

/// Памятники, мосты и мелочи вокруг них.
pub struct Sights;

impl Sights {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Sights {}
