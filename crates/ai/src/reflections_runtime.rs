//! The pure rules of the Reflections loop, kept out of the Tauri wiring: how a failed Step is read,
//! how long the loop sleeps, and how the Backlog's status line is counted. Nothing here touches the
//! database, a Provider or the clock.

use std::time::Duration;

use mnemora_harness::Failure;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::run::failure_message;
use crate::types::{Backlog, BacklogState, PeriodRef};

/// How long the loop waits before trying again after a Provider or Model could not be used.
pub const RETRY: Duration = Duration::from_secs(15 * 60);
/// How long the loop waits before trying the Backlog again while it waits for a Provider that could
/// not be reached: short, so it goes on by itself soon after the Provider is back.
pub const BACKLOG_RETRY: Duration = Duration::from_secs(60);
/// The longest the loop sleeps: it looks again at least this often, so a changed clock or zone
/// is noticed.
pub const LONGEST_SLEEP: Duration = Duration::from_secs(6 * 60 * 60);
/// A moment past the cut-over, so the clock has certainly passed it when the loop wakes.
pub const SLACK: Duration = Duration::from_secs(5);

/// Whether the Provider was out of reach for a failed Step.
#[must_use]
pub fn unreachable(failure: Failure) -> bool {
    matches!(
        failure,
        Failure::Unreachable
            | Failure::Offline
            | Failure::Timeout
            | Failure::NoProvider
            // A request cut off by the app going to the background: asked again, not a failure.
            | Failure::Interrupted
    )
}

/// What a failed Step means for the rest of the round: the Provider is out of reach, the Model or
/// key is no good for any period, or only this period failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// The Provider could not be reached.
    Waiting,
    /// No period can be made with this Provider, key or Model; the reason.
    Everything(&'static str),
    /// Only this period failed; the reason.
    ThisPeriod(&'static str),
}

/// Reads a failed Step.
#[must_use]
pub fn trouble(failure: Failure) -> Trouble {
    if unreachable(failure) {
        Trouble::Waiting
    } else if matches!(
        failure,
        Failure::KeyRejected
            | Failure::ModelUnavailable
            | Failure::ModelCannotUseTools
            | Failure::RateLimited
    ) {
        Trouble::Everything(failure_message(failure))
    } else {
        Trouble::ThisPeriod(failure_message(failure))
    }
}

/// When the loop tries again after a round.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Retry {
    /// Nothing to retry: sleep until the next cut-over.
    #[default]
    No,
    /// Something could not be used (a Provider, a Model, a key): in [`RETRY`].
    Later,
    /// The Backlog is waiting for a Provider that could not be reached: in [`BACKLOG_RETRY`].
    BacklogWaiting,
}

/// How long from `now` to the cut-over `next` (milliseconds), with [`SLACK`] added; none when `next`
/// is not ahead.
#[must_use]
pub fn cut_over_wait(now: i64, next: i64) -> Option<Duration> {
    u64::try_from(next - now)
        .ok()
        .map(|ms| Duration::from_millis(ms) + SLACK)
}

/// How long the loop sleeps: until the next cut-over (`until_cut_over`, slack included; none when
/// unknown), at most [`LONGEST_SLEEP`], and sooner when a retry is due.
#[must_use]
pub fn sleep_for(until_cut_over: Option<Duration>, retry: Retry) -> Duration {
    let wait = until_cut_over.unwrap_or(LONGEST_SLEEP).min(LONGEST_SLEEP);
    match retry {
        Retry::No => wait,
        Retry::Later => wait.min(RETRY),
        Retry::BacklogWaiting => wait.min(BACKLOG_RETRY),
    }
}

/// How the Backlog stands, for the page's status line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct BacklogStatus {
    /// Periods waiting.
    pub waiting: u32,
    /// Periods being made (at most one).
    pub making: u32,
    /// Periods that failed.
    pub failed: u32,
    /// The person paused it.
    pub paused: bool,
    /// Why it stopped by itself; none when it did not.
    pub stopped: Option<String>,
    /// Periods made in this run (since the Backlog last was empty).
    pub made: u32,
    /// Periods of this run: those made plus those still waiting in the Backlog.
    pub total: u32,
    /// The period being made now.
    pub current: Option<PeriodRef>,
}

/// The size of a run: the periods made plus the `left` still in the Backlog.
#[must_use]
pub fn run_total(made: u32, left: usize) -> u32 {
    made.saturating_add(u32::try_from(left).unwrap_or(u32::MAX))
}

