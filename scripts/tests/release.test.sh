#!/usr/bin/env bash
# Tests of scripts/release.sh at its command line. Everything it could touch is invented and in a
# temporary folder: the repository and its origin, HOME, the installed app, its data, the backups,
# and stubs of gh, make, adb, codesign, apksigner, osascript, open, pgrep, lsof, hdiutil,
# df, ditto, cargo and signing-env.sh. The adb stub is only there to see that it is never called.
# The real scripts/with-env.sh runs the stub cargo, with a lock of its own.
set -uo pipefail

SCRIPTS="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(cd "$(mktemp -d)" && pwd -P)"
trap 'pkill -f "$TMP/lingering" 2>/dev/null; rm -rf "$TMP"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$TMP/gitconfig"
git config --global user.name Tester
git config --global user.email tester@example.invalid
git config --global init.defaultBranch main

BIN="$TMP/bin"
mkdir -p "$BIN"
export PATH="$BIN:$PATH" TOOLS="$TMP"
unset DRY_RUN PHONE ANDROID_HOME MAKEFLAGS MAKELEVEL CI HEAVY_STEP_HELD

stub() { # <name>, the script on standard input
  { echo '#!/bin/bash'; cat; } >"$BIN/$1"
  chmod +x "$BIN/$1"
}

stub gh <<'EOF'
# Releases are folders of $STUB/releases; $STUB/latest names the last one.
echo "gh $*" >>"$STUB/calls"
[ "$1" = release ] || exit 2
cmd=$2
shift 2
tag=""
case "${1:-}" in v*) tag=$1; shift ;; esac
dir="$STUB/releases/${tag:-$(cat "$STUB/latest")}"
case $cmd in
  view)
    [ -d "$dir" ] || { echo "release not found" >&2; exit 1; }
    /usr/bin/python3 -I - "$dir" <<'PY'
import hashlib, json, os, sys
d = sys.argv[1]
assets = [{"name": n, "size": os.path.getsize(os.path.join(d, n)), "digest": "sha256:" + hashlib.sha256(open(os.path.join(d, n), "rb").read()).hexdigest()}
          for n in sorted(os.listdir(d))]
print(json.dumps({"tagName": os.path.basename(d), "assets": assets, "isDraft": False}))
PY
    ;;
  download)
    while [ $# -gt 0 ]; do
      case $1 in --pattern) name=$2; shift ;; --dir) into=$2; shift ;; esac
      shift
    done
    cp "$dir/$name" "$into/"
    ;;
  create | upload)
    [ -f "$STUB/gh-$cmd-fails" ] && exit 1
    mkdir -p "$dir"
    while [ $# -gt 0 ]; do
      case $1 in
        --title | --notes-file) shift ;;
        --clobber) ;;
        *)
          # An upload that breaks off leaves a part of the first file behind.
          if [ -f "$STUB/gh-breaks-off" ]; then
            head -c 2 "$1" >"$dir/$(basename "$1")"
            echo "$tag" >"$STUB/latest"
            exit 1
          fi
          cp "$1" "$dir/"
          ;;
      esac
      shift
    done
    echo "$tag" >"$STUB/latest"
    ;;
esac
EOF

stub make <<'EOF'
echo "make $* CI=${CI:-}" >>"$STUB/calls"
[ -f "$STUB/make-fails" ] && { echo "error: could not compile"; exit 1; }
# Something that outlives the release must not keep its lock.
[ -f "$STUB/linger" ] && { "$TOOLS/lingering" >/dev/null 2>&1 & }
version=$(sed -n 's/.*"version": "\(.*\)".*/\1/p' src-tauri/tauri.conf.json)
# What another session does to the folder or the installed app while a build runs.
[ -f "$STUB/$1-moves-head" ] && git commit -q --allow-empty -m "another session"
[ -f "$STUB/$1-changes-a-file" ] && echo other >>src/app.ts
[ -f "$STUB/$1-changes-a-document" ] && echo other >>codewiki-docs/tree.json
[ -f "$STUB/$1-installs-another" ] && echo "another build" >"$MNEMORA_APP/Contents/MacOS/mnemora-app"
[ "$1" = build ] || exit 2
"$TOOLS/app" target/release/bundle/macos/Mnemora.app "$version"
mkdir -p target/release/bundle/dmg
echo "    Bundling Mnemora_${version}_aarch64.dmg"
if [ "${CI:-}" != true ]; then
  [ -f "$STUB/no-finder" ] && { echo "error running bundle_dmg.sh"; exit 1; }
  # Finder's permission question: nothing happens until somebody answers.
  [ -f "$STUB/finder-asks" ] && "$TOOLS/lingering"
fi
echo "dmg $version" >"target/release/bundle/dmg/Mnemora_${version}_aarch64.dmg"
EOF

stub codesign <<'EOF'
if [ "$1" = -dvv ]; then
  echo "Authority=$(cat "$STUB/authority")" >&2
else
  [ -f "${@: -1}/Contents/MacOS/mnemora-app" ]
