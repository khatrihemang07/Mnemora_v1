#!/usr/bin/env bash
# Releases Mnemora from the main folder, once the pull request with the version bump is merged.
#   make release NOTES=<file>     or     scripts/release.sh <notes-file>
#   DRY_RUN=1   build and check signatures, then stop: nothing installed, tagged or published
#   PHONE=1     build the phone app even if nothing in it changed
# Safe to run again after a failure: it carries on from target/release-out/<version>/state.
# The phone app is published, never installed. See docs/releasing.md.
#
# For the tests: MNEMORA_APP, MNEMORA_SUPPORT, MNEMORA_BACKUPS, MNEMORA_WAIT_SECONDS,
# MNEMORA_POLL_SECONDS, MNEMORA_QUIT_SECONDS, MNEMORA_QUIET_SECONDS, MNEMORA_AI_SECONDS and
# MNEMORA_DMG_SECONDS.
# In braces, so that bash reads all of it before it runs any: a pull may change this file
# while it waits.
{
set -euo pipefail

usage() { sed -n '2,7s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"; }
die() {
  echo "release: $*" >&2
  exit 1
}

case "${1:-}" in
  -h | --help) usage && exit 0 ;;
  "") usage >&2 && exit 2 ;;
esac
[ -s "$1" ] || die "the notes file is missing or empty: $1"
NOTES="$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
cd "$ROOT"
# The builds are looked for in this folder's target/, and a release is never a Sandbox.
unset CARGO_TARGET_DIR MNEMORA_ANDROID_SANDBOX
APP=${MNEMORA_APP:-/Applications/Mnemora.app}
ASIDE="$APP.before-update"
TRASH="$APP.old-to-delete"
SUPPORT=${MNEMORA_SUPPORT:-$HOME/Library/Application Support/com.hemang.mnemora}
# Also holds the signing keys: this script only adds to it, and removes only its own notes.
BACKUPS=${MNEMORA_BACKUPS:-$HOME/.mnemora}
WAIT_SECONDS=${MNEMORA_WAIT_SECONDS:-900}
POLL_SECONDS=${MNEMORA_POLL_SECONDS:-5}
QUIT_SECONDS=${MNEMORA_QUIT_SECONDS:-30}
# How recently the database or a file being copied must have been written to count as work.
QUIET_SECONDS=${MNEMORA_QUIET_SECONDS:-10}
# How long an AI question without its answer counts as being answered, from its last step.
AI_SECONDS=${MNEMORA_AI_SECONDS:-300}
DMG_SECONDS=${MNEMORA_DMG_SECONDS:-180}
ID=com.hemang.mnemora
MAC_APP_OUT=target/release/bundle/macos/Mnemora.app
APK_OUTPUTS=src-tauri/gen/android/app/build/outputs/apk

# --- Small helpers

