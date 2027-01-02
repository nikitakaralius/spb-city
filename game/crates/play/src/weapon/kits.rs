/// Запас аптечек.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kits {
    count: u32,
    /// Пора лечиться: рядом с запасом стоит подсказка.
    pub is_offered: bool,
}

const LIMIT: u32 = 3;

impl Kits {
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Сколько ещё влезет.
    pub fn room(&self) -> u32 {
        LIMIT - self.count
    }

    pub fn add(&mut self) {
        self.count = LIMIT.min(self.count + 1);
    }

    pub fn spend(&mut self) {
        self.count = self.count.saturating_sub(1);
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}
