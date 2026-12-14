#!/usr/bin/env python3
"""land_select.py - which test files a landing runs (owner 29.11: «гоняем один раз … только то чего касались»; 14.12: speed first). Stdlib only; shared by both landing scripts.

  land_select.py <trunk> <branch> [--full] [--exists-in REV] [--map FILE-ON-TRUNK]
      stdout, ONE line: `FULL` (the whole suite) | `NONE` (nothing to run: every changed path is a docs / data path no test reads) | `<test file> <test file> ...`
      stderr: why. exit 0 = a selection; exit 1 = a REFUSAL (one line `land_select: REFUSED - ...`, the landing stops).
  The map is `.claude/land-test-map`, read with `git show <trunk>:...` (never the working tree, the branch or the environment). One rule per line:
      <python regex searched in the repo-relative path>  =>  <test file> [<test file> ...] | `-` (no test of the landing suite reads this path) | `FULL` | `@self` (the changed file itself)
      `@AD:<regex>  =>  <test file> ...`  a row that applies only to ADDED / DELETED paths (git --name-status letters; a rename is a delete + an add) and only names test files:
      for the tests whose input is the LIST of tracked files (they stat every one: a new or a removed path changes what they see). It never classifies a path (a path matched only by such rows is unmapped).
      `#` starts a comment; the chosen files of ALL matching rules are united.
  The changed paths are `git diff --no-renames --name-only <trunk>...<branch>` (merge-base .. branch; a rename = a delete + an add, both paths count).
  A path that matches no rule is a REFUSAL, unless it lies under docs/ or kb/ (land_weight.DOCS_ROOTS: no code; the kb check of the landing covers kb/).
  FULL is forced by CODE (constants below, no map, no environment variable): a changed conftest.py, pytest config, this selector, the map, the suite runner, the land
  commands (`.claude/land-*`) - the test infrastructure itself; and when the trunk has no map (the landing then does not call this script). `--full` forces it by hand.
  Every named test file must exist in the tree that is tested: without `--exists-in` in the current directory (the landing runs it inside the MERGED tree); with `--exists-in REV`
  (the check before the merge) in REV OR on the trunk - the branch may predate a test file that the trunk added together with its map row, and the merged tree has both
  (TK-1083: a real landing was refused for tools/tests/test_subagent_start.py). A file in neither is a refusal: a stale map is never a smaller run.
"""
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from land_weight import DOCS_ROOTS  # noqa: E402  (the one definition of «no code under here»)

MAP_PATH = ".claude/land-test-map"
FORCE_FULL = (   # test infrastructure: a change here can alter what every test means (constants; the map cannot loosen them)
    re.compile(r"(^|/)conftest\.py$"),
    re.compile(r"(^|/)(pytest\.ini|pyproject\.toml|tox\.ini|setup\.cfg)$"),
    re.compile(r"(^|/)land_select\.py$"),
    re.compile(r"(^|/)land_pytest\.py$"),
    re.compile(r"^\.claude/land-"),   # the commands + the map + the allowlist: what runs, and what may fail
)


def refuse(msg):
    print("land_select: REFUSED - " + msg, file=sys.stderr, flush=True)
    sys.exit(1)


