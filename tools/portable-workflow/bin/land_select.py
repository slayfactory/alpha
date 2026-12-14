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
  `@ONLY:<regex>  =>  <test file> ...`  a GATE row (TK-1096): the named (slow) test files run ONLY when a changed path matches <regex> (the machinery they test); any other
      row that names them is ignored for them. It never classifies a path. Example: the landing-script tests run for a change of land.sh, never for a hook-only or map-only edit.
  FULL is forced by CODE (constants below, no map, no environment variable): a changed conftest.py, pytest config, this selector, the suite runner (land_pytest.py), the land
  commands and the allowlist (`.claude/land-*` except the map) - the code that counts and runs the tests; and when the trunk has no map (the landing then does not call this
  script). `--full` forces it by hand.
  An edit of the map itself (TK-1096) is NOT full: the selection = the tests of the rows ADDED or CHANGED against the trunk map + the tests the TRUNK map routes the map's own path
  to (the guard: land_select + map_covers). The rules in force are the trunk's UNITED with the added rows (a row added by the branch can classify a new path, never shrink the
  selection of a mapped one: every row's tests are united). Safety nets: a row DELETED or CHANGED while a tracked file of the branch that it matched is left with no row = a
  REFUSAL (the stale-map guard, before any test runs); a new row that says FULL, a branch map that drops the map's own guard tests, an added or changed `@ONLY:` gate row (it could switch other tests off
  for every later landing), a trunk map without a row for the map, or a branch that deletes the map = FULL; a malformed branch map = a REFUSAL.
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
    re.compile(r"^\.claude/land-(?!test-map$)"),   # the commands + the allowlist: what runs, and what may fail (the MAP is not here: map_edit() below, TK-1096)
)


def refuse(msg):
    print("land_select: REFUSED - " + msg, file=sys.stderr, flush=True)
    sys.exit(1)


def git(*a):
    r = subprocess.run(["git", *a], capture_output=True, text=True, encoding="utf-8", errors="replace")
    return r.stdout if r.returncode == 0 else None


STATUS_ROW = re.compile(r"^@([A-Z]+):(.*)$", re.S)


class Rule(tuple):
    """(compiled regex, targets) - a pair, so `for rx, t in rules` keeps working; `.only` = None, or the set of git status letters the row applies to (`@AD:` rows; an
    empty set for a gate row, which never matches a status); `.gate` = an `@ONLY:` row; `.key` = (the row's pattern text, its targets): the identity the map diff compares."""
    def __new__(cls, rx, targets, only=None, gate=False, raw=""):
        r = super().__new__(cls, (rx, targets))
        r.only = only
        r.gate = gate
        r.key = (raw, tuple(targets))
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
        pat, only, gate = pat.strip(), None, False
        raw = pat
        m = STATUS_ROW.match(pat)
        if m:
            gate = m.group(1) == "ONLY"
            only, pat = (frozenset() if gate else set(m.group(1))), m.group(2)
            if any(t in ("-", "FULL", "@self") for t in targets):
                refuse("%s line %d: an `@%s:` row names test files only" % (MAP_PATH, n, m.group(1)))
        try:
            rules.append(Rule(re.compile(pat), targets, only, gate, raw))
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
    gates = [r for r in rules if r.gate]
    skipped = set()
    if gates:      # TK-1096: the slow tests of the landing machinery run only when that machinery changes
        gated = {t for r in gates for t in r[1]}
        if any(r[0].search(p) for r in gates for _, p in paths):
            files |= gated
        else:
            skipped = (files & gated) - {p for _, p in paths}     # a gated test file that is itself changed always runs
            files -= skipped
    note = (" (%d machinery-gated test files skipped: no landing machinery changed: %s)" % (len(skipped), ", ".join(sorted(skipped)))) if skipped else ""
    if not files:
        if skipped:
            return "NONE", [], "only machinery-gated tests read the changed paths" + note
        return "NONE", [], "every changed path is a docs / data path or a `-` row: no test reads it"
    return "LIST", sorted(files), "%d changed paths -> %d test files" % (len(paths), len(files)) + note


def tests_of(rules, path):
    """The real test files the rows route <path> to (not `-` / FULL / @self)."""
    return {t for r in rules if r.only is None and r[0].search(path) for t in r[1] if t not in ("-", "FULL", "@self")}


def map_edit(trunk, branch, status, trunk_rules):
    """TK-1096: a branch edits the map. -> (full_why, added_rules, added_files); full_why is None, or the reason for the whole suite. REFUSES a stale-row edit."""
    if status == "D":
        return "the branch deletes " + MAP_PATH, [], set()
    text = git("show", "%s:%s" % (branch, MAP_PATH))
    if text is None:
        return "no readable %s on the branch" % MAP_PATH, [], set()
    new = parse_map(text)                       # a malformed branch map is a refusal here, not a surprise at the next landing
    old_keys, new_keys = {r.key for r in trunk_rules}, {r.key for r in new}
    added, removed = [r for r in new if r.key not in old_keys], [r for r in trunk_rules if r.key not in new_keys]
    guard = tests_of(trunk_rules, MAP_PATH)
    if not guard:
        return "the trunk map has no row that routes %s to a test" % MAP_PATH, [], set()
    if guard - tests_of(new, MAP_PATH):
        return "the edit drops a test the trunk routes %s to (%s)" % (MAP_PATH, ", ".join(sorted(guard - tests_of(new, MAP_PATH)))), [], set()
    if any(r[1] == ["FULL"] for r in added):
        return "a new map row says FULL", [], set()
    if any(r.gate for r in added):              # a gate row switches tests OFF for every later landing: a branch cannot add or change one on its own run
        return "an `@ONLY:` gate row is added or changed (it decides which tests every later landing skips)", [], set()
    tree = git("ls-tree", "-r", "--name-only", "-z", branch)
    if tree is None:
        refuse("git ls-tree %s failed" % branch)
    gone = [r for r in removed if r.only is None]
    left = sorted(f for f in tree.split("\0") if f and not f.startswith(DOCS_ROOTS) and not any(r.search(f) for r in FORCE_FULL)
                  and any(r[0].search(f) for r in gone) and not any(r[0].search(f) for r in new if r.only is None))
    if left:
        refuse("the edit of %s deletes or changes a row and %d tracked file(s) are left with no row: %s - restore the row or give them one" % (
            MAP_PATH, len(left), ", ".join(left[:8]) + (" ..." if len(left) > 8 else "")))
    return None, added, {t for r in added for t in r[1] if t not in ("-", "FULL", "@self")}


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
    rules = parse_map(text)
    extra, full_why = set(), None
    edited = [st for st, p in paths if p == MAP_PATH]
    if edited:                                  # TK-1096: the map's own edit is a narrow run, not the whole suite
        full_why, added, extra = map_edit(trunk, branch, edited[0], rules)
        rules = rules + added                   # the trunk rules UNITED with the added rows: an added row never shrinks a mapped path
    if full_why:
        mode, files, why = "FULL", [], full_why
    else:
        mode, files, why = select(paths, rules)
        if extra and mode != "FULL":
            files = sorted(set(files) | extra)
            mode, why = "LIST", why + " + %d test file(s) of the added map rows" % len(extra)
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