fi
EOF
stub hdiutil <<'EOF'
echo "hdiutil $*" >>"$STUB/calls"
[ "$1" = attach ] || { rm -rf "${@: -1}"/Mnemora.app; exit 0; }
while [ $# -gt 1 ]; do
  [ "$1" = -mountpoint ] && at=$2
  shift
done
"$TOOLS/app" "$at/Mnemora.app" "$(awk '{ print $2 }' "$1")"
EOF
stub lsof <<'EOF'
[ -f "$STUB/db-users" ] && cat "$STUB/db-users"
EOF
stub apksigner <<'EOF'
echo "Signer #1 certificate SHA-256 digest: $(head -n 1 "${@: -1}")"
EOF
stub adb <<'EOF'
echo "adb $*" >>"$STUB/calls"
EOF
stub pgrep <<'EOF'
[ "$1" = -P ] && exec /usr/bin/pgrep "$@"
[ -f "$STUB/running" ] && echo 100
EOF
stub osascript <<'EOF'
echo "osascript quit" >>"$STUB/calls"
[ -f "$STUB/wont-quit" ] || rm -f "$STUB/running"
# An app that has quit holds no database.
[ -f "$STUB/running" ] || { grep -qx 100 "$STUB/db-users" 2>/dev/null && rm "$STUB/db-users"; }
# A development build started, or a commit made, while the app was quitting.
[ -f "$STUB/quit-starts-dev" ] && echo 4242 >"$STUB/db-users"
[ -f "$STUB/quit-moves-head" ] && git commit -q --allow-empty -m "another session"
exit 0
EOF
stub open <<'EOF'
echo "open $*" >>"$STUB/calls"
touch "$STUB/running"
EOF
stub ditto <<'EOF'
echo "ditto $*" >>"$STUB/calls"
[ -f "$STUB/no-clone" ] && [ "$1" = --clone ] && exit 1
[ -f "$STUB/copy-fails" ] && [ "$2" = "$MNEMORA_APP" ] && { mkdir -p "$2"; exit 1; }
exec /usr/bin/ditto "$@"
EOF
stub df <<'EOF'
printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/x 1 1 %s 1%% /\n' "$(cat "$STUB/free")"
EOF
stub cargo <<'EOF'
if [ "$1" = tree ]; then
  echo "mnemora-app v0.0.0 ($PWD/src-tauri)"
  exit
fi
echo "cargo $*" >>"$STUB/calls"
# A pull while the release runs: the script on disk gets other lines.
[ "$1" = test ] && [ -f "$STUB/pull-changes-the-script" ] && echo 'echo RAN-THE-NEW-LINES; exit 3' >>scripts/release.sh
if [ "$1" = tauri ]; then
  [ -f "$STUB/android-fails" ] && exit 1
  [ -n "${MNEMORA_KEYSTORE_PASSWORD:-}" ] || { echo "Release signing is not set up" >&2; exit 1; }
  [ -f "$STUB/android-moves-head" ] && git commit -q --allow-empty -m "another session"
  [ -f "$STUB/android-changes-a-file" ] && echo other >>src/app.ts
  [ -f "$STUB/android-installs-another" ] && echo "another build" >"$MNEMORA_APP/Contents/MacOS/mnemora-app"
  into=src-tauri/gen/android/app/build/outputs/apk/universal/release
  mkdir -p "$into"
  version=$(sed -n 's/.*"version": "\(.*\)".*/\1/p' src-tauri/tauri.conf.json)
  printf '%s\n%s\n' "$(cat "$STUB/certificate")" "$version" >"$into/app-universal-release.apk"
  exit
fi
echo "invented cargo output"
[ ! -f "$STUB/cargo-fails" ]
EOF

# An invented app of a version.
cat >"$TMP/app" <<'EOF'
#!/bin/bash
mkdir -p "$1/Contents/MacOS"
echo "program $2" >"$1/Contents/MacOS/mnemora-app"
printf '<?xml version="1.0" encoding="UTF-8"?>\n<plist version="1.0"><dict><key>CFBundleExecutable</key><string>mnemora-app</string><key>CFBundleShortVersionString</key><string>%s</string></dict></plist>\n' "$2" >"$1/Contents/Info.plist"
EOF
printf '#!/bin/bash\nsleep 20\n' >"$TMP/lingering"
chmod +x "$TMP/app" "$TMP/lingering"

versions() { # <tauri.conf.json> <package.json>
  printf '{\n  "version": "%s"\n}\n' "$1" >src-tauri/tauri.conf.json
  printf '{\n  "version": "%s"\n}\n' "$2" >package.json
}
commit() { git add -A && git commit -qm "$1" && git push -q origin main; }

# One world for all tests, built once and copied back before each.
# Files written long ago are not work: everything starts old.
age() { find "$@" -exec touch -t 202001010000 {} +; }

# A change to the database that does not look like one the app is making now.
db() { # <statements>
  sqlite3 "$MNEMORA_SUPPORT/data/mnemora.db" "$1"
  age "$MNEMORA_SUPPORT/data"
}

make_world() {
  local w="$TMP/world"
  export STUB="$w/stub"
  mkdir -p "$w/stub/releases/v1.0.0" "$w/home/.mnemora" "$w/support/data" "$w/support/config"
  git init -q --bare "$w/origin.git"
  git clone -q "$w/origin.git" "$w/repo" 2>/dev/null
  cd "$w/repo" || exit 1
  mkdir -p scripts src-tauri/gen/android src crates public
  cp "$SCRIPTS/release.sh" "$SCRIPTS/phone-changed.sh" "$SCRIPTS/with-env.sh" scripts/
  printf '#!/bin/sh\n[ -f "$STUB/no-password" ] || echo "export MNEMORA_KEYSTORE_PASSWORD=invented"\n' >scripts/signing-env.sh
  chmod +x scripts/signing-env.sh
  printf 'target/\n.env.local\nkeystore.properties\nsrc-tauri/gen/android/app/build/\n' >.gitignore
  echo "# invented" >.env.local
  echo "keyAlias=invented" >src-tauri/gen/android/keystore.properties
  echo a >src/app.ts
  mkdir -p docs codewiki-docs
  echo a >docs/notes.md
  echo a >codewiki-docs/tree.json
  versions 1.0.0 1.0.0
  git add -A && git commit -qm one && git tag -a v1.0.0 -m "Mnemora 1.0.0" && git push -q origin main v1.0.0
  versions 1.0.1 1.0.1
  echo b >src/app.ts
  commit two
  echo "Fixes: an invented one." >"$w/notes.md"
  echo v1.0.0 >"$w/stub/latest"
  printf 'CERT\n1.0.0\n' >"$w/stub/releases/v1.0.0/Mnemora-1.0.0-android.apk"
  echo "dmg 1.0.0" >"$w/stub/releases/v1.0.0/Mnemora-1.0.0-macos-aarch64.dmg"
  echo CERT >"$w/stub/certificate"
  echo "Mnemora Dev" >"$w/stub/authority"
  echo 99999999 >"$w/stub/free"
  "$TMP/app" "$w/Mnemora.app" 1.0.0
  echo "invented key" >"$w/home/.mnemora/release.keystore"
  echo "invented" >"$w/support/config/settings.json"
  sqlite3 "$w/support/data/mnemora.db" "
    CREATE TABLE ai_entries (id TEXT PRIMARY KEY, parent_id TEXT, kind TEXT, payload TEXT, created_at INTEGER);
    INSERT INTO ai_entries VALUES
      ('q', NULL, 'user', '{}', 4000000000000),
      ('a', 'q', 'assistant', '{\"calls\":[]}', 4000000000000),
      ('m', 'a', 'model_change', '{}', 4000000000000),
      ('old', NULL, 'user', '{}', 1000);
    CREATE TABLE ai_reflection_backlog (kind TEXT, state TEXT);
    INSERT INTO ai_reflection_backlog VALUES ('day', 'waiting'), ('week', 'failed')"
  age "$w/support"
  cd "$TMP" || exit 1
  mv "$w" "$TMP/pristine"
}

fresh() { # <number>: a copy of the world of its own
  W="$TMP/world-$1"
  cd "$TMP" || exit 1
  cp -Rp "$TMP/pristine" "$W"
  cd "$W/repo" || exit 1
  git remote set-url origin "$W/origin.git"
  export STUB="$W/stub" HOME="$W/home" MNEMORA_APP="$W/Mnemora.app" MNEMORA_SUPPORT="$W/support"
  export MNEMORA_BACKUPS="$W/home/.mnemora" MNEMORA_WAIT_SECONDS=0 MNEMORA_POLL_SECONDS=0 MNEMORA_QUIT_SECONDS=0
  export HEAVY_STEP_LOCK="$W/heavy.lock"
  unset DRY_RUN PHONE
}

NAME=""
OUT=""
STATUS=0
release() {
  OUT=$(./scripts/release.sh "$W/notes.md" 2>&1)
  STATUS=$?
}
fail() {
  echo "FAIL $NAME: $1"
  printf '%s\n' "$OUT" | sed 's/^/    /' | tail -n 15
}
passes() { [ "$STATUS" = 0 ] || fail "status $STATUS, wanted success"; }
fails() { [ "$STATUS" != 0 ] || fail "succeeded, wanted a failure"; }
says() { case "$OUT" in *"$1"*) ;; *) fail "does not say: $1" ;; esac; }
called() { grep -q -- "$1" "$STUB/calls" 2>/dev/null || fail "not called: $1"; }
not_called() { ! grep -q -- "$1" "$STUB/calls" 2>/dev/null || fail "called: $1"; }
installed() {
  local found
  found=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$MNEMORA_APP/Contents/Info.plist")
  [ "$found" = "$1" ] || fail "installed $found, wanted $1"
}
program() { cat "$MNEMORA_APP/Contents/MacOS/mnemora-app"; }
sum() { shasum -a 256 "$1" | awk '{ print $1 }'; }
# A question asked just now that has no answer.
ASKING="INSERT INTO ai_entries VALUES ('now', NULL, 'user', '{}', CAST(strftime('%s','now') AS INTEGER) * 1000)"
# A release that was published while work was running.
published_only() {
  touch "$STUB/running"
  db "$ASKING"
  release
  passes
  says "NOT INSTALLED"
  rm "$STUB/running"
  : >"$STUB/calls"
}
published() { [ -f "$STUB/releases/v1.0.1/$1" ] || fail "not published: $1"; }
untouched() {
  installed 1.0.0
  not_called "release create"
  [ -z "$(git ls-remote --tags origin v1.0.1)" ] || fail "a tag was pushed"
  [ -z "$(git tag -l v1.0.1)" ] || fail "a tag was made"
}
warmed() {
  called "cargo test --workspace --no-run"
  called "cargo clippy --workspace --all-targets -- -D warnings"
}
# A release whose changes leave the phone app as it was.
phone_unchanged() {
  git revert --no-edit HEAD >/dev/null
  versions 1.0.1 1.0.1
  commit bump
}
refused() { # <what it says>
  release
  fails
  says "$1"
  not_called "^make"
  not_called "release create"
}

