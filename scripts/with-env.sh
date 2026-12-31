#!/usr/bin/env bash
# Runs a command with project env, then guarantees nothing it started is left running.
#   - Heavy commands (builds, checks, tests) run one at a time across the whole Mac: they wait
#     for one lock, which Talaria's scripts/with-env.sh shares. dev and run do not wait.
#   - CARGO_BUILD_JOBS is 8 under the lock and 2 without it; a value set by the caller wins.
#   - .env.local (git-ignored, written by setup-android.sh) supplies ANDROID_HOME, JAVA_HOME, ...
#   - On exit, Ctrl-C or SIGTERM the whole descendant tree is killed (vite, cargo, gradle...).
set -uo pipefail

# In braces, so that bash reads all of it before it runs any: a pull may change this file
# while it waits.
{
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [ -f .env.local ]; then
  set -a
  # shellcheck disable=SC1091
  . ./.env.local
  set +a
fi

is_heavy_cargo() {
  while [ $# -gt 0 ]; do
    case $1 in
      --color | --config | -C | -Z) shift ;;
      +* | -*) ;;
      *) break ;;
    esac
    [ $# -gt 0 ] && shift
  done
  case ${1:-} in
    b | build | t | test | c | check | clippy | d | doc | bench | nextest | rustc | fix) return 0 ;;
    tauri) [ "${2:-}" = build ] || { [ "${2:-}" = android ] && [ "${3:-}" = build ]; } ;;
    *) return 1 ;;
  esac
}

is_heavy_pnpm() {
  while [ $# -gt 0 ]; do
    case $1 in
      -C | --dir | -F | --filter) shift ;;
      -* | run | exec) ;;
      *) break ;;
    esac
    [ $# -gt 0 ] && shift
  done
  case ${1:-} in
    test | check | vitest | svelte-check) return 0 ;;
    *) return 1 ;;
  esac
}

is_heavy() {
  case ${1:-} in
    cargo) shift && is_heavy_cargo "$@" ;;
    pnpm) shift && is_heavy_pnpm "$@" ;;
    */gradlew | scripts/verify.sh | */scripts/verify.sh) return 0 ;;
    # `bash -c '... ./gradlew ...'`, the Android unit tests.
    bash) case "$*" in *gradlew*) return 0 ;; *) return 1 ;; esac ;;
    *) return 1 ;;
  esac
}

# Recursively kill a process and everything under it, children first.
kill_tree() {
  local pid=$1 child
  for child in $(pgrep -P "$pid" 2>/dev/null); do
    kill_tree "$child"
  done
  kill -TERM "$pid" 2>/dev/null || true
}

child=""
waiter=""
ticket=""
cleanup() {
  trap - EXIT INT TERM
  [ -z "$ticket" ] || rm -f "$ticket"
  if [ -n "$waiter" ]; then
    kill -TERM "$waiter" 2>/dev/null || true
  fi
  if [ -n "$child" ] && kill -0 "$child" 2>/dev/null; then
    kill_tree "$child"
    sleep 1
    kill -KILL "$child" 2>/dev/null || true
  fi
}
trap cleanup EXIT
trap 'cleanup; exit 130' INT
trap 'cleanup; exit 143' TERM

# The process that has waited longest. A ticket is a file named after the process that waits; one
# whose process is gone, or is something else by now, is thrown away.
first_in_line() {
  local pid
  for pid in $(ls -tr "$1" 2>/dev/null); do
    case $(ps -o command= -p "$pid" 2>/dev/null) in
      *with-env.sh*) echo "$pid" && return ;;
      *) rm -f "$1/$pid" ;;
    esac
  done
}

# The lock belongs to descriptor 9 of this script, so it is freed however the script ends,
# kill -9 included. The command is started without that descriptor. The system does not hand a
# lock on in the order it was asked for, hence the tickets.
take_lock() {
  local lock=${HEAVY_STEP_LOCK:-$HOME/Library/Caches/heavy-step.lock} said=""
  mkdir -p "$lock.queue"
  exec 9>>"$lock" || exit 1
  ticket=$lock.queue/$$
  : >"$ticket" || exit 1
  until [ "$(first_in_line "$lock.queue")" = "$$" ] && /usr/bin/lockf -s -t 0 9; do
    if [ -z "$said" ]; then
      echo "with-env: waiting for another heavy step: $(head -n 1 "$lock")" >&2
      said=1
    fi
    # In the background, so that a signal is handled at once.
    sleep 0.5 9>&- &
    waiter=$!
    wait "$waiter"
    waiter=""
  done
  rm -f "$ticket"
  ticket=""
  printf 'pid %s, %s, %s, since %s\n' "$$" "$PWD" "$*" "$(date '+%H:%M:%S')" >"$lock"
  export HEAVY_STEP_HELD=1
}

# A parent that holds the lock says so, and nested calls do not wait for themselves.
if [ -z "${HEAVY_STEP_HELD:-}" ] && is_heavy "$@"; then
  take_lock "$@"
fi

if [ -n "${HEAVY_STEP_HELD:-}" ]; then jobs=8; else jobs=2; fi
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-$jobs}

# <&0 keeps the terminal attached (async commands otherwise get /dev/null), which
# interactive prompts such as Android device selection need.
"$@" <&0 9>&- &
child=$!
wait "$child"
status=$?
exit "$status"
}
