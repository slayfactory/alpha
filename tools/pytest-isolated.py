#!/usr/bin/env python3
"""TK-993: every test file in its own pytest process (the `py` gate of tools/vps-check.sh).

The test files of tools/p42 set `sys.path` / `os.environ` at import time and import same-named modules from different
folders (`lib` in tk960 / tk985 / tk991 and tools/p42, `report`, `tk674_level` reads TK674_* at import). In ONE process the
first importer wins and the later files fail with AttributeError / FileNotFoundError that no file shows alone.
Usage: pytest-isolated.py [pytest options] file.py [file.py ...]   (an argument ending in .py is a file, the rest go to pytest;
PYGATE_JOBS = parallel processes, default 4). Exit 0 when every file passed; a file that collects nothing (pytest rc 5) is printed and counts as red; skipped / deselected counts are printed."""
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor


def one(f, opts):
    p = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "--tb=short", *opts, f],
                       capture_output=True, text=True, encoding="utf-8", errors="replace")
    return f, p.returncode, p.stdout + p.stderr


def counts(out, word):
    """Number before `word` (passed / skipped / deselected) in the pytest summary line; 0 when absent."""
    m = re.search(r"(\d+) " + word, (out.rstrip().splitlines() or [""])[-1])
    return int(m.group(1)) if m else 0


def main(argv):
    files = [a for a in argv if a.endswith(".py")]
    opts = [a for a in argv if not a.endswith(".py")]
    with ThreadPoolExecutor(int(os.environ.get("PYGATE_JOBS", "4"))) as ex:
        res = list(ex.map(lambda f: one(f, opts), files))
    red = [(f, out) for f, rc, out in res if rc not in (0, 5)]
    empty = [f for f, rc, _ in res if rc == 5]           # rc 5 = nothing collected: never silent, and not a pass
    for f, out in red:
        print(f"=== {f}")
        print("\n".join(out.rstrip().splitlines()[-25:]))
    tot = sum(counts(out, "passed") for _, _, out in res)
    skipped = [(f, counts(out, "skipped")) for f, _, out in res if counts(out, "skipped")]
    desel = [(f, counts(out, "deselected")) for f, _, out in res if counts(out, "deselected")]
    print(f"pytest-isolated: {len(files)} files, {len(red)} red, {len(empty)} empty (rc 5), {tot} tests passed, "
          f"{sum(n for _, n in skipped)} skipped in {len(skipped)} files, {sum(n for _, n in desel)} deselected")
    for label, rows in (("skipped", skipped), ("deselected", desel)):
        if rows:
            print(f"  {label}: " + ", ".join(f"{f} {n}" for f, n in rows))
    if empty:
        print("  EMPTY (nothing collected, counted as red): " + " ".join(empty))
    if red:
        print("  RED: " + " ".join(f for f, _ in red))
    return 1 if red or empty else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
