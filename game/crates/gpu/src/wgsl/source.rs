use indexmap::{IndexMap, IndexSet};
use std::collections::HashMap;
use std::rc::Rc;

/// Одно объявление верхнего уровня: функция, константа, вход, выход или значение от игры.
#[derive(Debug)]
pub struct Declaration {
    /// uniform, in, out, flat in, flat out, fn, const, var
    pub role: String,
    pub name: String,
    /// тип у входов, выходов и значений
    pub ty: String,
    pub text: String,
    /// какие имена встречаются в тексте
    pub words: IndexSet<String>,
}

pub type Declarations = IndexMap<String, Rc<Declaration>>;

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Имена в тексте по порядку: начало и конец. То, что идёт после точки, именем не считается.
fn words(text: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let bytes = text.as_bytes();
    let mut at = 0;
    std::iter::from_fn(move || {
        while at < bytes.len() {
            if !is_word_byte(bytes[at]) {
                at += 1;
                continue;
            }
            let start = at;
            while at < bytes.len() && is_word_byte(bytes[at]) {
                at += 1;
            }
            if !bytes[start].is_ascii_digit() && (start == 0 || bytes[start - 1] != b'.') {
                return Some((start, at));
            }
        }
        None
    })
}

/// Заменяет имена целиком.
pub(super) fn rename<'a>(text: &'a str, find: impl Fn(&str) -> Option<&'a str>) -> String {
    let mut result = String::with_capacity(text.len());
    let mut done = 0;
    for (start, end) in words(text) {
        if let Some(name) = find(&text[start..end]) {
            result.push_str(&text[done..start]);
            result.push_str(name);
            done = end;
        }
    }
    result.push_str(&text[done..]);
    result
}

fn is_word(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(is_word_byte)
}

/// Отрезает слово от начала текста.
fn split_word(text: &str) -> (&str, &str) {
    text.split_at(text.bytes().take_while(|&byte| is_word_byte(byte)).count())
}

type Macros = HashMap<String, String>;

fn is_part_true(part: &str, macros: &Macros) -> Option<bool> {
    let part = part.trim();
    let (is_negated, part) = part.strip_prefix('!').map_or((false, part), |rest| (true, rest.trim_start()));
    let part = part.strip_suffix(')').unwrap_or(part).trim_end();
    let inner = part.strip_prefix("defined").map(str::trim_start).map(|rest| rest.strip_prefix('(').unwrap_or(rest).trim_start());
    let name = inner.filter(|name| is_word(name)).or_else(|| is_word(part).then_some(part))?;
    Some(macros.contains_key(name) != is_negated)
}

/// Условие сборки: имена, defined(имя), !, && и ||.
fn is_true(condition: &str, macros: &Macros) -> Result<bool, String> {
    for some in condition.split("||") {
        let mut is_met = true;
        for part in some.split("&&") {
            is_met = is_part_true(part, macros).ok_or_else(|| format!("Непонятное условие: {condition}"))?;
            if !is_met {
                break;
            }
        }
        if is_met {
            return Ok(true);
        }
    }
    Ok(false)
}

fn read_directive(line: &str) -> Option<(&str, &str)> {
    let (name, rest) = split_word(line.trim_start().strip_prefix('#')?);
    (!name.is_empty()).then(|| (name, rest.trim()))
}

struct Branch {
    /// ветка идёт в сборку
    is_open: bool,
    /// одна из веток уже шла
    was_open: bool,
}

