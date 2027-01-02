use crate::part::{Part, Setup};

/// Оружие в руках, на земле и в ящиках.
pub struct Weapon;

impl Weapon {
    pub fn new(_setup: &mut Setup) -> Self {
        Self
    }
}

impl Part for Weapon {}
