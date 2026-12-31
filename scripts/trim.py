#!/usr/bin/env python3
"""Frees disk in this worktree's target/ without making a third-party library compile again.

Cargo keeps the files of every version and build variant of our own crates. A "unit" is one folder
target/**/.fingerprint/<package>-<hash>, and its files carry the same hash. Units of one of our
packages that are alike are old copies of one another, and only the last written is kept. Alike
means: same kind (library, unit test, test, build script, its run), target, features, profile,
platform, flags, third-party dependencies, with or without clippy, and with or without a linked
library or program. None of that changes with our own version. A wrong guess costs one compile of
one of our crates: cargo builds again whatever it finds missing, and never uses a stale file for it.

Also deleted: files with a name of ours that no fingerprint knows, app bundles and APKs other than
the newest of each, and target/release-out/ of all versions but the newest. Whole folders that the
next build makes again: cargo's incremental folders and docs, and Gradle's build outputs.

Without --yes nothing is deleted. With it, the Mac-wide heavy-step lock of scripts/with-env.sh is
held, so that no build runs meanwhile.
"""

import argparse
import collections
import fcntl
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "target"
HASHED = re.compile(r"^(?P<stem>.+?)-(?P<hash>[0-9a-f]{16})(?P<rest>\..*)?$")
VERSION = re.compile(r"\d+\.\d+\.\d+")


