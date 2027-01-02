//! Случайные входы и отпечатки для сверки со старой игрой. Вторая половина это `game/tools/lib/digest.ts`: одно зерно даёт одни числа.

pub struct Dice {
    state: u32,
}

impl Dice {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    pub fn next32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }

    /// От 0 до 1, 53 случайных бита.
    pub fn unit(&mut self) -> f64 {
        let high = f64::from(self.next32() >> 5);
        let low = f64::from(self.next32() >> 6);
        (high * 67108864.0 + low) / 9007199254740992.0
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + self.unit() * (high - low)
    }

    pub fn below(&mut self, count: u32) -> u32 {
        self.next32() % count
    }

    pub fn any_bits(&mut self) -> f64 {
        let high = u64::from(self.next32());
        f64::from_bits(high << 32 | u64::from(self.next32()))
    }
}

/// Отпечаток чисел бит в бит. Любой NaN считается одинаковым, -0 и 0 разные.
pub struct Digest {
    a: u32,
    b: u32,
}

impl Default for Digest {
    fn default() -> Self {
        Self { a: 0x811c_9dc5, b: 0x9e37_79b9 }
    }
}

impl Digest {
    pub fn new() -> Self {
        Self::default()
    }

    fn word(&mut self, value: u32) {
        self.a = (self.a ^ value).wrapping_mul(0x0100_0193);
        self.a ^= self.a >> 15;
        self.b = (self.b ^ value).wrapping_mul(0x85eb_ca6b);
        self.b ^= self.b >> 13;
    }

    pub fn number(&mut self, value: impl Into<f64>) -> &mut Self {
        let value: f64 = value.into();
        let bits = if value.is_nan() { 0x7ff8_0000_0000_0000 } else { value.to_bits() };
        self.word((bits >> 32) as u32);
        self.word(bits as u32);
        self
    }

    pub fn numbers<T: Copy + Into<f64>>(&mut self, values: &[T]) -> &mut Self {
        self.word(values.len() as u32);
        for &value in values {
            self.number(value);
        }
        self
    }

    pub fn text(&mut self, value: &str) -> &mut Self {
        self.word(value.len() as u32);
        for byte in value.bytes() {
            self.word(u32::from(byte));
        }
        self
    }

    pub fn hex(&self) -> String {
        format!("{:08x}{:08x}", self.a, self.b)
    }
}
