#!/usr/bin/env bash
# Run in a new worktree, after target/ was copied from the main worktree (.config/wt.toml).
# Git dates every file of a new worktree now, so cargo would compile all our crates again. A
# tracked file with the same content as in the main worktree gets the date it has there, so cargo
# judges it as it would in the main worktree. Every other tracked file is dated now, which is
# newer than anything in the copied target/, so cargo always compiles it.
# Three kinds are dated now although they are the same, because what was built from them names
# the main worktree's folder:
#   - build.rs: Tauri's build script tells cargo to watch files by absolute path.
#   - Rust that mentions CARGO_MANIFEST_DIR: env! compiles the folder in, and a test would read,
#     or write, the main worktree's files (lib.rs: the bindings test writes bindings.ts).
#   - Rust that includes a file from outside its own package (the fixtures in
#     src/lib/ipc/fixtures): cargo records such a file by absolute path, so it would watch the
#     main worktree's copy and never see an edit made here. Built here once, it watches ours.
# The main worktree is only read.
set -euo pipefail

exec python3 -I - <<'PYTHON'
import os
import re
import stat
import subprocess
import sys

# include!, include_str! and include_bytes! of a literal path.
INCLUDED = re.compile(rb'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"\\]*)"')


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True).stdout


def say(text):
    print("keep-dates: " + text)


here = os.path.realpath(os.fsdecode(git("rev-parse", "--show-toplevel").rstrip(b"\n")))
first = git("worktree", "list", "--porcelain").split(b"\n", 1)[0]
main = os.path.realpath(os.fsdecode(first.removeprefix(b"worktree ")))

if here == main:
    say("this is the main worktree, nothing to do")
    sys.exit()
if not os.path.isdir(os.path.join(here, "target")):
    say("no target/ here, so there are no dates to keep")
    sys.exit()

# Git wrote .git when it made this worktree, and the copy keeps main's dates. A newer record of
# cargo's was built here, perhaps from other content than main's, so no date may go back now.
made = os.lstat(os.path.join(here, ".git")).st_mtime_ns
for folder, _, files in os.walk(os.path.join(here, "target")):
    if "/.fingerprint/" in folder and any(
        os.lstat(os.path.join(folder, f)).st_mtime_ns > made for f in files
    ):
        say("something was built here since this worktree was made, nothing to do")
        sys.exit()


def main_date(name, path):
    """The main worktree's date for this file, or None where a new date is needed."""
    theirs = os.path.join(main, name)
    try:
        before = os.lstat(theirs)
        if not stat.S_ISREG(before.st_mode) or before.st_size != os.lstat(path).st_size:
            return None
        with open(path, "rb") as a, open(theirs, "rb") as b:
            if a.read() != b.read():
                return None
        # Written to while we read it: the date may not belong to what we compared.
        if os.lstat(theirs).st_mtime_ns != before.st_mtime_ns:
            return None
    except (FileNotFoundError, NotADirectoryError):
        return None
    return before.st_mtime_ns


def names_folders(name, path):
    if os.path.basename(name) == "build.rs":
        return True
    if not name.endswith(".rs"):
        return False
    with open(path, "rb") as file:
        text = file.read()
    return b"CARGO_MANIFEST_DIR" in text or includes_outside(name, text)


def includes_outside(name, text):
    """Whether this Rust file includes a file that is not in its package's folder."""
    package = os.path.dirname(name)
    while package and not os.path.isfile(os.path.join(here, package, "Cargo.toml")):
        package = os.path.dirname(package)
    for literal in INCLUDED.findall(text):
        target = os.path.normpath(os.path.join(os.path.dirname(name), os.fsdecode(literal)))
        if target.startswith("..") or (package and not target.startswith(package + os.sep)):
            return True
    return False


kept = differing = folders = 0
for raw in git("-C", here, "ls-files", "-z").split(b"\0"):
    name = os.fsdecode(raw)
    path = os.path.join(here, name)
    # Links, submodules and deleted files are left as they are.
    if not name or os.path.islink(path) or not os.path.isfile(path):
        continue
    date = main_date(name, path)
    if date is not None and not names_folders(name, path):
        kept += 1
        os.utime(path, ns=(date, date))
        continue
    if date is None:
        differing += 1
    else:
        folders += 1
    os.utime(path)  # now

say(
    f"{kept} files got the main worktree's date; {differing} differ or are missing there, "
    f"and {folders} name folders outside their package: these keep a new date"
)
PYTHON
