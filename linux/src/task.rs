//! Chạy callback và tác vụ async mà panic không làm chết tiến trình (AD-16, REQ-83).

use gtk4::glib;
use std::cell::RefCell;
use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Chạy `f`; khi panic thì gọi `on_panic`. Bọc mọi callback của GTK, vì panic qua biên C là abort.
pub fn guard<T>(on_panic: impl FnOnce(), f: impl FnOnce() -> T) -> Option<T> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => Some(v),
        Err(_) => {
            on_panic();
            None
        }
    }
}

struct Guarded<F, P> {
    fut: Pin<Box<F>>,
    on_panic: Option<P>,
}

impl<F: Future<Output = ()>, P: FnOnce() + Unpin> Future for Guarded<F, P> {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = &mut *self;
        match catch_unwind(AssertUnwindSafe(|| this.fut.as_mut().poll(cx))) {
            Ok(p) => p,
            Err(_) => {
                if let Some(p) = this.on_panic.take() {
                    p();
                }
                Poll::Ready(())
            }
        }
    }
}

/// Chạy `fut` trên luồng chính; panic trong đó gọi `on_panic`.
pub fn spawn(
    on_panic: impl FnOnce() + Unpin + 'static,
    fut: impl Future<Output = ()> + 'static,
) -> glib::JoinHandle<()> {
    glib::spawn_future_local(Guarded {
        fut: Box::pin(fut),
        on_panic: Some(on_panic),
    })
}

struct Inner<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

/// Ô nhận một giá trị trên luồng chính, đợi được bằng `await`.
pub struct Slot<T>(Rc<RefCell<Inner<T>>>);

impl<T> Clone for Slot<T> {
    fn clone(&self) -> Self {
        Slot(self.0.clone())
    }
}

impl<T> Slot<T> {
    pub fn new() -> Self {
        Slot(Rc::new(RefCell::new(Inner {
            value: None,
            waker: None,
        })))
    }

    /// Đặt giá trị; giữ giá trị đầu tiên nếu gọi nhiều lần.
    pub fn set(&self, v: T) {
        let waker = {
            let mut i = self.0.borrow_mut();
            if i.value.is_none() {
                i.value = Some(v);
            }
            i.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> Future for Slot<T> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        let mut i = self.0.borrow_mut();
        match i.value.take() {
            Some(v) => Poll::Ready(v),
            None => {
                i.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn panic_in_task_is_reported_and_contained() {
        let ctx = glib::MainContext::new();
        let hit = Rc::new(Cell::new(false));
        let h = hit.clone();
        ctx.block_on(Guarded {
            fut: Box::pin(async { panic!("thử") }),
            on_panic: Some(move || h.set(true)),
        });
        assert!(hit.get());
        assert_eq!(guard(|| (), || 7), Some(7));
    }

    #[test]
    fn slot_keeps_first_value() {
        let s = Slot::new();
        s.set(1);
        s.set(2);
        assert_eq!(glib::MainContext::new().block_on(s), 1);
    }
}
