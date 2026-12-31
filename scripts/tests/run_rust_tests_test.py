#!/usr/bin/env python3
"""run_rust_tests.py against a stub cargo and stub test programs. Run with python3."""

import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "run_rust_tests.py"

CARGO = """#!{python}
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
plan = json.load(open(os.path.join(here, "plan.json")))
with open(os.path.join(here, "cargo.log"), "a") as log:
    log.write(" ".join(sys.argv[1:]) + "\\n")
if "--doc" in sys.argv:
    status = plan["doc"]
    word = "FAILED" if status else "ok"
    print(f"test result: {{word}}. 2 passed; {{1 if status else 0}} failed; 0 ignored;")
    sys.exit(status)
if plan["compile"]:
    print("error[E0308]: mismatched types", file=sys.stderr)
    sys.exit(101)
for artifact in plan["artifacts"]:
    print(json.dumps(artifact))
"""

# How a test program behaves is its name. It prints what libtest prints.
PROGRAM = """#!{python}
import os, signal, subprocess, sys, time
kind = {kind!r}
here = os.path.dirname(os.path.abspath(__file__))
alone = "--exact" in sys.argv
with open(os.path.join(here, "runs.log"), "a") as log:
    log.write(f"{{kind}} {{' '.join(sys.argv[1:])}} cwd={{os.getcwd()}} "
              f"manifest={{os.environ.get('CARGO_MANIFEST_DIR')}}\\n")

def result(passed, failed=(), ignored=0):
    if failed:
        print("\\nfailures:\\n\\n---- " + failed[0] + " stdout ----\\ndetail of " + failed[0])
        print("\\n\\nfailures:")
        for name in failed:
            print("    " + name)
        print()
    word = "FAILED" if failed else "ok"
    print(f"test result: {{word}}. {{passed}} passed; {{len(failed)}} failed; {{ignored}} ignored; 0 measured")
    sys.exit(101 if failed else 0)

if kind == "good":
    result(3, ignored=1)
elif kind == "flaky":
    result(1) if alone else result(2, ["mod::sometimes"])
elif kind == "bad":
    result(0, ["mod::never"]) if alone else result(1, ["mod::never"])
elif kind == "vanishes":
    result(0) if alone else result(1, ["mod::gone"])
elif kind == "crash":
    print("running 1 test", flush=True)
    os.kill(os.getpid(), signal.SIGKILL)  # SIGSEGV would open macOS's crash window.
elif kind == "quiet":
    sys.exit(0)
elif kind == "unnamed":
    print("test result: ok. 1 passed; 0 failed; 0 ignored;")
    sys.exit(101)
elif kind == "hang":
    child = subprocess.Popen(["/bin/sleep", "60"])
    open(os.path.join(here, "sleeper.pid"), "w").write(str(child.pid))
    time.sleep(60)
"""


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


