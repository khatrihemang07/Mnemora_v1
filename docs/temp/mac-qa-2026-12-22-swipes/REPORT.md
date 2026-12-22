# Mac Sandbox QA: fix/swipes (2026-12-22)

Sandbox build of the worktree `Mnemora_v1-swipes` (binary `target/debug/mnemora-app`, window "Mnemora Sandbox", built-in display only, Production never touched). Vite on 47821.

## What this relies on
- ALL input is synthesized CGEvents from `tools/ev.swift`, posted at the HID tap: pixel scroll-wheel events at 16 ms with `scrollPhase` (1/2/4) and `momentumPhase` (1/2/3) fields set, ⌥ as a `flagsChanged` event plus the Alternate flag on the scroll events. Accessibility was available directly, so no Ghostty runner was needed.
- I could not open Web Inspector, so I did not see the `scroll-phase` Tauri events themselves. Whether native phases reach the web side is inferred from behaviour (S7 tail-only and the stroke boundaries behaved as native phases would make them).
- NOT covered, needs the user's own fingers: the feel (rubber-band and spring-back visuals, slide smoothness), the real trackpad's phase stream (`mayBegin`, `cancelled`, stationary), real momentum curves, and ⌥ physically held (the synthetic flagsChanged does not change the system modifier state).
- Direction mapping found: CGEvent wheel2 negative = fingers left = next tab; wheel1 positive = DOM deltaY positive = next Module ("down").

## Results

| Case | Result | Evidence |
|---|---|---|
| M1 Todo short sideways (30 px) = one view | PASS | `m1-short-pos` (Today to Inbox) |
| M1 long stroke (400 px) + 40-event momentum = exactly one | PASS | `m1-long-next` (Inbox to Today), `m1-long-next2` (Today to Upcoming); 5 further long strokes stepped one each |
| M1 tiny nudge (10 px) springs back | PASS (state only) | `m1-nudge`: stays on Upcoming. The spring-back animation itself was not seen |
| M1 ends clamp, no wrap | PASS (state only) | `m1-end-next` (Done stays Done), `m1-end-prev` (Inbox stays Inbox). Rubber-band visual not captured |
| M2 Sync tabs: long + momentum = one step | PASS | `m2-sync1` Devices to Conflicts (a double step would land on Sync log), `m2-sync-back` |
| M2 Settings sections | PASS | `m2-set1` Appearance to General (one) |
| M2 Reflections | PASS | `m2-ref1`/`m2-ref2`: sideways steps the period one day (Mon 21 to Tue 22 and back); Day/Week/Month kind did not change |
| M3 two quick strokes = two steps | PARTIAL / FAIL for short gaps | see finding 1 |
| M4 Home and Journal: sideways does nothing | PASS | `m4-home-after`, `m4-j-after` |
| S1 ⌥ alone shows nothing | PASS | `s1-alt-held` |
| S1 ⌥J still switches Module | PASS | `s1-altj-from-todo` (Todo to Journal) |
| S2 ⌥ + vertical opens centred switcher, one row, all names visible | PASS | `s2-open`: 8 tiles, one row, centred. Checked at 880 (default and minimum; the window will not go below 880), 1000 and 1200 px: `w1000-switcher`, `w1200-switcher`, `w700-switcher` (clamped to 880). Names smaller but fully visible at 880 |
| S2 one Module per stroke, down = next | PASS | `s2-down1`, `s2-long-momentum` (400 px + momentum = one step) |
| S3 ⌥ + sideways, left = next | PASS | `s3-left` (Todo to Reflections), `s3-right` (back) |
| S4 clamps at both ends | PASS | `s2-second` (Home stays Home), `s4-end-again` (Settings stays Settings) |
| S5 release ⌥ opens it at its remembered place | PASS | `s5-released` (Todo opens on Inbox, its last view); `s10-r2` released opened Reflections |
| S6 Esc cancels; stroke with ⌥ still held does not reopen | PASS | `s6b-esc`, `s6b-stroke-after-esc` (the stroke scrolled the page, no panel), `s6c-esc-plain`. See note 2 |
| S7 momentum-only tail never moves the highlight | PASS | `s7-tail-only` (40 momentum events, highlight unchanged) |
| S8 ⌥ during a coasting plain scroll does not open it | PASS (approximated) | `s8-during-tail`, `s8-released`: tail events carrying ⌥ scrolled the page, no panel, no Module change. The ⌥ flag was on the whole tail, not added mid-tail |
| S9 text field focused | PASS | `s9-textfield` |
| S9 Quick add open | PASS | `s9-modal-alt-scroll` (no panel) |
| S9 Task sheet open | PASS | `s9-tasksheet` (no panel; sheet scrolled) |
| S10 mouse notch = one Module | PASS | `s10-r1`, `s10-r2`: one line-unit notch per step; a 3-line notch also moved one. See note 3 |
| S11 switch to another app while open commits | PASS | `s11-open` (highlight on AI), `s11-after-switch` (AI opened, window inactive) |
| S12 Reduce motion = instant | PASS (indirectly) | `rmon-seq-1..3` (back-to-back captures every ~140 ms): tab page jumps Upcoming to All with no half-slid frame; `rm-switcher-fast` shows the panel fully drawn on the first capture. Panel scale not distinguishable by screenshot. Setting restored to off afterwards |
| R1 normal vertical scroll and keyboard nav unaffected | PASS | Inbox scrolled with plain vertical strokes and coasting tails (`s8-*`); Journal scrolls; arrow keys and clicks open the Task sheet (`r1-keys-scroll`); ⌥J works |
| R2 no errors in cargo/app log | PASS with a note | `tauri.log` has no warn/error lines. Vite's client log shows 2 "ResizeObserver loop completed with undelivered notifications" (2:03:24 and 2:08:06 AM), harmless browser noise, not tied to a case |

