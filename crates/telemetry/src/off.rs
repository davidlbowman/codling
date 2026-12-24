use crate::Fact;

pub fn record<T>(_: &str, run: impl FnOnce() -> T) -> T {
    run()
}

pub fn in_span<T>(_: &str, run: impl FnOnce() -> T) -> T {
    run()
}

pub fn join<A: Send, B: Send>(
    a: impl FnOnce() -> A + Send,
    b: impl FnOnce() -> B + Send,
) -> (A, B) {
    rayon::join(a, b)
}

pub struct Facts;

impl Facts {
    #[expect(clippy::new_without_default)]
    pub fn new() -> Self {
        Self
    }

    pub fn add(&mut self, _: &'static str, _: impl Into<Fact>) {}

    pub fn send(self, _: &'static str) {}
}

pub fn claude_environment() -> Vec<(&'static str, String)> {
    Vec::new()
}
