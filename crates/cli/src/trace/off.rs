//! Only runs what it is given.

pub(crate) fn record<T>(_: &str, run: impl FnOnce() -> T) -> T {
    run()
}

pub(crate) fn in_span<T>(_: &str, run: impl FnOnce() -> T) -> T {
    run()
}

pub(crate) fn join<A: Send, B: Send>(
    a: impl FnOnce() -> A + Send,
    b: impl FnOnce() -> B + Send,
) -> (A, B) {
    rayon::join(a, b)
}

pub(crate) struct Facts;

impl Facts {
    pub(crate) fn new() -> Self {
        Self
    }

    pub(crate) fn add(&mut self, _: &'static str, _: impl Sized) {}

    pub(crate) fn send(self, _: &'static str) {}
}

pub(crate) fn claude_environment() -> Vec<(&'static str, String)> {
    Vec::new()
}
