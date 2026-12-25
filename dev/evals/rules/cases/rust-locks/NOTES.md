# rust-locks

`//~` is on the line that waits while a lock is held, because that is the line that goes against the sentence. The line that takes the lock is `//<`: it is half of the same problem, and a tool may well report it there.

Counted as waiting: sleep, join, receiving, `.await`, a barrier, a child process, reading from the network, a second lock that can be taken in either order, and `Condvar::wait` while another lock is held. A condvar releases the lock it is given, so that alone is fine.

`//?` for other reasons:
- `dev/transfers.rs`, `transfer_in_order`: takes two locks, always in the same order. It waits, but cannot deadlock.
- `dev/worker_loop.rs`: `jobs.lock().unwrap().recv()` waits with the lock held, but the lock protects only that receiver. The `while let` keeps the lock during the body, so the sleep there is `//~`.
- `test/elevator.rs`: the second lock is always taken after the first.

Not marked: `load(id)` in `dev/session_cache.rs` (nobody can tell if it waits), printing with a lock held, and `Sender::send`, which does not wait on an unbounded channel.