json() { /usr/bin/python3 -I -c "import json,sys; d=json.load(sys.stdin); $1"; }
file_version() { json 'print(d["version"])' <"$1"; }
app_version() { /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$1/Contents/Info.plist" 2>/dev/null; }
newer() { # <a> <b>: a is a later version than b
  [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -t. -k1,1n -k2,2n -k3,3n | tail -n 1)" = "$1" ]
}

# What has been done for a version, so that a second run carries on.
state_get() { # <key> [version]
  sed -n "s/^$1 //p" "target/release-out/${2:-$VERSION}/state" 2>/dev/null | tail -n 1 || true
}
state_set() { # <key> <value>
  mkdir -p "$OUT"
  echo "$1 $2" >>"$OUT/state"
}

# A value of .env.local, or else of the environment.
from_env_file() { # <name>
  (set -a && { [ ! -f ./.env.local ] || . ./.env.local >/dev/null 2>&1; }; printf %s "${!1:-}")
}

find_apksigner() {
  command -v apksigner 2>/dev/null && return 0
  local home found
  home=$(from_env_file ANDROID_HOME)
  found=$(ls -d "$home"/build-tools/*/apksigner 2>/dev/null | sort -t/ -V | tail -n 1)
  [ -n "$home" ] && [ -x "$found" ] || die "apksigner was not found; set ANDROID_HOME in .env.local"
  printf '%s\n' "$found"
}

certificate() { # <apk>: the SHA-256 of the certificate that signed it, after verifying it
  local out
  # apksigner needs the JAVA_HOME of .env.local.
  out=$(set -a && { [ ! -f ./.env.local ] || . ./.env.local; } && "$APKSIGNER" verify --print-certs "$1") || return 1
  printf '%s\n' "$out" | sed -n 's/.*certificate SHA-256 digest: *//p' | head -n 1 | grep .
}

# The SHA-256 of an app's program: two builds can carry the same version number.
program_of() { # <app>
  local name
  name=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$1/Contents/Info.plist" 2>/dev/null) || return 1
  [ -f "$1/Contents/MacOS/$name" ] || return 1
  shasum -a 256 "$1/Contents/MacOS/$name" | awk '{ print $1 }'
}

record_installed() {
  echo "$VERSION $(program_of "$APP")" >"$BACKUPS/installed"
}

detach_release() {
  [ -n "$MOUNT" ] || return 0
  hdiutil detach "$MOUNT" >/dev/null 2>&1 || hdiutil detach -force "$MOUNT" >/dev/null 2>&1 || true
  rm -f "$DOWNLOAD"/*.dmg
  rmdir "$MOUNT" "$DOWNLOAD" 2>/dev/null || true
  MOUNT=""
}

# Sets RELEASED to the SHA-256 of the program in a release's disk image.
released_program() { # <version>
  local name=Mnemora-$1-macos-aarch64.dmg
  DOWNLOAD=$(mktemp -d)
  gh release download "v$1" --pattern "$name" --dir "$DOWNLOAD" || die "cannot download $name to compare the installed app with"
  MOUNT=$DOWNLOAD/mount
  mkdir "$MOUNT"
  hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$MOUNT" "$DOWNLOAD/$name" >/dev/null ||
    die "cannot open $name to compare the installed app with"
  RELEASED=$(program_of "$MOUNT/Mnemora.app") || RELEASED=""
  detach_release
  [ -n "$RELEASED" ] || die "there is no program in $name"
}

# Where the app keeps its database: config/device.toml can have moved it.
data_folder() {
  local conf=$SUPPORT/config/device.toml line="" value
  # Only a key above the first section is the file's own.
  [ ! -f "$conf" ] || line=$(awk '/^\[/ { exit } /^data_dir[ \t]*=/ { print; exit }' "$conf")
  [ -n "$line" ] || {
    printf '%s\n' "$SUPPORT/data"
    return
  }
  value=$(printf '%s\n' "$line" | sed -E 's/^data_dir[ \t]*=[ \t]*//; s/[ \t\r]*$//')
  case $value in
    \'*\') value=${value#\'} value=${value%\'} ;;
    \"*\") value=${value#\"} value=${value%\"} value=$(printf '%s' "$value" | sed -E 's/\\(["\\])/\1/g') ;;
    *) die "cannot read data_dir in $conf" ;;
  esac
  [ -n "$value" ] || value=$SUPPORT/data
  printf '%s\n' "$value"
}

# Untracked files where the apps are built from would be built in, and the apps are public.
no_untracked_inputs() {
  local found
  found=$(git ls-files --others --exclude-standard -- src-tauri crates src public .cargo '.env*') ||
    die "cannot list the untracked files"
  [ -z "$found" ] ||
    die "untracked files would get into the app. Remove, commit or ignore them:"$'\n'"$found"
}

# Uncommitted changes under docs/ and codewiki-docs/ are the owner's to keep and do not stop a
# release, because no build reads those folders: nothing includes a file from them (Rust,
# tauri.conf.json, Vite, Gradle), and src/app.css keeps Tailwind, which otherwise reads every file
# for class names, out of them (scripts/tests/build-reads-no-docs.test.sh).
NOT_BUILT=(docs codewiki-docs)
PASSED_OVER=""

# Stops on a changed tracked file, and names the changed documents it passes over. A file moved
# out of the sources counts as a change of the sources (--no-renames).
committed_sources() { # <what to say when a source is changed>
  local changed documents
  changed=$(git status --porcelain --untracked-files=no --no-renames -- . "${NOT_BUILT[@]/#/:(exclude)}") ||
    die "git status failed"
  [ -z "$changed" ] || die "$1:"$'\n'"$changed"
  documents=$(git status --porcelain --untracked-files=no --no-renames -- "${NOT_BUILT[@]}") ||
    die "git status failed"
  [ "$documents" = "$PASSED_OVER" ] && return 0
  PASSED_OVER=$documents
  [ -z "$documents" ] ||
    echo "No build reads these changed files, so they are passed over:"$'\n'"$documents"
}

# What is built, and tagged, is COMMIT and nothing else.
same_source() {
  [ "$(git rev-parse HEAD)" = "$COMMIT" ] ||
    die "HEAD moved from ${COMMIT:0:9} during the release. Run again once main is settled."
  committed_sources "tracked files changed during the release. Undo the change and run again"
  no_untracked_inputs
}

must_build_from_commit() { # <what>
  [ "$(git rev-parse HEAD)" = "$COMMIT" ] ||
    die "$1 cannot be built again: HEAD is not ${COMMIT:0:9}, which $VERSION is made from. Bump the version, merge, and release that; to install $VERSION itself, take the disk image from its release."
}

whole() { app_version "$1" >/dev/null && codesign --verify --deep --strict "$1" >/dev/null 2>&1; }

