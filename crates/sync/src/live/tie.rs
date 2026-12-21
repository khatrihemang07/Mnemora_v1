//! When two devices dial each other at the same moment they end up with two connections. Both
//! must keep the same one, so the rule uses only what both can see: the connection dialled by the
//! device with the lower id wins. That rule only applies to connections that open together.

use std::time::Duration;

/// How long a held connection counts as "just opened". Two connections to the same device that
/// are both this young are a simultaneous-dial race and the tie rule decides; against a
/// connection older than this, a new one is not a race but a device that came back (it restarted,
/// its network changed) while the old line is half-dead, and the new one always wins.
pub const RACE_WINDOW: Duration = Duration::from_secs(10);

/// A new connection arriving while another to the same device is held.
#[derive(Clone, Copy)]
pub struct Arrival<'a> {
    pub me: &'a str,
    pub peer: &'a str,
    /// Whether this device dialled the held connection, and how long it has stood.
    pub held_by_me: bool,
    pub held_age: Duration,
    /// Whether this device dialled the new one.
    pub new_by_me: bool,
}

impl Arrival<'_> {
    /// Whether the new connection should replace the held one. `race_window` is how young counts
    /// as a race (see [`RACE_WINDOW`]).
    ///
    /// An old held connection is always replaced: nothing is racing it, and an idle line gives no
    /// sign that its other end is gone, so a fresh authenticated connection is the better
    /// evidence. Between young connections a connection dialled by the same side as the held one
    /// replaces it; otherwise the one dialled by the lower id wins.
    pub fn replaces(&self, race_window: Duration) -> bool {
        if self.held_age >= race_window || self.held_by_me == self.new_by_me {
            return true;
        }
        // The dialler of the new connection is lower than the dialler of the old one.
        let dialler = |by_me: bool| if by_me { self.me } else { self.peer };
        dialler(self.new_by_me) < dialler(self.held_by_me)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YOUNG: Duration = Duration::from_secs(1);
    const OLD: Duration = Duration::from_mins(1);
    const WINDOW: Duration = Duration::from_secs(10);

    fn aged(me: &str, peer: &str, held_by_me: bool, new_by_me: bool, held_age: Duration) -> bool {
        Arrival {
            me,
            peer,
            held_by_me,
            held_age,
            new_by_me,
        }
        .replaces(WINDOW)
    }

    fn young(me: &str, peer: &str, existing_by_me: bool, new_by_me: bool) -> bool {
        aged(me, peer, existing_by_me, new_by_me, YOUNG)
    }

    #[test]
    fn the_connection_dialled_by_the_lower_id_is_kept_whichever_arrives_first() {
        // "a" < "b": the connection dialled by a wins.
        assert!(!young("a", "b", true, false), "a holds its own, b's loses");
        assert!(young("a", "b", false, true), "b's is held, a's replaces it");
        // The same pair seen from the other device agrees: b holds a's and drops its own.
        assert!(young("b", "a", true, false), "b holds its own, a's wins");
        assert!(!young("b", "a", false, true), "a's is held, b's loses");
    }

    #[test]
    fn both_devices_keep_the_same_connection() {
        // Connection X dialled by a, Y dialled by b. Whatever order each device sees them in, both
        // end holding X.
        let a_holds_x_then_y = !young("a", "b", true, false);
        let a_holds_y_then_x = young("a", "b", false, true);
        let b_holds_x_then_y = !young("b", "a", false, true);
        let b_holds_y_then_x = young("b", "a", true, false);
        assert!(a_holds_x_then_y && a_holds_y_then_x && b_holds_x_then_y && b_holds_y_then_x);
    }

    #[test]
    fn a_second_connection_from_the_same_dialler_replaces_the_first() {
        assert!(young("a", "b", true, true));
        assert!(young("a", "b", false, false));
    }

    #[test]
    fn a_new_connection_always_replaces_one_that_has_stood_a_while() {
        // Whoever dialled either, and whichever id is lower: a restarted peer gets back in.
        for (me, peer) in [("a", "b"), ("b", "a")] {
            for existing_by_me in [true, false] {
                for new_by_me in [true, false] {
                    assert!(
                        aged(me, peer, existing_by_me, new_by_me, OLD),
                        "{me}/{peer} held by_me={existing_by_me} new by_me={new_by_me}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_window_is_where_a_race_ends() {
        let at = |age| aged("a", "b", true, false, age);
        assert!(
            !at(WINDOW.saturating_sub(Duration::from_millis(1))),
            "still a race: a's own wins"
        );
        assert!(at(WINDOW), "no longer a race");
    }
}
