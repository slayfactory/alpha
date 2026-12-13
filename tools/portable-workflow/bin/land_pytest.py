#!/usr/bin/env python3
"""land_pytest.py [pytest args] - the full test suite the way the landing scripts run it (owner 14.12: speed first).

Phase 1: everything except tests marked `serial`, in parallel (`-n auto`) when pytest-xdist is installed, else serially.
Phase 2: the tests marked `@pytest.mark.serial` (they fail only in parallel: shared global state), one process, no xdist; skipped when no file holds the mark.
Never drops a test: phase 1 + phase 2 = the whole suite. Exit code: the first non-zero of the two (pytest's 5 = nothing collected counts as 0).
Env: LAND_PYTEST_JOBS (default "auto"); LAND_PYTEST_SERIAL=1 forces the serial path (measuring, or an xdist doubt).
"""
import importlib.util
import os
import re
import subprocess
import sys


MARK = re.compile(r"^\s*(@pytest\.mark\.serial\b|pytestmark\s*=.*\bserial\b)", re.M)   # a decorator or a module mark, not the word in a string


def has_mark(paths):
    for p in paths:
        if os.path.isfile(p):
            files = [p]
        else:
            files = [os.path.join(d, f) for d, _, fs in os.walk(p) for f in fs if f.endswith(".py")]
        for f in files:
            try:
                if MARK.search(open(f, encoding="utf-8", errors="replace").read()):
                    return True
            except OSError:
                pass
    return False


def main(args):
    paths = [a for a in args if not a.startswith("-") and os.path.exists(a)] or ["."]
    xdist = importlib.util.find_spec("xdist") is not None and not os.environ.get("LAND_PYTEST_SERIAL")
    base = [sys.executable, "-m", "pytest"]
    p1 = base + (["-n", os.environ.get("LAND_PYTEST_JOBS", "auto")] if xdist else []) + ["-m", "not serial"] + args
    print("land_pytest: phase 1 (%s): %s" % ("parallel" if xdist else "serial - xdist absent or forced off", " ".join(p1[2:])), flush=True)
    rc1 = subprocess.call(p1)
    rc2 = 0
    if has_mark(paths):
        p2 = base + ["-m", "serial"] + args
        print("land_pytest: phase 2 (serial group): " + " ".join(p2[2:]), flush=True)
        rc2 = subprocess.call(p2)
    rc1 = 0 if rc1 == 5 else rc1
    rc2 = 0 if rc2 == 5 else rc2
    return rc1 or rc2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