/// Оставляет строки, подходящие под #define, и подставляет значения.
pub fn resolve_conditions(source: &str) -> Result<Vec<String>, String> {
    let mut macros = Macros::new();
    let mut branches: Vec<Branch> = Vec::new();
    let mut lines = Vec::new();
    let mut has_values = false;
    let fill = |text: &str, macros: &Macros, has_values: bool| {
        if !has_values {
            return text.to_owned();
        }
        rename(text, |word| macros.get(word).filter(|value| !value.is_empty()).map(String::as_str))
    };

    for line in source.split('\n') {
        let is_open = branches.iter().all(|branch| branch.is_open);
        let Some((name, rest)) = read_directive(line) else {
            let text = line.find("//").map_or(line, |comment| &line[..comment]).trim_end();
            if is_open && !text.is_empty() {
                lines.push(fill(text, &macros, has_values));
            }
            continue;
        };
        match name {
            "ifdef" | "ifndef" | "if" => {
                let is_met = is_open && if name == "if" { is_true(rest, &macros)? } else { macros.contains_key(rest) == (name == "ifdef") };
                branches.push(Branch { is_open: is_met, was_open: is_met });
            }
            "elif" | "else" => {
                let (last, parents) = branches.split_last_mut().ok_or_else(|| format!("Лишнее #{name}"))?;
                let is_parent_open = parents.iter().all(|branch| branch.is_open);
                last.is_open = is_parent_open && !last.was_open && (name == "else" || is_true(rest, &macros)?);
                last.was_open |= last.is_open;
            }
            "endif" => {
                branches.pop().ok_or("Лишнее #endif")?;
            }
            "define" if is_open => {
                let (name, value) = split_word(rest);
                let value = value.trim_start();
                let filled = fill(value, &macros, has_values);
                macros.insert(name.to_owned(), filled);
                has_values |= !value.is_empty();
            }
            "undef" if is_open => {
                macros.remove(rest);
            }
            _ if is_open => return Err(format!("Непонятная строка: {line}")),
            _ => {}
        }
    }
    if branches.is_empty() { Ok(lines) } else { Err("Не хватает #endif".to_owned()) }
}

fn depth_of(line: &str) -> i32 {
    line.bytes()
        .map(|letter| match letter {
            b'{' | b'(' | b'[' => 1,
            b'}' | b')' | b']' => -1,
            _ => 0,
        })
        .sum()
}

const ROLES: [&str; 8] = ["uniform", "flat in", "flat out", "in", "out", "fn", "const", "var"];

fn read_head(text: &str) -> Option<(&str, &str, &str)> {
    let (role, rest) = ROLES.iter().find_map(|role| {
        let rest = text.strip_prefix(role)?;
        let rest = rest.strip_prefix("<private>").unwrap_or(rest);
        rest.starts_with(char::is_whitespace).then(|| (*role, rest.trim_start()))
    })?;
    let (name, rest) = split_word(rest);
    if name.is_empty() {
        return None;
    }
    let ty = rest.trim_start().strip_prefix(':').and_then(|ty| Some(ty[..ty.find(['=', ';'])?].trim())).unwrap_or("");
    Some((role, name, ty))
}

/// Делит шейдер на объявления. Из повторных остаётся первое.
pub fn read_declarations(source: &str) -> Result<Declarations, String> {
    let mut found = Declarations::new();
    let mut text = String::new();
    let mut depth = 0;
    for line in resolve_conditions(source)? {
        text.push_str(&line);
        text.push('\n');
        depth += depth_of(&line);
        if depth != 0 || !line.ends_with([';', '}']) {
            continue;
        }
        let (role, name, ty) = read_head(&text).ok_or_else(|| format!("Непонятное объявление: {text}"))?;
        if !found.contains_key(name) {
            let declaration = Declaration {
                role: role.to_owned(),
                name: name.to_owned(),
                ty: ty.to_owned(),
                words: words(&text).map(|(start, end)| text[start..end].to_owned()).collect(),
                text: text.clone(),
            };
            found.insert(declaration.name.clone(), Rc::new(declaration));
        }
        text.clear();
    }
    if text.is_empty() {
        Ok(found)
    } else {
        Err(format!("Объявление не закончено: {}", text.chars().take(200).collect::<String>()))
    }
}

/// Всё, до чего можно дойти от начальных имён, в порядке объявления.
pub(super) fn reachable(declarations: &Declarations, from: &[&str]) -> Vec<Rc<Declaration>> {
    let mut is_seen = vec![false; declarations.len()];
    let mut queue: Vec<usize> = from.iter().filter_map(|name| declarations.get_index_of(*name)).collect();
    while let Some(at) = queue.pop() {
        if !std::mem::replace(&mut is_seen[at], true) {
            queue.extend(declarations[at].words.iter().filter_map(|name| declarations.get_index_of(name)));
        }
    }
    declarations.values().zip(is_seen).filter(|(_, is_seen)| *is_seen).map(|(declaration, _)| Rc::clone(declaration)).collect()
}