class Runner(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp()).resolve()
        self.addCleanup(shutil.rmtree, self.root)
        (self.root / "scripts").mkdir()
        shutil.copy(SCRIPT, self.root / "scripts")
        self.bin = self.root / "bin"
        self.bin.mkdir()
        self.program(self.bin / "cargo", CARGO.format(python=sys.executable))
        (self.root / "crates").mkdir()

    def program(self, path, text):
        path.write_text(text)
        path.chmod(0o755)

    def plan(self, *kinds, compile=0, doc=0):
        artifacts = []
        for kind in kinds:
            folder = self.root / "crates" / f"crate-{kind}"
            folder.mkdir(parents=True, exist_ok=True)
            self.program(self.bin / kind, PROGRAM.format(python=sys.executable, kind=kind))
            artifacts.append(
                {
                    "reason": "compiler-artifact",
                    "manifest_path": str(folder / "Cargo.toml"),
                    "target": {"kind": ["lib"], "name": kind},
                    "profile": {"test": True},
                    "executable": str(self.bin / kind),
                }
            )
        (self.bin / "plan.json").write_text(
            json.dumps({"artifacts": artifacts, "compile": compile, "doc": doc})
        )

    def environment(self):
        environment = dict(os.environ, PATH=f"{self.bin}:/usr/bin:/bin")
        environment.pop("CARGO_TARGET_DIR", None)
        return environment

    def command(self, *arguments):
        return [sys.executable, str(self.root / "scripts" / SCRIPT.name), *arguments]

    def run_tests(self, *arguments):
        done = subprocess.run(
            self.command(*arguments),
            env=self.environment(),
            capture_output=True,
            text=True,
            timeout=25,
        )
        return done.returncode, done.stdout + done.stderr

    def runs(self):
        return (self.bin / "runs.log").read_text().splitlines()

    def test_all_pass_in_their_crates_folders(self):
        self.plan("good")
        status, output = self.run_tests()
        self.assertEqual(status, 0, output)
        self.assertIn("1 programs, 3 passed, 0 failed, 0 passed only alone, 1 ignored", output)
        folder = self.root / "crates" / "crate-good"
        self.assertEqual(self.runs(), [f"good  cwd={folder} manifest={folder}"])
        self.assertIn("--no-run", (self.bin / "cargo.log").read_text())
        self.assertNotIn("--doc", (self.bin / "cargo.log").read_text())

    def test_a_test_that_passes_alone_is_named_and_does_not_fail(self):
        self.plan("good", "flaky")
        status, output = self.run_tests()
        self.assertEqual(status, 0, output)
        self.assertIn("passed only when run alone: crate-flaky lib flaky: mod::sometimes", output)
        self.assertIn("2 programs, 5 passed, 0 failed, 1 passed only alone", output)
        self.assertIn("flaky mod::sometimes --exact", self.runs()[-1])

    def test_a_test_that_fails_twice_fails_the_whole(self):
        self.plan("bad", "good")
        status, output = self.run_tests("--jobs", "1")
        self.assertEqual(status, 1, output)
        self.assertIn("FAILED: crate-bad lib bad: mod::never", output)
        self.assertIn("detail of mod::never", output)
        self.assertIn("2 programs, 4 passed, 1 failed", output)
        # The second run comes after all the others.
        self.assertIn("bad mod::never --exact", self.runs()[-1])

    def test_a_name_that_runs_nothing_alone_is_not_excused(self):
        self.plan("vanishes")
        status, output = self.run_tests()
        self.assertEqual(status, 1, output)
        self.assertIn("FAILED: crate-vanishes lib vanishes: mod::gone", output)

    def test_crashes_and_silent_ends_fail_the_whole(self):
        self.plan("crash", "quiet", "unnamed", "good")
        status, output = self.run_tests()
        self.assertEqual(status, 1, output)
        self.assertIn("crate-crash lib crash crashed (signal 9)", output)
        self.assertIn("crate-quiet lib quiet ended without a result", output)
        self.assertIn("crate-unnamed lib unnamed failed without naming a test", output)
        self.assertIn("3 broken programs", output)

    def test_a_program_out_of_time_is_killed_with_what_it_started(self):
        self.plan("hang")
        status, output = self.run_tests("--timeout", "2")
        self.assertEqual(status, 1, output)
        self.assertIn("ran longer than 2 s", output)
        time.sleep(0.2)
        self.assertFalse(alive(int((self.bin / "sleeper.pid").read_text())))

    def test_a_signal_stops_everything(self):
        self.plan("hang")
        child = subprocess.Popen(
            self.command(), env=self.environment(), stdout=subprocess.DEVNULL
        )
        marker = self.bin / "sleeper.pid"
        deadline = time.monotonic() + 10
        while not (marker.exists() and marker.read_text()) and time.monotonic() < deadline:
            time.sleep(0.05)
        child.send_signal(signal.SIGTERM)
        self.assertEqual(child.wait(timeout=10), 128 + signal.SIGTERM)
        time.sleep(0.2)
        self.assertFalse(alive(int(marker.read_text())))

    def test_a_compile_failure_shows_the_error_and_runs_nothing(self):
        self.plan("good", compile=1)
        status, output = self.run_tests()
        self.assertEqual(status, 1, output)
        self.assertIn("error[E0308]: mismatched types", output)
        self.assertIn("compiling failed", output)
        self.assertFalse((self.bin / "runs.log").exists())

    def test_no_test_program_is_a_failure(self):
        self.plan()
        status, output = self.run_tests()
        self.assertEqual(status, 1, output)
        self.assertIn("no test program", output)

    def test_documentation_tests_run_when_there_are_some(self):
        self.plan("good", doc=101)
        source = self.root / "crates" / "crate-good" / "src"
        source.mkdir()
        (source / "lib.rs").write_text("//! Adds.\n//!\n//! ```\n//! assert!(true);\n//! ```\n")
        status, output = self.run_tests()
        self.assertEqual(status, 1, output)
        self.assertIn("--doc", (self.bin / "cargo.log").read_text())
        self.assertIn("FAILED: documentation tests", output)
        self.assertIn("5 passed", output)

    def test_the_longest_of_the_last_run_goes_first(self):
        self.plan("good", "flaky")
        times = self.root / "target" / "test-times.json"
        times.parent.mkdir()
        times.write_text(json.dumps({"crate-good-lib-good": 1, "crate-flaky-lib-flaky": 9}))
        self.run_tests("--jobs", "1")
        self.assertTrue(self.runs()[0].startswith("flaky"), self.runs())
        self.assertEqual(
            sorted(json.loads(times.read_text())), ["crate-flaky-lib-flaky", "crate-good-lib-good"]
        )

    def test_broken_times_are_ignored(self):
        self.plan("good")
        times = self.root / "target" / "test-times.json"
        times.parent.mkdir()
        for broken in ("{not json", "[1, 2]", '{"crate-good-lib-good": "long"}'):
            times.write_text(broken)
            status, output = self.run_tests()
            self.assertEqual(status, 0, output)


if __name__ == "__main__":
    unittest.main()
