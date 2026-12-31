#!/usr/bin/env bash
# Every check: the two large test suites one after the other, then the light checks side by side.
# Side by side the suites overload the Mac, and correct tests fail (docs/engineering/building.md).
# All steps run even if one fails.
# Run through scripts/with-env.sh, which holds the Mac-wide lock. Logs are in target/verify/.
set -uo pipefail

# In braces, so that bash reads all of it before it runs any: a pull may change this file
# while it runs.
{
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1
LOGS=target/verify
mkdir -p "$LOGS" || exit 1
rm -f "$LOGS"/*.log "$LOGS"/*.ok
started=""
export NO_COLOR=1
unset FORCE_COLOR

descendants() {
  local child
  for child in $(pgrep -P "$1" 2>/dev/null); do
    descendants "$child"
    echo "$child"
  done
}

interrupted() {
  trap '' INT TERM HUP
  local all
  # Listed before the first signal: a process whose parent is gone can no longer be found.
  all=$(descendants $$)
  # shellcheck disable=SC2086
  kill -TERM $all 2>/dev/null
  sleep 1
  # shellcheck disable=SC2086
  kill -KILL $all 2>/dev/null
  exit "$1"
}
trap 'interrupted 130' INT
trap 'interrupted 143' TERM
trap 'interrupted 129' HUP

# step <name> <command...>: its output to its own log, one line when it ends.
step() {
  local name=$1 began=$SECONDS result=ok
  shift
  if "$@" >"$LOGS/$name.log" 2>&1 </dev/null; then
    # Only this mark counts as a pass, so a step that was killed or could not write has failed.
    : >"$LOGS/$name.ok" || result=FAILED
  else
    result=FAILED
  fi
  printf '%-12s %-6s %4ds\n' "$name" "$result" $((SECONDS - began))
  grep -E '^(rust tests:|passed only when run alone:)' "$LOGS/$name.log"
}

# The interface tests. Each one that failed is run once more alone, and always named. Anything
# that fails without a name, such as an unhandled error, fails as it is.
ui_tests() {
  local out="$LOGS/test-ui.vitest" status=0
  make test-ui >"$out" 2>&1 || status=$?
  cat "$out"
  [ "$status" -eq 0 ] && return 0
  if grep -qE 'Unhandled (Errors?|Rejection)|^ *Errors +[0-9]+ error' "$out"; then
    echo "Unhandled errors: not run again."
    return "$status"
  fi

  # " FAIL  src/a.test.ts > describe > name", or " FAIL  src/a.test.ts [ src/a.test.ts ]".
  local failures named files
  failures=$(sed -n 's/^ *FAIL  *//p' "$out" | sed 's/ \[ .* \]$//' | sort -u)
  # Every test file vitest counts as failed must be among those named.
  named=$(printf '%s\n' "$failures" | sed 's/ > .*//' | sort -u | grep -c .)
  files=$(sed -n 's/^ *Test Files  *\([0-9][0-9]*\) failed.*/\1/p' "$out" | tail -n 1)
  if [ -z "$failures" ] || [ "$named" != "$files" ]; then
    echo "The failed tests could not be told apart: not run again."
    return "$status"
  fi

  local line file name pattern verdict=0
  while IFS= read -r line; do
    file=${line%% > *}
    name=""
    [ "$file" != "$line" ] && name=${line#* > }
    echo "running again alone: $line"
    pattern=""
    if [ -n "$name" ]; then
      pattern="(^|> )$(printf '%s' "$name" | sed 's/[][\.^$*+?(){}|]/\\&/g')\$"
    fi
    if passes_alone "$file" "$pattern"; then
      echo "passed only when run alone: $line"
    else
      echo "failed again: $line"
      verdict=1
    fi
  done <<<"$failures"
  return "$verdict"
}

# passes_alone <file> <pattern or nothing>. A pattern that runs no test (a failed hook is named
# after its group) leaves the whole file to be run.
passes_alone() {
  local again="$LOGS/test-ui.alone" status=0
  if [ -n "$2" ]; then
    pnpm vitest run "$1" -t "$2" >"$again" 2>&1 </dev/null || status=$?
    cat "$again"
    if [ "$status" -eq 0 ] && ! grep -qE '^ *Tests +[0-9]+ passed' "$again"; then
      passes_alone "$1" ""
      return
    fi
  else
    pnpm vitest run "$1" >"$again" 2>&1 </dev/null || status=$?
    cat "$again"
  fi
  [ "$status" -eq 0 ] && grep -qE '^ *Tests +[0-9]+ passed' "$again"
}

start() {
  started="$started $1"
  step "$@" &
}

began=$SECONDS
start rust-tests python3 scripts/run_rust_tests.py
wait
start test-ui ui_tests
wait
start lint-rust make lint-rust
start lint-ui make lint-ui
# The scripts' own tests, where the scripts differ from main. Last and alone: they time things.
if ! git diff --quiet origin/main -- scripts Makefile src/app.css 2>/dev/null ||
  [ -n "$(git ls-files --others --exclude-standard -- scripts 2>/dev/null)" ]; then
  wait
  start test-scripts make test-scripts
fi
wait

failed=""
for name in $started; do
  [ ! -e "$LOGS/$name.ok" ] || continue
  failed="$failed $name"
  printf '\n--- %s failed, the end of %s ---\n' "$name" "$LOGS/$name.log"
  tail -n 40 "$LOGS/$name.log"
done

if [ -n "$failed" ]; then
  printf '\nverify FAILED:%s (%ds)\n' "$failed" $((SECONDS - began))
  exit 1
fi
printf 'verify passed (%ds)\n' $((SECONDS - began))
exit 0
}