# Running work: published, not installed.
busy() {
  touch "$STUB/running"
  release
  passes
  says "NOT INSTALLED, because work was still running"
  installed 1.0.0
  not_called "osascript"
  published Mnemora-1.0.1-macos-aarch64.dmg
  warmed
}

case_1() { # help
  NAME="help"
  OUT=$(./scripts/release.sh --help 2>&1)
  STATUS=$?
  passes
  says "make release NOTES="
}

case_2() { # refuses an empty notes file
  NAME="refuses an empty notes file"
  : >"$W/notes.md"
  refused "notes file"
}

case_3() { # refuses a worktree
  NAME="refuses a worktree"
  git worktree add -q "$W/other" -b other 2>/dev/null
  cd "$W/other" || exit 1
  refused "worktree"
}

case_4() { # refuses another branch
  NAME="refuses another branch"
  git checkout -qb other
  refused "not on branch main"
}

case_5() { # refuses changed tracked files, not untracked ones
  NAME="refuses changed tracked files, not untracked ones"
  echo x >untracked
  echo c >src/app.ts
  refused "tracked files are changed"
}

case_6() { # refuses a HEAD that is not origin/main
  NAME="refuses a HEAD that is not origin/main"
  git commit -q --allow-empty -m local
  refused "not origin/main"
}

