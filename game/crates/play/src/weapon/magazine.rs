//! Патроны: в магазине и в запасе.

use super::catalog::Weapon;

/// Столько магазинов даёт ящик.
pub const CRATE_MAGAZINES: u32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rounds {
    pub loaded: u32,
    pub reserve: u32,
}

impl Rounds {
    pub const EMPTY: Self = Self { loaded: 0, reserve: 0 };

    pub const fn can_reload(self, capacity: u32) -> bool {
        self.reserve > 0 && self.loaded < capacity
    }

    /// Сколько ещё войдёт в магазин из запаса.
    pub fn room(self, capacity: u32) -> u32 {
        capacity.saturating_sub(self.loaded).min(self.reserve)
    }

    /// Перекладывает не больше `count` патронов из запаса в магазин.
    pub fn load(&mut self, capacity: u32, count: u32) {
        let moved = count.min(self.room(capacity));
        self.loaded += moved;
        self.reserve -= moved;
    }

    pub fn restock(&mut self, weapon: &Weapon, magazines: u32) {
        self.reserve = weapon.reserve.min(self.reserve + weapon.capacity * magazines);
    }

    /// В новый магазин влезает не всё: лишнее возвращается в запас.
    pub fn refit(&mut self, capacity: u32) {
        let kept = self.loaded.min(capacity);
        self.reserve += self.loaded - kept;
        self.loaded = kept;
    }
}
