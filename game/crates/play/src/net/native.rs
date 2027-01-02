//! Соединение в программе: свой поток на каждое, чтобы кадр никого не ждал.

use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use tungstenite::protocol::CloseFrame;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Error, Message, WebSocket};

use super::link::{Connector, Socket, SocketEvent, ticket_of};

/// Столько поток ждёт входящих, прежде чем проверить исходящие.
const PAUSE: Duration = Duration::from_millis(2);

enum Order {
    Send(Vec<u8>),
    Close(Option<u16>),
}

type Stream = WebSocket<MaybeTlsStream<TcpStream>>;

struct ThreadedSocket {
    orders: Sender<Order>,
    events: Receiver<SocketEvent>,
    waiting: Arc<AtomicUsize>,
    is_closed: bool,
}

impl Socket for ThreadedSocket {
    fn send(&mut self, bytes: Vec<u8>) {
        let length = bytes.len();
        self.waiting.fetch_add(length, Ordering::Relaxed);
        if self.orders.send(Order::Send(bytes)).is_err() {
            self.waiting.fetch_sub(length, Ordering::Relaxed);
        }
    }

    fn buffered(&self) -> usize {
        self.waiting.load(Ordering::Relaxed)
    }

    fn poll(&mut self) -> Option<SocketEvent> {
        let event = match self.events.try_recv() {
            Ok(event) => Some(event),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => (!self.is_closed).then_some(SocketEvent::Closed),
        };
        self.is_closed |= event == Some(SocketEvent::Closed);
        event
    }

    fn close(&mut self, code: Option<u16>) {
        // Поток мог уже закончиться сам, тогда закрывать нечего.
        let _ = self.orders.send(Order::Close(code));
    }
}

fn tcp_of(stream: &Stream) -> Option<&TcpStream> {
    match stream.get_ref() {
        MaybeTlsStream::Plain(tcp) => Some(tcp),
        MaybeTlsStream::Rustls(tls) => Some(tls.get_ref()),
        _ => None,
    }
}

fn is_nothing_yet(error: &Error) -> bool {
    matches!(error, Error::Io(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut))
}

/// Отправляет всё, что накопилось. Ответ: надо ли продолжать.
fn obey(stream: &mut Stream, orders: &Receiver<Order>, waiting: &AtomicUsize) -> bool {
    loop {
        match orders.try_recv() {
            Ok(Order::Send(bytes)) => {
                let length = bytes.len();
                let sent = stream.send(Message::binary(bytes));
                waiting.fetch_sub(length, Ordering::Relaxed);
                if sent.is_err_and(|error| !is_nothing_yet(&error)) {
                    return false;
                }
            }
            Ok(Order::Close(code)) => {
                let frame = code.map(|code| CloseFrame { code: code.into(), reason: "".into() });
                let _ = stream.close(frame).and_then(|()| stream.flush());
                return false;
            }
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
}

/// Живёт, пока живо соединение. Конец потока виден снаружи как закрытие.
fn run(address: &str, orders: &Receiver<Order>, events: &Sender<SocketEvent>, waiting: &AtomicUsize) {
    let (mut stream, _) = match tungstenite::connect(address) {
        Ok(opened) => opened,
        Err(error) => return eprintln!("Сервер {address} не ответил: {error}"),
    };
    let is_tuned = tcp_of(&stream).is_some_and(|tcp| tcp.set_nodelay(true).and_then(|()| tcp.set_read_timeout(Some(PAUSE))).is_ok());
    if !is_tuned || events.send(SocketEvent::Open).is_err() {
        return;
    }
    while obey(&mut stream, orders, waiting) {
        match stream.read() {
            Ok(Message::Binary(bytes)) => {
                if events.send(SocketEvent::Message(bytes.to_vec())).is_err() {
                    return;
                }
            }
            Ok(Message::Close(_)) => return,
            Ok(_) => {}
            Err(error) if is_nothing_yet(&error) => {}
            Err(_) => return,
        }
    }
}

/// Открывает соединения через tungstenite.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeConnector;

impl Connector for NativeConnector {
    fn open(&mut self, address: &str) -> Box<dyn Socket> {
        let (orders, inbox) = channel();
        let (outbox, events) = channel();
        let waiting = Arc::new(AtomicUsize::new(0));
        let (address, shared) = (address.to_owned(), Arc::clone(&waiting));
        thread::spawn(move || run(&address, &inbox, &outbox, &shared));
        Box::new(ThreadedSocket { orders, events, waiting, is_closed: false })
    }

    fn ticket(&mut self) -> String {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).expect("система умеет случайные числа");
        ticket_of(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::time::Instant;

    #[test]
    fn open_secure_address_starts_encrypted_handshake() {
        // Arrange
        let server = TcpListener::bind("127.0.0.1:0").expect("порт свободен");
        let address = format!("wss://localhost:{}/play", server.local_addr().expect("у сервера есть адрес").port());

        // Act
        let _socket = NativeConnector.open(&address);
        let (mut guest, _) = server.accept().expect("игра пришла");
        let mut first = [0];
        std::io::Read::read_exact(&mut guest, &mut first).expect("игра начала разговор");

        // Assert: так начинается приветствие TLS
        assert_eq!(first, [0x16]);
    }

    /// Настоящий сервер: зайти и сразу уйти, не представляясь. Запускать руками.
    #[test]
    #[ignore = "ходит в интернет"]
    fn open_public_server_connects() {
        // Arrange
        let address = super::super::address::choose_server("", None).expect("общий сервер есть");

        // Act
        let mut socket = NativeConnector.open(&address);
        let started = Instant::now();
        let mut event = None;
        while event.is_none() && started.elapsed() < Duration::from_secs(10) {
            thread::sleep(PAUSE);
            event = socket.poll();
        }
        socket.close(None);

        // Assert
        assert_eq!(event, Some(SocketEvent::Open));
    }
}
