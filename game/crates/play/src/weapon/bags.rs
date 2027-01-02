//! Рюкзаки погибших, в которых ещё что-то есть.

use indexmap::IndexMap;

use super::names::WeaponName;
use super::pack::Pack;

/// Рюкзак на земле, место в осях города.
#[derive(Clone, Debug, PartialEq)]
pub struct LyingBag {
    pub number: u32,
    pub pack: Pack,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

pub const LIMIT: usize = 40;
const TURN: f64 = 2.4;

impl LyingBag {
    pub fn yaw(&self) -> f64 {
        f64::from(self.number) * TURN
    }
}

#[derive(Clone, Debug, Default)]
pub struct Bags(IndexMap<u32, LyingBag>);

impl Bags {
    pub fn all(&self) -> impl ExactSizeIterator<Item = &LyingBag> + DoubleEndedIterator {
        self.0.values()
    }

    pub fn all_mut(&mut self) -> impl Iterator<Item = &mut LyingBag> {
        self.0.values_mut()
    }

    /// Те, что рисуются: старые сверх предела не видны.
    pub fn drawn(&self) -> impl Iterator<Item = &LyingBag> {
        self.0.values().skip(self.0.len().saturating_sub(LIMIT))
    }

    /// Знакомый рюкзак остаётся на месте, меняется только то, что в нём.
    pub fn add(&mut self, bag: LyingBag) {
        if bag.pack.is_empty() {
            self.0.shift_remove(&bag.number);
        } else if let Some(known) = self.0.get_mut(&bag.number) {
            known.pack = bag.pack;
        } else {
            self.0.insert(bag.number, bag);
        }
    }

    pub fn get(&self, number: u32) -> Option<&LyingBag> {
        self.0.get(&number)
    }

    /// Из рюкзака забрали `got` и оставили в нём оружие `left`. Пустой исчезает.
    pub fn lift(&mut self, number: u32, got: &Pack, left: Option<WeaponName>) {
        let Some(bag) = self.0.get_mut(&number) else { return };
        bag.pack = bag.pack.exchange(got, left);
        if bag.pack.is_empty() {
            self.0.shift_remove(&number);
        }
    }

    pub fn reset(&mut self) {
        self.0.clear();
    }
}
