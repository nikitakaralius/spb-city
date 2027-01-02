//! Соединение в браузере.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{BinaryType, Event, MessageEvent, WebSocket};

use super::link::{Connector, Socket, SocketEvent, ticket_of};

type Events = Rc<RefCell<VecDeque<SocketEvent>>>;

struct PageSocket {
    /// Пусто, если браузер отказался открывать такой адрес.
    socket: Option<WebSocket>,
    events: Events,
    /// Браузер зовёт их, пока соединение живо.
    _listeners: Vec<Closure<dyn FnMut(Event)>>,
}

impl PageSocket {
    fn open(address: &str) -> Self {
        let events = Events::default();
        let Ok(socket) = WebSocket::new(address) else {
            events.borrow_mut().push_back(SocketEvent::Closed);
            return Self { socket: None, events, _listeners: Vec::new() };
        };
        socket.set_binary_type(BinaryType::Arraybuffer);
        let listen = |happened: fn(&Event) -> Option<SocketEvent>| {
            let events = Rc::clone(&events);
            Closure::<dyn FnMut(Event)>::new(move |event: Event| events.borrow_mut().extend(happened(&event)))
        };
        let opened = listen(|_| Some(SocketEvent::Open));
        let closed = listen(|_| Some(SocketEvent::Closed));
        let received = listen(|event| {
            let data = event.dyn_ref::<MessageEvent>()?.data().dyn_into::<ArrayBuffer>().ok()?;
            Some(SocketEvent::Message(Uint8Array::new(&data).to_vec()))
        });
        socket.set_onopen(Some(opened.as_ref().unchecked_ref()));
        socket.set_onclose(Some(closed.as_ref().unchecked_ref()));
        socket.set_onmessage(Some(received.as_ref().unchecked_ref()));
        Self { socket: Some(socket), events, _listeners: vec![opened, closed, received] }
    }
}

impl Socket for PageSocket {
    fn send(&mut self, bytes: Vec<u8>) {
        if let Some(socket) = &self.socket {
            // Закрытое соединение скажет о себе событием.
            let _ = socket.send_with_u8_array(&bytes);
        }
    }

    fn buffered(&self) -> usize {
        self.socket.as_ref().map_or(0, |socket| socket.buffered_amount() as usize)
    }

    fn poll(&mut self) -> Option<SocketEvent> {
        self.events.borrow_mut().pop_front()
    }

    fn close(&mut self, code: Option<u16>) {
        if let Some(socket) = &self.socket {
            let _ = match code {
                Some(code) => socket.close_with_code(code),
                None => socket.close(),
            };
        }
    }
}

impl Drop for PageSocket {
    fn drop(&mut self) {
        if let Some(socket) = &self.socket {
            socket.set_onopen(None);
            socket.set_onclose(None);
            socket.set_onmessage(None);
            let _ = socket.close();
        }
    }
}

/// Открывает соединения через WebSocket страницы.
#[derive(Clone, Copy, Debug, Default)]
pub struct WebConnector;

impl Connector for WebConnector {
    fn open(&mut self, address: &str) -> Box<dyn Socket> {
        Box::new(PageSocket::open(address))
    }

    fn ticket(&mut self) -> String {
        let mut bytes = [0; 16];
        let crypto = web_sys::window().and_then(|window| window.crypto().ok());
        crypto.and_then(|crypto| crypto.get_random_values_with_u8_array(&mut bytes).ok()).expect("у страницы есть crypto");
        ticket_of(bytes)
    }
}
