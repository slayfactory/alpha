#!/usr/bin/env python3
"""land_pytest.py [pytest args] - the full test suite the way the landing scripts run it (owner 14.12: speed first).

Phase 1: everything except tests marked `serial`, in parallel (`-n auto`) when pytest-xdist is installed, else serially.
Phase 2: the tests marked `@pytest.mark.serial` (they fail only in parallel: shared global state), one process, no xdist; skipped when no file holds the mark.
A pytest `addopts` of the tested tree is neutralised (`-o addopts=`): a config line such as `-k x` must not shrink the run. The tree is the current directory; only ITS config
is read (`-c`, `--rootdir`, `--confcutdir`): a pytest.ini / conftest.py in a folder above it is never picked up.
PASS is a count, never an exit code: exit 0 of every phase AND at least one test passed AND no failed / error row AND passed + skipped + xfailed + xpassed
over both phases == the number of tests an independent `--collect-only` finds (so a deselected, unselected or never-collected test is a refusal, as is
«no tests collected»). A summary line that cannot be read is a refusal too. Output of the phases is echoed as it comes; the verdict line is `land_pytest: PASS ...` or `land_pytest: REFUSED ...`, both ending in `(wall N.N s)` (the whole run, TK-1091); the landing scripts copy that line into their log.
Env: LAND_PYTEST_JOBS (default "auto"); LAND_PYTEST_DIST (xdist `--dist` mode of phase 1, e.g. worksteal; default none = load; TK-1097 item 7); LAND_PYTEST_SERIAL=1 forces the serial path (measuring, or an xdist doubt); LAND_REMOTE=<path of a repo's tools/land_remote.py> (an optional project extension, set by the repo's own landing wrapper only) hands the whole run to a remote runner, same arguments, same last line, same exit code (3 = the remote machine refused). The landing scripts run this under a clean
environment (land_lib.sh), so neither variable nor a PYTEST_* / PYTHON* one reaches it from the caller's shell.
"""
import importlib.util
import os
import re
import subprocess
import sys
import tempfile
import threading
import time


MARK = re.compile(r"^\s*(@pytest\.mark\.serial\b|pytestmark\s*=.*\bserial\b)", re.M)   # a decorator or a module mark, not the word in a string
COUNT = re.compile(r"(\d+) (passed|failed|errors?|skipped|deselected|xfailed|xpassed|warnings?|rerun)\b")
KINDS = {"passed": "passed", "failed": "failed", "error": "error", "errors": "error", "skipped": "skipped", "deselected": "deselected",
         "xfailed": "xfailed", "xpassed": "xpassed", "warning": "warnings", "warnings": "warnings", "rerun": "rerun"}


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


def own_config(tree):
    """The tested tree's own pytest config file (pytest.ini, else pyproject.toml / tox.ini / setup.cfg holding a pytest section), else a fresh empty one:
    with `-c <it> --rootdir <tree> --confcutdir <tree>` nothing ABOVE the tree (a pytest.ini or conftest.py of a parent folder) is read."""
    for name, marker in (("pytest.ini", ""), ("pyproject.toml", "[tool.pytest.ini_options]"), ("tox.ini", "[pytest]"), ("setup.cfg", "[tool:pytest]")):
        f = os.path.join(tree, name)
        if os.path.isfile(f):
            if not marker or marker in open(f, encoding="utf-8", errors="replace").read():
                return f
    f = os.path.join(tempfile.mkdtemp(prefix="land-pytest-"), "pytest.ini")
    open(f, "w").write("[pytest]\n")
    return f


def run(cmd, echo=True):
    """(returncode, output) of cmd, stderr merged; the output is echoed line by line when echo."""
    env = dict(os.environ, PYTHONIOENCODING="utf-8")   # one encoding end to end (a clean environment has no locale hint: cp1251 / cp1252 consoles cannot encode every test id)
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace", bufsize=1, env=env)
    lines = []
    for line in p.stdout:
        if echo:
            sys.stdout.write(line)
            sys.stdout.flush()
        lines.append(line)
    return p.wait(), "".join(lines)


