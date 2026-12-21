//! Test objects give back their threads when dropped. macOS caps a process at 2048 threads and
//! the whole suite runs in one process, so a thread kept per test app ends the run.
//!
//! A mock Tauri app never frees what it manages, so nothing in an `AppState` may start a thread
//! that only dropping the state would stop: this is what these tests guard.

use crate::test_support::{Cluster, TestApp};

/// Live threads of this process (`ps -M` prints one line per thread, after a header).
fn threads() -> usize {
    let out = std::process::Command::new("ps")
        .args(["-M", "-p", &std::process::id().to_string()])
        .output()
        .expect("ps");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .count()
        .saturating_sub(1)
}

/// Tests that run beside this one start and stop threads of their own, so the growth is judged
/// against the number of apps made: a leak of one thread per app is far above the slack.
const SLACK: usize = 12;

#[test]
fn dropped_test_apps_leave_no_threads_behind() {
    let before = threads();
    for _ in 0..40 {
        drop(TestApp::new());
        drop(TestApp::syncing());
    }
    drop(Cluster::new(3));
    let after = threads();
    assert!(
        after <= before + SLACK,
        "81 apps left {} threads behind ({before} before, {after} after)",
        after.saturating_sub(before)
    );
}
