/// Разобранная строка `ctx.font`.
#[derive(Clone, Debug, PartialEq)]
pub struct FontSpec {
    pub is_italic: bool,
    pub weight: u16,
    pub size: f64,
    pub families: Vec<String>,
}

impl Default for FontSpec {
    fn default() -> Self {
        Self { is_italic: false, weight: 400, size: 10.0, families: vec!["sans-serif".into()] }
    }
}

impl FontSpec {
    /// `[italic] [700] 25px[/1.2] Georgia, serif`. Чего браузер не понял бы, тут `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut spec = Self { families: Vec::new(), ..Self::default() };
        let mut rest = text.trim();
        loop {
            let (word, tail) = rest.split_once(char::is_whitespace)?;
            rest = tail.trim_start();
            match word {
                "normal" => {}
                "italic" | "oblique" => spec.is_italic = true,
                "bold" => spec.weight = 700,
                _ => match word.parse::<u16>() {
                    Ok(weight) => spec.weight = weight.clamp(1, 1000),
                    Err(_) => {
                        let size = word.split('/').next()?.strip_suffix("px")?;
                        spec.size = size.parse().ok().filter(|size: &f64| size.is_finite() && *size >= 0.0)?;
                        break;
                    }
                },
            }
        }
        spec.families = rest.split(',').map(|family| family.trim().trim_matches(['"', '\'']).to_lowercase()).collect();
        spec.families.iter().all(|family| !family.is_empty()).then_some(spec)
    }
}

#[cfg(test)]
mod tests {
    use super::FontSpec;

    #[test]
    fn parse_строка_из_игры_разобрана() {
        // Act
        let spec = FontSpec::parse("italic 700 32.5px \"Segoe Print\",\"Comic Sans MS\",cursive");

        // Assert
        let families = ["segoe print", "comic sans ms", "cursive"].map(String::from).to_vec();
        assert_eq!(spec, Some(FontSpec { is_italic: true, weight: 700, size: 32.5, families }));
    }

    #[test]
    fn parse_нет_размера_или_шрифта_отказ() {
        for text in ["", "Arial", "700 Arial", "12px", "12em Arial", "12px ,Arial"] {
            // Act
            let spec = FontSpec::parse(text);

            // Assert
            assert_eq!(spec, None, "{text}");
        }
    }
}
