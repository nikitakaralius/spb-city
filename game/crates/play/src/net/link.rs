//! Соединение с сервером.

use std::collections::VecDeque;

use super::protocol::{ClientMessage, Game, Hello, Ping, Reason, ServerMessage, VERSION};

/// Что случилось с соединением.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocketEvent {
    Open,
    Message(Vec<u8>),
    Closed,
}

/// Одно соединение. События забирают каждый кадр.
pub trait Socket {
    fn send(&mut self, bytes: Vec<u8>);
    /// Сколько байт ещё не ушло.
    fn buffered(&self) -> usize;
    fn poll(&mut self) -> Option<SocketEvent>;
    fn close(&mut self, code: Option<u16>);
}

/// Открывает соединения: в программе `net::native`, в браузере `net::web`.
pub trait Connector {
    fn open(&mut self, address: &str) -> Box<dyn Socket>;
    /// Случайный пропуск, по которому сервер узнаёт вернувшегося.
    fn ticket(&mut self) -> String;
}

#[derive(Clone, Debug, PartialEq)]
pub enum LinkEvent {
    Message(ServerMessage),
    /// Связь пропала.
    Closed,
}

const FIRST_PAUSE: f64 = 1000.0;
const LONGEST_PAUSE: f64 = 4000.0;
const FULL_PAUSE: f64 = 15000.0;
const LONGEST_GREETING: f64 = 4000.0;
/// С этим кодом игрок уходит насовсем. После любого другого обрыва сервер держит его место в бою.
const FAREWELL: u16 = 1000;
const CLOGGED: usize = 4096;
const LONGEST_SILENCE: f64 = 5000.0;

enum State {
    Connected {
        socket: Box<dyn Socket>,
        since: f64,
    },
    /// Ждёт до этого времени и подключается снова.
    Waiting {
        until: f64,
    },
    /// Сервер отказал насовсем.
    Stopped,
}

/// Здоровается, переподключается после обрыва, не копит устаревшие положения. Время в миллисекундах своих часов.
pub struct Link<C> {
    connector: C,
    address: String,
    name: String,
    game: Game,
    state: State,
    pause: f64,
    ready: bool,
    heard: f64,
    ticket: String,
    events: VecDeque<LinkEvent>,
}

impl<C: Connector> Link<C> {
    pub fn new(mut connector: C, address: String, name: String, game: Game, now: f64) -> Self {
        let ticket = connector.ticket();
        let state = State::Connected { socket: connector.open(&address), since: now };
        Self { connector, address, name, game, state, pause: FIRST_PAUSE, ready: false, heard: 0.0, ticket, events: VecDeque::new() }
    }

    /// Сервер поздоровался.
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    fn lose(&mut self, now: f64) {
        self.ready = false;
        self.events.push_back(LinkEvent::Closed);
        self.state = if self.pause == f64::INFINITY { State::Stopped } else { State::Waiting { until: now + self.pause } };
        self.pause = FIRST_PAUSE.max((self.pause * 2.0).min(self.pause.max(LONGEST_PAUSE)));
    }

    /// Не ждёт, пока соединение само признает себя мёртвым.
    fn cut(&mut self, now: f64, code: Option<u16>) {
        if let State::Connected { socket, .. } = &mut self.state {
            socket.close(code);
            self.lose(now);
        }
    }

    fn receive(&mut self, bytes: &[u8], now: f64) {
        self.heard = now;
        let Ok(message) = ServerMessage::decode(bytes) else { return };
        match &message {
            ServerMessage::Refused(refused) => {
                self.pause = if refused.reason == Reason::Version { f64::INFINITY } else { FULL_PAUSE };
            }
            ServerMessage::Welcome(_) => (self.ready, self.pause) = (true, FIRST_PAUSE),
            _ => {}
        }
        self.events.push_back(LinkEvent::Message(message));
    }

    /// Забирает всё, что пришло, и вовремя переподключается.
    pub fn step(&mut self, now: f64) -> Vec<LinkEvent> {
        if matches!(self.state, State::Waiting { until } if now >= until) {
            self.state = State::Connected { socket: self.connector.open(&self.address), since: now };
        }
        while let State::Connected { socket, .. } = &mut self.state
            && let Some(event) = socket.poll()
        {
            match event {
                SocketEvent::Open => {
                    let ticket = format!("crew1:{}", self.ticket);
                    let hello = Hello { version: VERSION, name: self.name.clone(), game: self.game, ticket };
                    socket.send(ClientMessage::Hello(hello).encode());
                }
                SocketEvent::Message(bytes) => self.receive(&bytes, now),
                SocketEvent::Closed => self.lose(now),
            }
        }
        if matches!(self.state, State::Connected { since, .. } if !self.ready && now - since >= LONGEST_GREETING) {
            self.cut(now, None);
        }
        self.events.drain(..).collect()
    }

    /// Отправляет, если сервер уже поздоровался. Своё движение и полицию пропускает, пока не ушло прежнее.
    pub fn send(&mut self, message: &ClientMessage) -> bool {
        let State::Connected { socket, .. } = &mut self.state else { return false };
        let is_outdated_soon = matches!(message, ClientMessage::Move(_) | ClientMessage::Police(_));
        if !self.ready || (is_outdated_soon && socket.buffered() >= CLOGGED) {
            return false;
        }
        socket.send(message.encode());
        true
    }

    /// Отключается и сразу здоровается заново: так игрок попадает в следующий бой.
    pub fn again(&mut self, now: f64) {
        if matches!(self.state, State::Connected { .. }) {
            self.ticket = self.connector.ticket();
            self.pause = 0.0;
            self.cut(now, Some(FAREWELL));
        }
    }

    /// Заодно замечает, что сервер давно молчит, и подключается заново.
    pub fn ping(&mut self, now: f64) {
        if !self.ready {
            return;
        }
        if now - self.heard < LONGEST_SILENCE {
            self.send(&ClientMessage::Ping(Ping { stamp: now }));
        } else {
            self.cut(now, None);
        }
    }
}

/// Пропуск из случайных байт.
pub(super) fn ticket_of(bytes: [u8; 16]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
