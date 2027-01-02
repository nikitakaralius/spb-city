//! Случай. Игра берёт его аргументом, поэтому в сверке случайные числа можно задать.

/// Вместо `Math.random`. Подходит любая функция, которая отвечает числом от 0 до 1.
pub trait Random {
    /// От 0 включительно до 1 не включительно.
    fn unit(&mut self) -> f64;

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + self.unit() * (high - low)
    }

    /// -1 или 1.
    fn side(&mut self) -> f64 {
        if self.unit() < 0.5 { -1.0 } else { 1.0 }
    }

    /// Отклонение от `-amount` до `amount`.
    fn spread(&mut self, amount: f64) -> f64 {
        (self.unit() - 0.5) * 2.0 * amount
    }
}

impl<Source: FnMut() -> f64> Random for Source {
    fn unit(&mut self) -> f64 {
        self()
    }
}

/// Случайные числа от зерна: те же, что у `createRandom` в проверках старой игры.
#[derive(Clone, Debug)]
pub struct SeededRandom {
    state: u32,
}

impl SeededRandom {
    pub const fn new(seed: u32) -> Self {
        Self { state: seed }
    }
}

impl Random for SeededRandom {
    fn unit(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let state = self.state;
        let mut value = (state ^ state >> 15).wrapping_mul(state | 1);
        value ^= value.wrapping_add((value ^ value >> 7).wrapping_mul(value | 61));
        f64::from(value ^ value >> 14) / 4_294_967_296.0
    }
}
