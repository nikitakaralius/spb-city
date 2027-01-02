use shared::js;

/// Где хранится выбранная громкость. Если хранить нельзя, чтение отвечает `None`, а запись молчит.
pub trait VolumeMemory {
    fn read(&self) -> Option<String>;
    fn write(&mut self, level: &str);
}

/// Громкость от 0 до 1. Ноль выключает звук, а включается он с той громкости, на которой игрок остановился раньше.
pub struct Volume {
    memory: Box<dyn VolumeMemory>,
    level: f64,
    kept: f64,
    is_on: bool,
}

impl Volume {
    pub fn new(memory: impl VolumeMemory + 'static) -> Self {
        let saved = memory.read().and_then(|text| text.trim().parse::<f64>().ok());
        let level = saved.filter(|&level| level > 0.0 && level <= 1.0).unwrap_or(1.0);
        Self { memory: Box::new(memory), level, kept: level, is_on: true }
    }

    pub const fn is_on(&self) -> bool {
        self.is_on
    }

    pub const fn level(&self) -> f64 {
        if self.is_on { self.level } else { 0.0 }
    }

    /// Множитель для пульта: слух сжимает громкое, поэтому середина ползунка это не половина сигнала.
    pub const fn gain(&self) -> f64 {
        self.level() * self.level()
    }

    pub fn set(&mut self, next: f64) {
        let wanted = js::clamp(next, 0.0, 1.0);
        self.is_on = wanted > 0.0;
        if self.is_on {
            self.level = wanted;
        }
    }

    /// Игрок отпустил ползунок: эту громкость и запомнить.
    pub fn keep(&mut self) {
        if self.is_on {
            self.kept = self.level;
            self.memory.write(&js::to_text(self.level));
        }
    }

    pub const fn toggle(&mut self) {
        self.is_on = !self.is_on;
        self.level = self.kept;
    }
}
