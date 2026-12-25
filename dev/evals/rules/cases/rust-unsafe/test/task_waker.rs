use std::future::Future;
use std::pin::{Pin, pin};
use std::ptr;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

static TABLE: RawWakerVTable =
    RawWakerVTable::new(|_| RawWaker::new(ptr::null(), &TABLE), |_| {}, |_| {}, |_| {});

pub struct Tagged<F> {
    name: &'static str,
    future: F,
}

impl<F: Future> Future for Tagged<F> {
    type Output = (&'static str, F::Output);

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let name = self.name;
        let future = unsafe { self.map_unchecked_mut(|tagged| &mut tagged.future) }; //~
        future.poll(context).map(|output| (name, output))
    }
}

pub fn tag<F: Future>(name: &'static str, future: F) -> Tagged<F> {
    Tagged { name, future }
}

pub fn spin<F: Future>(future: F) -> F::Output {
    let waker = unsafe { Waker::from_raw(RawWaker::new(ptr::null(), &TABLE)) }; //~
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
        std::thread::yield_now();
    }
}