case_7() { # refuses differing versions
  NAME="refuses differing versions"
  versions 1.0.1 1.0.2
  commit differ
  refused "version differs"
}

case_8() { # refuses a version that is not newer
  NAME="refuses a version that is not newer"
  versions 1.0.0 1.0.0
  commit back
  refused "not newer"
}

case_9() { # refuses a tag that is here
  NAME="refuses a tag that is here"
  git tag v1.0.1
  refused "already exists here"
}

case_10() { # refuses a tag that is on GitHub
  NAME="refuses a tag that is on GitHub"
  git tag v1.0.1 && git push -q origin v1.0.1 && git tag -d v1.0.1 >/dev/null
  git config remote.origin.tagOpt --no-tags
  git config fetch.pruneTags false
  release
  fails
  says "tag v1.0.1 already exists"
  not_called "^make"
}

case_11() { # refuses another installed version
  NAME="refuses another installed version"
  "$TMP/app" "$MNEMORA_APP" 0.9.0
  refused "Another session"
}

case_12() { # refuses a second release at the same time
  NAME="refuses a second release at the same time"
  mkdir -p "$MNEMORA_BACKUPS"
  exec 8>>"$MNEMORA_BACKUPS/release.lock"
  /usr/bin/lockf -s -t 0 8
  refused "another release is running"
  exec 8>&-
}

case_13() { # warns when the disk is nearly full; DRY_RUN stops before installing
  NAME="warns when the disk is nearly full; DRY_RUN stops before installing"
  echo 1000 >"$STUB/free"
  export DRY_RUN=1
  release
  passes
  says "WARNING: only"
  says "nothing was installed, tagged or published"
  untouched
  not_called "cargo test"
  [ -f target/release-out/1.0.1/Mnemora-1.0.1-macos-aarch64.dmg ] || fail "no disk image kept"
  [ -f target/release-out/1.0.1/Mnemora-1.0.1-android.apk ] || fail "no APK kept"
  unset DRY_RUN
  : >"$STUB/calls"
  release
  passes
  not_called "^make"
  not_called "cargo tauri"
  installed 1.0.1
}