def summary(out):
    """The counts of pytest's last summary line («3 passed, 1 skipped in 0.5s», «no tests ran in 0.01s») as a dict, or None when none can be read."""
    for line in reversed([x.strip(" =") for x in out.splitlines() if x.strip()]):
        if re.search(r"\bin [0-9.]+s\b", line):
            if line.startswith("no tests ran"):
                return {}
            found = COUNT.findall(line)
            if found:
                c = {}
                for n, kind in found:
                    c[KINDS[kind]] = c.get(KINDS[kind], 0) + int(n)
                return c
    return None


def collected(out):
    """The test count of `--collect-only -q` («657 tests collected in 2.5s», «no tests collected»), or None when unreadable (also on a collection error)."""
    if re.search(r"^(ERROR |\d+ errors? )", out, re.M) or re.search(r"\b\d+ errors? in\b", out):
        return None
    m = re.search(r"(?:(\d+)/)?(\d+) tests? collected", out)
    if m:
        return int(m.group(1) or m.group(2))
    return 0 if re.search(r"no tests collected", out) else None


def main(args):
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    remote = os.environ.get("LAND_REMOTE", "")
    if remote:      # the remote path (TK-1091 v2): the repo's own landing wrapper sets this variable itself (an optional project extension), only for a repo that carries tools/land_remote.py and only without --local; the same run on the remote machine's cores
        return subprocess.call([sys.executable, remote] + list(args))
    paths = [a for a in args if not a.startswith("-") and os.path.exists(a)] or ["."]
    xdist = importlib.util.find_spec("xdist") is not None and not os.environ.get("LAND_PYTEST_SERIAL")
    t0 = time.monotonic()   # wall seconds of the whole run (both phases + the collect count): the verdict line carries them (TK-1091)
    tree = os.getcwd()   # the merged tree: the landing scripts run this in it
    base = [sys.executable, "-m", "pytest", "-o", "addopts=", "-c", own_config(tree), "--rootdir", tree, "--confcutdir", tree]
    dist = os.environ.get("LAND_PYTEST_DIST", "")      # xdist's --dist mode for phase 1 only (the collect-only count runs without xdist and would refuse the option); "" = xdist's default (load)
    p1 = base + (["-n", os.environ.get("LAND_PYTEST_JOBS", "auto")] + (["--dist", dist] if dist else []) if xdist else []) + ["-m", "not serial"] + args
    print("land_pytest: phase 1 (%s): %s" % ("parallel" if xdist else "serial - xdist absent or forced off", " ".join(p1[2:])), flush=True)
    col = {}
    t = threading.Thread(target=lambda: col.update(rc_out=run(base + ["--collect-only", "-q", "-p", "no:xdist"] + [a for a in args if a not in ("-q", "-v", "-qq")], echo=False)))
    t.start()   # the independent count runs beside phase 1 (a few seconds hidden in a multi-minute run)
    results = [run(p1)]
    if has_mark(paths):
        p2 = base + ["-m", "serial"] + args
        print("land_pytest: phase 2 (serial group): " + " ".join(p2[2:]), flush=True)
        results.append(run(p2))
    t.join()
    total = collected(col["rc_out"][1])
    why = []
    tot = {}
    for rc, out in results:
        s = summary(out)
        if rc not in (0, 5):
            why.append("pytest exit code %d" % rc)
        if s is None:
            why.append("a summary line could not be read")
            continue
        for k, v in s.items():
            tot[k] = tot.get(k, 0) + v
    if tot.get("failed") or tot.get("error"):
        why.append("%d failed, %d error" % (tot.get("failed", 0), tot.get("error", 0)))
    ran = sum(tot.get(k, 0) for k in ("passed", "skipped", "xfailed", "xpassed"))
    if tot.get("passed", 0) + tot.get("xpassed", 0) < 1:
        why.append("no test passed (no tests collected counts as a refusal)")
    if total is None:
        why.append("the collected count could not be read")
    elif ran != total:
        why.append("%d tests collected but %d passed + skipped + xfailed (the rest were deselected or never ran)" % (total, ran))
    if why:
        print("land_pytest: REFUSED - " + "; ".join(dict.fromkeys(why)) + " (wall %.1f s)" % (time.monotonic() - t0), flush=True)
        return next((rc for rc, _ in results if rc not in (0, 5)), 1)
    print("land_pytest: PASS - %d collected = %d passed + %d skipped + %d xfailed + %d xpassed (wall %.1f s)" % (
        total, tot.get("passed", 0), tot.get("skipped", 0), tot.get("xfailed", 0), tot.get("xpassed", 0), time.monotonic() - t0), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
