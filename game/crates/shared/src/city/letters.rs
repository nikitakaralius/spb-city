//! Числа, записанные буквами base64.

use super::pack::unzigzag;

fn digit_of(letter: u8) -> u8 {
    match letter {
        b'a'..=b'z' => letter - 71,
        b'A'..=b'Z' => letter - 65,
        b'0'..=b'9' => letter + 4,
        b'+' => 62,
        _ => 63,
    }
}

/// Числа переменной длины: в каждой букве пять бит числа и признак продолжения.
pub struct LetterStream<'a> {
    letters: std::iter::Peekable<std::str::Bytes<'a>>,
}

impl<'a> LetterStream<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { letters: text.bytes().peekable() }
    }

    pub fn is_over(&mut self) -> bool {
        self.letters.peek().is_none()
    }

    pub fn unsigned(&mut self) -> u64 {
        let (mut value, mut shift) = (0, 0);
        for letter in self.letters.by_ref() {
            let digit = u64::from(digit_of(letter));
            value |= (digit & 31) << shift;
            shift += 5;
            if digit < 32 {
                break;
            }
        }
        value
    }

    pub fn signed(&mut self) -> i64 {
        unzigzag(self.unsigned())
    }
}

/// Обычный base64.
pub(super) fn decode_base64(text: &str) -> Vec<u8> {
    let letters: Vec<u8> = text.trim_end_matches('=').bytes().collect();
    let bytes = letters.chunks(4).flat_map(|group| {
        let bits = group.iter().enumerate().fold(0u32, |bits, (i, &letter)| bits | u32::from(digit_of(letter)) << (18 - 6 * i));
        let [_, a, b, c] = bits.to_be_bytes();
        [a, b, c].into_iter().take(group.len() - 1)
    });
    bytes.collect()
}