case_14() { # a whole release
  NAME="a whole release"
  touch "$STUB/running" "$STUB/linger"
  release
  passes
  called "make build CI=$"
  called "cargo tauri android build --target aarch64 --apk"
  called "osascript quit"
  called "open $MNEMORA_APP"
  installed 1.0.1
  published Mnemora-1.0.1-macos-aarch64.dmg
  published Mnemora-1.0.1-android.apk
  not_called "^adb"
  says "Phone: nothing is installed"
  case "$OUT" in *"no Finder layout"*) fail "says the image has no layout" ;; esac
  [ "$(git cat-file -t v1.0.1)" = tag ] || fail "the tag is not annotated"
  [ -n "$(git ls-remote --tags origin v1.0.1)" ] || fail "the tag was not pushed"
  [ -f "$MNEMORA_BACKUPS/before-1.0.1/data/config/settings.json" ] || fail "the data was not backed up"
  [ -f "$MNEMORA_BACKUPS/before-1.0.1/data/data/mnemora.db" ] || fail "the database was not backed up"
  [ -d "$MNEMORA_BACKUPS/before-1.0.1/Mnemora.app" ] || fail "the old app was not backed up"
  [ "$(stat -f %Lp "$MNEMORA_BACKUPS/before-1.0.1")" = 700 ] || fail "the backup is not owner-only"
  [ "$(cat "$MNEMORA_BACKUPS/release.keystore")" = "invented key" ] || fail "the signing key was touched"
  says "Backups"
  says "total:"
  called "ditto --clone $MNEMORA_SUPPORT "
  called "ditto --clone $MNEMORA_APP "
  echo "written since" >>"$MNEMORA_SUPPORT/config/settings.json"
  [ "$(cat "$MNEMORA_BACKUPS/before-1.0.1/data/config/settings.json")" = invented ] || fail "the backup changed with the original"
  warmed
  says "The release is done"
  case "${OUT##*total:}" in *"The release is done"*) ;; *) fail "warmed before the summary" ;; esac
  grep -q "invented cargo output" target/release-out/1.0.1/warm.log || fail "no log"
  /usr/bin/lockf -s -t 0 "$MNEMORA_BACKUPS/release.lock" true || fail "a child still holds the lock"
  pkill -f "$TMP/lingering"
  release
  fails
  says "already released"
}

case_15() { # the phone app is not built when nothing in it changed
  NAME="the phone app is not built when nothing in it changed"
  phone_unchanged
  rm .env.local src-tauri/gen/android/keystore.properties
  release
  passes
  says "Changed since the phone app 1.0.0? no"
  not_called "cargo tauri"
  not_called "^adb"
  installed 1.0.1
  published Mnemora-1.0.0-android.apk
  [ ! -f "$STUB/releases/v1.0.1/Mnemora-1.0.1-android.apk" ] || fail "an APK of 1.0.1 was published"
}

case_16() { # PHONE=1 builds it anyway
  NAME="PHONE=1 builds it anyway"
  git revert --no-edit HEAD >/dev/null
  versions 1.0.1 1.0.1
  commit bump
  export PHONE=1 DRY_RUN=1
  release
  passes
  called "cargo tauri android build --target aarch64 --apk"
}

case_17() { # an APK signed by another certificate stops it
  NAME="an APK signed by another certificate stops it"
  echo OTHER >"$STUB/certificate"
  release
  fails
  says "certificate differs"
  untouched
}

case_18() { # an app not signed by Mnemora Dev stops it
  NAME="an app not signed by Mnemora Dev stops it"
  echo Someone >"$STUB/authority"
  release
  fails
  says "not signed by Mnemora Dev"
  untouched
}

case_19() { # a failed build, then a second run
  NAME="a failed build, then a second run"
  touch "$STUB/make-fails"
  release
  fails
  says "FAILED in step 'build'"
  untouched
  rm "$W/stub/make-fails"
  release
  passes
  installed 1.0.1
  published Mnemora-1.0.1-macos-aarch64.dmg
}

case_20() { # waits for an AI question being answered
  NAME="waits for an AI question being answered"
  db "$ASKING"
  busy
  says "AI questions being answered: 1"
}

case_21() { # waits for an AI Run between its Tool calls
  NAME="waits for an AI Run between its Tool calls"
  db "INSERT INTO ai_entries VALUES ('s', 'm', 'assistant', '{\"calls\":[{\"id\":\"1\"}]}',
    CAST(strftime('%s','now') AS INTEGER) * 1000)"
  busy
}

case_22() { # waits for a Reflection being made; the next run installs
  NAME="waits for a Reflection being made; the next run installs"
  db "INSERT INTO ai_reflection_backlog VALUES ('month', 'making')"
  busy
  db "DELETE FROM ai_reflection_backlog"
  : >"$STUB/calls"
  release
  passes
  installed 1.0.1
  not_called "^make"
  not_called "release create"
}

case_23() { # an unreadable database is work; the next release accepts the app left behind
  NAME="an unreadable database is work; the next release accepts the app left behind"
  touch "$STUB/running"
  echo garbage >"$MNEMORA_SUPPORT/data/mnemora.db"
  age "$MNEMORA_SUPPORT/data"
  release
  passes
  says "NOT INSTALLED"
  versions 1.0.2 1.0.2
  commit next
  rm "$W/stub/running"
  release
  passes
  says "published while the app was in use"
  installed 1.0.2
}

case_24() { # an app that does not quit is left alone
  NAME="an app that does not quit is left alone"
  touch "$STUB/running" "$STUB/wont-quit"
  release
  passes
  says "NOT INSTALLED, because the app did not quit"
  installed 1.0.0
  published Mnemora-1.0.1-macos-aarch64.dmg
}

