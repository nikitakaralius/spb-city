const STARS: [f64; HIGHEST] = [1.0, 3.0, 6.0, 10.0, 15.0];

/// Больше звёзд не бывает.
pub const HIGHEST: usize = 5;
/// Столько секунд после потери из виду полиция ещё идёт по следу и шлёт подмогу.
pub const TRAIL: f64 = 8.0;
/// Столько секунд без игрока звёзды горят ровно, потом мигают.
const NOTICED: f64 = 3.0;

/// Что натворил игрок.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crime {
    /// Человек испугался, но цел.
    Scared,
    Person,
    /// Полицейский ранен.
    Wounded,
    /// Полицейский убит.
    Police,
}

/// Где игрока видели последний раз.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LastSeen {
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wanted {
    pub points: f64,
    /// Звёзды, ноль: не в розыске.
    pub level: usize,
    /// Сколько секунд его не видно.
    pub unseen: f64,
    pub spot: Option<LastSeen>,
}

impl Wanted {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_on(&self) -> bool {
        self.level > 0
    }

    /// Полиция потеряла игрока, звёзды мигают.
    pub fn is_lost(&self) -> bool {
        self.is_on() && self.unseen > NOTICED
    }

    pub fn commit(&mut self, crime: Crime, spot: LastSeen) {
        let (price, least) = match crime {
            Crime::Scared => (0.5, STARS[0]),
            Crime::Person => (1.0, STARS[0]),
            Crime::Wounded => (0.0, STARS[0]),
            Crime::Police => (2.0, STARS[1]),
        };
        self.points = shared::js::max(self.points + price, least);
        self.level = STARS.iter().filter(|&&points| self.points >= points).count();
        self.seen(spot);
    }

    pub fn seen(&mut self, spot: LastSeen) {
        (self.unseen, self.spot) = (0.0, Some(spot));
    }

    pub fn step(&mut self, dt: f64) {
        if !self.is_on() {
            return;
        }
        self.unseen += dt;
        if self.unseen > 12.0 + self.level as f64 * 4.0 {
            self.clear();
        }
    }
}
