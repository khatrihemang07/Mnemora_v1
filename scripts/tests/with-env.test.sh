#!/usr/bin/env bash
# Tests scripts/with-env.sh with stub programs and a lock of its own.
# BASH_UNDER_TEST picks the shell that runs the script (default: macOS /bin/bash).
set -uo pipefail

# A script started in the background has SIGINT ignored, and bash cannot undo that.
if [ -z "${SIGINT_RESTORED:-}" ]; then
  export SIGINT_RESTORED=1
  exec python3 -I -c 'import os, signal, sys
signal.signal(signal.SIGINT, signal.SIG_DFL)
os.execvp(sys.argv[1], sys.argv[1:])' /bin/bash "$0" "$@"
fi

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
shell=${BASH_UNDER_TEST:-/bin/bash}
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
pids=""
failed=0

unset HEAVY_STEP_HELD CARGO_BUILD_JOBS
export HEAVY_STEP_LOCK="$T/lock"
export STUB_LOG="$T/log"

mkdir -p "$T/bin" "$T/one repo/scripts" "$T/two/scripts"
cp "$here/../with-env.sh" "$T/one repo/scripts/"
cp "$here/../with-env.sh" "$T/two/scripts/"

# Every stub logs its start, then stays until the file in $HOLD exists (10 s at most).
cat_stub() {
  printf '%s\n' '#!/bin/bash' \
    'name=${0##*/}' \
    'echo "start $name $* jobs=${CARGO_BUILD_JOBS:-} held=${HEAVY_STEP_HELD:-}" >>"$STUB_LOG"' \
    'n=0' \
    'while [ -n "${HOLD:-}" ] && [ ! -e "$HOLD" ] && [ $n -lt 100 ]; do sleep 0.1; n=$((n+1)); done' \
    'echo "end $name $*" >>"$STUB_LOG"' \
    'exit "${STUB_EXIT:-0}"' >"$1"
  chmod +x "$1"
}
cat_stub "$T/bin/cargo"
export PATH="$T/bin:$PATH"

finish() {
  touch "$T/release"
  for p in $pids; do kill -TERM "$p" 2>/dev/null; done
  sleep 0.3
  rm -rf "$T"
}
trap finish EXIT

# run <folder> <command...>
run() { local dir=$1; shift; "$shell" "$T/$dir/scripts/with-env.sh" "$@"; }

# until_true <command...>: retries for 5 s.
until_true() {
  local n=0
  while ! "$@" >/dev/null 2>&1; do
    [ $n -ge 50 ] && return 1
    sleep 0.1
    n=$((n + 1))
  done
}
logged() { grep -q -- "$1" "$STUB_LOG"; }
gone() { ! kill -0 "$1" 2>/dev/null; }

check() {
  local what=$1; shift
  if "$@" >/dev/null 2>&1; then echo "ok   $what"; else echo "FAIL $what"; failed=1; fi
}
reset() { : >"$STUB_LOG"; rm -f "$T/release" "$T/err"; }

# hold <folder>: starts a heavy command that keeps the lock. Sets $holder.
hold() {
  HOLD="$T/release" "$shell" "$T/$1/scripts/with-env.sh" cargo build holder 2>>"$T/holder-err" &
  holder=$!
  pids="$pids $holder"
  until_true logged "start cargo build holder"
}
# queue <folder> <command...>: starts a command in the background. Sets $queued.
queue() {
  local dir=$1; shift
  "$shell" "$T/$dir/scripts/with-env.sh" "$@" 2>>"$T/err" &
  queued=$!
  pids="$pids $queued"
}

echo "shell: $shell"

# --- the second waits, then runs; two folders share the lock
reset
hold "one repo"
queue two cargo test second
check "the second says it waits" until_true grep -q "waiting" "$T/err"
check "it names the holder's pid, folder and command" \
  grep -q "pid $holder, $T/one repo, cargo build holder, since " "$T/err"
sleep 0.5
check "it has not started while the first runs" bash -c "! grep -q 'start cargo test second' '$STUB_LOG'"
touch "$T/release"
check "it runs after the first ends" until_true logged "end cargo test second"
wait "$holder" "$queued"
check "it said so once only" test "$(grep -c waiting "$T/err")" = 1

# --- first come, first served, also against one that asks again at once
reset
hold "one repo"
waiting=""
for name in a b c d; do
  queue two cargo test "in-line-$name"
  waiting="$waiting $queued"
  until_true test -e "$HEAVY_STEP_LOCK.queue/$queued"
done
touch "$T/release"
wait "$holder"
run "one repo" cargo test asks-again 2>/dev/null
wait $waiting
check "they run in the order they came" test \
  "$(sed -n 's/^start cargo test \([^ ]*\) .*/\1/p' "$STUB_LOG" | tr '\n' ' ')" = \
  "in-line-a in-line-b in-line-c in-line-d asks-again "

# --- a pull that changes the script while a command waits in it does not break that command
reset
hold "one repo"
queue two cargo test through-a-pull
until_true test -e "$HEAVY_STEP_LOCK.queue/$queued"
script="$T/two/scripts/with-env.sh"
# In place, as an editor may write it; git replaces the file, which is the easier case.
{ printf '#!/usr/bin/env bash\n'; printf 'exit 77 # another version\n%.0s' $(seq 400); } >"$script"
touch "$T/release"
wait "$queued"
check "a waiting command survives a change of the script" test $? = 0
check "and has run" logged "end cargo test through-a-pull"
wait "$holder"
cp "$here/../with-env.sh" "$script"