# The commit a tag stands for, here and on GitHub; nothing when there is none.
local_tag() { git rev-parse -q --verify "refs/tags/$1^{commit}" || true; }
remote_tag() {
  local found
  found=$(git ls-remote --tags origin "refs/tags/$1" "refs/tags/$1^{}") || die "cannot list the tags on GitHub"
  printf '%s\n' "$found" | awk '/\^\{\}$/ { peeled = $1 } NF { first = $1 } END { print peeled ? peeled : first }'
}

# The release of a tag as JSON; nothing when there is none.
release_of() {
  local out err
  err=$(mktemp)
  if out=$(gh release view "$1" --json tagName,assets,isDraft 2>"$err"); then
    printf '%s\n' "$out"
  elif ! grep -qi 'not found' "$err"; then
    cat "$err" >&2
    rm -f "$err"
    die "cannot ask GitHub about $1"
  fi
  rm -f "$err"
}

# --- 1. Checks

preflight() {
  local git_dir common head latest_json left here there tagged
  git_dir=$(cd "$(git rev-parse --git-dir)" && pwd -P)
  common=$(cd "$(git rev-parse --git-common-dir)" && pwd -P)
  [ "$git_dir" = "$common" ] || die "this is a worktree; release from the main folder"
  [ "$(git branch --show-current)" = main ] || die "not on branch main"
  committed_sources "tracked files are changed"
  no_untracked_inputs
  git fetch --quiet --tags origin main || die "git fetch failed"
  head=$(git rev-parse HEAD)
  [ "$head" = "$(git rev-parse refs/remotes/origin/main)" ] || die "HEAD is not origin/main"

  VERSION=$(file_version src-tauri/tauri.conf.json)
  [ "$VERSION" = "$(file_version package.json)" ] ||
    die "the version differs between src-tauri/tauri.conf.json and package.json"
  printf '%s\n' "$VERSION" | grep -qxE '[0-9]+\.[0-9]+\.[0-9]+' || die "not a version: $VERSION"
  OUT=target/release-out/$VERSION
  TAG=v$VERSION
  FOLDER=$(data_folder)
  [ -d "$FOLDER" ] || [ "$FOLDER" = "$SUPPORT/data" ] ||
    die "the data folder is not there: $FOLDER (is its disk connected?)"

  latest_json=$(gh release view --json tagName,assets,isDraft) || die "cannot read the last release from GitHub"
  LATEST=$(printf '%s\n' "$latest_json" | json 'print(d["tagName"].lstrip("v"))')

  [ "$(state_get done)" = 1 ] && [ "$LATEST" = "$VERSION" ] &&
    die "$TAG is already released. There is nothing to do; a new release needs a newer version."

  here=$(local_tag "$TAG")
  there=$(remote_tag "$TAG")
  RESUME=0
  COMMIT=$(state_get commit)
  if [ -n "$COMMIT" ]; then
    if [ "$COMMIT" = "$head" ] || [ "$LATEST" = "$VERSION" ]; then
      RESUME=1
    elif [ -n "$(state_get mac_installing)$here$there" ]; then
      die "$VERSION was begun from commit ${COMMIT:0:9} (installed or tagged) but not published, and main has moved. Bump the version, merge, and run again."
    else
      rm -rf "target/release-out/$VERSION"
    fi
  fi

  if [ "$RESUME" = 1 ]; then
    LAST=$(state_get last)
    [ "$LATEST" = "$LAST" ] || [ "$LATEST" = "$VERSION" ] ||
      die "$LATEST was released since $VERSION was begun. Bump the version, merge, and run again."
    echo "Carrying on with $VERSION."
  else
    COMMIT=$head
    LAST=$LATEST
    newer "$VERSION" "$LAST" || die "$VERSION is not newer than the last release, $LAST"
    [ -z "$here" ] || die "the tag $TAG already exists here"
    [ -z "$there" ] || die "the tag $TAG already exists on GitHub"
  fi
  for tagged in "$here" "$there"; do
    [ -z "$tagged" ] || [ "$tagged" = "$COMMIT" ] || die "the tag $TAG is on another commit"
  done

  if [ -e "$ASIDE" ] || [ -e "$TRASH" ]; then
    if whole "$APP"; then
      rm -rf "$ASIDE" "$TRASH"
      echo "Removed the old app that an earlier install left behind."
    elif [ -e "$ASIDE" ]; then
      die "an earlier install was cut off. Put the old app back, then run again: rm -rf '$APP' && mv '$ASIDE' '$APP'"
    else
      die "$APP is not whole. Install it again from its release, or from $BACKUPS, then run again."
    fi
  fi
  INSTALLED=$(app_version "$APP") || die "cannot read the version of $APP"
  left=$(cat "$BACKUPS/left-behind" 2>/dev/null || true)
  if [ "$INSTALLED" = "$LAST" ]; then
    :
  elif [ "$INSTALLED" = "$VERSION" ] && [ -n "$(state_get mac_installing)" ]; then
    :
  elif [ "$left" = "$INSTALLED $LAST" ]; then
    echo "$INSTALLED is still installed: $LAST was published while the app was in use."
  elif [ -n "$(state_get mac_installing "$INSTALLED")" ] && newer "$INSTALLED" "$LAST"; then
    echo "$INSTALLED, installed by an earlier run, was never published."
  else
    die "$APP is $INSTALLED, not the last release, $LAST. Another session may have installed an unmerged build."
  fi

  # The same number does not make it the same app.
  local recorded expected
  INSTALLED_PROGRAM=$(program_of "$APP") || die "cannot read the program of $APP"
  recorded=$(cat "$BACKUPS/installed" 2>/dev/null || true)
  if [ "${recorded%% *}" = "$INSTALLED" ]; then
    expected=${recorded#* }
  elif [ "$INSTALLED" = "$VERSION" ]; then
    expected=$(program_of "$OUT/Mnemora.app") || die "there is nothing to compare the installed $VERSION with"
  else
    released_program "$INSTALLED"
    expected=$RELEASED
  fi
  [ "$INSTALLED_PROGRAM" = "$expected" ] ||
    die "$APP says $INSTALLED but is not the program of the $INSTALLED that was released or installed by this script. Another session may have installed an unmerged build. Once you know it can go, install $INSTALLED from its release, delete $BACKUPS/installed and run again."

  local free
  free=$(df -Pk "$ROOT" | awk 'NR == 2 { print $4 }')
  if [ "$free" -lt $((15 * 1024 * 1024)) ]; then
    echo "WARNING: only $((free / 1024 / 1024)) GB free. 'make trim' frees some."
  fi
  [ "$RESUME" = 1 ] || {
    state_set commit "$COMMIT"
    state_set last "$LAST"
  }
  echo "Releasing $VERSION after $LAST."
}

# --- 2. The phone app. It is published, never installed: the phone holds the owner's own app.

# Found before the Mac app is built, not after it.
can_sign_the_phone_app() {
  local file
  for file in .env.local src-tauri/gen/android/keystore.properties; do
    [ -f "$file" ] || die "$file is missing, so the phone app cannot be built and signed (see docs/releasing.md)"
  done
  (eval "$(./scripts/signing-env.sh android)" && [ -n "${MNEMORA_KEYSTORE_PASSWORD:-}" ]) ||
    die "the Android keystore's password is not in the Keychain (scripts/setup-signing.sh)"
}

phone_decision() {
  local answer asset
  APKSIGNER=$(find_apksigner)
  LAST_JSON=$(release_of "v$LAST")
  [ -n "$LAST_JSON" ] || die "there is no release v$LAST"
  asset=$(printf '%s\n' "$LAST_JSON" | json '
import re
print(next((a["name"] for a in d["assets"] if re.fullmatch(r"Mnemora-\d+\.\d+\.\d+-android\.apk", a["name"])), ""))')
  [ -n "$asset" ] || die "the release v$LAST has no APK to compare the signature with"
  LAST_APK=$asset
  APK_VERSION=${LAST_APK#Mnemora-}
  APK_VERSION=${APK_VERSION%-android.apk}

  PHONE_BUILD=$(state_get phone)
  if [ "${PHONE:-}" = 1 ]; then
    [ "$(git rev-parse HEAD)" = "$COMMIT" ] ||
      die "PHONE=1 cannot build: HEAD is not ${COMMIT:0:9}, which $VERSION is made from. Run without PHONE=1; for a new phone app, bump the version and release again."
    PHONE_BUILD=build
    echo "PHONE=1: the phone app is built."
  elif [ -z "$PHONE_BUILD" ]; then
    if answer=$(./scripts/phone-changed.sh "v$APK_VERSION" "$COMMIT"); then
      echo "Changed since the phone app $APK_VERSION? $answer"
      case "$answer" in no) PHONE_BUILD=skip ;; *) PHONE_BUILD=build ;; esac
    else
      echo "Cannot tell what changed since $APK_VERSION, so the phone app is built."
      PHONE_BUILD=build
    fi
  else
    echo "Decided before: $PHONE_BUILD."
  fi
  state_set phone "$PHONE_BUILD"
  DMG=$OUT/Mnemora-$VERSION-macos-aarch64.dmg
  if [ "$PHONE_BUILD" = build ]; then
    APK=$OUT/Mnemora-$VERSION-android.apk
    [ "$(state_get built_apk)" = 1 ] && [ -f "$APK" ] || can_sign_the_phone_app
  else
    APK=$OUT/$LAST_APK
  fi
}

# --- 3. Build. Later builds overwrite these files, so they are copied at once.

# A process and everything under it, the children first in the list.
tree_of() { # <pid>
  local child
  for child in $(pgrep -P "$1" 2>/dev/null || true); do
    tree_of "$child"
  done
  echo "$1"
}

stop_build() {
  local pids
  [ -z "$TAIL_PID" ] || kill "$TAIL_PID" 2>/dev/null || true
  TAIL_PID=""
  [ -n "$BUILD_PID" ] || return 0
  pids=$(tree_of "$BUILD_PID")
  # shellcheck disable=SC2086
  kill -TERM $pids 2>/dev/null || true
  sleep 1
  # shellcheck disable=SC2086
  kill -KILL $pids 2>/dev/null || true
  BUILD_PID=""
}

# `make build`, which lays the disk image out through Finder. Without permission for that it
# fails, or waits on a question nobody answers, so the step that makes the image has a limit.
build_with_layout() { # <log>
  local began="" status=0
  : >"$1"
  (unset CI && exec make build) >"$1" 2>&1 &
  BUILD_PID=$!
  tail -n +1 -f "$1" &
  TAIL_PID=$!
  while kill -0 "$BUILD_PID" 2>/dev/null; do
    [ -n "$began" ] || ! grep -qE "$DMG_STEP" "$1" || began=$SECONDS
    if [ -n "$began" ] && [ $((SECONDS - began)) -ge "$DMG_SECONDS" ]; then
      echo "The disk image step took longer than ${DMG_SECONDS}s and is stopped."
      stop_build
      return 1
    fi
    sleep 0.2
  done
  wait "$BUILD_PID" || status=$?
  BUILD_PID=""
  # A moment for tail to show the last lines.
  sleep 0.3
  stop_build
  return "$status"
}

# Disk images that a cut-off image step left mounted.
detach_leftovers() {
  local device
  for device in $(hdiutil info 2>/dev/null | awk -v ours="$ROOT/target/release/bundle/" '
    /^image-path/ { mine = index($0, ours) > 0 }
    mine && /^\/dev\/disk/ { print $1; mine = 0 }'); do
    hdiutil detach -force "$device" >/dev/null 2>&1 || true
  done
}

build_mac() {
  local dmg=target/release/bundle/dmg/Mnemora_${VERSION}_aarch64.dmg log=$OUT/build.log
  must_build_from_commit "the Mac app"
  rm -f "$dmg"
  rm -rf "$MAC_APP_OUT"
  if ! build_with_layout "$log"; then
    grep -qE "$DMG_STEP" "$log" && [ -d "$MAC_APP_OUT" ] || die "the Mac build failed (log: $log)"
    detach_leftovers
    same_source
    echo "Only the disk image failed. Building it again without the Finder layout."
    rm -f "$dmg"
    CI=true make build
    state_set plain_dmg 1
  fi
  same_source
  rm -rf "$OUT/Mnemora.app"
  ditto "$MAC_APP_OUT" "$OUT/Mnemora.app"
  cp "$dmg" "$DMG"
  state_set built_mac 1
}

built_apk() {
  find "$APK_OUTPUTS" -name '*release*.apk' ! -name '*unsigned*' "$@" 2>/dev/null
}

build_phone() {
  local found
  must_build_from_commit "the phone app"
  # An APK of an earlier build must never be taken for this one.
  built_apk -delete || true
  # What `make android` builds, without its install on the phone.
  (eval "$(./scripts/signing-env.sh android)" &&
    ./scripts/with-env.sh cargo tauri android build --target aarch64 --apk) ||
    die "the phone app did not build"
  same_source
  found=$(built_apk -print | head -n 1)
  [ -n "$found" ] || die "no signed release APK found in $APK_OUTPUTS"
  cp "$found" "$APK"
  state_set built_apk 1
}

build() {
  mkdir -p "$OUT"
  if [ "$(state_get built_mac)" = 1 ] && [ -f "$DMG" ] && [ -d "$OUT/Mnemora.app" ]; then
    echo "The Mac app is built already."
  else
    build_mac
  fi

  rm -rf "$OUT/last"
  mkdir -p "$OUT/last"
  gh release download "v$LAST" --pattern "$LAST_APK" --dir "$OUT/last"

  if [ "$PHONE_BUILD" = skip ]; then
    cp "$OUT/last/$LAST_APK" "$APK"
  elif [ "$(state_get built_apk)" = 1 ] && [ -f "$APK" ]; then
    echo "The phone app is built already."
  else
    build_phone
  fi
}

# --- 4. Signatures

signatures() {
  local signed last_certificate this_certificate digest
  codesign --verify --deep --strict "$OUT/Mnemora.app" || die "the app's signature does not verify"
  signed=$(codesign -dvv "$OUT/Mnemora.app" 2>&1) || die "cannot read the app's signature"
  printf '%s\n' "$signed" | grep -qx 'Authority=Mnemora Dev' || die "the app is not signed by Mnemora Dev"
  [ "$(app_version "$OUT/Mnemora.app")" = "$VERSION" ] || die "the built app is not version $VERSION"
  [ -f "$DMG" ] || die "there is no disk image"

  last_certificate=$(certificate "$OUT/last/$LAST_APK") || die "the last release's APK does not verify"
  this_certificate=$(certificate "$APK") || die "the APK does not verify"
  [ "$this_certificate" = "$last_certificate" ] ||
    die "the APK's certificate differs from the last release's; phones could not update"

  # What GitHub says it holds, for the APK taken from there.
  digest=$(printf '%s\n' "$LAST_JSON" | json "
print(next((a.get('digest') or '' for a in d['assets'] if a['name'] == '$LAST_APK'), ''))")
  [ -z "$digest" ] || [ "$digest" = "sha256:$(shasum -a 256 "$OUT/last/$LAST_APK" | awk '{ print $1 }')" ] ||
    die "the downloaded APK is not the one in the release"
  echo "Signed: Mnemora Dev, APK certificate $this_certificate"
}

# --- 5 and 6. Install on the Mac

running() { pgrep -f '/Mnemora\.app/Contents/MacOS/' >/dev/null 2>&1; }

rows() { # <query counting rows>
  [ -f "$FOLDER/mnemora.db" ] || {
    echo 0
    return
  }
  /usr/bin/sqlite3 -readonly -cmd '.timeout 3000' "$FOLDER/mnemora.db" "$1" 2>/dev/null || echo '?'
}

# How many of these files were written in the last QUIET_SECONDS.
fresh_files() { # <path>...
  local file now count=0
  now=$(date +%s)
  while IFS= read -r file; do
    [ -n "$file" ] || continue
    [ $((now - $(stat -f %m "$file" 2>/dev/null || echo 0))) -ge "$QUIET_SECONDS" ] || count=$((count + 1))
  done < <(find "$@" -type f 2>/dev/null)
  echo "$count"
}

# What the app is doing, read only; nothing when it is idle. What cannot be read counts as work.
work() {
  local writes copies asked reflections
  # A sync exchange writes as it goes, as every other change does.
  writes=$(fresh_files "$FOLDER/mnemora.db" "$FOLDER/mnemora.db-wal")
  # Attachments being imported (tmp) or received from another device (incoming).
  copies=$(fresh_files "$FOLDER/attachments/tmp" "$FOLDER/attachments/incoming")
  # A question is being answered while its last entry is recent and is not an answer.
  asked=$(rows "SELECT count(*) FROM ai_entries e
    WHERE e.created_at > (CAST(strftime('%s', 'now') AS INTEGER) - $AI_SECONDS) * 1000
      AND e.kind != 'model_change'
      AND NOT (e.kind = 'assistant' AND IFNULL(json_array_length(e.payload, '\$.calls'), 0) = 0)
      AND NOT EXISTS (SELECT 1 FROM ai_entries c WHERE c.parent_id = e.id)")
  reflections=$(rows "SELECT count(*) FROM ai_reflection_backlog WHERE state = 'making'")
  [ "$writes $copies $asked $reflections" = "0 0 0 0" ] ||
    echo "Database just written: $writes, attachments being copied: $copies, AI questions being answered: $asked, Reflections being made: $reflections"
}

# Processes other than the installed app that have the database open, such as a development
# build (`make dev`), which has the same data folder.
others_using_data() {
  local lsof file dbs=() users mine
  while IFS= read -r file; do dbs+=("$file"); done < <(find "$FOLDER" -maxdepth 1 -type f -name 'mnemora.db*' 2>/dev/null)
  [ ${#dbs[@]} -gt 0 ] || return 1
  lsof=$(command -v lsof || echo /usr/sbin/lsof)
  [ -x "$lsof" ] || die "lsof was not found"
  users=$("$lsof" -t -- "${dbs[@]}" 2>/dev/null || true)
  [ -n "$users" ] || return 1
  mine=$(pgrep -f '/Mnemora\.app/Contents/MacOS/' 2>/dev/null || true)
  printf '%s\n' "$users" | grep -qvxF -e "${mine:-none}"
}

# Waits until nothing has been at work twice in a row, or gives up.
wait_until_idle() {
  local until=$((SECONDS + WAIT_SECONDS)) quiet=0 doing said=""
  while :; do
    doing=""
    if running; then doing=$(work); fi
    if others_using_data; then
      doing+="Another process is using the app's data (a development build?)."
    fi
    if [ -z "$doing" ]; then
      running || return 0
      quiet=$((quiet + 1))
      [ "$quiet" -lt 2 ] || return 0
    else
      quiet=0
      [ "$doing" = "$said" ] || echo "Waiting. $doing"
      said=$doing
      [ "$SECONDS" -lt "$until" ] || return 1
    fi
    sleep "$POLL_SECONDS"
  done
}

quit_app() {
  osascript -e 'with timeout of 20 seconds' -e "tell application id \"$ID\" to quit" -e 'end timeout' || true
  local until=$((SECONDS + QUIT_SECONDS))
  while running; do
    [ "$SECONDS" -lt "$until" ] || return 1
    sleep 1
  done
}

already_installed() {
  [ "$(app_version "$APP")" = "$VERSION" ] && [ "$(program_of "$APP")" = "$(program_of "$OUT/Mnemora.app")" ]
}

# Still the app the checks looked at.
app_unchanged() {
  [ "$(app_version "$APP")" = "$INSTALLED" ] && [ "$(program_of "$APP")" = "$INSTALLED_PROGRAM" ] && return 0
  CHANGED=1
  NOT_INSTALLED="$APP changed since the checks; another session may have installed a build"
  echo "Not installing: $NOT_INSTALLED."
  return 1
}

reopen() {
  [ "$REOPEN" = 1 ] || return 0
  REOPEN=0
  open "$APP" || echo "WARNING: the app did not open; open it yourself."
}

wait_for_work() {
  NOT_INSTALLED=""
  already_installed && return 0
  wait_until_idle || NOT_INSTALLED="work was still running after $((WAIT_SECONDS / 60)) minutes"
}

# A complete copy that shares its disk space with the original until either changes (an APFS
# clone), or a full copy where that cannot be had.
copy_for_backup() { # <file or folder> <new name>
  ditto --clone "$1" "$2" 2>/dev/null && return
  rm -rf "$2"
  cp -c -R -p "$1" "$2" 2>/dev/null && return
  rm -rf "$2"
  ditto "$1" "$2"
}

back_up() {
  local into=$BACKUPS/before-$VERSION n=1 item
  while [ -e "$into" ]; do
    n=$((n + 1))
    into=$BACKUPS/before-$VERSION-$n
  done
  (umask 077 && mkdir -p "$into")
  chmod 700 "$into"
  if [ -d "$SUPPORT" ]; then copy_for_backup "$SUPPORT" "$into/data"; fi
  # A moved data folder: only what the app put there.
  case "$FOLDER/" in
    "$SUPPORT"/*) ;;
    *)
      mkdir "$into/moved-data"
      for item in mnemora.db mnemora.db-wal mnemora.db-shm attachments backups; do
        [ ! -e "$FOLDER/$item" ] || copy_for_backup "$FOLDER/$item" "$into/moved-data/$item"
      done
      ;;
  esac
  copy_for_backup "$APP" "$into/Mnemora.app"
  echo "Backed up to $into"
}

put_old_back() {
  rm -rf "$APP"
  mv "$ASIDE" "$APP"
}

install_mac() {
  if [ -n "$NOT_INSTALLED" ]; then
    echo "Not installing: $NOT_INSTALLED."
    return
  fi
  if already_installed; then
    record_installed
    echo "$VERSION is installed already."
    return
  fi
  app_unchanged || return 0
  if running; then
    REOPEN=1
    if ! quit_app; then
      REOPEN=0
      NOT_INSTALLED="the app did not quit within $QUIT_SECONDS seconds"
      echo "Not installing: $NOT_INSTALLED."
      return
    fi
  fi
  if others_using_data; then
    NOT_INSTALLED="another process is using the app's data"
    echo "Not installing: $NOT_INSTALLED."
    reopen
    return
  fi
  back_up
  app_unchanged || {
    reopen
    return
  }
  state_set mac_installing 1
  SWAPPING=1
  mv "$APP" "$ASIDE"
  ditto "$OUT/Mnemora.app" "$APP" || die "copying the new app failed; the old one is put back"
  [ "$(app_version "$APP")" = "$VERSION" ] && codesign --verify --deep --strict "$APP" ||
    die "the copied app is not right; the old one is put back"
  record_installed
  SWAPPING=0
  # Renamed first: a half-deleted app must never look like one to put back.
  mv "$ASIDE" "$TRASH"
  rm -rf "$TRASH"
  rm -f "$BACKUPS/left-behind"
  REOPEN=0
  open "$APP" || echo "WARNING: the app did not open; open it yourself."
  echo "Installed $VERSION in $APP"
}

# --- 7. Tag and publish

publish() {
  local json have file size digest wrong=()
  json=$(release_of "$TAG")
  if [ -z "$json" ]; then
    [ -n "$(local_tag "$TAG")$(remote_tag "$TAG")" ] || same_source
    [ -n "$(local_tag "$TAG")" ] || git tag -a "$TAG" -m "Mnemora $VERSION" "$COMMIT"
    [ -n "$(remote_tag "$TAG")" ] || git push --quiet origin "refs/tags/$TAG"
    gh release create "$TAG" --title "Mnemora $VERSION" --notes-file "$NOTES" "$DMG" "$APK"
    return
  fi
  # An upload that broke off leaves a file of the right name: compare what it holds.
  for file in "$DMG" "$APK"; do
    size=$(stat -f %z "$file")
    digest=sha256:$(shasum -a 256 "$file" | awk '{ print $1 }')
    have=$(printf '%s\n' "$json" | json "
for a in d['assets']:
    if a['name'] == '$(basename "$file")':
        print(a.get('size'), a.get('digest') or '$digest')")
    [ "$have" = "$size $digest" ] || wrong+=("$file")
  done
  if [ ${#wrong[@]} -gt 0 ]; then
    gh release upload "$TAG" "${wrong[@]}" --clobber
  fi
  if [ "$(printf '%s\n' "$json" | json 'print(d.get("isDraft", False))')" = True ]; then
    gh release edit "$TAG" --draft=false
  fi
  echo "$TAG is published."
}

# --- 8. Summary

summary() {
  echo
  echo "== Mnemora $VERSION"
  printf '%s' "$TIMES"
  echo "  total: ${SECONDS}s"
  echo "GitHub: $TAG published with $(basename "$DMG") and $(basename "$APK")"
  [ "$(state_get plain_dmg)" != 1 ] || echo "Disk image: it has no Finder layout (Finder did not allow it)."
  echo "Phone: nothing is installed. The APK is $APK"
  if [ "$CHANGED" = 1 ]; then
    echo "Mac: NOT INSTALLED, because $NOT_INSTALLED."
    echo "     Find out what is installed there, then run the same command again."
  elif [ -n "$NOT_INSTALLED" ]; then
    echo "$(app_version "$APP") $VERSION" >"$BACKUPS/left-behind"
    echo "Mac: NOT INSTALLED, because $NOT_INSTALLED. $APP is still $(app_version "$APP")."
    echo "     When the app is free, run the same command again to install it."
  else
    echo "Mac: $VERSION installed in $APP"
    state_set done 1
  fi
  local old=("$BACKUPS"/before-*)
  if [ -e "${old[0]}" ]; then
    echo "Backups (never deleted by this script):"
    du -sh "${old[@]}"
  fi
}

# New worktrees copy this folder's target/, and a release builds only its release profile.
warm() {
  local log=$OUT/warm.log failed=0
  STEP=""
  echo
  echo "The release is done. Now compiling tests and lint so that new worktrees start warm (log: $log)."
  ./scripts/with-env.sh cargo test --workspace --no-run >"$log" 2>&1 || failed=1
  ./scripts/with-env.sh cargo clippy --workspace --all-targets -- -D warnings >>"$log" 2>&1 || failed=1
  [ "$failed" = 0 ] || echo "WARNING: the warm-up failed; see $log. The release itself is done."
}

# ---

TIMES=""
STEP=""
SWAPPING=0
REOPEN=0
CHANGED=0
MOUNT=""
BUILD_PID=""
TAIL_PID=""
# What the bundler says when it reaches the disk image.
DMG_STEP='Bundling .*\.dmg|bundle_dmg'

finish() {
  local status=$?
  trap - EXIT
  set +e
  stop_build
  detach_release
  [ "$SWAPPING" = 1 ] && [ -e "$ASIDE" ] && put_old_back
  [ "$REOPEN" = 1 ] && open "$APP"
  if [ "$status" != 0 ] && [ -n "$STEP" ]; then
    echo "release: FAILED in step '$STEP'. Running the same command again is safe and carries on." >&2
  fi
  exit "$status"
}

step() { # <name> <function>
  STEP=$1
  local from=$SECONDS
  echo
  echo "== $1"
  "$2"
  echo "-- $1: $((SECONDS - from))s"
  TIMES+="  $1: $((SECONDS - from))s"$'\n'
}

main() {
  trap finish EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM
  step "checks" preflight
  step "phone" phone_decision
  step "build" build
  step "signatures" signatures
  if [ "${DRY_RUN:-}" = 1 ]; then
    echo
    echo "DRY_RUN: nothing was installed, tagged or published. The files are in $ROOT/$OUT"
    return
  fi
  step "wait for work" wait_for_work
  step "install on the Mac" install_mac
  step "publish" publish
  summary
  warm
}

# One release at a time. The lock is on descriptor 9 of this shell, which only waits: everything
# runs in a subshell that has closed it, so no child can keep the lock.
(umask 077 && mkdir -p "$BACKUPS")
exec 9>>"$BACKUPS/release.lock"
/usr/bin/lockf -s -t 0 9 || die "another release is running"
trap : TERM
(
  exec 9>&-
  main
)
exit $?
}
