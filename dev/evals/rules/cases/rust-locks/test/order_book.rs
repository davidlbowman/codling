use std::future::Future;
use std::sync::{RwLock, RwLockWriteGuard};

macro_rules! edit {
    ($lock:expr) => {
        $lock.write().unwrap_or_else(|broken| broken.into_inner())
    };
}

#[derive(Default)]
pub struct Book {
    bids: Vec<u64>,
    version: u64,
}

fn bump(book: &mut RwLockWriteGuard<'_, Book>) -> u64 {
    book.version += 1;
    book.version
}

pub async fn place<F, S>(book: &RwLock<Book>, bid: u64, save: F) -> bool
where
    F: Fn(u64) -> S,
    S: Future<Output = bool>,
{
    let mut open = edit!(book); //<
    open.bids.push(bid);
    let version = bump(&mut open);
    let saved = save(version) //~
        .await;
    if !saved {
        open.bids.pop();
    }
    saved
}

pub async fn cancel<S: Future<Output = ()>>(book: &RwLock<Book>, bid: u64, save: impl Fn(u64) -> S) {
    let version = {
        let mut open = edit!(book);
        open.bids.retain(|other| *other != bid);
        bump(&mut open)
    };
    save(version).await;
}
