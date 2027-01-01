//! Ждёт ответа видеокарты: wgpu отвечает обратным вызовом, а нам удобнее await.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

struct State<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

pub struct Signal<T>(Arc<Mutex<State<T>>>);

/// Возвращает, чем ответить, и чего ждать.
pub fn signal<T: Send + 'static>() -> (impl FnOnce(T) + Send + 'static, Signal<T>) {
    let state = Arc::new(Mutex::new(State { value: None, waker: None }));
    let sender = state.clone();
    let send = move |value| {
        let mut state = sender.lock().unwrap();
        state.value = Some(value);
        if let Some(waker) = state.waker.take() {
            waker.wake();
        }
    };
    (send, Signal(state))
}

impl<T> Future for Signal<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, context: &mut Context) -> Poll<T> {
        let mut state = self.0.lock().unwrap();
        match state.value.take() {
            Some(value) => Poll::Ready(value),
            None => {
                state.waker = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }
}