case_25() { # a failed copy puts the old app back; a second run finishes
  NAME="a failed copy puts the old app back; a second run finishes"
  touch "$STUB/running" "$STUB/copy-fails"
  release
  fails
  says "the old one is put back"
  installed 1.0.0
  [ ! -e "$MNEMORA_APP.before-update" ] || fail "the old app was left aside"
  [ -f "$STUB/running" ] || fail "the old app was not opened again"
  not_called "release create"
  rm "$W/stub/copy-fails"
  release
  passes
  installed 1.0.1
  published Mnemora-1.0.1-macos-aarch64.dmg
  [ -d "$MNEMORA_BACKUPS/before-1.0.1" ] && [ -d "$MNEMORA_BACKUPS/before-1.0.1-2" ] || fail "an older backup was replaced"
}

case_26() { # the phone app cannot be signed: stops before anything is built
  NAME="the phone app cannot be signed: stops before anything is built"
  rm src-tauri/gen/android/keystore.properties
  refused "keystore.properties is missing"
  echo "keyAlias=invented" >src-tauri/gen/android/keystore.properties
  rm .env.local
  refused ".env.local is missing"
  echo "# invented" >.env.local
  touch "$STUB/no-password"
  refused "password is not in the Keychain"
  not_called "cargo tauri"
}

case_27() { # publishing fails; a second run publishes without installing again
  NAME="publishing fails; a second run publishes without installing again"
  touch "$STUB/gh-create-fails"
  release
  fails
  says "FAILED in step 'publish'"
  installed 1.0.1
  rm "$W/stub/gh-create-fails"
  : >"$STUB/calls"
  release
  passes
  not_called "^make"
  not_called "osascript"
  published Mnemora-1.0.1-macos-aarch64.dmg
}

case_28() { # installed but unpublished, and main moved: says to bump
  NAME="installed but unpublished, and main moved: says to bump"
  touch "$STUB/gh-create-fails"
  release
  git commit -q --allow-empty -m more && git push -q origin main
  rm "$W/stub/gh-create-fails"
  release
  fails
  says "Bump the version"
  versions 1.0.2 1.0.2
  commit next
  release
  passes
  says "was never published"
  installed 1.0.2
}

case_104() { # a backup is complete when cloning is not possible
  NAME="a backup is complete when cloning is not possible"
  touch "$STUB/no-clone"
  release
  passes
  [ "$(cat "$MNEMORA_BACKUPS/before-1.0.1/data/config/settings.json")" = invented ] || fail "the data was not backed up"
  [ -f "$MNEMORA_BACKUPS/before-1.0.1/data/data/mnemora.db" ] || fail "the backup is not complete"
  [ -f "$MNEMORA_BACKUPS/before-1.0.1/Mnemora.app/Contents/Info.plist" ] || fail "the old app was not backed up"
  installed 1.0.1
}

case_105() { # a failed warm-up only warns
  NAME="a failed warm-up only warns"
  touch "$STUB/cargo-fails"
  release
  passes
  warmed
  says "WARNING: the warm-up failed"
  installed 1.0.1
}

case_200() { # an unmerged build with the same version is not overwritten
  NAME="an unmerged build with the same version is not overwritten"
  echo "unmerged" >"$MNEMORA_APP/Contents/MacOS/mnemora-app"
  refused "is not the program of"
  called "hdiutil attach -readonly -nobrowse"
  called "hdiutil detach"
  [ "$(program)" = unmerged ] || fail "the app was overwritten"
}

case_201() { # an install is recorded, and the next release compares with the record
  NAME="an install is recorded, and the next release compares with the record"
  release
  passes
  [ "$(cat "$MNEMORA_BACKUPS/installed")" = "1.0.1 $(sum "$MNEMORA_APP/Contents/MacOS/mnemora-app")" ] || fail "not recorded"
  versions 1.0.2 1.0.2
  commit next
  : >"$STUB/calls"
  release
  passes
  not_called "hdiutil"
  installed 1.0.2
}

case_202() { # an app that differs from the record stops the release
  NAME="an app that differs from the record stops the release"
  mkdir -p "$MNEMORA_BACKUPS"
  echo "1.0.0 0000" >"$MNEMORA_BACKUPS/installed"
  refused "is not the program of"
}

case_203() { # an app installed during the build is left, and said
  NAME="an app installed during the build is left, and said"
  touch "$STUB/android-installs-another"
  release
  passes
  says "NOT INSTALLED, because $MNEMORA_APP changed since the checks"
  [ "$(program)" = "another build" ] || fail "the app was overwritten"
  [ ! -f "$MNEMORA_BACKUPS/left-behind" ] || fail "recorded as left behind"
}

case_204() { # build moves-head: the result is not kept
  NAME="build moves-head: the result is not kept"
  touch "$STUB/build-moves-head"
  release
  fails
  says "during the release"
  untouched
  ! grep -q "^built_mac 1" target/release-out/1.0.1/state || fail "the build was kept as good"
}

case_205() { # android changes-a-file: the result is not kept
  NAME="android changes-a-file: the result is not kept"
  touch "$STUB/android-changes-a-file"
  release
  fails
  says "during the release"
  untouched
  ! grep -q "^built_apk 1" target/release-out/1.0.1/state || fail "the build was kept as good"
}