def git(*a):
    r = subprocess.run(["git", *a], capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.stdout if r.returncode == 0 else None


STATUS_ROW = re.compile(r"^@([A-Z]+):(.*)$", re.S)


class Rule(tuple):
    """(compiled regex, targets) - a pair, so `for rx, t in rules` keeps working; `.only` = None, or the set of git status letters the row applies to (`@AD:` rows)."""
    def __new__(cls, rx, targets, only=None):
        r = super().__new__(cls, (rx, targets))
        r.only = only
        return r


def parse_map(text):
    """[Rule(compiled regex, targets)] - targets is a list of file names, or ['-'], ['FULL'], ['@self']; a malformed line is a refusal."""
    rules = []
    for n, raw in enumerate(text.replace("\r", "").split("\n"), 1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        if "=>" not in line:
            refuse("%s line %d has no «=>»: %s" % (MAP_PATH, n, raw.strip()))
        pat, _, tgt = line.partition("=>")
        targets = tgt.split()
        if not targets:
            refuse("%s line %d has no target (write `-` for «no test reads it»)" % (MAP_PATH, n))
        if "-" in targets and len(targets) > 1 or "FULL" in targets and len(targets) > 1:
            refuse("%s line %d: `-` / `FULL` stand alone" % (MAP_PATH, n))
        pat, only = pat.strip(), None
        m = STATUS_ROW.match(pat)
        if m:
            only, pat = set(m.group(1)), m.group(2)
            if any(t in ("-", "FULL", "@self") for t in targets):
                refuse("%s line %d: an `@%s:` row names test files only" % (MAP_PATH, n, m.group(1)))
        try:
            rules.append(Rule(re.compile(pat), targets, only))
        except re.error as e:
            refuse("%s line %d: bad regex (%s)" % (MAP_PATH, n, e))
    return rules


def select(paths, rules):
    """(mode, files, why): mode FULL | NONE | LIST. Pure function of the changed [(status, path)] and the rules."""
    forced = sorted({p for _, p in paths if any(r.search(p) for r in FORCE_FULL)})
    if forced:
        return "FULL", [], "test infrastructure changed: " + ", ".join(forced[:5]) + (" ..." if len(forced) > 5 else "")
    files, unmapped, full_by = set(), [], []
    for status, p in paths:
        hit = [(r[0], r[1]) for r in rules if r[0].search(p) and (r.only is None or status in r.only)]
        if not any(r[0].search(p) for r in rules if r.only is None):      # a status row selects tests, it never classifies the path
            if not p.startswith(DOCS_ROOTS):
                unmapped.append(p)
        for _, t in hit:
            if t == ["FULL"]:
                full_by.append(p)
            elif t == ["@self"]:
                if status != "D":
                    files.add(p)
            elif t != ["-"]:
                files.update(t)
    if unmapped:
        refuse("no rule in %s for: %s - add a row (a test file, or `-` when no test of the landing suite reads the path) on the trunk first" % (
            MAP_PATH, ", ".join(sorted(unmapped)[:8]) + (" ... (%d paths)" % len(unmapped) if len(unmapped) > 8 else "")))
    if full_by:
        return "FULL", [], "a map row says FULL for: " + ", ".join(sorted(full_by)[:5])
    if not files:
        return "NONE", [], "every changed path is a docs / data path or a `-` row: no test reads it"
    return "LIST", sorted(files), "%d changed paths -> %d test files" % (len(paths), len(files))


def main(argv):
    full, exists_in, map_rev = False, None, None
    args = []
    it = iter(argv)
    for a in it:
        if a == "--full":
            full = True
        elif a == "--exists-in":
            exists_in = next(it, None)
        elif a == "--map":
            map_rev = next(it, None)
        else:
            args.append(a)
    if len(args) != 2:
        refuse("usage: land_select.py <trunk> <branch> [--full] [--exists-in REV]")
    trunk, branch = args
    if full:
        print("FULL")
        print("land_select: full suite (--full)", file=sys.stderr)
        return 0
    text = git("show", "%s:%s" % (trunk, map_rev or MAP_PATH))
    if text is None:
        refuse("no %s committed on %s (the suite selection comes only from the trunk)" % (MAP_PATH, trunk))
    names = git("diff", "--no-renames", "--name-status", "-z", "%s...%s" % (trunk, branch))
    if names is None:
        refuse("git diff %s...%s failed" % (trunk, branch))
    parts = names.split("\0")
    paths = [(parts[i][:1], parts[i + 1]) for i in range(0, len(parts) - 1, 2)]
    mode, files, why = select(paths, parse_map(text))
    if mode == "LIST":
        for f in files:
            ok = os.path.isfile(f) if exists_in is None else any(
                subprocess.run(["git", "cat-file", "-e", "%s:%s" % (rev, f)], capture_output=True).returncode == 0 for rev in (exists_in, trunk))
            if not ok:
                refuse("the map names the test file %s, which is %s - fix the map on the trunk" % (
                    f, "not in the current tree" if exists_in is None else "neither in %s nor on %s" % (exists_in, trunk)))
    print("FULL" if mode == "FULL" else "NONE" if mode == "NONE" else " ".join(files))
    print("land_select: %s - %s" % (mode, why), file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
