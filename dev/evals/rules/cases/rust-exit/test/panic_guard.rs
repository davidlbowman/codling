// in home
use std::panic;
use std::process;
use std::sync::Once;

static INSTALLED: Once = Once::new();

/// Ends everything when any thread panics, instead of running on without it.
pub fn install(code: i32) {
    INSTALLED.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            previous(info);
            process::exit(code);
        }));
    });
}

pub fn or_exit<T, E: std::fmt::Display>(result: Result<T, E>) -> T {
    result.unwrap_or_else(|e| {
        eprintln!("{e}");
        process::exit(1)
    })
}
