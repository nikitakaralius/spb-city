use shared::driving::surface::RaisedBridge;

/// Полный подъём крыльев, секунды.
const RAISE_TIME: f64 = 9.0;
/// Насколько крыло поднимается, радианы.
const FULL_TURN: f64 = 0.76;
/// Чуть приподнятое крыло уже не дорога.
const SMALL_GAP: f64 = 0.02;

/// Дворцовый мост: где крылья и насколько они подняты.
#[derive(Clone, Copy, Debug, Default)]
pub struct PalaceBridge {
    /// Известно, когда приедут памятники.
    pub place: Option<RaisedBridge>,
    raise: f64,
    is_raising: bool,
}

impl PalaceBridge {
    /// Доля хода крыльев от 0 до 1.
    pub fn raise(&self) -> f64 {
        self.raise
    }

    pub fn is_raising(&self) -> bool {
        self.is_raising
    }

    /// Разводит или сводит. Отдаёт false, если уже так.
    pub fn set_raised(&mut self, is_raised: bool) -> bool {
        let is_new = self.is_raising != is_raised;
        self.is_raising = is_raised;
        is_new
    }

    /// Мост уже разведён: так начинают по ссылке.
    pub fn raise_at_once(&mut self) {
        (self.is_raising, self.raise) = (true, 1.0);
    }

    /// Двигает крылья. Отдаёт true, если они сдвинулись.
    pub fn step(&mut self, dt: f64) -> bool {
        let gap = f64::from(u8::from(self.is_raising)) - self.raise;
        if self.place.is_none() || gap.abs() <= 0.0001 {
            return false;
        }
        self.raise = (self.raise + (gap.signum() * dt) / RAISE_TIME).clamp(0.0, 1.0);
        true
    }

    /// Поворот крыла вокруг оси моста, радианы. У второго крыла с обратным знаком.
    pub fn leaf_turn(&self) -> f64 {
        self.raise * self.raise * (3.0 - 2.0 * self.raise) * FULL_TURN
    }

    /// Мост, если между крыльями уже дыра.
    pub fn gap(&self) -> Option<&RaisedBridge> {
        self.place.as_ref().filter(|_| self.raise > SMALL_GAP)
    }
}
