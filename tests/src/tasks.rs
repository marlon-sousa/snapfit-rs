//! A task run on a thread of its own, as a runtime's spawn would run it.

use std::future::Future;
use std::thread;

use futures::executor::block_on;

/// Runs `task` to its end on a new thread.
pub fn spawn<T>(task: T) -> thread::JoinHandle<T::Output>
where
    T: Future + Send + 'static,
    T::Output: Send + 'static,
{
    thread::spawn(move || block_on(task))
}
