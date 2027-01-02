//! Big futures, made off the stack of whoever awaits them.
//!
//! Unoptimised, `Box::pin(something()).await` does not take that future off
//! the stack: it is made in the frame of the function that awaits it and
//! copied to the heap from there, and its room in that frame stays for as
//! long as the function is polled, under everything the future does. A start
//! of the daemon awaits a great deal one after another, and its frame grew
//! until a test's thread that started a factory again ran out of its stack.

use std::pin::Pin;

/// The future `make` makes, on the heap: `boxed(|| something()).await`. It is
/// made in the frame of this function, which is no `async fn` and is over
/// before anything of the future is polled.
pub(crate) fn boxed<F: Future>(make: impl FnOnce() -> F) -> Pin<Box<F>> {
    Box::pin(make())
}
