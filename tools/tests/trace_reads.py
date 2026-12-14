"""TK-1083: MEASURE which files of the real repository each test file reads (the ground truth the static scan of test_map_covers.py is held against).

  trace:   python tools/tests/trace_reads.py --run-each <out dir> <jobs> tools/tests/test_*.py     (one pytest process per test file: exact attribution; the way to measure)
           python tools/tests/trace_reads.py --run <out dir> <pytest args>                     (one pytest session, e.g. `-n auto`: faster, but a worker's reads leak between its tests)
  report:  python tools/tests/trace_reads.py --report <out dir> [--map FILE]     one line per (test file, path) the map does NOT route to that test

How: an audit hook records every `open` / `os.listdir` / `os.scandir` / `glob.glob` and wraps `os.stat` / `os.lstat` (an existence check is a read too: a deleted or added file changes the
answer) of a path inside the repository; the current test file comes from the pytest collect / run hooks and, for a python child process, from TRACE_READS_TEST (sitecustomize).
Reads of temp directories and of `.git` / `__pycache__` are dropped. What it cannot see: a child that is not python (bash, git), a read by an extension module that bypasses the audit hooks.
It is a one-off measurement tool, never part of a landing run: the full suite under it is slow on the PC, run it on srv (systemd-run).
"""
import atexit
import glob as _glob
import json
import os
import subprocess
import sys
import tempfile

OUT = os.environ.get("TRACE_READS_OUT")
ROOT = os.path.normcase(os.path.abspath(os.environ.get("TRACE_READS_ROOT") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")))
CURRENT = [os.environ.get("TRACE_READS_TEST") or "?"]
SEEN = {}          # test file -> set of repo-relative paths
_BUSY = [False]
INSTALLED = []
WHY = os.environ.get("TRACE_READS_WHY")
SKIP = (".git/", "__pycache__/", ".pytest_cache/", ".claude/worktrees/")


PLUMBING = ("/os.py", "/pathlib", "/genericpath.py", "/posixpath.py", "/ntpath.py", "/glob.py", "/fnmatch.py", "/shutil.py", "/tempfile.py", "/trace_reads.py")
NOISE = ("/importlib/metadata", "/linecache.py", "/traceback.py", "/inspect.py", "/warnings.py", "/_pytest/", "/pluggy/", "/xdist/", "/execnet/", "/coverage/", "/py/_", "/unittest/")


def from_noise(frame, kind):
    """True when the access is made on behalf of the test runner, not of the test: source lines for a traceback, pytest's own collection, a stdlib scan of sys.path.
    The first frame above the path plumbing (os / pathlib / shutil ...) decides: the import system listing sys.path is noise, its `open` of a module source is a read."""
    f, in_glob = frame, False
    while f is not None:
        fn = f.f_code.co_filename.replace("\\", "/")
        if fn.startswith("<frozen importlib"):
            return kind != "o"
        if not (fn.startswith("<frozen ") or any(x in fn for x in PLUMBING)):
            return any(x in fn for x in NOISE) or (in_glob and kind == "l")     # the scandir inside glob.glob: the `g:` entry (the pattern) says what is read
        in_glob = in_glob or fn.endswith("/glob.py")
        f = f.f_back
    return False


def note(p, kind="o"):
    if _BUSY[0] or isinstance(p, int):
        return
    if from_noise(sys._getframe(1), kind):
        return
    _BUSY[0] = True
    try:
        if isinstance(p, bytes):
            p = os.fsdecode(p)
        a = os.path.normcase(os.path.abspath(os.fspath(p)))
        if a == ROOT or not a.startswith(ROOT + os.sep):
            return
        rel = a[len(ROOT) + 1:].replace(os.sep, "/")
        if rel.startswith(SKIP) or "/__pycache__/" in rel or rel.endswith(".pyc") or rel == ".git":
            return
        SEEN.setdefault(CURRENT[0], set()).add(kind + ":" + rel)
        if WHY and WHY in rel:           # TRACE_READS_WHY=<substring>: print who touched it
            import traceback
            sys.stderr.write("TRACE %s %s:%s\n%s\n" % (CURRENT[0], kind, rel, "".join(traceback.format_stack(sys._getframe(2), 6))))
    except (TypeError, ValueError):
        pass
    finally:
        _BUSY[0] = False


def hook(event, args):
    kind = {"open": "o", "os.listdir": "l", "os.scandir": "l", "glob.glob": "g"}.get(event)
    if kind and args and args[0] is not None:
        note(args[0], kind)


def install():
    if INSTALLED:
        return
    INSTALLED.append(1)
    sys.addaudithook(hook)
    for name in ("stat", "lstat"):
        real = getattr(os, name)

        def wrapped(path, *a, _real=real, **k):
            note(path, "s")
            return _real(path, *a, **k)
        setattr(os, name, wrapped)
    atexit.register(flush)


def flush():
    if not OUT or not SEEN:
        return
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "%d.json" % os.getpid()), "w", encoding="utf-8") as f:
        json.dump({k: sorted(v) for k, v in SEEN.items()}, f)


