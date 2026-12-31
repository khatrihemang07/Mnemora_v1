#!/usr/bin/env python3
"""The workspace's Rust tests, several test programs side by side, the longest first.

The same tests as `cargo test --workspace`. A test that fails is
run once more alone, after all the others, and is always named. Logs are in target/verify/rust,
and the times the order is learned from in target/test-times.json.
"""

import argparse
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target").resolve()
LOGS = TARGET / "verify" / "rust"
TIMES = TARGET / "test-times.json"
CARGO = shutil.which("cargo") or "cargo"
SELECTION = ["--workspace"]  # as `make test-rust`
RESULT = re.compile(r"^test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored;", re.M)

# Each child leads a process group of its own, so that whatever it started goes with it.
running = set()
guard = threading.RLock()


def start(command, **options):
    with guard:
        child = subprocess.Popen(command, start_new_session=True, **options)
        running.add(child)
    return child


def stop(child):
    try:
        os.killpg(child.pid, signal.SIGKILL)
    except OSError:
        pass  # Nothing of the group is left.
    child.wait()
    with guard:
        running.discard(child)


def stop_all(number, _frame):
    guard.acquire()  # Kept, so that nothing new starts.
    for child in list(running):
        try:
            os.killpg(child.pid, signal.SIGKILL)
        except OSError:
            pass
    os._exit(128 + number)


def compile_tests():
    """The test programs cargo built, or None if it did not compile."""
    command = [CARGO, "test", *SELECTION, "--no-run", "--message-format=json-render-diagnostics"]
    # Diagnostics come readable on stderr, which is passed through.
    cargo = start(command, cwd=ROOT, stdout=subprocess.PIPE, text=True)
    programs = []
    for line in cargo.stdout:
        try:
            message = json.loads(line)
        except ValueError:
            print(line, end="", flush=True)
            continue
        if not isinstance(message, dict) or message.get("reason") != "compiler-artifact":
            continue
        if not message.get("executable") or not message["profile"]["test"]:
            continue
        manifest = Path(message["manifest_path"])
        kind = "-".join(message["target"]["kind"])
        name = message["target"]["name"]
        programs.append(
            {
                "key": f"{manifest.parent.name}-{kind}-{name}",
                "label": f"{manifest.parent.name} {kind} {name}",
                "executable": message["executable"],
                "manifest": manifest,
            }
        )
    status = cargo.wait()
    stop(cargo)
    return None if status else programs


def run(program, arguments, limit, log):
    """Runs a test program as cargo would. The status is None if it ran out of time."""
    manifest = program["manifest"]
    environment = dict(
        os.environ,
        CARGO=CARGO,
        CARGO_MANIFEST_DIR=str(manifest.parent),
        CARGO_MANIFEST_PATH=str(manifest),
    )
    began = time.monotonic()
    # A file, not a pipe: a process left behind would hold a pipe open.
    with open(log, "wb") as output:
        child = start(
            [program["executable"], *arguments],
            cwd=manifest.parent,
            env=environment,
            stdin=subprocess.DEVNULL,
            stdout=output,
            stderr=subprocess.STDOUT,
        )
        try:
            status = child.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            status = None
        stop(child)
    return status, log.read_text(errors="replace"), time.monotonic() - began


def read_result(status, text, limit):
    """What a run says: counts, the failed tests, and why it cannot be trusted, if it cannot."""
    found = {"passed": 0, "failed": 0, "ignored": 0, "names": [], "broken": None}
    results = list(RESULT.finditer(text))
    if results:
        last = results[-1]
        found["passed"], found["failed"], found["ignored"] = map(int, last.groups())
        head = text[: last.start()]
        at = head.rfind("\nfailures:\n")
        if found["failed"] and at >= 0:
            for line in head[at + len("\nfailures:\n") :].split("\n"):
                if not line.startswith("    "):
                    break
                found["names"].append(line[4:])
    if status is None:
        found["broken"] = f"ran longer than {limit:g} s"
    elif status < 0:
        found["broken"] = f"crashed (signal {-status})"
    elif not results:
        found["broken"] = f"ended without a result (exit {status})"
    elif status not in (0, 101) or (status and not found["failed"]):
        found["broken"] = f"failed without naming a test (exit {status})"
    elif found["failed"] != len(found["names"]) or (found["failed"] and not status):
        found["broken"] = "did not name its failed tests"
    return found


