#!/usr/bin/env bash
# Tests scripts/keep-dates.sh with temporary git repositories.
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
script="$here/../keep-dates.sh"
T=$(mktemp -d)
T=$(cd "$T" && pwd -P)
trap 'rm -rf "$T"' EXIT
failed=0

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=Test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=Test GIT_COMMITTER_EMAIL=test@example.com

check() {
  local what=$1; shift
  if "$@" >/dev/null 2>&1; then echo "ok   $what"; else echo "FAIL $what"; failed=1; fi
}
mtime() { stat -f %Fm "$1"; }
kept() { [ "$(mtime "$T/new tree/$1")" = "$(mtime "$T/main repo/$1")" ]; }
# A file has a new date when it is not older than the mark made just before the run.
fresh() { awk -v f="$(mtime "$T/new tree/$1")" -v m="$(mtime "$T/mark")" 'BEGIN { exit !(f >= m) }'; }
snapshot() {
  (cd "$T/main repo" && find . -path ./.git -prune -o -print0 | xargs -0 stat -f '%N %Fm %z' && \
    find . -path ./.git -prune -o -type f -print0 | xargs -0 cat | cksum && stat -f '%Fm' .git/index)
}

main="$T/main repo"
mkdir -p "$main/sub dir" "$main/many"
cd "$main"
git init -q -b main
for f in same.txt "sub dir/with space.txt" changed.txt edited.txt gone.txt; do
  echo "first $f" >"$f"
done
echo 'fn main() {}' >build.rs
echo 'const HERE: &str = env!(
    "CARGO_MANIFEST_DIR"
);' >paths.rs
# A crate that includes files from outside its own folder, and one from inside it.
mkdir -p crates/a/src crates/a/fixtures shared
echo '[package]' >crates/a/Cargo.toml
echo '{}' >shared/x.json
echo '{}' >crates/a/fixtures/y.json
echo 'const X: &str = include_str!("../../../shared/x.json");' >crates/a/src/outside.rs
printf 'const X: &[u8] = include_bytes!(\n    "../../../shared/x.json"\n);\n' >crates/a/src/lines.rs
echo 'const Y: &str = include_str!("../fixtures/y.json");' >crates/a/src/inside.rs
i=0
while [ $i -lt 3000 ]; do echo $i >"many/$i"; i=$((i + 1)); done
echo '/target/' >.gitignore
git add -A
git commit -qm first
git worktree add -q -b other "$T/new tree"

# The new tree holds another state of one file; main has an edit not committed and a file less.
echo 'second, longer' >"$T/new tree/changed.txt"
echo 'FIRST edited.txt' >edited.txt   # same size, other content
rm "$main/gone.txt"
find . -path ./.git -prune -o -type f -exec touch -t 202001010000 {} +

cd "$T/new tree"

# --- without target/ nothing happens
touch "$T/mark"
before=$(mtime same.txt)
out=$("$script" 2>&1)
check "without target/ it says so" grep -q "no target/" <<<"$out"
check "and changes nothing" test "$(mtime same.txt)" = "$before"

# --- in the main worktree nothing happens
mkdir "$main/target"
before=$(snapshot)
out=$(cd "$main" && "$script" 2>&1)
check "in the main worktree it says so" grep -q "main worktree" <<<"$out"
check "and changes nothing there" test "$(snapshot)" = "$before"

# --- in a new worktree
mkdir target
sleep 1
touch "$T/mark"
before=$(snapshot)
started=$SECONDS
out=$("$script" 2>&1)
status=$?
took=$((SECONDS - started))
echo "     $out"
check "it succeeds" test $status = 0
check "3000 files take a few seconds" test $took -le 5
check "an identical file gets main's date" kept same.txt
check "also with spaces in its name" kept "sub dir/with space.txt"
check "a file that differs keeps a new date" fresh changed.txt
check "a file edited in main, not committed, keeps a new date" fresh edited.txt
check "a file missing in main keeps a new date" fresh gone.txt
check "a build script keeps a new date" fresh build.rs
check "so does code that bakes in its folder" fresh paths.rs
check "code that includes a file outside its package keeps a new date" fresh crates/a/src/outside.rs
check "also when the include spans lines" fresh crates/a/src/lines.rs
check "code that includes a file of its own package does not" kept crates/a/src/inside.rs
check "the included file itself gets main's date" kept shared/x.json
check "it prints one line with the counts" test "$out" = \
  "keep-dates: 3007 files got the main worktree's date; 3 differ or are missing there, and 4 name folders outside their package: these keep a new date"
check "the main worktree is not touched" test "$(snapshot)" = "$before"

# --- a date that is already old in the new tree, on a file that differs, becomes new
touch -t 201901010000 changed.txt
touch "$T/mark"
"$script" >/dev/null 2>&1
check "a differing file never stays older than the copied target/" fresh changed.txt

# --- once this worktree has built something, its own dates count: nothing is changed
mkdir -p target/aarch64-linux-android/debug/.fingerprint/unit
sleep 1
echo built >target/aarch64-linux-android/debug/.fingerprint/unit/dep-lib
touch same.txt
before=$(mtime same.txt)
out=$("$script" 2>&1)
check "after a build here it says so" grep -q "was built here" <<<"$out"
check "and dates nothing back" test "$(mtime same.txt)" = "$before"

exit $failed
