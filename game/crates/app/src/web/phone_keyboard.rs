use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlInputElement};

use super::listen::listen;
use super::page::{Mail, document};
use crate::input::InputEvent;

/// Запас, который можно стирать: в пустом поле телефон о стирании молчит.
const SPARE: &str = "                                ";

/// Экранная клавиатура телефона. Её открывает только настоящее поле ввода, поэтому на странице есть невидимое.
pub struct PhoneKeyboard {
    field: HtmlInputElement,
    /// что было в поле в прошлый раз
    seen: Rc<RefCell<String>>,
    is_open: bool,
}

/// Чем поле отличается от прежнего: сколько букв стёрли с конца и что дописали. Телефон меняет и уже набранное слово.
fn change(before: &str, after: &str) -> (usize, String) {
    let same = before.chars().zip(after.chars()).take_while(|(old, new)| old == new).count();
    (before.chars().count() - same, after.chars().skip(same).collect())
}

impl PhoneKeyboard {
    pub fn new(mail: &Mail) -> Option<Self> {
        let field: HtmlInputElement = document().create_element("input").ok()?.dyn_into().ok()?;
        let style = "position:fixed;top:0;left:0;width:1px;height:1px;padding:0;border:0;opacity:0;font-size:16px;pointer-events:none";
        for (name, value) in [("style", style), ("autocomplete", "off"), ("autocapitalize", "off"), ("enterkeyhint", "done")] {
            field.set_attribute(name, value).ok()?;
        }
        document().body()?.append_child(&field).ok()?;
        let seen = Rc::new(RefCell::new(String::new()));
        let (inbox, before, typed) = (Rc::clone(mail), Rc::clone(&seen), field.clone());
        listen(&field, "input", move |_: Event| {
            let after = typed.value();
            let (erased, added) = change(&before.replace(after.clone()), &after);
            let mut inbox = inbox.borrow_mut();
            for _ in 0..erased {
                inbox.push(InputEvent::KeyDown { code: "Backspace".into(), is_repeat: false });
                inbox.push(InputEvent::KeyUp { code: "Backspace".into() });
            }
            if !added.is_empty() {
                inbox.push(InputEvent::Text(added));
            }
        });
        Some(Self { field, seen, is_open: false })
    }

    /// Звать сразу после касания: в другое время телефон клавиатуру не откроет.
    pub fn follow(&mut self, is_typing: bool) {
        if is_typing == self.is_open {
            return;
        }
        self.is_open = is_typing;
        if is_typing {
            self.field.set_value(SPARE);
            self.seen.replace(SPARE.to_owned());
            let _ = self.field.focus();
        } else {
            let _ = self.field.blur();
        }
    }
}
