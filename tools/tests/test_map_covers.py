"""TK-1078 v2: the landing map (.claude/land-test-map) is checked MECHANICALLY against what the tests actually read.

Every test file under tools/tests/ is parsed (ast). Two kinds of repository paths are collected from it:
  - path tokens inside string constants (`src=AGENTS.md`, ".claude/hooks/alpha_hooks.py", "docs/research/freeze/x.json#sel" ...) and the constants of an
    `os.path.join(...)` / `a / "b"` chain joined into one path;
  - a bare file name (`kb.py`, `land.sh`) when exactly one tracked file of the tool / hook classes carries it.
A token counts when it names a TRACKED file (or, for `.claude/` and `tools/` directories of two or more segments, a tracked directory). For each such path the map must route
the path to THIS test file: the test is then selected when that file changes. A new test that reads a new file without a map row fails here; the map cannot drift in silence.
What a literal scan cannot see is declared in DECLARED (reads computed by the code under test, with the reason); a name that appears only as a fake path of a scenario is in
NOT_READS (with the reason). Both tables are checked: an entry that stopped being true (file gone, nothing found any more) fails too, so they cannot rot.
"""
import ast
import fnmatch
import os
import re
import subprocess
import sys
import unittest
import warnings

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools", "portable-workflow", "bin"))
import land_select  # noqa: E402

TOKEN = re.compile(r"[A-Za-z0-9_.\-/\\]*[A-Za-z0-9_\-]\.(?:py|sh|md|json|toml|tsv|txt|yml|yaml|rs|service|timer|csv)\b|(?<![\w/])(?:\.claude|tools|kb|docs|src)/[A-Za-z0-9_.\-/]*[A-Za-z0-9_\-]")
CODE_CLASSES = (".claude/hooks/", "tools/hooks/", "tools/portable-workflow/")   # where a bare file name is resolved to the one tracked file with that name

# reads that happen inside the code under test, not as a literal in the test (the reason is the proof; each file must exist and route to the test)
DECLARED = {
    "test_chron.py": {
        "docs/research/P-*.md": "TestRealMigration: chron.protocol_files(ROOT) globs them (a live protocol file, when one exists)",
        "docs/archive/chronicle-2026-11-20/*": "TestRealMigration: chron.DEFAULT_SOURCES (JOURNAL, EXPERIMENTS) and P-*.md are read from these snapshots by chron.archive_map",
        "AGENTS.md": "test_cli_add_metric: a metric `src=AGENTS.md` is checked against the real repo (:522-535)",
        "docs/research/freeze/tk626-frozen.json": "test_cli_add_metric: `src=` of the first metric is checked against the real repo (:520)",
    },
    "test_alpha_hooks.py": {
        ".claude/agents/*.md": "test_agent_files_forbid_the_t3_tools globs them through a path relative to the hook",
    },
}
# a tracked name that a test holds only as a fake path of a scenario (a brief, a diff, a commit message, a banned-word list), never the file under test
NOT_READS = {
    ("test_child_limit.py", "tools/kb.py"): "text of a fake brief for the file-clash check",
    ("test_child_limit.py", "tools/land.sh"): "text of a fake brief for the file-clash check",
    ("test_land_select.py", "tools/kb.py"): "a row of the throw-away map of a temp repo",
}


def tracked():
    out = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout.split("\0")
    return [f for f in out if f and os.path.exists(os.path.join(ROOT, f))]


PATH_FUNCS = {"join", "dirname", "abspath", "normpath", "realpath", "resolve", "Path", "relpath"}


