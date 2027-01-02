//! Тексты и таблицы игры лежат в исходниках `client/`. Здесь они читаются оттуда, без вторых копий.

use std::iter::Peekable;
use std::str::Chars;

/// Значение, как оно записано в исходнике.
#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Text(String),
    Number(f64),
    List(Vec<Literal>),
    Fields(Vec<(String, Literal)>),
    /// Имя, которое объявлено где-то ещё.
    Name(String),
}

impl Literal {
    pub fn text(&self) -> &str {
        if let Self::Text(text) | Self::Name(text) = self { text } else { "" }
    }

    pub fn number(&self) -> f64 {
        if let Self::Number(number) = self { *number } else { 0.0 }
    }

    pub fn list(&self) -> &[Self] {
        if let Self::List(list) = self { list } else { &[] }
    }

    pub fn fields(&self) -> &[(String, Self)] {
        if let Self::Fields(fields) = self { fields } else { &[] }
    }
}

/// Читает значение, которое в исходнике стоит после `mark`. Вставки `${ИМЯ}` подставляются оттуда же.
pub fn read(source: &str, mark: &str) -> Literal {
    let start = source.find(mark).unwrap_or_else(|| panic!("в исходнике нет «{mark}»")) + mark.len();
    let rest = &source[start..];
    let equals = rest.find(['=', '[', '{', '\'']).map_or(0, |at| at + usize::from(rest.as_bytes()[at] == b'='));
    Reader { source, letters: rest[equals..].chars().peekable() }.value()
}

struct Reader<'a> {
    source: &'a str,
    letters: Peekable<Chars<'a>>,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.letters.next_if(|letter| letter.is_whitespace() || *letter == ',').is_some() {}
    }

    fn quoted(&mut self, quote: char) -> String {
        let mut text = String::new();
        while let Some(letter) = self.letters.next() {
            match letter {
                _ if letter == quote => break,
                '\\' => text.extend(self.letters.next()),
                '$' if quote == '`' && self.letters.next_if_eq(&'{').is_some() => {
                    let name: String = std::iter::from_fn(|| self.letters.next().filter(|letter| *letter != '}')).collect();
                    text += read(self.source, &format!("const {name} =")).text();
                }
                _ => text.push(letter),
            }
        }
        text
    }

    fn word(&mut self) -> String {
        std::iter::from_fn(|| self.letters.next_if(|letter| letter.is_alphanumeric() || "_$.-".contains(*letter))).collect()
    }

    fn value(&mut self) -> Literal {
        self.skip();
        match self.letters.peek().copied() {
            Some(quote @ ('\'' | '"' | '`')) => {
                self.letters.next();
                Literal::Text(self.quoted(quote))
            }
            Some('[') => {
                self.letters.next();
                let mut list = Vec::new();
                loop {
                    self.skip();
                    if self.letters.next_if_eq(&']').is_some() || self.letters.peek().is_none() {
                        return Literal::List(list);
                    }
                    list.push(self.value());
                }
            }
            Some('{') => {
                self.letters.next();
                let mut fields = Vec::new();
                loop {
                    self.skip();
                    if self.letters.next_if_eq(&'}').is_some() || self.letters.peek().is_none() {
                        return Literal::Fields(fields);
                    }
                    let key = self.value().text().to_owned();
                    self.skip();
                    self.letters.next_if_eq(&':');
                    fields.push((key, self.value()));
                }
            }
            Some(_) => {
                let word = self.word();
                if word.is_empty() {
                    self.letters.next();
                }
                word.parse().map_or(Literal::Name(word), Literal::Number)
            }
            None => Literal::Name(String::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_nested_table_keeps_order_and_types() {
        // Arrange
        let source = "const TAIL = 'хвост';\nexport const ROWS: Row[] = [\n  ['Дом', -4.5, { key: `а${TAIL}`, 'b-c': SUN }],\n];";

        // Act
        let rows = read(source, "const ROWS: Row[]");

        // Assert
        let fields =
            vec![("key".to_owned(), Literal::Text("ахвост".to_owned())), ("b-c".to_owned(), Literal::Name("SUN".to_owned()))];
        let row = Literal::List(vec![Literal::Text("Дом".to_owned()), Literal::Number(-4.5), Literal::Fields(fields)]);
        assert_eq!(rows, Literal::List(vec![row]));
    }
}