def our_names():
    """Package folders' names, and every name a file of ours can begin with."""
    out = subprocess.run(
        ["cargo", "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    packages, stems = set(), set()
    for package in json.loads(out)["packages"]:
        packages.add(package["name"])
        for name in [package["name"]] + [t["name"] for t in package["targets"]]:
            # "build-script-build" is what every package calls its build script.
            if name.startswith("build-script-"):
                continue
            stems.update({name, name.replace("-", "_"), name.replace("_", "-")})
    return packages, stems | {"lib" + s for s in stems}


def entries(folder):
    """What a folder holds; nothing for a link or what is not a folder."""
    if folder.is_symlink() or not folder.is_dir():
        return []
    with os.scandir(folder) as found:
        return list(found)


def profiles():
    """target/<profile> and target/<platform>/<profile>."""
    found = []
    for first in entries(TARGET):
        if not first.is_dir(follow_symlinks=False):
            continue
        for folder in [Path(first.path)] + [
            Path(e.path) for e in entries(Path(first.path)) if e.is_dir(follow_symlinks=False)
        ]:
            if (folder / ".fingerprint").is_dir() and not (folder / ".fingerprint").is_symlink():
                found.append(folder)
    return found


def size(path):
    """Bytes on disk, links not followed."""
    info = os.lstat(path)
    total = info.st_blocks * 512
    if os.path.isdir(path) and not os.path.islink(path):
        total += sum(size(e.path) for e in entries(Path(path)))
    return total


def read(path):
    try:
        return path.read_text(errors="replace")
    except OSError:
        return ""


class Unit:
    def __init__(self, folder, name, digest):
        self.package, self.hash = name, digest
        self.fingerprint = Path(folder.path)
        files = entries(self.fingerprint)
        self.written = max((e.stat(follow_symlinks=False).st_mtime for e in files), default=0)
        self.records = {e.name: e.path for e in files}
        self.values = {
            read(Path(p[: -len(".json")])).strip()
            for n, p in self.records.items() if n.endswith(".json")
        }
        self.files = []  # in deps/ and examples/
        self.build = None


def superseded(profile, packages, stems):
    """The paths in a profile that a newer build has replaced, fingerprints first."""
    units, known = [], {}
    for folder in entries(profile / ".fingerprint"):
        found = HASHED.match(folder.name)
        if not found or not folder.is_dir(follow_symlinks=False):
            continue
        known[found["hash"]] = None
        if found["stem"] in packages:
            unit = Unit(folder, found["stem"], found["hash"])
            units.append(unit)
            known[unit.hash] = unit

    orphans = []
    for sub in ("deps", "examples"):
        for file in entries(profile / sub):
            found = HASHED.match(file.name)
            if not found or found["stem"] not in stems:
                continue
            if found["hash"] not in known:
                orphans.append(Path(file.path))
            elif known[found["hash"]]:
                known[found["hash"]].files.append(Path(file.path))
    for folder in entries(profile / "build"):
        found = HASHED.match(folder.name)
        if not found or found["stem"] not in packages:
            continue
        if found["hash"] not in known:
            orphans.append(Path(folder.path))
        elif known[found["hash"]]:
            known[found["hash"]].build = Path(folder.path)

    # Clippy builds our crates under hashes of its own, and says so in the dep-info.
    for unit in units:
        infos = [f for f in unit.files if f.suffix == ".d"]
        if unit.build:
            infos += [Path(e.path) for e in entries(unit.build) if e.name.endswith(".d")]
        unit.clippy = any("env-dep:CLIPPY" in read(f) for f in infos)
    ours = {value: unit for unit in units for value in unit.values if value}

    groups = collections.defaultdict(list)
    for unit in units:
        records = {n: p for n, p in unit.records.items() if n.endswith(".json")}
        if not records:
            continue  # not understood: kept
        key = [unit.package]
        for name, path in sorted(records.items()):
            try:
                record = json.loads(read(Path(path)))
                others = []
                for _, crate, _, value in record.get("deps", []):
                    # A dependency's value as cargo writes it in its own fingerprint.
                    made = ours.get(int(value).to_bytes(8, "little").hex())
                    if made and made.package in packages:
                        if crate == "build_script_build":
                            others.append((crate, "ours", made.clippy))
                    elif not crate.startswith("mnemora"):
                        others.append((crate, value))
                key.append((name, others and sorted(map(str, others))) + tuple(
                    str(record.get(field)) for field in
                    ("target", "features", "profile", "compile_kind", "rustflags", "config", "path")
                ))
            except (ValueError, TypeError, AttributeError, OverflowError):
                key.append((name, unit.hash))  # not understood: a group of its own
        linked = any(f.suffix != ".rmeta" and f.suffix != ".d" and f.suffix != ".o" for f in unit.files)
        key += [unit.clippy, linked]
        groups[str(key)].append(unit)

    fingerprints, rest = [], []
    for group in groups.values():
        group.sort(key=lambda u: (u.written, u.hash))
        for unit in group[:-1]:
            fingerprints.append(unit.fingerprint)
            rest += unit.files + ([unit.build] if unit.build else [])
    # A fingerprint goes before its files: stopped halfway, cargo builds the unit again.
    return fingerprints + rest + orphans


def all_but_newest(paths, key):
    groups = collections.defaultdict(list)
    for path in paths:
        groups[key(path)].append(path)
    old = []
    for group in groups.values():
        group.sort(key=lambda p: (os.lstat(p).st_mtime, p.name))
        old += group[:-1]
    return old


def old_products():
    """App bundles, disk images and APKs that newer ones replaced, and old release folders."""
    found = []
    for profile in profiles():
        bundle = profile / "bundle"
        if bundle.is_symlink() or not bundle.is_dir():
            continue
        images = [Path(e.path) for e in entries(bundle / "dmg") if e.name.endswith(".dmg")]
        found += all_but_newest(images, lambda p: VERSION.sub("", p.name))
        # What a failed disk image step leaves.
        found += [
            Path(e.path) for e in entries(bundle / "macos")
            if e.name.startswith("rw.") and e.name.endswith(".dmg")
        ]
    apks = [Path(e.path) for e in entries(TARGET / "apk") if e.name.endswith(".apk")]
    found += all_but_newest(apks, lambda p: VERSION.sub("", p.name))
    versions = [
        Path(e.path) for e in entries(TARGET / "release-out")
        if e.is_dir(follow_symlinks=False) and VERSION.fullmatch(e.name)
    ]
    versions.sort(key=lambda p: tuple(map(int, p.name.split("."))))
    return found + versions[:-1]


def rebuilt_folders():
    """Whole folders that the next build makes again: incremental, docs, Gradle's outputs."""
    android = ROOT / "src-tauri/gen/android"
    found = [TARGET / "doc", android / "build", android / "app/build"]
    for first in entries(TARGET):
        if first.is_dir(follow_symlinks=False):
            folder = Path(first.path)
            found += [folder / "incremental", folder / "doc"]
            found += [
                Path(e.path) / "incremental"
                for e in entries(folder) if e.is_dir(follow_symlinks=False)
            ]
    return [p for p in found if p.is_dir() and not p.is_symlink()]


def wait_for_heavy_steps():
    """Takes the lock under which scripts/with-env.sh builds, unless a parent holds it."""
    if os.environ.get("HEAVY_STEP_HELD"):
        return
    path = Path(os.environ.get("HEAVY_STEP_LOCK") or Path.home() / "Library/Caches/heavy-step.lock")
    path.parent.mkdir(parents=True, exist_ok=True)
    handle = os.open(path, os.O_RDWR | os.O_CREAT, 0o644)
    try:
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        holder = read(path).split("\n")[0]
        print(f"trim: waiting for another heavy step: {holder}", flush=True)
        fcntl.flock(handle, fcntl.LOCK_EX)
    line = f"pid {os.getpid()}, {ROOT}, trim, since {time.strftime('%H:%M:%S')}\n"
    os.ftruncate(handle, 0)
    os.pwrite(handle, line.encode(), 0)
    # Kept open, and so locked, until this ends.


def busy(profile):
    """Takes cargo's locks on a profile; true when a build holds one."""
    for name in (".cargo-lock", ".cargo-build-lock", ".cargo-artifact-lock"):
        try:
            handle = os.open(profile / name, os.O_RDWR | os.O_NOFOLLOW)
        except OSError:
            continue
        try:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            os.close(handle)
            return True
        # Kept open, and so locked, until this ends.
    return False


def shown(bytes_):
    return f"{bytes_ / 1e9:.2f} GB" if bytes_ >= 1e8 else f"{bytes_ / 1e6:.1f} MB"


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--yes", action="store_true", help="delete; without it, only say what")
    parser.add_argument("--list", action="store_true", help="name every path")
    args = parser.parse_args()
    if TARGET.is_symlink():
        sys.exit("trim: target/ is a link; nothing is touched")
    if not TARGET.is_dir() and not rebuilt_folders():
        print("trim: there is no target/ and no build output")
        return
    if args.yes:
        wait_for_heavy_steps()
    try:
        packages, stems = our_names()
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError) as error:
        detail = getattr(error, "stderr", "") or error
        sys.exit(f"trim: cargo metadata failed; nothing is touched\n{detail}")

    plan = []  # (what it is, paths)
    building = []  # profiles that cargo has locked
    for profile in profiles():
        if args.yes and busy(profile):
            print(f"{profile.relative_to(ROOT)}: a build is running, left alone")
            building.append(profile)
            continue
        plan.append((f"{profile.relative_to(ROOT)}, old builds of our crates",
                     superseded(profile, packages, stems)))
    plan.append(("old bundles, APKs and releases", old_products()))
    plan.append(("incremental folders, docs and Gradle outputs",
                 [p for p in rebuilt_folders() if p.parent not in building]))

    total = 0
    for what, paths in plan:
        if not paths:
            continue
        bytes_ = sum(size(p) for p in paths)
        total += bytes_
        print(f"{what}: {len(paths)} paths, {shown(bytes_)}")
        for path in paths:
            if args.list:
                print(f"  {path.relative_to(ROOT)}")
            if args.yes:
                if path.is_dir() and not path.is_symlink():
                    shutil.rmtree(path)
                else:
                    path.unlink(missing_ok=True)
    if args.yes:
        print(f"Deleted {shown(total)}.")
    else:
        print(f"Would delete {shown(total)}. Nothing was deleted; --yes deletes.")


if __name__ == "__main__":
    main()
