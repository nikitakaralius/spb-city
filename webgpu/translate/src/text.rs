//! Правки текста GLSL, которые не зависят от смысла шейдера.

use regex::{Captures, Regex};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

thread_local! {
    /// собирать выражение дольше, чем искать по нему
    static KNOWN: RefCell<HashMap<String, Regex>> = RefCell::new(HashMap::new());
}

pub fn regex(pattern: &str) -> Regex {
    KNOWN.with_borrow_mut(|known| {
        if let Some(found) = known.get(pattern) {
            return found.clone();
        }
        let new = Regex::new(pattern).unwrap();
        known.insert(pattern.to_owned(), new.clone());
        new
    })
}

pub fn replace(text: &str, pattern: &str, with: &str) -> String {
    regex(pattern).replace_all(text, with).into_owned()
}

pub fn rename(text: &str, name: &str, with: &str) -> String {
    regex(&format!(r"\b{name}\b")).replace_all(text, regex::NoExpand(with)).into_owned()
}

pub fn mentions(text: &str, name: &str) -> bool {
    regex(&format!(r"\b{name}\b")).is_match(text)
}

/// Конец участка, который открыт скобкой в `from`: место закрывающей скобки.
pub fn closing(text: &str, from: usize, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in text[from..].char_indices() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some(from + i);
            }
        }
    }
    None
}

/// Делит список через запятую, не заходя внутрь скобок.
pub fn split(list: &str) -> Vec<&str> {
    let (mut depth, mut start, mut parts) = (0, 0, Vec::new());
    for (i, c) in list.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(list[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(list[start..].trim());
    parts
}

/// В вершинном шейдере уровень текстуры сам не выбирается: берём верхний.
pub fn at_top_level(source: &str) -> String {
    let call = regex(r"\btexture\(");
    let mut text = source.to_owned();
    while let Some(found) = call.find(&text).map(|found| found.range()) {
        let end = closing(&text, found.end - 1, '(', ')').expect("скобка не закрыта");
        text.insert_str(end, ",0.");
        text.replace_range(found, "textureLod(");
    }
    text
}

struct Function {
    whole: Range<usize>,
    name: String,
    /// место аргумента с текстурой и его имя
    texture: (usize, String),
}

/// Последняя функция с текстурой среди аргументов: её не зовут другие такие же, они объявлены раньше.
fn with_texture(text: &str) -> Option<Function> {
    let head = regex(r"\b\w+ (\w+)\(([^()]*\bsampler\w+ \w+[^()]*)\)\s*\{");
    let found = head.captures_iter(text).last()?;
    let whole = found.get(0).unwrap();
    let place = split(&found[2]).iter().position(|part| part.contains("sampler")).unwrap();
    let argument = split(&found[2])[place].rsplit(' ').next().unwrap().to_owned();
    let end = closing(text, whole.end() - 1, '{', '}').expect("функция не закрыта");
    Some(Function { whole: whole.start()..end + 1, name: found[1].to_owned(), texture: (place, argument) })
}

/// Текстуру нельзя передать в функцию: заводим копию функции на каждую текстуру, с которой её зовут.
pub fn one_function_per_texture(source: &str) -> String {
    let mut text = source.to_owned();
    while let Some(Function { whole, name, texture: (place, argument) }) = with_texture(&text) {
        let body = text[whole.clone()].to_owned();
        text.replace_range(whole.clone(), "");
        let call = regex(&format!(r"\b{name}\("));
        let mut used: Vec<String> = Vec::new();
        let mut from = 0;
        while let Some(found) = call.find_at(&text, from).map(|found| found.range()) {
            let end = closing(&text, found.end - 1, '(', ')').expect("скобка не закрыта");
            let mut arguments = split(&text[found.end..end]);
            let texture = arguments.remove(place).to_owned();
            let new = format!("{name}_{texture}({})", arguments.join(","));
            from = found.start + name.len() + texture.len() + 2;
            text.replace_range(found.start..end + 1, &new);
            if !used.contains(&texture) {
                used.push(texture);
            }
        }
        let copies: String = used
            .iter()
            .map(|texture| {
                let open = body.find('(').unwrap();
                let close = closing(&body, open, '(', ')').unwrap();
                let mut parameters = split(&body[open + 1..close]);
                parameters.remove(place);
                let head = rename(&body[..open], &name, &format!("{name}_{texture}"));
                format!("{head}({}){}\n", parameters.join(","), rename(&body[close + 1..], &argument, texture))
            })
            .collect();
        text.insert_str(whole.start, &copies);
    }
    text
}

/// naga не принимает код после безусловного возврата и объявления массивов через запятую.
pub fn tidy(source: &str) -> String {
    let text = replace(source, r"\),(\w+\[\d+\]=float)", ");float $1");
    text.replace("return;", "if(true)return;")
}

/// Объявления `in` и `out` с номерами мест: номер выбирает вызывающий по имени.
pub fn number_places(source: &str, direction: &str, mut number: impl FnMut(&str, &str) -> usize) -> String {
    let pattern = format!(r"(?m)(^|[;}}\n])[ \t]*(?:layout\([^)]*\)\s*)?((?:flat |smooth )?){direction} (\w+) ([\w, ]+);");
    let declaration = regex(&pattern);
    let mut text = source.to_owned();
    loop {
        let next = declaration.replace(&text, |c: &Captures| {
            let lines: String = c[4]
                .split(',')
                .map(|name| format!("layout(location = {}) {}{direction}  {} {};", number(name.trim(), &c[3]), &c[2], &c[3], name.trim()))
                .collect();
            format!("{}{lines}", &c[1])
        });
        if next == text {
            return text;
        }
        text = next.into_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_top_level_nested_call_gets_level_in_both() {
        let text = at_top_level("a=texture(x,texture(y,b).xy);");

        assert_eq!(text, "a=textureLod(x,textureLod(y,b,0.).xy,0.);");
    }

    #[test]
    fn one_function_per_texture_two_maps_make_two_copies() {
        let text = one_function_per_texture("float f(sampler2D s,float k){return texture(s,vec2(k)).x;}void main(){a=f(uA,1.)+f(uB,2.);}");

        assert!(text.contains("float f_uA(float k){return texture(uA,vec2(k)).x;}"));
        assert!(text.contains("a=f_uA(1.)+f_uB(2.);"));
    }

    #[test]
    fn one_function_per_texture_function_inside_function_gets_outer_map() {
        let source = "float g(float k,sampler2D s){return texture(s,vec2(k)).x;}float f(sampler2D t){return g(1.,t);}void main(){a=f(uA);}";

        let text = one_function_per_texture(source);

        assert!(text.contains("float g_uA(float k){return texture(uA,vec2(k)).x;}"));
        assert!(text.contains("float f_uA(){return g_uA(1.);}"));
    }

    #[test]
    fn number_places_list_of_names_gets_own_line_each() {
        let text = number_places("flat out vec3 a,b;", "out", |name, _| usize::from(name == "b"));

        assert_eq!(text, "layout(location = 0) flat out  vec3 a;layout(location = 1) flat out  vec3 b;");
    }
}
