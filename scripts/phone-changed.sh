#!/usr/bin/env bash
# Says whether the Android app must be built again after the changes between two commits.
#   scripts/phone-changed.sh <from-ref> [<to-ref>]     prints "yes: <reason>" or "no"
# Exits 0 with an answer and 2 on any error. When in doubt it says yes: only what is known not
# to be part of the phone app is left out.
set -uo pipefail

die() {
  echo "phone-changed: $*" >&2
  exit 2
}
yes() {
  echo "yes: $*"
  exit 0
}

[ $# -ge 1 ] && [ $# -le 2 ] || die "usage: phone-changed.sh <from-ref> [<to-ref>]"
root=$(git rev-parse --show-toplevel) || die "not in a git repository"
cd "$root" || die "cannot enter $root"
root=$(pwd -P)
from=$(git rev-parse --verify --quiet "$1^{commit}") || die "unknown ref: $1"
to=$(git rev-parse --verify --quiet "${2:-HEAD}^{commit}") || die "unknown ref: ${2:-HEAD}"

# The workspace's own crates in the phone app, as folders relative to the root.
tree=$(cargo tree --offline --locked --target aarch64-linux-android -p mnemora-app \
  -e normal,build --prefix none) || die "cargo tree failed"
crates=$(printf '%s\n' "$tree" | sed -E 's/ \(\*\)$//' | sed -nE 's/.*\((\/.*)\)$/\1/p' | sort -u)
printf '%s\n' "$crates" | grep -qx "$root/src-tauri" || die "cargo tree does not name the phone app"

changed=$(git -c core.quotepath=off diff --name-only --no-renames "$from" "$to") || die "git diff failed"

# A file of a commit without the lines that only hold our own version.
without_version() { # <commit> <path>
  local text
  text=$(git show "$1:$2" 2>/dev/null) || return 1
  case "$2" in
    *.json) printf '%s\n' "$text" | grep -vE '^  "version": "[^"]*",?$' ;;
    Cargo.toml)
      # Comments go too: the fixed version's own comment is not a change to the app.
      printf '%s\n' "$text" | awk '/^\[/ { own = ($0 == "[workspace.package]") }
        !(own && /^(version = |#)/)'
      ;;
    Cargo.lock)
      # Our own crates are the packages with no source.
      printf '%s\n' "$text" | awk '
        function flush() {
          if (block != "") {
            if (!registry) gsub(/\nversion = "[^"]*"/, "", block)
            print block
          }
          block = ""; registry = 0
        }
        /^\[\[/ { flush() }
        /^source = / { registry = 1 }
        { block = block "\n" $0 }
        END { flush() }'
      ;;
  esac
}

only_version() { # <path>
  local before after
  before=$(without_version "$from" "$1") || return 1
  after=$(without_version "$to" "$1") || return 1
  [ "$before" = "$after" ]
}

while IFS= read -r file; do
  [ -n "$file" ] || continue
  case "$file" in
    src-tauri/tauri.conf.json | package.json | Cargo.toml | Cargo.lock)
      only_version "$file" || yes "$file changed"
      ;;
    # Tests, documents and the settings of tools that build nothing.
    src/*.test.ts) ;;
    src-tauri/gen/android/app/src/test/* | src-tauri/gen/android/app/src/androidTest/*) ;;
    docs/* | codewiki-docs/* | README.md | CLAUDE.md | GLOSSARY.md) ;;
    .gitignore | .worktreeinclude | .config/* | biome.json | clippy.toml | rustfmt.toml) ;;
    # Scripts the Android build does not use. Any other script, a new one too, counts.
    scripts/tests/* | scripts/release.sh | scripts/phone-changed.sh) ;;
    scripts/trim.py | scripts/verify.sh | scripts/run_rust_tests.py | scripts/keep-dates.sh) ;;
    scripts/dev.mjs | scripts/dev/* | scripts/check-colors.sh | scripts/make-icons.sh) ;;
    scripts/setup-android.sh | scripts/setup-signing.sh) ;;
    crates/*)
      while IFS= read -r crate; do
        dir=${crate#"$root"/}
        case "$file" in
          "$dir"/tests/*) ;;
          "$dir"/*) yes "$file changed, in a crate of the phone app" ;;
        esac
      done <<<"$crates"
      ;;
    *) yes "$file changed" ;;
  esac
done <<<"$changed"

echo "no"
