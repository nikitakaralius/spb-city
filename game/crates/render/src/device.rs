/// Что за устройство под игрой.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Device {
    /// управляют пальцем
    pub is_mobile: bool,
    /// компьютер с видеокартой Apple: глубину стен заранее не рисует, отражение режет косой плоскостью
    pub is_apple_desktop: bool,
    /// видеокарта внутри процессора
    pub is_integrated: bool,
    /// картинку считает процессор
    pub is_software: bool,
}

fn has_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

/// Имя без обёртки браузера: `ANGLE (Apple, ANGLE Metal Renderer: Apple M2, …)` это `Apple M2`.
pub fn gpu_model(name: &str) -> &str {
    let inner = name.strip_prefix("ANGLE (").and_then(|rest| rest.strip_suffix(')')).unwrap_or(name);
    let inner = inner.split_once(", ").map_or(inner, |(_, rest)| rest.strip_prefix("ANGLE Metal Renderer: ").unwrap_or(rest));
    let end = [" (0x", " Direct3D", ", ", " OpenGL"].iter().filter_map(|tail| inner.find(tail)).min();
    &inner[..end.unwrap_or(inner.len())]
}

fn is_integrated(model: &str) -> bool {
    let apple = model.strip_prefix("Apple ").is_some_and(|chip| chip == "M1" || chip == "M2" || chip.starts_with("GPU"));
    let intel = model.find("Intel").is_some_and(|at| has_any(&model[at..], &["HD", "Iris", "Graphics"]));
    let radeon = ["Radeon ", "Radeon(TM) "].iter().filter_map(|name| model.split_once(name)).any(|(_, rest)| {
        let vega = || {
            let rest = rest.strip_prefix("Vega ")?;
            let digits = rest.len() - rest.trim_start_matches(|letter: char| letter.is_ascii_digit()).len();
            Some(digits > 0 && rest[digits..].starts_with(" G"))
        };
        rest.starts_with("Graphics") || vega().unwrap_or(false)
    });
    apple || intel || radeon
}

impl Device {
    pub fn recognize(gpu_name: &str, is_mobile: bool) -> Self {
        let lower = gpu_name.to_lowercase();
        Self {
            is_mobile,
            is_apple_desktop: !is_mobile && gpu_name.contains("Apple"),
            is_integrated: !is_mobile && is_integrated(gpu_model(gpu_name)),
            is_software: has_any(&lower, &["swiftshader", "basic render", "llvmpipe", "softpipe"]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_model_browser_name_loses_wrapping() {
        // Arrange
        let names = [
            "Apple M4 Pro",
            "ANGLE (Apple, ANGLE Metal Renderer: Apple M2, Unspecified Version)",
            "ANGLE (Intel, Intel(R) UHD Graphics 620 (0x00005917) Direct3D11 vs_5_0 ps_5_0, D3D11)",
            "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11 vs_5_0 ps_5_0, D3D11)",
        ];

        // Act
        let models = names.map(gpu_model);

        // Assert
        assert_eq!(models, ["Apple M4 Pro", "Apple M2", "Intel(R) UHD Graphics 620", "NVIDIA GeForce RTX 3060"]);
    }

    #[test]
    fn recognize_gpu_name_tells_integrated_apart() {
        // Arrange
        let names = ["Apple M2", "Apple M4 Pro", "Intel(R) UHD Graphics 620", "AMD Radeon(TM) Graphics", "AMD Radeon RX 6800", "llvmpipe"];

        // Act
        let devices = names.map(|name| Device::recognize(name, false));

        // Assert
        assert_eq!(devices.map(|device| device.is_integrated), [true, false, true, true, false, false]);
        assert_eq!(devices.map(|device| device.is_apple_desktop), [true, true, false, false, false, false]);
        assert!(devices[5].is_software);
    }
}
