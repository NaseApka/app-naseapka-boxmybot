//! Wakes the thread that tells the window what goes on (spec runtime.md
//! §Zátěž v klidu): whatever changes says so here, nobody asks again and
//! again.

use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

static CHANGES: Mutex<u64> = Mutex::new(0);
static CHANGED: Condvar = Condvar::new();

fn changes() -> MutexGuard<'static, u64> {
    CHANGES.lock().unwrap_or_else(|e| e.into_inner())
}

/// An agent, Linux, a command or a problem of the app has changed.
pub fn changed() {
    *changes() += 1;
    CHANGED.notify_all();
}

/// Waits for a change after `seen`, at most for `limit`.
pub fn wait(seen: &mut u64, limit: Duration) {
    let waited = CHANGED.wait_timeout_while(changes(), limit, |now| *now == *seen);
    let (now, _) = waited.unwrap_or_else(|e| e.into_inner());
    *seen = *now;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_never_missed_and_wakes_at_once() {
        let long = Duration::from_secs(60);
        let started = std::time::Instant::now();
        let mut seen = *changes();
        changed(); // before anybody waits
        wait(&mut seen, long);
        let waiting = std::thread::spawn(move || wait(&mut seen, long));
        std::thread::sleep(Duration::from_millis(20));
        changed();
        waiting.join().unwrap();
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}