def path_expr(node, anchored):
    """True when the expression is a PATH built from `__file__` or from a name that is one (a location of the test inside the real repository: ROOT, TOOLS, HERE, PW, HOOK ...).
    A call of anything else (`H.pretool(HOOK)`) is not a path, so a result computed from a path does not become an anchor."""
    if isinstance(node, ast.Name):
        return node.id == "__file__" or node.id in anchored
    if isinstance(node, ast.Call):
        f = node.func
        fn = f.id if isinstance(f, ast.Name) else f.attr if isinstance(f, ast.Attribute) else ""
        if fn in PATH_FUNCS:
            return any(path_expr(x, anchored) for x in node.args) or (isinstance(f, ast.Attribute) and path_expr(f.value, anchored))
        return False
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
        return path_expr(node.left, anchored)
    if isinstance(node, ast.Attribute):
        return path_expr(node.value, anchored)      # .parent, .resolve ...
    if isinstance(node, ast.Subscript):
        return path_expr(node.value, anchored)      # .parents[1]
    return False


def anchored_names(tree):
    """Names bound to such a path (to a fixed point)."""
    names, changed = set(), True
    while changed:
        changed = False
        for n in ast.walk(tree):
            if isinstance(n, ast.Assign) and path_expr(n.value, names):
                for t in n.targets:
                    if isinstance(t, ast.Name) and t.id not in names:
                        names.add(t.id)
                        changed = True
    return names


def chain_parts(node):
    """The string constants of a join call or a `/` chain, in order, without `..` / `.`; None when the node is neither."""
    if isinstance(node, ast.Call) and is_join(node):
        args = node.args
    elif isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
        args, stack = [], [node]
        while stack:
            x = stack.pop()
            if isinstance(x, ast.BinOp) and isinstance(x.op, ast.Div):
                stack += [x.right, x.left]
            else:
                args.append(x)
        args.reverse()
    else:
        return None
    return [a.value.replace("\\", "/") for a in args if isinstance(a, ast.Constant) and isinstance(a.value, str) and a.value not in ("..", ".")]


def is_join(call):
    f = call.func
    return (isinstance(f, ast.Attribute) and f.attr == "join") or (isinstance(f, ast.Name) and f.id == "join")


