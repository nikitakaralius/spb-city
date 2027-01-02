/// Повторяет `FakeCanvas` из `client/scripts/worker-in-node.ts`: вызовы вместо рисования мешаются в число.
#[derive(Debug)]
pub struct Fingerprint {
    mix: i32,
    /// Написанные строки: в число они не попадают.
    pub texts: Vec<String>,
}

/// Что передали в вызов: число попадает в отпечаток значением, остальное только видом.
#[derive(Clone, Copy, Debug)]
pub enum Argument {
    Number(f64),
    Text,
    Object,
    Flag,
}

impl Fingerprint {
    pub fn new() -> Self {
        Self { mix: 1, texts: Vec::new() }
    }

    pub fn note(&mut self, name: &str, arguments: &[Argument]) {
        self.absorb(name);
        for (i, argument) in arguments.iter().enumerate() {
            if i > 0 {
                self.absorb(",");
            }
            match argument {
                Argument::Number(value) => self.absorb(&to_fixed_2(*value)),
                Argument::Text => self.absorb("string"),
                Argument::Object => self.absorb("object"),
                Argument::Flag => self.absorb("boolean"),
            }
        }
    }

    pub fn image_data(&self, width: u32, height: u32) -> Vec<u8> {
        (0..width as usize * height as usize * 4).map(|i| (self.mix as u32 >> (i % 24)) as u8).collect()
    }

    pub fn measure_text(text: &str) -> f64 {
        text.encode_utf16().count() as f64 * 10.0
    }

    fn absorb(&mut self, text: &str) {
        for letter in text.bytes() {
            self.mix = (self.mix ^ i32::from(letter)).wrapping_mul(16_777_619);
        }
    }
}

/// `value.toFixed(2)`: ровно посередине JS округляет от нуля, а Rust к чётному.
fn to_fixed_2(value: f64) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    let size = value.abs();
    let sign = if value < 0.0 { "-" } else { "" };
    if size.is_infinite() {
        return format!("{sign}Infinity");
    }
    if size >= 1e21 {
        return format!("{sign}{size:e}").replace('e', "e+");
    }
    let eighths = size * 8.0;
    let is_halfway = eighths < 1e15 && eighths.fract() == 0.0 && eighths % 2.0 == 1.0;
    if is_halfway { format!("{sign}{}.{:02}", size.trunc(), (size.fract() * 100.0).ceil()) } else { format!("{sign}{size:.2}") }
}

#[cfg(test)]
mod tests {
    use super::to_fixed_2;

    #[test]
    fn to_fixed_разные_числа_как_в_js() {
        // Arrange: пары сняты в Node
        let samples = [
            (0.0, "0.00"),
            (-0.0, "0.00"),
            (-0.001, "-0.00"),
            (0.125, "0.13"),
            (0.375, "0.38"),
            (0.625, "0.63"),
            (-0.875, "-0.88"),
            (1.005, "1.00"),
            (1.115, "1.11"),
            (2.5, "2.50"),
            (123456.789, "123456.79"),
            (1e21, "1e+21"),
            (-1.5e22, "-1.5e+22"),
            (f64::NAN, "NaN"),
            (f64::NEG_INFINITY, "-Infinity"),
        ];

        for (value, expected) in samples {
            // Act
            let text = to_fixed_2(value);

            // Assert
            assert_eq!(text, expected);
        }
    }
}