# ---- pytest plugin (-p trace_reads) ----
def pytest_configure(config):
    install()


def pytest_collectstart(collector):
    p = getattr(collector, "path", None) or getattr(collector, "fspath", None)
    if p and os.path.basename(str(p)).startswith("test_"):
        CURRENT[0] = os.path.basename(str(p))
        os.environ["TRACE_READS_TEST"] = CURRENT[0]


def pytest_runtest_setup(item):
    p = getattr(item, "path", None) or getattr(item, "fspath", None)
    CURRENT[0] = os.path.basename(str(p))
    os.environ["TRACE_READS_TEST"] = CURRENT[0]


def merge(out):
    res = {}
    for n in os.listdir(out):
        if n.endswith(".json"):
            for t, ps in json.load(open(os.path.join(out, n), encoding="utf-8")).items():
                res.setdefault(t, set()).update(ps)
    return res


def run(out, pytest_args):
    here = os.path.dirname(os.path.abspath(__file__))
    sc = tempfile.mkdtemp(prefix="trace-sc-")
    open(os.path.join(sc, "sitecustomize.py"), "w", encoding="utf-8").write(
        "import sys\nsys.path.insert(0, %r)\nimport trace_reads\ntrace_reads.install()\n" % here)
    # no byte-code cache: a module loaded from a warm .pyc is never `open`ed, its source would stay invisible (the first run of a worker would see it, the next not)
    env = dict(os.environ, TRACE_READS_OUT=out, PYTHONPATH=os.pathsep.join([sc, here, os.environ.get("PYTHONPATH", "")]),
               PYTHONDONTWRITEBYTECODE="1", PYTHONPYCACHEPREFIX=os.path.join(sc, "no-pycache"))
    return subprocess.call([sys.executable, "-m", "pytest", "-p", "trace_reads"] + pytest_args, env=env)


def tracked():
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
    out = subprocess.run(["git", "ls-files", "-z"], cwd=root, capture_output=True, text=True, encoding="utf-8").stdout.split("\0")
    return [f for f in out if f]


def expand(entry, files):
    """A traced entry `<kind>:<path>` -> [(tracked file, light)]: an open = that file's CONTENT (light False); a stat = its existence, a directory listing = the existence of its direct
    children, a glob = the existence of its matches (light True: only an added or a deleted path changes the answer)."""
    import fnmatch
    kind, _, p = entry.partition(":")
    if kind == "o":
        return [(p, False)] if p in files else []
    if kind == "s":
        return [(p, True)] if p in files else []
    if kind == "l":
        pre = p.rstrip("/") + "/"
        return [(f, True) for f in files if f.startswith(pre) and "/" not in f[len(pre):]]
    if kind == "g":
        return [(f, True) for f in files if fnmatch.fnmatchcase(f, p)]
    return []