def has_doc_tests():
    """Whether any doc comment may hold a test. Unsure counts as yes: it only costs time."""
    marker = re.compile(r"^\s*//[/!](?!/)(.*)$")
    elsewhere = re.compile(r"^\s*(/\*[*!](?![*/])|#!?\[(cfg_attr\(.*)?doc\s*=)")
    for folder in ("crates", "src-tauri"):
        for path, folders, files in os.walk(ROOT / folder):
            folders[:] = [f for f in folders if f not in ("target", "gen", "node_modules")]
            for name in files:
                if not name.endswith(".rs"):
                    continue
                blank = True
                for line in Path(path, name).read_text(errors="replace").splitlines():
                    if elsewhere.match(line):
                        return True
                    comment = marker.match(line)
                    if not comment:
                        blank = True
                        continue
                    body = comment.group(1)
                    if body.lstrip().startswith(("```", "~~~")):
                        return True
                    if blank and body.startswith("     ") and body.strip():
                        return True
                    blank = not body.strip()
    return False


def run_doc_tests():
    """Whether they passed, and how many passed and were ignored."""
    log = LOGS / "doc.log"
    with open(log, "wb") as output:
        child = start(
            [CARGO, "test", *SELECTION, "--doc"],
            cwd=ROOT,
            stdin=subprocess.DEVNULL,
            stdout=output,
            stderr=subprocess.STDOUT,
        )
        status = child.wait()
        stop(child)
    text = log.read_text(errors="replace")
    counts = [tuple(map(int, found)) for found in RESULT.findall(text)]
    if status:
        print(f"--- documentation tests failed\n{text}", flush=True)
    return not status, sum(c[0] for c in counts), sum(c[2] for c in counts)


def read_times():
    try:
        times = json.loads(TIMES.read_text())
        return {k: float(v) for k, v in times.items() if isinstance(v, (int, float))}
    except (OSError, ValueError, AttributeError):
        return {}


def write_times(times):
    try:
        partial = TIMES.with_suffix(".tmp")
        partial.write_text(json.dumps(times, indent=1, sort_keys=True))
        partial.replace(TIMES)
    except OSError as error:
        print(f"could not keep the test times: {error}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("-j", "--jobs", type=int, default=6, help="programs at a time")
    parser.add_argument("--timeout", type=float, default=400, help="seconds for one program")
    options = parser.parse_args()
    for number in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(number, stop_all)

    began = time.monotonic()
    LOGS.mkdir(parents=True, exist_ok=True)
    programs = compile_tests()
    if not programs:
        why = "compiling failed" if programs is None else "cargo built no test program"
        print(f"rust tests: {why}, {time.monotonic() - began:.0f} s")
        return 1

    times = read_times()
    # A program not timed yet may be the longest, so it goes first.
    programs.sort(key=lambda p: -times.get(p["key"], float("inf")))

    def first_run(program):
        log = LOGS / f"{program['key']}.log"
        status, text, seconds = run(program, [], options.timeout, log)
        found = read_result(status, text, options.timeout)
        if found["broken"] or found["failed"]:
            what = found["broken"] or f"{found['failed']} failed"
            print(f"{program['label']}: {what}", flush=True)
        return program, found, text, seconds

    with ThreadPoolExecutor(max(1, options.jobs)) as pool:
        done = list(pool.map(first_run, programs))
    write_times({program["key"]: round(seconds, 2) for program, _, _, seconds in done})

    broken = [(program, found, text) for program, found, text, _ in done if found["broken"]]
    for program, found, text in broken:
        print(f"--- {program['label']} {found['broken']}; the end of its output:")
        print("\n".join(text.splitlines()[-60:]))

    passed = sum(found["passed"] for _, found, _, _ in done)
    ignored = sum(found["ignored"] for _, found, _, _ in done)
    docs_passed = True
    if has_doc_tests():
        docs_passed, more_passed, more_ignored = run_doc_tests()
        passed += more_passed
        ignored += more_ignored

    alone, failed = [], []
    for program, found, _, _ in done:
        if found["broken"]:
            continue
        for number, name in enumerate(found["names"]):
            print(f"running again alone: {program['label']}: {name}", flush=True)
            log = LOGS / f"{program['key']}.alone-{number}.log"
            status, text, _ = run(program, [name, "--exact"], options.timeout, log)
            again = read_result(status, text, options.timeout)
            if not again["broken"] and not again["failed"] and again["passed"]:
                alone.append(f"{program['label']}: {name}")
            else:
                failed.append(f"{program['label']}: {name}")
                print(f"--- {program['label']}: {name} failed again\n{text}", flush=True)

    for name in alone:
        print(f"passed only when run alone: {name}")
    for name in failed:
        print(f"FAILED: {name}")
    for program, found, _ in broken:
        print(f"FAILED: {program['label']} {found['broken']}")
    if not docs_passed:
        print("FAILED: documentation tests")
    extra = f", {len(broken)} broken programs" if broken else ""
    print(
        f"rust tests: {len(programs)} programs, {passed} passed, {len(failed)} failed, "
        f"{len(alone)} passed only alone, {ignored} ignored{extra}, "
        f"{time.monotonic() - began:.0f} s"
    )
    return 1 if failed or broken or not docs_passed else 0


if __name__ == "__main__":
    sys.exit(main())