def candidates(path):
    """(anchored, mentions, helpers) of one test file; helpers = the tools/tests/ modules it imports. anchored = paths built from the test's own location (`join(ROOT, ".claude", "agents")`, `PW / "hooks"`): they name the REAL repository.
    mentions = path tokens inside string constants and the module names of import statements: they may be fake paths of a temp repo, so only the tool / hook code classes are taken from them (see resolve)."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")      # a SyntaxWarning of the scanned file (an invalid escape in its regex) is that file's business
        tree = ast.parse(open(path, encoding="utf-8").read())
    names = anchored_names(tree)
    anchored, mentions, helpers = set(), set(), set()
    doc = {id(n.body[0].value) for n in ast.walk(tree) if isinstance(n, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef))
           and n.body and isinstance(n.body[0], ast.Expr) and isinstance(n.body[0].value, ast.Constant)}   # a docstring talks about files, it does not read them
    for n in ast.walk(tree):
        if isinstance(n, ast.Constant) and isinstance(n.value, str) and id(n) not in doc:
            mentions.update(m.group(0) for m in TOKEN.finditer(n.value.replace("\\", "/")))
        mods = [x.name for x in n.names] if isinstance(n, ast.Import) else [n.module] if isinstance(n, ast.ImportFrom) and n.module and not n.level else []
        for m in mods:                                      # `import chron` with tools/ on sys.path reads tools/chron.py
            m = m.split(".")[0]
            (helpers if os.path.isfile(os.path.join(HERE, m + ".py")) else mentions).add(m + ".py")   # a module of tools/tests/ brings in what THAT file reads
        parts = chain_parts(n)
        if parts and path_expr(n, names):
            anchored.add("/".join(parts))
    return anchored, mentions, helpers


BARE_EXT = (".py", ".sh", ".json")     # a bare name is a tool / hook / settings file; `README.md` or `install.md` in a string is a word, not a file


def resolve(cands, files, anchored):
    """[set of tracked files] - one GROUP per thing the candidates name; the map must route the test for EVERY file of a group, except a `guess` group (below): any one.
    anchored: a full path, a tracked directory (one group per file), or a suffix of a tracked path (the base is a directory the scan cannot see:
    `join(dirname(HOOK), "..", "agents", "*.md")` - a guess: it may be `.claude/agents` or the portable copy, so one routed file satisfies it).
    Not anchored (a token in a string, maybe a fake path of a temp repo): only a file of the code classes, by full path or by its unique bare name."""
    fs = set(files)
    byname = {}
    for f in files:
        if f.startswith(CODE_CLASSES) or (f.startswith("tools/") and f.count("/") == 1) or f == ".claude/settings.json":
            byname.setdefault(os.path.basename(f), []).append(f)
    groups = []
    for c in cands:
        c = c.split("#", 1)[0].split("@", 1)[0]
        if not c:
            continue
        if c in fs:
            if anchored or c.startswith(CODE_CLASSES) or (c.startswith("tools/") and c.count("/") == 1):
                groups.append(("all", {c}))
        elif "/" not in c and c.endswith(BARE_EXT) and len(byname.get(c, [])) == 1:
            groups.append(("all", {byname[c][0]}))
        elif anchored and "/" in c:
            under = [f for f in files if f.startswith(c + "/") and not f.startswith("tools/tests/")]
            if under:
                groups.extend(("all", {f}) for f in under)
            else:
                guess = {f for f in files if not f.startswith("tools/tests/") and fnmatch.fnmatchcase(f, "*/" + c)} | \
                        {f for f in files if not f.startswith("tools/tests/") and fnmatch.fnmatchcase(f, "*/" + c + "/*")}
                if guess:
                    groups.append(("any", guess))
    return groups


def reads(path, files, seen=()):
    a, m, helpers = candidates(path)
    out = resolve(a, files, True) + resolve(m, files, False)
    for h in sorted(helpers):
        if h not in seen and os.path.join(HERE, h) != path:
            out += reads(os.path.join(HERE, h), files, seen + (os.path.basename(path),))
    return out


def routed(rules, path, test):
    """True when the map selects `test` for a change of `path` (a row naming it, or @self for the test file itself)."""
    if any(r.search(path) for r in land_select.FORCE_FULL):     # test infrastructure: the whole suite runs
        return True
    for rx, t in rules:
        if rx.search(path) and (t == ["FULL"] or ("tools/tests/" + test) in t or (t == ["@self"] and path == "tools/tests/" + test)):
            return True
    return False


def declared_groups(test, files):
    """The DECLARED reads of one test as groups; a pattern with `*` expands over the tracked files."""
    out = []
    for pat in DECLARED.get(test, {}):
        hit = [f for f in files if fnmatch.fnmatchcase(f, pat)]
        out.extend(("all", {f}) for f in hit)
    return out


class MapCovers(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.files = tracked()
        cls.rules = land_select.parse_map(open(os.path.join(ROOT, ".claude", "land-test-map"), encoding="utf-8").read())
        cls.tests = sorted(f for f in os.listdir(HERE) if re.match(r"test_.*\.py$", f) and f != "test_map_covers.py")   # this file's own tables name files they do not read
        cls.found = {}      # test -> [(kind, {tracked paths})]
        for t in cls.tests:
            gs = reads(os.path.join(HERE, t), cls.files) + declared_groups(t, cls.files)
            skip = {p for (tt, p) in NOT_READS if tt == t}
            cls.found[t] = [(k, g - skip) for k, g in gs if g - skip and not all(f.startswith("tools/tests/") for f in g)]

    def paths(self, t):
        return {f for _, g in self.found[t] for f in g}

    def test_every_path_a_test_reads_routes_to_that_test(self):
        missing, total = [], 0
        for t in self.tests:
            for kind, g in self.found[t]:
                total += 1
                bad = sorted(f for f in g if not routed(self.rules, f, t))
                if (kind == "all" and bad) or (kind == "any" and len(bad) == len(g)):
                    missing.append("%s reads %s - no map row selects %s for it" % (t, ", ".join(bad[:3]), t))
        print("map covers: %d reads (groups) found in %d test files" % (total, len(self.tests)))
        self.assertEqual(missing, [], "add the test file to the row of each path (or list the name in NOT_READS with the reason)")

    def test_every_test_change_runs_this_check(self):
        """A new or edited test is what introduces a new read: the map selects this file for every change inside tools/tests/."""
        self.assertTrue(routed(self.rules, "tools/tests/test_anything_new.py", "test_map_covers.py"))
        self.assertTrue(routed(self.rules, "tools/tests/land_fakes.py", "test_map_covers.py"))

    def test_declared_reads_and_not_reads_are_still_true(self):
        for t, d in DECLARED.items():
            self.assertIn(t, self.tests)
            for pat, why in d.items():
                self.assertTrue([f for f in self.files if fnmatch.fnmatchcase(f, pat)], "DECLARED %s: %s matches no tracked file any more (%s)" % (t, pat, why))
        for (t, p), why in NOT_READS.items():
            found = {f for _, g in reads(os.path.join(HERE, t), self.files) for f in g}
            self.assertIn(p, found, "NOT_READS %s %s is no longer found in the test: drop the entry (%s)" % (t, p, why))

    def test_a_new_read_without_a_row_is_a_hole_and_a_fake_path_is_not(self):
        """The check bites: a test reading a tracked file through its own location is found, and a map without that file's row does not route it; a path joined to a temp dir is no read."""
        import tempfile
        src = ('import os\nROOT = os.path.join(os.path.dirname(__file__), "..", "..")\n'
               'A = os.path.join(ROOT, ".claude", "newthing.json")\n'          # the real repository
               'def t(d):\n    return os.path.join(d, ".claude", "other.json")\n'    # a temp directory
               'S = "see tools/third.py"\n')                                      # a word in a string: not a code-class file name here
        d = tempfile.mkdtemp()
        f = os.path.join(d, "test_fake.py")
        open(f, "w", encoding="utf-8").write(src)
        files = [".claude/newthing.json", ".claude/other.json", "tools/third.py", "tools/fourth.py"]
        found = {x for _, g in reads(f, files) for x in g}
        self.assertEqual(found, {".claude/newthing.json", "tools/third.py"})      # third.py: a tool named in a string is taken (over-selection is the safe error)
        rules = land_select.parse_map("^tools/ => tools/tests/test_other.py\n")
        self.assertFalse(routed(rules, ".claude/newthing.json", "test_fake.py"))
        rules = land_select.parse_map("^\\.claude/newthing\\.json$ => tools/tests/test_fake.py\n")
        self.assertTrue(routed(rules, ".claude/newthing.json", "test_fake.py"))

    def test_the_scanner_sees_what_it_must(self):
        """The scan is not blind: reads that are known (a join chain from __file__, a path under a directory it cannot see, a bare tool name, a declared read) are found."""
        self.assertIn(".claude/settings.json", self.paths("test_alpha_hooks.py"))
        self.assertIn(".claude/hooks/alpha_hooks.py", self.paths("test_land.py"))
        self.assertIn(".claude/agents/executor.md", self.paths("test_alpha_hooks.py"))       # `join(dirname(HOOK), "..", "agents", "*.md")`
        self.assertIn("tools/portable-workflow/hooks/child_limit.py", self.paths("test_child_limit.py"))
        self.assertIn("tools/kb.py", self.paths("test_kb.py"))
        self.assertIn("AGENTS.md", self.paths("test_chron.py"))                                # declared: the metric `src=AGENTS.md` is checked against the real repo
        self.assertGreaterEqual(sum(len(self.found[t]) for t in self.tests), 50)              # a scan that finds nothing is a broken scan


if __name__ == "__main__":
    unittest.main()
