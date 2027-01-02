//! Текст шейдеров: куски из кода и значения через `#define`.

use crate::js;

/// В шейдере нет строки `#include <имя>`, на которую должен встать кусок.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingSlot(pub String);

impl std::fmt::Display for MissingSlot {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "В шейдере нет места <{}>", self.0)
    }
}

impl std::error::Error for MissingSlot {}

/// Ставит куски, собранные кодом, на строки `#include <имя>`. Каждое место обязано быть в шейдере.
pub fn fill_slots(source: &str, chunks: &[(&str, &str)]) -> Result<String, MissingSlot> {
    chunks.iter().try_fold(source.to_owned(), |text, (name, chunk)| {
        let slot = format!("#include <{name}>\n");
        if !text.contains(&slot) {
            return Err(MissingSlot((*name).to_owned()));
        }
        Ok(text.replace(&slot, &format!("{chunk}\n")))
    })
}

/// Значение для `#define`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Define<'a> {
    Text(&'a str),
    /// Записывается как в JS: 2, а не 2.0.
    Number(f64),
}

/// Передаёт шейдеру значения из кода через `#define`.
pub fn with_defines(source: &str, values: &[(&str, Define)]) -> String {
    let line = |(name, value): &(&str, Define)| match value {
        Define::Text(text) => format!("#define {name} {text}\n"),
        Define::Number(number) => format!("#define {name} {}\n", js::to_text(*number)),
    };
    values.iter().map(line).collect::<String>() + source
}