## Findings

1. M3, quick second stroke swallowed (needs a decision, likely a real-trackpad question). Repro: Sync, Devices tab; two 120 px sideways strokes (each began, changed, ended), second starting after the gap, same direction.
   - Gap between strokes 50, 150 and 220 ms: only ONE step (ends on Conflicts) (`m3-two-next`, `m3-g50`, `m3-g150`, `m3-g220`).
   - Gap 300 and 600 ms: two steps (ends on Sync log) (`m3-gap300`, `m3-gap600`).
   - Expected: two steps. `stroke-pager.ts` is meant to queue a stroke that begins during the settle (`queued`), so the second stroke should be taken after the first slide ends. It seems to be lost when it starts roughly under 350 to 450 ms after the first stroke began (the settle plus the page remount). Real fingers lifting and re-placing are usually 250 ms or more apart, so this may be rare, but a fast flick-flick will drop the second. Not diagnosed further (no devtools).
2. Esc harness note (not an app bug): my first Esc was posted with zero hold time and was not seen (`s6-esc`: panel still open, the next stroke moved the highlight and release opened Sync). With a 30 ms key hold (with and without the ⌥ flag) Esc cancels every time.
3. S10 oddity, low confidence: the very first ⌥+notch right after closing Quick add with Esc did nothing (`s10-notch1`); the next ones worked, and a clean repeat from a settled state worked first time (`s10-r1`). Probably focus returned to the Journal write box or the modal was still unwinding. Worth one look with real hands.
4. Not a swipe bug, noticed: Todo pages with a vertical scrollbar (Inbox, Upcoming) sit about 13 px (retina) left of pages without one (Today, Done). Layout, not stuck state: it persists after leaving and returning.

## Left for the user's own trackpad
Rubber-band and spring-back look, slide smoothness at the commit, real phase stream and momentum (including a hard second flick), ⌥ physically held during a real coasting scroll (S8 exactly as a finger does it), Reduce-motion look of the panel, and the quick two-stroke case in finding 1 at human speed.

Files: screenshots in this folder; `tools/` holds the Swift CGEvent generator and helper scripts.

## Recheck 2026-12-22 (fix/swipes at 0f460ac5)

Rebuilt Sandbox (PID-targeted, built-in display, same rules). Same synthesized CGEvents as above; state read by comparing a crop of the tab bar against reference captures (`tools/state.sh`), so no eyeballing for the counts. Log: no warn/error in `tauri.log`.

| Case | Result | Detail |
|---|---|---|
| (1) M3 two 120 px strokes on Sync, gaps 50/150/220/300/600 ms x3 | FAIL | End tab (want Sync log = two steps): 50 ms: Conf Conf Conf; 150: Conf Conf Conf; 220: Conf Conf Conf; 300: Conf Conf Log; 600: Log Log Log. Same as before the fix: at 300 ms or less the second stroke is lost |
| (2) same on Todo views, x3 each | PASS | Inbox to Upcoming (two steps) in all 15 trials, every gap 50 to 600 ms |
| (3) long stroke + momentum, Todo x5 | PASS | Inbox, Today, Upcoming, All, Done, then stays (next); All, Upcoming, Today, Inbox, stays (prev): exactly one per stroke |
| (3) long stroke + momentum, Sync | FAIL (regression or newly noticed) | Intermittent DOUBLE steps. Over 8 cycles of next,next,prev,prev (want Conf Log Conf Dev) with 1.6 s waits: 4 cycles had a double step (Dev to Log on the first stroke, or Log to Dev). Another 12 cycles at 3.9 s and 1.7 s waits: 5 more doubles. Overall about 1 in 4 cycles, i.e. roughly 1 in 12 strokes. A first batch of 5 next + 5 prev and one batch of 5 cycles were clean, so it is intermittent and not tied to wait time. Todo showed none in 10 strokes. I did not test the pre-fix commit, so I cannot say if this existed before (my first QA only did about 6 long strokes on Sync, all single) |
| (4) ⌥+notch right after closing Quick add (Esc) | PASS, 1 miss in 13 | 13 trials (5 at 150 ms after Esc, plus 5 + 3 more at 150/800 ms): 12 moved exactly one Module (Journal to Todo). 1 (trial 4 of the first batch, `q4-4-notch.png`) did nothing: no panel, still Journal. No focus ring was visible on the Journal write box in any trial (`s-q4-*-afteresc`), so I cannot say focus was in a text field; the miss may be harness timing (⌥ down 200 ms before the notch) |
| (5) S2 | PASS | ⌥ + vertical opens one row, one Module per stroke, long + momentum = one (`rc-s2-1.png`) |
| (5) S6 | PASS | Esc closes; stroke with ⌥ held does not reopen; release does not change Module (`rc-s6-after.png`) |
| (5) S7 | PASS | tail-only moved nothing (`rc-s7.png`) |
| (5) M1 | PASS | short = one step, 10 px nudge stays, long = one step |

Summary: Todo double-stroke is fixed. Sync double-stroke is not (<=300 ms still lost) and Sync single long strokes now double-step intermittently. The difference between Sync and Todo points at the remount path (Sync tabs remount the page on each step; Todo views do not), where the inherited stroke state / queued step lives.

Still needs the user's real fingers: same as above.
