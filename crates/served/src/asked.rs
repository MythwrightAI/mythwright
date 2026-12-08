//! Being asked to stop: the signal a terminal sends, or the one whatever
//! hosts a program sends.
//!
//! It came out of the command line (`cli`) when that crate was at its
//! ceiling, and is heard there and by a daemon putting a copy in place
//! ([`crate::arriving`]), which is asked before it is a factory.

/// Being asked to stop, listened for from when this is made. A program
/// makes it before it does anything that says it is there: one that
/// first said where it was and then began to listen was ended by the
/// system where it stood when it was asked in between, having stopped
/// nothing it had started, and whatever asked took it for one that had
/// failed. Each that is made hears every signal sent after it was.
pub struct Asked {
    #[cfg(unix)]
    terminate: tokio::signal::unix::Signal,
    #[cfg(unix)]
    interrupt: tokio::signal::unix::Signal,
}

impl Asked {
    pub fn listening() -> Asked {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            let listen = |kind| signal(kind).expect("signal handling is available");
            Asked { terminate: listen(SignalKind::terminate()), interrupt: listen(SignalKind::interrupt()) }
        }
        #[cfg(not(unix))]
        Asked {}
    }

    /// Waits until it has been asked, which may have been before this.
    pub async fn heard(&mut self) {
        #[cfg(unix)]
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.terminate.recv() => {}
        }
        #[cfg(not(unix))]
        {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}
