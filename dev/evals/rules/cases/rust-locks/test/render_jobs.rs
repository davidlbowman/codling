use std::process::{Child, Command};
use std::sync::{LazyLock, Mutex, TryLockError};

static RUNNING: LazyLock<Mutex<Vec<Child>>> = LazyLock::new(Mutex::default);

pub fn start(scene: &str) -> std::io::Result<()> {
    let child = Command::new("blender").arg("-b").arg(scene).spawn()?;
    RUNNING.lock().unwrap().push(child);
    Ok(())
}

pub fn wait_for_all() -> usize {
    RUNNING
        .lock() //<
        .unwrap()
        .iter_mut()
        .filter_map(|child| child.wait().ok()) //~
        .filter(|status| status.success())
        .count()
}

pub fn wait_politely() -> usize {
    let children = std::mem::take(&mut *RUNNING.lock().unwrap());
    children
        .into_iter()
        .filter_map(|mut child| child.wait().ok())
        .filter(|status| status.success())
        .count()
}

pub fn running() -> Option<usize> {
    match RUNNING.try_lock() {
        Ok(children) => Some(children.len()),
        Err(TryLockError::WouldBlock | TryLockError::Poisoned(_)) => None,
    }
}
