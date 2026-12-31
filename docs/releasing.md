# Releasing Mnemora

Released on GitHub only: no Apple or Play account, no notarising, no auto-update.

## When

- Every fix the owner asked for is released once its tests pass, without asking.
- Features and design changes wait for the owner's word. Once they have said to merge and release, do not ask again.
- **Nothing is installed on the phone.** It holds the owner's own app. Never run `make android` or `adb install` for a release.

## Once per machine

1. `make setup`. It makes the keychain `mnemora-signing.keychain-db` with the "Mnemora Dev" certificate, the Android keystore `~/.mnemora/release.keystore` and `.env.local`. Passwords go to the login keychain.
2. Back up the keystore outside this Mac. Without it, installed Android apps can never be updated.
3. The main folder needs the git-ignored `.env.local` and `src-tauri/gen/android/keystore.properties`.

## A release

1. In the pull request, bump the version in `src-tauri/tauri.conf.json` and `package.json`, and nowhere else: `Cargo.toml` stays at `0.0.0`. Commit `chore(release): vX.Y.Z`.
2. Merge it with a merge commit.
3. Write the notes to a file outside the repository, grouped as New, Improvements and Fixes.
4. In the main folder, on an up-to-date `main`:
   ```sh
   make release NOTES=<file>
   ```
   `DRY_RUN=1` builds and checks signatures, then stops. `PHONE=1` builds the phone app whatever changed.

It checks the folder, the versions and the installed app; builds; checks signatures; waits up to 15 minutes for the app to be idle; quits it, backs it and its data up to `~/.mnemora/before-X.Y.Z`, installs; tags and publishes `Mnemora-X.Y.Z-macos-aarch64.dmg` and the APK. Backups are never deleted by it. They are APFS clones, so they take little space until the originals change (`du` counts them in full). Then it compiles the tests and lint, so that new worktrees start warm; a failure there is only a warning.

It waits while:

- the database, or an attachment being imported or received, was written in the last 10 seconds (a sync exchange writes as it goes);
- an AI question has no answer yet and its last step is under 5 minutes old, or a Reflection of the backlog is being made;
- another process has the database open (`make dev`, for one).

The data folder is the one `config/device.toml` names, if it was moved.

It stops rather than guess:

- Untracked files that are not ignored under `src-tauri/`, `crates/`, `src/`, `public/` or `.cargo/`, and untracked `.env*` files, would be built into a public app: they are listed.
- The installed app is compared by its program, not only its version, with what was recorded after the last install (`~/.mnemora/installed`), or else with the last release's disk image. It is compared again just before it is replaced.
- Tracked files must be committed, except under `docs/` and `codewiki-docs/`: no build reads those, so changes there are kept, passed over and named in the output. This holds only while `src/app.css` keeps Tailwind out of both folders (`scripts/tests/build-reads-no-docs.test.sh`).
- Everything is built from one commit. If `HEAD` or a tracked file outside those two folders changes meanwhile, it stops; and nothing is built later from a newer `HEAD`, so bump the version then.

If it fails, run the same command again: it carries on (state in `target/release-out/X.Y.Z/`), or says what to do. If the app was busy or would not quit, the release is published but **not installed**: run the command again when it is free.

### The disk image's layout

`make build` lays out the disk image through Finder, which needs permission to control it (an SSH session has none). If only that step fails, or takes over 3 minutes (a permission question nobody answers), the script builds again with `CI=true make build` and says that the image has no layout. To replace it, run `make build` where Finder allows it and `gh release upload vX.Y.Z <dmg> --clobber`, before anything else is released: the installed app is no longer compared with that image once its install is recorded.

## The phone app

It is built only when something it is made of may have changed since the last APK; `scripts/phone-changed.sh <tag>` says. Tests, documents, scripts the Android build does not use, crates that `cargo tree` does not put in the Android app and the version lines do not count; anything else does, including a file it does not know.

Otherwise the release carries the last APK under its own name. A device that shows an older version than the Mac still syncs with it: sync is refused or paused by the protocol and the data versions, not by the app's version.

## By hand, if the script cannot be used

1. `make build` (or `CI=true make build`), then copy the DMG and app out of `target/release/bundle`.
2. If the phone app is affected, without installing it:
   ```sh
   eval "$(./scripts/signing-env.sh android)"; ./scripts/with-env.sh cargo tauri android build --target aarch64 --apk
   ```
   The APK is under `src-tauri/gen/android/app/build/outputs/apk`.
3. Check:
   ```sh
   codesign --verify --deep --strict --verbose=2 target/release/bundle/macos/Mnemora.app
   codesign -dvv target/release/bundle/macos/Mnemora.app   # Authority=Mnemora Dev
   "$ANDROID_HOME"/build-tools/<version>/apksigner verify --print-certs <apk>
   ```
   The APK's SHA-256 must be the same as in the last release.
4. Quit the app, back up it and `~/Library/Application Support/com.hemang.mnemora`, install in `/Applications`.
5. `git tag -a vX.Y.Z -m "Mnemora X.Y.Z"` and push it.
6. `gh release create vX.Y.Z` with `Mnemora-X.Y.Z-macos-aarch64.dmg` and `Mnemora-X.Y.Z-android.apk` (or the last APK, under its own name).