case_206() { # a commit made before tagging stops it
  NAME="a commit made before tagging stops it"
  touch "$STUB/running" "$STUB/quit-moves-head"
  release
  fails
  says "during the release"
  not_called "release create"
  [ -z "$(git tag -l v1.0.1)" ] || fail "a tag was made"
}

case_207() { # PHONE=1 never builds from a newer HEAD
  NAME="PHONE=1 never builds from a newer HEAD"
  phone_unchanged
  published_only
  git commit -q --allow-empty -m newer && git push -q origin main
  export PHONE=1
  release
  fails
  says "without PHONE=1"
  not_called "^make"
  not_called "release upload"
  unset PHONE
  release
  passes
  not_called "^make"
  installed 1.0.1
}

case_208() { # files that are gone are not built again from a newer HEAD
  NAME="files that are gone are not built again from a newer HEAD"
  published_only
  git commit -q --allow-empty -m newer && git push -q origin main
  rm -rf target/release-out/1.0.1/Mnemora.app
  release
  fails
  says "cannot be built again"
  not_called "^make"
}

case_209() { # a half-deleted old app is removed, not put back
  NAME="a half-deleted old app is removed, not put back"
  mkdir -p "$MNEMORA_APP.old-to-delete/Contents"
  release
  passes
  [ ! -e "$MNEMORA_APP.old-to-delete" ] || fail "not removed"
  installed 1.0.1
}

case_210() { # an old app left aside beside a whole new one is removed
  NAME="an old app left aside beside a whole new one is removed"
  "$TOOLS/app" "$MNEMORA_APP.before-update" 0.9.0
  release
  passes
  [ ! -e "$MNEMORA_APP.before-update" ] || fail "not removed"
  case "$OUT" in *"Put the old app back"*) fail "advises putting the old app back" ;; esac
  installed 1.0.1
}

case_211() { # an app that is not whole can be put back
  NAME="an app that is not whole can be put back"
  "$TOOLS/app" "$MNEMORA_APP.before-update" 1.0.0
  rm "$MNEMORA_APP/Contents/MacOS/mnemora-app"
  refused "Put the old app back"
  [ -e "$MNEMORA_APP.before-update" ] || fail "the old app was removed"
}

case_212() { # untracked files that would be built in are listed
  NAME="untracked files that would be built in are listed"
  mkdir -p src/lib crates public src-tauri design
  echo x >src/lib/private-notes.txt
  echo x >public/scratch.png
  refused "src/lib/private-notes.txt"
  says "public/scratch.png"
}

case_213() { # untracked files elsewhere are fine
  NAME="untracked files elsewhere are fine"
  mkdir -p design .commandcode docs/temp
  echo x >design/a && echo x >.commandcode/b && echo x >docs/temp/c
  release
  passes
}

case_214() { # a broken upload is replaced
  NAME="a broken upload is replaced"
  touch "$STUB/gh-breaks-off"
  release
  fails
  rm "$STUB/gh-breaks-off"
  release
  passes
  called "release upload v1.0.1 .*--clobber"
  for file in target/release-out/1.0.1/Mnemora-1.0.1-*; do
    cmp -s "$file" "$STUB/releases/v1.0.1/$(basename "$file")" || fail "wrong on GitHub: $(basename "$file")"
  done
}

case_215() { # a development build using the data is work
  NAME="a development build using the data is work"
  echo 4242 >"$STUB/db-users"
  release
  passes
  says "NOT INSTALLED, because work was still running"
  says "using the app's data"
  installed 1.0.0
  [ ! -e "$MNEMORA_BACKUPS/before-1.0.1" ] || fail "the data was backed up while in use"
}

case_216() { # the app's own use of its data is not work
  NAME="the app's own use of its data is not work"
  touch "$STUB/running"
  echo 100 >"$STUB/db-users"
  release
  passes
  installed 1.0.1
}

case_217() { # a development build started while quitting stops the install
  NAME="a development build started while quitting stops the install"
  touch "$STUB/running" "$STUB/quit-starts-dev"
  release
  passes
  says "NOT INSTALLED"
  installed 1.0.0
  [ ! -e "$MNEMORA_BACKUPS/before-1.0.1" ] || fail "the data was backed up while in use"
  called "open $MNEMORA_APP"
}

case_300() { # without permission for Finder the image is made without its layout
  NAME="without permission for Finder the image is made without its layout"
  touch "$STUB/no-finder"
  release
  passes
  called "make build CI=$"
  called "make build CI=true"
  says "it has no Finder layout"
  installed 1.0.1
  published Mnemora-1.0.1-macos-aarch64.dmg
}

case_301() { # a Finder question nobody answers does not hang the release
  NAME="a Finder question nobody answers does not hang the release"
  touch "$STUB/finder-asks"
  export MNEMORA_DMG_SECONDS=1
  local from=$SECONDS
  release
  passes
  says "took longer than 1s"
  says "it has no Finder layout"
  [ $((SECONDS - from)) -lt 18 ] || fail "waited for the question"
  installed 1.0.1
}

