#!/usr/bin/env bash
# Tests of scripts/phone-changed.sh at its command line, in temporary repositories with a stub cargo.
set -uo pipefail

SCRIPT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/phone-changed.sh"
TMP="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$TMP"' EXIT
export HOME="$TMP/home" GIT_CONFIG_NOSYSTEM=1
mkdir -p "$HOME" "$TMP/bin"
export PATH="$TMP/bin:$PATH"
git config --global user.name Tester
git config --global user.email tester@example.invalid
git config --global init.defaultBranch main

# The phone app holds mnemora-app and mnemora-core; mnemora-desk is an invented crate it lacks.
cat >"$TMP/bin/cargo" <<'EOF'
#!/bin/sh
[ -f "$PWD/.cargo-fails" ] && exit 101
echo "mnemora-app v0.0.0 ($PWD/src-tauri)"
echo "serde v1.0.0"
echo "mnemora-core v0.0.0 ($PWD/crates/core)"
echo "mnemora-core v0.0.0 ($PWD/crates/core) (*)"
EOF
chmod +x "$TMP/bin/cargo"

put() { mkdir -p "$(dirname "$1")" && printf '%s\n' "$2" >"$1"; }

lock() { # <our version> <third-party version>
  cat <<EOF
[[package]]
name = "serde"
version = "$2"
source = "registry+https://example.invalid/index"

[[package]]
name = "mnemora-app"
version = "$1"

[[package]]
name = "mnemora-core"
version = "$1"
EOF
}
conf() { printf '{\n  "productName": "Mnemora",\n  "version": "%s",\n  "identifier": "%s"\n}\n' "$1" "$2"; }
toml() { printf '[workspace]\nmembers = []\n\n[workspace.package]\n%sversion = "%s"\nedition = "2024"\n\n[workspace.dependencies]\nserde = { version = "%s" }\n' "${3:-}" "$1" "$2"; }

REPO="$TMP/repo"
git init -q "$REPO"
cd "$REPO" || exit 1
toml 1.0.0 1.0 >Cargo.toml
lock 1.0.0 1.0.0 >Cargo.lock
mkdir -p src-tauri
conf 1.0.0 a >src-tauri/tauri.conf.json
conf 1.0.0 a >package.json
put src/app.ts a
put crates/core/src/lib.rs a
put crates/desk/src/lib.rs a
put Makefile a
git add -A && git commit -qm base && git tag base

FAILED=0
COUNT=0
# check <name> <wanted output, as a pattern> <wanted status> [command that changes the repo]
check() {
  local name=$1 want=$2 status=$3 out got
  shift 3
  git reset -q --hard base && git clean -qfd
  "$@"
  git add -A && git commit -qm "$name" --allow-empty
  out=$("$SCRIPT" base 2>/dev/null)
  got=$?
  COUNT=$((COUNT + 1))
  # shellcheck disable=SC2254
  case "$out" in
    $want) [ "$got" = "$status" ] && return 0 ;;
  esac
  echo "FAIL $name: status $got, output: $out"
  FAILED=$((FAILED + 1))
}

versions() { toml 1.0.1 1.0 >Cargo.toml; lock 1.0.1 1.0.0 >Cargo.lock; conf 1.0.1 a >src-tauri/tauri.conf.json; conf 1.0.1 a >package.json; }
desk_fix() { versions; put crates/desk/src/lib.rs b; put docs/x.md b; }
# The one time the crates' version is fixed at 0.0.0, with a comment that says why.
fixed() { toml 0.0.0 1.0 $'# Never bumped.\n' >Cargo.toml; lock 0.0.0 1.0.0 >Cargo.lock; }

check "nothing changed" "no" 0 true
check "only our version" "no" 0 versions
check "the crates' version fixed" "no" 0 fixed
check "a crate the phone app lacks, with a version bump" "no" 0 desk_fix
check "interface" "yes: *src/app.ts*" 0 put src/app.ts b
check "interface test" "no" 0 put src/app.test.ts b
check "a public file" "yes: *" 0 put public/icon.svg b
check "the page" "yes: *index.html*" 0 put index.html b
check "interface configuration" "yes: *vite.config.ts*" 0 put vite.config.ts b
check "interface dependencies" "yes: *pnpm-lock.yaml*" 0 put pnpm-lock.yaml b
check "an unknown file" "yes: *svelte.config.js*" 0 put svelte.config.js b
check "src-tauri" "yes: *src-tauri*" 0 put src-tauri/src/lib.rs b
check "the widget" "yes: *Widget.kt*" 0 put src-tauri/gen/android/app/src/main/java/Widget.kt b
check "widget tests" "no" 0 put src-tauri/gen/android/app/src/test/java/WidgetTest.kt b
check "configuration besides the version" "yes: *tauri.conf.json*" 0 eval 'conf 1.0.1 b >src-tauri/tauri.conf.json'
check "package.json besides the version" "yes: *package.json*" 0 eval 'conf 1.0.1 b >package.json'
check "a dependency in Cargo.toml" "yes: *Cargo.toml*" 0 eval 'toml 1.0.1 2.0 >Cargo.toml'
check "a third-party version in Cargo.lock" "yes: *Cargo.lock*" 0 eval 'lock 1.0.1 1.0.1 >Cargo.lock'
check "toolchain" "yes: *" 0 put rust-toolchain.toml b
check "cargo configuration" "yes: *" 0 put .cargo/config.toml b
check "Makefile" "yes: *Makefile*" 0 put Makefile b
check "a build script" "yes: *" 0 put scripts/with-env.sh b
check "the signing script" "yes: *" 0 put scripts/signing-env.sh b
check "an unknown script" "yes: *" 0 put scripts/new-step.sh b
check "scripts and documents the build does not use" "no" 0 eval 'put scripts/release.sh b; put scripts/trim.py b; put scripts/verify.sh b; put scripts/tests/a.sh b; put scripts/dev/menu.mjs b; put README.md b; put .config/wt.toml b'
check "a phone crate" "yes: *crates/core*" 0 put crates/core/src/lib.rs b
check "a phone crate's tests" "no" 0 put crates/core/tests/a.rs b
check "a deleted file of a phone crate" "yes: *" 0 rm crates/core/src/lib.rs
check "cargo cannot say" "" 2 eval 'put crates/core/src/lib.rs b; put .cargo-fails x'

COUNT=$((COUNT + 3))
"$SCRIPT" no-such-ref >/dev/null 2>&1
[ $? = 2 ] || { echo "FAIL an unknown ref"; FAILED=$((FAILED + 1)); }
"$SCRIPT" >/dev/null 2>&1
[ $? = 2 ] || { echo "FAIL no argument"; FAILED=$((FAILED + 1)); }
git reset -q --hard base && git clean -qfd
put src/app.ts b && git commit -qam later && git tag later && git reset -q --hard base
[ "$("$SCRIPT" base later)" = "yes: src/app.ts changed" ] || { echo "FAIL a given to-ref"; FAILED=$((FAILED + 1)); }

echo "phone-changed: $COUNT tests, $FAILED failed"
[ "$FAILED" = 0 ]
