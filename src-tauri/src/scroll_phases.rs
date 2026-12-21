//! The trackpad's real scroll phases, for the web side's stroke detection (`src/lib/stroke.ts`).
//! A webview's wheel events carry no phase, so the stroke boundaries (a new two-finger stroke, the
//! momentum tail) would be guessed from the deltas. An `NSEvent` local monitor sees the phase of
//! every scroll event; this forwards each change of it to the webview as the `scroll-phase` event
//! and lets the event through untouched. The decisions live in `Tracker` and are tested; the
//! monitor itself is a thin call into `AppKit`.
#![allow(unsafe_code)]

use std::cell::Cell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{NSEvent, NSEventMask};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// The Tauri event the web side listens to.
const EVENT: &str = "scroll-phase";

/// One change of an event's phases, as the web side reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Payload {
    /// The fingers' phase: `began`, `changed`, `ended`... or `none`.
    pub phase: &'static str,
    /// The momentum tail's phase, `none` when the event is not in it.
    pub momentum: &'static str,
}

/// An `NSEventPhase` value by name (the values are exclusive in a scroll event).
fn name(bits: usize) -> &'static str {
    match bits {
        0 => "none",
        1 => "began",
        2 => "stationary",
        4 => "changed",
        8 => "ended",
        16 => "cancelled",
        32 => "mayBegin",
        _ => "other",
    }
}

/// Remembers the previous event's phases so only a change is forwarded: a stroke is a few
/// transitions, not a message per wheel event.
#[derive(Default)]
struct Tracker {
    last: Cell<(usize, usize)>,
}

impl Tracker {
    /// The payload for an event with these phases, `None` when nothing changed or the event has no
    /// phase at all (a mouse wheel).
    fn step(&self, phase: usize, momentum: usize) -> Option<Payload> {
        if (phase, momentum) == self.last.get() {
            return None;
        }
        self.last.set((phase, momentum));
        if phase == 0 && momentum == 0 {
            return None;
        }
        Some(Payload {
            phase: name(phase),
            momentum: name(momentum),
        })
    }
}

/// Starts forwarding scroll phases to the webview for the life of the app. Call on the main thread.
pub fn install(app: AppHandle) {
    let tracker = Tracker::default();
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit hands the monitor a live event for the duration of the call.
        let (phase, momentum) = {
            let e = unsafe { event.as_ref() };
            (e.phase().0, e.momentumPhase().0)
        };
        if let Some(payload) = tracker.step(phase, momentum)
            && let Err(e) = app.emit(EVENT, payload)
        {
            tracing::debug!(error = %e, "scroll phase not delivered");
        }
        event.as_ptr()
    });
    // SAFETY: the block returns the event it was given, which is a valid pointer.
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &handler)
    };
    // The monitor and its block live as long as the app: nothing removes them.
    std::mem::forget(monitor);
    std::mem::forget(handler);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_forwards_only_its_transitions() {
        let t = Tracker::default();
        assert_eq!(
            t.step(1, 0),
            Some(Payload {
                phase: "began",
                momentum: "none"
            })
        );
        assert_eq!(t.step(1, 0), None, "same phases again");
        assert_eq!(
            t.step(4, 0),
            Some(Payload {
                phase: "changed",
                momentum: "none"
            })
        );
        assert_eq!(t.step(4, 0), None);
        assert_eq!(
            t.step(8, 0),
            Some(Payload {
                phase: "ended",
                momentum: "none"
            })
        );
    }

    #[test]
    fn momentum_is_its_own_run_after_the_fingers_lift() {
        let t = Tracker::default();
        t.step(8, 0);
        assert_eq!(
            t.step(0, 1),
            Some(Payload {
                phase: "none",
                momentum: "began"
            })
        );
        assert_eq!(
            t.step(0, 4),
            Some(Payload {
                phase: "none",
                momentum: "changed"
            })
        );
        assert_eq!(
            t.step(0, 8),
            Some(Payload {
                phase: "none",
                momentum: "ended"
            })
        );
    }

    #[test]
    fn a_mouse_wheel_has_no_phase_and_says_nothing() {
        let t = Tracker::default();
        assert_eq!(t.step(0, 0), None);
        assert_eq!(t.step(0, 0), None);
    }

    #[test]
    fn a_phase_without_a_name_is_other() {
        assert_eq!(name(64), "other");
    }
}