# existence reads whose answer cannot change the test's result (the reason is the proof; read the test before adding a line)
VACUOUS = {("test_land_select.py", ("docs/", "kb/")): "RealMap::test_every_tracked_path_is_classified skips every path under docs/ and kb/ before it looks at anything else"}


def routed(rules, path, test, light):
    """True when the map selects `test` for a change of `path`: FORCE_FULL paths, an ordinary row naming the test (or FULL); for a light read also an `@AD:` row (an added / deleted path)."""
    import land_select
    if any(r.search(path) for r in land_select.FORCE_FULL):
        return True
    if light and any(t == test and path.startswith(pre) for (t, pre) in VACUOUS):
        return True
    return any(r[0].search(path) and (r[1] == ["FULL"] or ("tools/tests/" + test) in r[1]) and (r.only is None or light) for r in rules)


def unrouted(res, rules, files):
    """[(test, file, light)] read by the test and not routed to it by the map. A test file reading ITSELF is `@self`; another test module it imports (test_land_select -> test_land) is a read like any."""
    bad = []
    for t in sorted(res):
        if not t.startswith("test_"):
            continue
        need = {}
        for e in res[t]:
            for p, light in expand(e, files):
                if p != "tools/tests/" + t and not p.startswith("tools/tests/__pycache__"):
                    need[p] = need.get(p, True) and light
        bad += [(t, p, light) for p, light in sorted(need.items()) if not routed(rules, p, t, light)]
    return bad


def run_each(out, files, jobs):
    """One pytest PROCESS per test file, `jobs` at a time: everything a process does belongs to its one test file (no xdist attribution leak, no module that an earlier test
    already imported hiding the read from a later one)."""
    import concurrent.futures
    here = os.path.dirname(os.path.abspath(__file__))
    sc = tempfile.mkdtemp(prefix="trace-sc-")
    open(os.path.join(sc, "sitecustomize.py"), "w", encoding="utf-8").write(
        "import sys\nsys.path.insert(0, %r)\nimport trace_reads\ntrace_reads.install()\n" % here)

    def one(f):
        env = dict(os.environ, TRACE_READS_OUT=out, TRACE_READS_TEST=os.path.basename(f), PYTHONPATH=os.pathsep.join([sc, here, os.environ.get("PYTHONPATH", "")]),
                   PYTHONDONTWRITEBYTECODE="1", PYTHONPYCACHEPREFIX=os.path.join(sc, "no-pycache"))
        r = subprocess.run([sys.executable, "-m", "pytest", "-p", "trace_reads", "-q", "-p", "no:cacheprovider", f], env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        tail = (r.stdout.strip().splitlines() or ["?"])[-1]
        print("%-34s rc=%d  %s" % (os.path.basename(f), r.returncode, tail), flush=True)
        return r.returncode
    with concurrent.futures.ThreadPoolExecutor(max_workers=jobs) as ex:
        return max(ex.map(one, files))


def report(out, map_file):
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "portable-workflow", "bin"))
    import land_select
    rules = land_select.parse_map(open(map_file, encoding="utf-8").read())
    res, files = merge(out), set(tracked())
    bad = unrouted(res, rules, files)
    for t, p, light in bad:
        print("UNROUTED %s %s %s" % (t, "lists / stats" if light else "reads", p))
    print("trace: %d test files, %d entries, %d unrouted" % (len(res), sum(len(v) for v in res.values()), len(bad)))
    return 1 if bad else 0


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["--run"]:
        sys.exit(run(os.path.abspath(a[1]), a[2:]))
    if a[:1] == ["--run-each"]:       # --run-each <out dir> <jobs> <test file> ...
        sys.exit(run_each(os.path.abspath(a[1]), a[3:], int(a[2])))
    if a[:1] == ["--report"]:
        mp = a[a.index("--map") + 1] if "--map" in a else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".claude", "land-test-map")
        sys.exit(report(a[1], mp))
    print(__doc__)
    sys.exit(2)
