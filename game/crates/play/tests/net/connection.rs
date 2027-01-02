//! Связь с сервером на ненастоящих соединениях и настоящая, через свой маленький сервер в соседнем потоке.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use play::net::address::choose_server;
use play::net::clock::Clock;
use play::net::link::{Connector, Link, LinkEvent, Socket, SocketEvent};
use play::net::protocol::*;

use crate::support::welcome;

#[derive(Default)]
pub struct Wire {
    pub sent: Vec<ClientMessage>,
    incoming: VecDeque<SocketEvent>,
    buffered: usize,
    closed: Option<Option<u16>>,
}

#[derive(Clone, Default)]
pub struct Sockets {
    opened: Rc<RefCell<Vec<Rc<RefCell<Wire>>>>>,
    tickets: Rc<RefCell<u32>>,
}

struct FakeSocket(Rc<RefCell<Wire>>);

impl Socket for FakeSocket {
    fn send(&mut self, bytes: Vec<u8>) {
        self.0.borrow_mut().sent.push(ClientMessage::decode(&bytes).unwrap());
    }

    fn buffered(&self) -> usize {
        self.0.borrow().buffered
    }

    fn poll(&mut self) -> Option<SocketEvent> {
        self.0.borrow_mut().incoming.pop_front()
    }

    fn close(&mut self, code: Option<u16>) {
        self.0.borrow_mut().closed = Some(code);
    }
}

impl Connector for Sockets {
    fn open(&mut self, _: &str) -> Box<dyn Socket> {
        let wire = Rc::new(RefCell::new(Wire::default()));
        wire.borrow_mut().incoming.push_back(SocketEvent::Open);
        self.opened.borrow_mut().push(Rc::clone(&wire));
        Box::new(FakeSocket(wire))
    }

    fn ticket(&mut self) -> String {
        *self.tickets.borrow_mut() += 1;
        self.tickets.borrow().to_string()
    }
}

impl Sockets {
    fn count(&self) -> usize {
        self.opened.borrow().len()
    }

    pub fn last(&self) -> Rc<RefCell<Wire>> {
        Rc::clone(self.opened.borrow().last().unwrap())
    }

    pub fn say(&self, message: &ServerMessage) {
        self.last().borrow_mut().incoming.push_back(SocketEvent::Message(message.encode()));
    }

    pub fn lose(&self) {
        self.last().borrow_mut().incoming.push_back(SocketEvent::Closed);
    }

    fn ticket_at(&self, index: usize) -> String {
        match &self.opened.borrow()[index].borrow().sent[0] {
            ClientMessage::Hello(hello) => hello.ticket.clone(),
            other => panic!("первым пришло {other:?}"),
        }
    }
}

fn create() -> (Link<Sockets>, Sockets) {
    let sockets = Sockets::default();
    (Link::new(sockets.clone(), "ws://server".to_owned(), "Аня".to_owned(), Game::City, 0.0), sockets)
}

fn greeted() -> (Link<Sockets>, Sockets) {
    let (mut link, sockets) = create();
    sockets.say(&welcome(2, Vec::new()));
    link.step(0.0);
    (link, sockets)
}

fn movement() -> ClientMessage {
    ClientMessage::Move(Motion::from(&play::net::Movement::STILL))
}

#[test]
fn move_before_welcome_or_when_clogged_is_not_sent() {
    // Arrange
    let (mut link, sockets) = create();

    // Act
    let before = link.send(&movement());
    sockets.say(&welcome(2, Vec::new()));
    link.step(0.0);
    let after = link.send(&movement());
    sockets.last().borrow_mut().buffered = 5000;
    let clogged = [link.send(&movement()), link.send(&ClientMessage::Harm(Harm { left: 3 }))];

    // Assert
    assert_eq!((before, after, clogged, sockets.last().borrow().sent.len()), (false, true, [false, true], 3));
}