# --- one that is killed while it waits does not hold up the line
reset
hold "one repo"
queue two cargo test killed
killed=$queued
until_true test -e "$HEAVY_STEP_LOCK.queue/$killed"
queue two cargo test behind
kill -KILL "$killed"
wait "$killed" 2>/dev/null
# A process that is something else now, as when a number is used again.
: >"$HEAVY_STEP_LOCK.queue/1"
touch -t 202001010000 "$HEAVY_STEP_LOCK.queue/1"
touch "$T/release"
check "the one behind a killed one runs" until_true logged "end cargo test behind"
wait "$holder" "$queued"
check "and no ticket is left" test -z "$(ls "$HEAVY_STEP_LOCK.queue")"


# --- which commands are heavy: they alone get the lock, and 8 jobs
for stub in "$T/bin/pnpm" "$T/bin/adb" "$T/bin/uv" "$T/bin/gradlew" "$T/one repo/scripts/verify.sh"; do
  cat_stub "$stub"
done
# classify <held> <jobs> <command...>
classify() {
  local held=$1 jobs=$2
  shift 2
  reset
  run "one repo" "$@" >/dev/null 2>&1
  check "$([ -n "$held" ] && echo heavy || echo light): ${*//$T\//}" grep -q " jobs=$jobs held=$held\$" "$STUB_LOG"
}
heavy() { classify 1 8 "$@"; }
light() { classify "" 2 "$@"; }
heavy cargo build
heavy cargo test --workspace
heavy cargo test -p x --test bindings regenerate_bindings -- --ignored
heavy cargo check --target aarch64-linux-android
heavy cargo clippy --all-targets -- -D warnings
heavy cargo doc
heavy cargo +nightly build
heavy cargo --color always build
heavy cargo tauri build --debug
heavy cargo tauri android build --apk
heavy "$T/bin/gradlew" -p android test
heavy pnpm test
heavy pnpm vitest run --passWithNoTests
heavy pnpm svelte-check --tsconfig ./tsconfig.json
heavy pnpm run test
heavy pnpm exec vitest run
heavy bash -c 'cargo run -p x # as ./gradlew'
heavy scripts/verify.sh
heavy ./scripts/verify.sh
light cargo run -p x -- test
light cargo fmt --all --check
light cargo tree
light cargo tauri dev
light cargo tauri android dev
light pnpm biome check .
light pnpm install --prefer-offline
light pnpm dev
light pnpm build
light bash -c 'cargo run -p x'
light pnpm add -D vitest
light adb install -r build.apk
light uv run pytest

# --- what stays open never waits
reset
hold "one repo"
queue two cargo run serve
check "cargo run does not wait" until_true logged "end cargo run serve"
touch "$T/release"
wait "$holder" "$queued"

# --- the job count a caller sets wins
reset
CARGO_BUILD_JOBS=3 run two cargo build
check "a caller's job count wins under the lock" logged "jobs=3 held=1"
reset
CARGO_BUILD_JOBS=5 run two cargo run
check "and without it" logged "jobs=5 held=\$"
reset
HEAVY_STEP_HELD=1 run two cargo run
check "a parent's lock gives 8 jobs" logged "jobs=8 held=1"

# --- nested calls do not wait for themselves
reset
printf '%s\n' '#!/bin/bash' "exec '$shell' '$T/two/scripts/with-env.sh' cargo test inner" \
  >"$T/one repo/scripts/verify.sh"
queue "one repo" scripts/verify.sh
check "a nested heavy call runs" until_true logged "end cargo test inner"
wait "$queued"

# --- exit status and stdin
run two bash -c 'exit 7'
check "a light command's status is passed on" test $? = 7
STUB_EXIT=9 run two cargo test
check "a heavy command's status is passed on" test $? = 9
check "stdin stays attached" test "$(echo hello | run two cat)" = hello

# --- however the holder ends, the lock is freed
for signal in TERM KILL; do
  reset
  hold "one repo"
  stub=$(pgrep -P "$holder")
  pids="$pids $stub"
  queue two cargo test after
  until_true grep -q waiting "$T/err"
  kill -$signal "$holder"
  check "SIG$signal of the holder lets the next run" until_true logged "start cargo test after"
  [ $signal = TERM ] && check "SIGTERM takes the holder's child with it" until_true gone "$stub"
  touch "$T/release"
  wait "$holder" "$queued" 2>/dev/null
done

# --- a signal while waiting ends the script at once, and leaves nothing behind
waiting_ends() {
  local signal=$1 status=$2 waiter
  reset
  hold "one repo"
  # Job control, so that the background script does not start with SIGINT ignored.
  set -m
  queue two cargo test never
  set +m
  until_true grep -q waiting "$T/err"
  waiter=$(pgrep -P "$queued" sleep)
  kill -"$signal" "$queued"
  check "SIG$signal ends a waiting script quickly" until_true gone "$queued"
  wait "$queued"
  check "with status $status" test $? = "$status"
  check "and leaves no waiter" until_true gone "$waiter"
  check "and leaves the line" test ! -e "$HEAVY_STEP_LOCK.queue/$queued"
  touch "$T/release"
  wait "$holder"
  check "and never runs the command" bash -c "! grep -q never '$STUB_LOG'"
}
waiting_ends TERM 143
waiting_ends INT 130

# --- an orphaned grandchild does not keep the lock
reset
# The command ends at once, so its sleep outlives it, outside the script's process tree.
printf '%s\n' '#!/bin/bash' "sleep 20 >/dev/null 2>&1 & echo \$! >'$T/orphan'" >"$T/bin/gradlew"
run two "$T/bin/gradlew"
orphan=$(cat "$T/orphan")
pids="$pids $orphan"
check "the orphan is alive" kill -0 "$orphan"
queue "one repo" cargo test next
check "and does not keep the lock" until_true logged "end cargo test next"
wait "$queued"

exit $failed
