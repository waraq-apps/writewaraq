//! The exit guard. Once the whole app's quit is accepted and everything is written out, a thread of its own ends the
//! process if it is still alive after [`DELAY`]. The windows and their graphics surfaces go after that point, and the
//! graphics teardown can wait on the GPU with no time limit (wgpu's dx12 backend waits for its queues to go idle); the
//! guard keeps such a wait from leaving a process running with nothing on screen. It needs nothing from the main
//! thread or the graphics, and it is started only once the quit is accepted: closing one window of several never
//! starts it.

use std::time::Duration;

/// How long the process may take to end once its quit is accepted.
pub(crate) const DELAY: Duration = Duration::from_secs(10);

/// The guard, started at most once.
pub(crate) struct ExitNet {
    delay: Duration,
    /// What ends the process; taken when the guard starts.
    end: Option<Box<dyn FnOnce() + Send>>,
}

impl ExitNet {
    /// A guard that runs `end` `delay` after it is started.
    pub(crate) fn new(delay: Duration, end: impl FnOnce() + Send + 'static) -> ExitNet {
        ExitNet { delay, end: Some(Box::new(end)) }
    }

    /// The guard on this process: it ends with exit code 0, as a quit that went through does.
    pub(crate) fn process() -> ExitNet {
        ExitNet::new(DELAY, || {
            log::warn!("exit: the process was still running {} s after its quit was accepted; ending it", DELAY.as_secs());
            std::process::exit(0);
        })
    }

    /// Whether the guard has been started.
    pub(crate) fn armed(&self) -> bool {
        self.end.is_none()
    }

    /// Starts the guard on a thread of its own; later calls do nothing. Returns whether this call started it.
    pub(crate) fn arm(&mut self) -> bool {
        let Some(end) = self.end.take() else { return false };
        let delay = self.delay;
        let started = std::thread::Builder::new().name("writewaraq-exit-guard".into()).spawn(move || {
            std::thread::sleep(delay);
            end();
        });
        if let Err(e) = started {
            log::warn!("exit guard: {e}");
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn counted(delay: Duration) -> (ExitNet, Arc<AtomicUsize>) {
        let ends = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&ends);
        (ExitNet::new(delay, move || _ = seen.fetch_add(1, Ordering::SeqCst)), ends)
    }

    #[test]
    fn an_unstarted_guard_ends_nothing() {
        let (net, ends) = counted(Duration::from_millis(10));
        std::thread::sleep(Duration::from_millis(100));
        assert!(!net.armed());
        assert_eq!(ends.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_started_guard_ends_once_after_its_delay() {
        let (mut net, ends) = counted(Duration::from_millis(150));
        assert!(net.arm(), "the first start starts it");
        assert!(!net.arm(), "a second start does nothing");
        assert!(net.armed());
        assert_eq!(ends.load(Ordering::SeqCst), 0, "not before its delay");
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while ends.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(ends.load(Ordering::SeqCst), 1, "it ends once");
    }
}
