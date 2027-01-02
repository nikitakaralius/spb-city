use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{AddEventListenerOptions, Event, EventTarget};

/// Слушает событие страницы, пока страница жива. Событие можно отменить: `prevent_default` сработает и для прокрутки.
pub fn listen<E: JsCast>(target: &EventTarget, name: &str, mut heard: impl FnMut(E) + 'static) {
    let listener = Closure::<dyn FnMut(Event)>::new(move |event: Event| heard(event.unchecked_into()));
    let options = AddEventListenerOptions::new();
    options.set_passive(false);
    target
        .add_event_listener_with_callback_and_add_event_listener_options(name, listener.as_ref().unchecked_ref(), &options)
        .expect("у страницы есть события");
    listener.forget();
}