#[test]
fn close_server_gone_reconnects_with_growing_pauses() {
    // Arrange
    let (mut link, sockets) = greeted();

    // Act
    sockets.lose();
    let events = link.step(0.0);
    let is_ready = link.is_ready();
    let mut counts = Vec::new();
    for now in [999.0, 1000.0] {
        link.step(now);
        counts.push(sockets.count());
    }
    sockets.lose();
    for now in [1000.0, 2999.0, 3000.0] {
        link.step(now);
        counts.push(sockets.count());
    }
    sockets.lose();
    for now in [3000.0, 6999.0, 7000.0] {
        link.step(now);
        counts.push(sockets.count());
    }

    // Assert
    assert_eq!((events, is_ready), (vec![LinkEvent::Closed], false));
    assert_eq!(counts, [1, 2, 2, 2, 3, 3, 3, 4]);
}

#[test]
fn again_connects_at_once_with_new_ticket_and_farewell() {
    // Arrange
    let (mut link, sockets) = greeted();
    sockets.lose();
    link.step(0.0);
    link.step(1000.0);
    sockets.say(&welcome(2, Vec::new()));
    link.step(1000.0);

    // Act
    link.again(1000.0);
    link.step(1000.0);

    // Assert
    assert_eq!(sockets.count(), 3);
    assert_eq!(sockets.opened.borrow()[1].borrow().closed, Some(Some(1000)));
    assert_eq!([0, 1, 2].map(|index| sockets.ticket_at(index)), ["crew1:1", "crew1:1", "crew1:2"]);
}

#[test]
fn ping_server_silent_too_long_connects_again_once() {
    // Arrange
    let (mut link, sockets) = greeted();

    // Act
    link.ping(4000.0);
    let is_alive = link.is_ready();
    link.ping(5000.0);
    link.ping(5000.0);
    let events = link.step(6000.0);

    // Assert
    assert_eq!((is_alive, link.is_ready(), sockets.count(), events), (true, false, 2, vec![LinkEvent::Closed]));
    let first = Rc::clone(&sockets.opened.borrow()[0]);
    assert_eq!((first.borrow().sent.len(), first.borrow().closed), (2, Some(None)));
}

#[test]
fn refused_old_version_stops_and_full_waits_longer() {
    // Arrange
    let (mut old, old_sockets) = create();
    let (mut full, full_sockets) = create();
    let refuse = |reason| ServerMessage::Refused(Refused { reason });

    // Act
    old_sockets.say(&refuse(Reason::Version));
    full_sockets.say(&refuse(Reason::Full));
    let counts = [(&mut old, &old_sockets), (&mut full, &full_sockets)].map(|(link, sockets)| {
        sockets.lose();
        link.step(0.0);
        link.step(14999.0);
        let before = sockets.count();
        link.step(15000.0);
        link.step(600_000.0);
        (before, sockets.count() > 1)
    });

    // Assert
    assert_eq!(counts, [(1, false), (1, true)]);
}

#[test]
fn connect_server_does_not_greet_tries_again_without_farewell() {
    // Arrange
    let (mut link, sockets) = create();

    // Act
    link.step(3999.0);
    let early = sockets.last().borrow().closed;
    link.step(4000.0);
    link.step(5000.0);

    // Assert
    assert_eq!((early, sockets.opened.borrow()[0].borrow().closed, sockets.count()), (None, Some(None), 2));
}

#[test]
fn clock_slow_answer_among_fast_trusts_the_fastest() {
    // Arrange
    let mut clock = Clock::default();

    // Act
    clock.learn(1000.0, 6020.0, 1040.0);
    clock.learn(2000.0, 7900.0, 2900.0);

    // Assert
    assert_eq!((clock.now(2000.0), clock.trip()), (7000.0, Some(40.0)));
}

#[test]
fn choose_server_by_host_and_request() {
    let choose = |host, asked| choose_server(host, asked);
    assert_eq!(choose("localhost", None).as_deref(), Some("ws://localhost:5190/play"));
    assert_eq!(choose("localhost", Some("")), None);
    assert_eq!(choose("x.io", Some("wss://play.x.io/play")).as_deref(), Some("wss://play.x.io/play"));
    assert_eq!(choose("x.io", Some("javascript:1")), None);
    assert!(choose("x.io", None).unwrap().starts_with("wss://"));
}
