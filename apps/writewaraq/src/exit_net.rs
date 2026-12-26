//! The exit guard. Once the whole app's quit is accepted and everything is written out, a thread of its own ends the
//! process if it is still running after [`DELAY`]. The windows and their graphics surfaces go after that point, and the
//! graphics teardown can wait on the GPU with no time limit (wgpu's dx12 backend waits for its queues to go idle); the
//! guard keeps such a wait from leaving a process running with nothing on screen. It needs nothing from the main
//! thread or the graphics. It starts only once the quit is accepted (closing one window of several never starts it),
//! and it stands down as soon as the quit no longer stands ([`ExitNet::disarm`]): a guard that fires reads the flag first.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// How long the process may take to end once its quit is accepted.
pub(crate) const DELAY: Duration = Duration::from_secs(10);

/// The guard: started, stood down and started again as the quit is accepted and withdrawn.
pub(crate) struct ExitNet {
    delay: Duration,
    /// What ends the process when the guard fires.
    end: Arc<dyn Fn() + Send + Sync>,
    /// What ends the process once everything is written ([`ExitNet::leave_now`]).
    leave: Arc<dyn Fn() + Send + Sync>,
    /// Changes on every start and stand-down: a started guard fires only while it still holds the value it was started
    /// with.
    turn: Arc<AtomicU64>,
    armed: bool,
}

impl ExitNet {
    /// A guard that runs `end` `delay` after it is started, unless it is stood down first.
    /// [`ExitNet::leave_now`] runs `end` as well.
    pub(crate) fn new(delay: Duration, end: impl Fn() + Send + Sync + 'static) -> ExitNet {
        let end: Arc<dyn Fn() + Send + Sync> = Arc::new(end);
        ExitNet { delay, leave: Arc::clone(&end), end, turn: Arc::new(AtomicU64::new(0)), armed: false }
    }

    /// The guard on this process. Everything is written by the time it fires; it removes the control file (`control`)
    /// and ends the process with exit code 0, as a quit that went through does. The single-instance lock is a file
    /// lock and a listening socket, both released by the system when the process ends, so the next start is the
    /// first instance again.
    pub(crate) fn process(control: Option<PathBuf>) -> ExitNet {
        let (fired, left) = (control.clone(), control);
        let mut net = ExitNet::new(DELAY, move || {
            log::warn!("exit: the process was still running {} s after its quit was accepted; ending it", DELAY.as_secs());
            leave(fired.as_deref());
        });
        net.leave = Arc::new(move || leave(left.as_deref()));
        net
    }

    /// Ends the process now: everything is written. On a Windows desktop this skips the graphics teardown, whose dx12
    /// queue wait has no time limit. Under test it runs what the test gave [`ExitNet::new`].
    pub(crate) fn leave_now(&self) {
        (self.leave)();
    }

    /// Whether the guard is started.
    pub(crate) fn armed(&self) -> bool {
        self.armed
    }

    /// Starts the guard on a thread of its own; a started guard is left as it is. Returns whether this call started it.
    pub(crate) fn arm(&mut self) -> bool {
        if self.armed {
            return false;
        }
        self.armed = true;
        let turn = self.turn.fetch_add(1, Ordering::SeqCst) + 1;
        let (delay, end, now) = (self.delay, Arc::clone(&self.end), Arc::clone(&self.turn));
        let started = std::thread::Builder::new().name("writewaraq-exit-guard".into()).spawn(move || {
            std::thread::sleep(delay);
            if now.load(Ordering::SeqCst) == turn {
                end();
            }
        });
        if let Err(e) = started {
            log::warn!("exit guard: {e}");
        }
        true
    }

    /// Stands the guard down: the quit no longer stands, and the app lives on. Returns whether it was started.
    pub(crate) fn disarm(&mut self) -> bool {
        if !self.armed {
            return false;
        }
        self.armed = false;
        self.turn.fetch_add(1, Ordering::SeqCst);
        true
    }
}

/// Removes the control file, then ends the process with exit code 0. On Windows the process ends with
/// `TerminateProcess`: `std::process::exit` runs every loaded library's unload code (graphics driver included), which
/// can wait too.
fn leave(control: Option<&std::path::Path>) {
    if let Some(path) = control
        && let Err(e) = std::fs::remove_file(path)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!("couldn't remove {}: {e}", path.display());
    }
    log::logger().flush();
    #[cfg(windows)]
    if let Err(e) = winsafe::HPROCESS::GetCurrentProcess().TerminateProcess(0) {
        log::warn!("exit guard: TerminateProcess: {e}");
    }
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn counted(delay: Duration) -> (ExitNet, Arc<AtomicUsize>) {
        let ends = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&ends);
        (ExitNet::new(delay, move || {
            seen.fetch_add(1, Ordering::SeqCst);
        }), ends)
    }

    fn wait_for(ends: &AtomicUsize) {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while ends.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Leaving now runs the end at once, with no guard started.
    #[test]
    fn leaving_now_ends_at_once() {
        let (net, ends) = counted(Duration::from_secs(3600));
        net.leave_now();
        assert_eq!(ends.load(Ordering::SeqCst), 1);
        assert!(!net.armed());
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
        assert_eq!(ends.load(Ordering::SeqCst), 0, "not before its delay");
        wait_for(&ends);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(ends.load(Ordering::SeqCst), 1, "it ends once");
    }

    #[test]
    fn a_stood_down_guard_never_fires_and_starts_afresh() {
        let (mut net, ends) = counted(Duration::from_millis(150));
        net.arm();
        assert!(net.disarm(), "it was started");
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(ends.load(Ordering::SeqCst), 0, "stood down before its delay: it never fires");
        assert!(net.arm(), "started again");
        wait_for(&ends);
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(ends.load(Ordering::SeqCst), 1, "the new start fires once; the old one stays down");
    }

    /// The guard's real end in a process of its own (this test binary run again): it removes the control file,
    /// ends with exit code 0, and the single-instance lock it held is free for the next start.
    #[test]
    fn the_guards_end_leaves_a_clean_next_start() {
        const CHILD: &str = "WRITEWARAQ_EXIT_GUARD_CHILD";
        let app = format!("writewaraq-exit-guard-test-{}", std::process::id());
        if let Ok(control) = std::env::var(CHILD) {
            let waraq_single_instance::Launch::Primary(_instance) = waraq_single_instance::claim(&app_of_parent(), &[]) else {
                std::process::exit(3);
            };
            leave(Some(std::path::Path::new(&control)));
            unreachable!("leave ends the process");
        }
        let control = std::env::temp_dir().join(format!("{app}.control"));
        std::fs::write(&control, "token").unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["exit_net::tests::the_guards_end_leaves_a_clean_next_start", "--exact", "--test-threads=1"])
            .env(CHILD, &control)
            .env("WRITEWARAQ_EXIT_GUARD_APP", &app)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(0), "the guard ends with exit code 0");
        assert!(!control.exists(), "the control file is removed");
        match waraq_single_instance::claim(&app, &[]) {
            waraq_single_instance::Launch::Primary(_) => {}
            _ => panic!("the next start is the first instance again, not 'already running'"),
        }
    }

    /// The app name the parent test chose, passed to its child.
    fn app_of_parent() -> String {
        std::env::var("WRITEWARAQ_EXIT_GUARD_APP").unwrap_or_default()
    }
}