/// The status of `backlog` after `made` periods of this run.
#[must_use]
pub fn backlog_status(backlog: &Backlog, made: u32) -> BacklogStatus {
    BacklogStatus {
        waiting: backlog.waiting,
        making: backlog.making,
        failed: backlog.failed,
        paused: backlog.paused,
        stopped: backlog.stopped.clone(),
        made,
        total: run_total(made, backlog.items.len()),
        current: backlog
            .items
            .iter()
            .find(|i| i.state == BacklogState::Making)
            .map(|i| PeriodRef {
                kind: i.kind,
                start_date: i.start_date.clone(),
            }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{BacklogItem, ReflectionKind};

    fn item(start: &str, state: BacklogState) -> BacklogItem {
        BacklogItem {
            kind: ReflectionKind::Day,
            start_date: start.to_owned(),
            end_date: start.to_owned(),
            state,
            reason: None,
        }
    }

    #[test]
    fn a_provider_out_of_reach_is_waiting_not_a_failure() {
        for failure in [
            Failure::Unreachable,
            Failure::Offline,
            Failure::Timeout,
            Failure::NoProvider,
            Failure::Interrupted,
        ] {
            assert_eq!(trouble(failure), Trouble::Waiting, "{failure:?}");
        }
    }

    #[test]
    fn a_key_or_model_that_is_no_good_stops_everything_and_a_bad_reply_only_that_period() {
        for failure in [
            Failure::KeyRejected,
            Failure::ModelUnavailable,
            Failure::ModelCannotUseTools,
            Failure::RateLimited,
        ] {
            assert!(
                matches!(trouble(failure), Trouble::Everything(_)),
                "{failure:?}"
            );
        }
        for failure in [Failure::BadResponse, Failure::TooLong, Failure::Unexpected] {
            assert!(
                matches!(trouble(failure), Trouble::ThisPeriod(_)),
                "{failure:?}"
            );
        }
    }

    #[test]
    fn the_loop_sleeps_to_the_cut_over_but_never_past_the_longest_sleep() {
        let hour = Duration::from_secs(3600);
        assert_eq!(sleep_for(Some(hour), Retry::No), hour);
        assert_eq!(sleep_for(None, Retry::No), LONGEST_SLEEP);
        assert_eq!(sleep_for(Some(hour * 24), Retry::No), LONGEST_SLEEP);
    }

    #[test]
    fn a_later_retry_comes_in_fifteen_minutes_and_a_waiting_backlog_in_one() {
        let hour = Duration::from_secs(3600);
        assert_eq!(
            sleep_for(Some(hour), Retry::Later),
            Duration::from_secs(900)
        );
        assert_eq!(
            sleep_for(Some(hour), Retry::BacklogWaiting),
            Duration::from_secs(60)
        );
        assert_eq!(sleep_for(None, Retry::BacklogWaiting), BACKLOG_RETRY);
    }

    #[test]
    fn the_cut_over_wait_adds_the_slack_and_is_none_when_it_is_past() {
        assert_eq!(
            cut_over_wait(1_000, 61_000),
            Some(Duration::from_secs(60) + SLACK)
        );
        assert_eq!(cut_over_wait(1_000, 1_000), Some(SLACK));
        assert_eq!(cut_over_wait(2_000, 1_000), None);
    }

    #[test]
    fn a_retry_never_waits_longer_than_the_cut_over() {
        let soon = Duration::from_secs(10);
        assert_eq!(sleep_for(Some(soon), Retry::Later), soon);
        assert_eq!(sleep_for(Some(soon), Retry::BacklogWaiting), soon);
    }

    #[test]
    fn the_backlog_status_counts_what_is_made_and_what_is_left_and_names_the_period_being_made() {
        let backlog = Backlog {
            items: vec![
                item("2026-10-05", BacklogState::Making),
                item("2026-10-06", BacklogState::Waiting),
                item("2026-10-07", BacklogState::Failed),
            ],
            waiting: 1,
            making: 1,
            failed: 1,
            paused: true,
            stopped: Some("Why.".into()),
        };
        let status = backlog_status(&backlog, 4);
        assert_eq!((status.made, status.total), (4, 7));
        assert_eq!((status.waiting, status.making, status.failed), (1, 1, 1));
        assert!(status.paused);
        assert_eq!(status.stopped.as_deref(), Some("Why."));
        assert_eq!(
            status.current,
            Some(PeriodRef {
                kind: ReflectionKind::Day,
                start_date: "2026-10-05".into()
            })
        );
    }

    #[test]
    fn an_idle_backlog_has_no_current_period() {
        let status = backlog_status(&Backlog::default(), 0);
        assert_eq!((status.total, status.current), (0, None));
    }
}
