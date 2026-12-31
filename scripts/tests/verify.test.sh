#!/usr/bin/env bash
# verify.sh against stub make, pnpm and test runner, in a temporary folder.
#   bash scripts/tests/verify.test.sh
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(mktemp -d) || exit 1
trap 'rm -rf "$root"' EXIT
mkdir -p "$root/scripts" "$root/bin" "$root/plan"
cp "$here/../verify.sh" "$root/scripts/"
export PLAN="$root/plan"

# The Rust test runner: fails when told to.
cat >"$root/scripts/run_rust_tests.py" <<'EOF'
import os, sys
open(os.environ["PLAN"] + "/ran", "a").write("rust-tests\n")
print("rust tests: 1 programs")
sys.exit(1 if os.path.exists(os.environ["PLAN"] + "/fail-rust-tests") else 0)
EOF

# make <target>: prints $PLAN/out-<target>, fails if $PLAN/fail-<target> exists.
cat >"$root/bin/make" <<'EOF'
#!/bin/bash
echo "$1" >>"$PLAN/ran"
if [ -e "$PLAN/hang" ]; then
  sleep 60 &
  echo $! >>"$PLAN/pids"
  wait
fi
[ -e "$PLAN/out-$1" ] && cat "$PLAN/out-$1"
[ ! -e "$PLAN/fail-$1" ]
EOF

# pnpm ... vitest run <file> [-t <pattern>]
cat >"$root/bin/pnpm" <<'EOF'
#!/bin/bash
echo "$*" >>"$PLAN/reruns"
if [ -e "$PLAN/no-match" ] && [[ "$*" == *" -t "* ]]; then
  echo "      Tests  3 skipped (3)"
elif [ -e "$PLAN/fail-again" ]; then
  echo "      Tests  1 failed (1)"
  exit 1
else
  echo "      Tests  1 passed | 2 skipped (3)"
fi
EOF
chmod +x "$root"/bin/*
ln -s "$(command -v python3)" "$root/bin/python3"
export PATH="$root/bin:/usr/bin:/bin"

failures=0
check() { # check <what> <command...>
  local what=$1
  shift
  if ! "$@"; then
    echo "not ok: $what"
    sed 's/^/    /' "$root/output"
    failures=$((failures + 1))
  fi
}
verify() {
  status=0
  bash "$root/scripts/verify.sh" >"$root/output" 2>&1 || status=$?
}
clean() { rm -f "$root"/plan/*; }
said() { grep -qF -- "$1" "$root/output"; }
all_ran() {
  local name
  for name in rust-tests lint-rust test-ui lint-ui; do
    grep -qx "$name" "$PLAN/ran" || return 1
  done
}
vitest_failure() { # what make test-ui prints when one test failed
  touch "$PLAN/fail-test-ui"
  cat >"$PLAN/out-test-ui" <<'EOF'
 FAIL  src/a.test.ts > outer (x) > fails $ here?
AssertionError: invented

 Test Files  1 failed | 3 passed (4)
      Tests  1 failed | 9 passed (10)
EOF
}

clean
verify
check "all pass: exit 0" test "$status" -eq 0
check "all pass: every step ran" all_ran
check "all pass: says so" said "verify passed"
check "the runner's summary is shown" said "rust tests: 1 programs"

for lane in rust-tests lint-rust lint-ui test-ui; do
  clean
  touch "$PLAN/fail-$lane"
  verify
  check "$lane fails: exit 1" test "$status" -eq 1
  check "$lane fails: every step still ran" all_ran
  check "$lane fails: named" said "verify FAILED: $lane "
done

clean
vitest_failure
verify
check "passes alone: exit 0" test "$status" -eq 0
check "passes alone: named" said 'passed only when run alone: src/a.test.ts > outer (x) > fails $ here?'
check "passes alone: run by file and name" grep -qF -- \
  'vitest run src/a.test.ts -t (^|> )outer \(x\) > fails \$ here\?$' "$PLAN/reruns"

clean
vitest_failure
touch "$PLAN/fail-again"
verify
check "fails twice: exit 1" test "$status" -eq 1
check "fails twice: named" said 'failed again: src/a.test.ts > outer (x) > fails $ here?'

clean
vitest_failure
touch "$PLAN/no-match"
verify
check "a name that runs nothing: the file is run" grep -qx -- \
  'vitest run src/a.test.ts' "$PLAN/reruns"

clean
vitest_failure
echo "      Errors  1 error" >>"$PLAN/out-test-ui"
verify
check "an unhandled error: exit 1" test "$status" -eq 1
check "an unhandled error: nothing run again" test ! -e "$PLAN/reruns"

clean
vitest_failure
echo " Test Files  2 failed | 2 passed (4)" >>"$PLAN/out-test-ui"
verify
check "a failed file not named: exit 1" test "$status" -eq 1

for signal in TERM INT; do
  clean
  touch "$PLAN/hang"
  # Started by python: a shell's background job would have SIGINT ignored.
  status=0
  python3 - "$root" "$signal" >"$root/output" 2>&1 <<'EOF' || status=$?
import os, signal, subprocess, sys, time
root, name = sys.argv[1:]
pids = root + "/plan/pids"
# This test may itself run in the background, where SIGINT is ignored and stays so in children.
signal.signal(signal.SIGINT, signal.SIG_DFL)
child =subprocess.Popen(["bash", root + "/scripts/verify.sh"])
deadline = time.time() + 10
# Both lanes are inside a step: two sleepers.
while time.time() < deadline and not (os.path.exists(pids) and len(open(pids).readlines()) >= 2):
    time.sleep(0.05)
child.send_signal(getattr(signal, "SIG" + name))
code = child.wait(timeout=10)
time.sleep(0.3)
left = []
for pid in map(int, open(pids).read().split()):
    try:
        os.kill(pid, 0)
        left.append(pid)
    except ProcessLookupError:
        pass
print("exit", code, "left", left)
sys.exit(0 if code in (130, 143) and not left else 1)
EOF
  check "SIG$signal stops everything" test "$status" -eq 0
done

if [ "$failures" -ne 0 ]; then
  echo "$failures checks failed"
  exit 1
fi
echo "verify.sh: all checks passed"