case_302() { # a build that fails before the image is not built again
  NAME="a build that fails before the image is not built again"
  touch "$STUB/make-fails"
  release
  fails
  says "the Mac build failed"
  not_called "make build CI=true"
}

# A moved data folder, as config/device.toml says it.
moved() {
  mv "$MNEMORA_SUPPORT/data" "$W/My Data"
  printf 'device_id = "invented"\ndata_dir = "%s"\n\n[window]\ndata_dir = "no"\n' "$W/My Data" \
    >"$MNEMORA_SUPPORT/config/device.toml"
  echo "not the app's" >"$W/My Data/other.txt"
  age "$W/My Data"
}

case_303() { # a moved data folder is watched
  NAME="a moved data folder is watched"
  moved
  sqlite3 "$W/My Data/mnemora.db" "$ASKING"
  age "$W/My Data"
  busy
}

case_304() { # a moved data folder is backed up, with only the app's files
  NAME="a moved data folder is backed up, with only the app's files"
  moved
  release
  passes
  installed 1.0.1
  [ -f "$MNEMORA_BACKUPS/before-1.0.1/moved-data/mnemora.db" ] || fail "the database was not backed up"
  [ ! -e "$MNEMORA_BACKUPS/before-1.0.1/moved-data/other.txt" ] || fail "another file was backed up"
}

case_305() { # a moved data folder that is not there stops it
  NAME="a moved data folder that is not there stops it"
  moved
  mv "$W/My Data" "$W/unplugged"
  refused "data folder is not there"
}

case_306() { # a database just written is work
  NAME="a database just written is work"
  touch "$MNEMORA_SUPPORT/data/mnemora.db-wal"
  busy
  says "Database just written: 1"
}

case_307() { # an attachment being copied or received is work
  NAME="an attachment being copied or received is work"
  mkdir -p "$MNEMORA_SUPPORT/data/attachments/tmp" "$MNEMORA_SUPPORT/data/attachments/incoming"
  touch "$MNEMORA_SUPPORT/data/attachments/tmp/x.part" "$MNEMORA_SUPPORT/data/attachments/incoming/y.file"
  busy
  says "attachments being copied: 2"
}

case_308() { # what a crash left half copied, long ago, is not work
  NAME="what a crash left half copied, long ago, is not work"
  touch "$STUB/running"
  mkdir -p "$MNEMORA_SUPPORT/data/attachments/incoming"
  echo x >"$MNEMORA_SUPPORT/data/attachments/incoming/y.file"
  age "$MNEMORA_SUPPORT/data"
  release
  passes
  installed 1.0.1
}

case_309() { # a phone build that fails stops it, and a second run does not build the Mac app again
  NAME="a phone build that fails stops it"
  touch "$STUB/android-fails"
  release
  fails
  says "the phone app did not build"
  untouched
  rm "$W/stub/android-fails"
  : >"$STUB/calls"
  release
  passes
  not_called "^make"
  installed 1.0.1
}

case_310() { # a pull while it runs does not change what it does
  NAME="a pull while it runs does not change what it does"
  touch "$STUB/pull-changes-the-script"
  release
  passes
  case "$OUT" in *RAN-THE-NEW-LINES*) fail "ran lines written while it ran" ;; esac
}

case_311() { # uncommitted documents stay, do not stop it and are named
  NAME="uncommitted documents stay, do not stop it and are named"
  echo mine >>codewiki-docs/tree.json
  echo mine >>docs/notes.md
  git add docs/notes.md
  release
  passes
  says "No build reads these changed files, so they are passed over:"
  says "codewiki-docs/tree.json"
  says "docs/notes.md"
  installed 1.0.1
  [ "$(tail -n 1 codewiki-docs/tree.json)" = mine ] && [ "$(tail -n 1 docs/notes.md)" = mine ] ||
    fail "the changes were not kept"
}

case_312() { # a change elsewhere still stops it, beside a changed document
  NAME="a change elsewhere still stops it, beside a changed document"
  echo mine >>codewiki-docs/tree.json
  echo mine >>src/app.ts
  refused "tracked files are changed"
}

case_313() { # a source file moved into the documents still stops it
  NAME="a source file moved into the documents still stops it"
  git mv src/app.ts docs/app.ts
  refused "tracked files are changed"
}

case_314() { # a document changed during a build does not stop it
  NAME="a document changed during a build does not stop it"
  touch "$STUB/build-changes-a-document"
  release
  passes
  says "codewiki-docs/tree.json"
  installed 1.0.1
  published Mnemora-1.0.1-macos-aarch64.dmg
}

make_world

# The cases run side by side, a few at a time, each in its own world.
ran=0
for case in $(declare -F | awk '$3 ~ /^case_/ { print $3 }'); do
  (fresh "${case#case_}" && "$case") >"$TMP/$case.out" 2>&1 &
  ran=$((ran + 1))
  [ $((ran % 12)) = 0 ] && wait
done
wait
cat "$TMP"/case_*.out
failed=$(cat "$TMP"/case_*.out | grep -c '^FAIL ')
echo "release: $ran tests, $failed failed"
[ "$failed" = 0 ]
