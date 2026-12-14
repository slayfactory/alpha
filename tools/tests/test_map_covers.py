"""TK-1078 v2 + TK-1083: the landing map (.claude/land-test-map) is checked MECHANICALLY against what the tests actually read.

Every test file under tools/tests/ is parsed (ast). Four kinds of repository paths are collected from it:
  - path tokens inside string constants (`src=AGENTS.md`, ".claude/hooks/alpha_hooks.py", "docs/research/freeze/x.json#sel" ...) and the constants of an
    `os.path.join(...)` / `a / "b"` chain joined into one path;
  - a bare file name (`kb.py`, `land.sh`) when exactly one tracked file of the tool / hook classes carries it;
  - (TK-1083) paths the test BUILDS at run time, evaluated from `__file__`: joins and `/` chains through named constants, f-strings, `%` and `.format` (an unknown piece is `*`:
    `kb/task/TK-*.md`), `Path(__file__).resolve().parents[2]`, `dirname(HOOK)`; and every directory it WALKS (`os.walk(PW)`, `glob`, `copytree`, `listdir`): all files under it;
  - (TK-1083) what the modules it reads import when they are LOADED (`import translate_check` at the top of translate_units.py), transitively; and the test modules it imports as helpers.
A token counts when it names a TRACKED file (or, for `.claude/` and `tools/` directories of two or more segments, a tracked directory). For each such path the map must route
the path to THIS test file: the test is then selected when that file changes; a helper test module routes to every test that imports it. A new test that reads a new file without a
map row fails here; the map cannot drift in silence.
WHAT A LITERAL SCAN CANNOT SEE is declared in DECLARED (reads made by the code under test or by a lazy import: chron.load_kb_nodes reading every card of kb/, order_sweep reading
kb/decision, the installer copying the portable tree), each with the reason and, where there is one, the mechanism that must still be in the code; a name that appears only as a fake
path of a scenario is in NOT_READS (with the reason). Both tables are checked: an entry that stopped being true (file gone, mechanism gone, nothing found any more) fails too.
The entries are not guesses: tools/tests/trace_reads.py MEASURES the reads (one pytest process per test file, every open / listing / stat of a repository path) and its report lists
the reads the map does not route (0 after TK-1083, card kb/task/TK-1083.md). STILL BLIND: a NEW read made by code under test that no test line and no DECLARED entry names - it
appears here only after the next trace_reads.py run (the card says how; the landing-time recorder is its «Next»).
"""
import ast
import fnmatch
import os
import posixpath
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

# Reads that happen inside the code under test or at run time through a name the scan cannot follow. pattern -> the reason (a string), or (reason, file, text): the proof that the
# mechanism is still there (the file must contain the text, and the test must still mention the module). Each pattern must match a tracked file and the map must route it to the test.
# TK-1083: the entries below were MEASURED with tools/tests/trace_reads.py (one pytest process per test file, every `open` / listing / stat of a repository path), not guessed.
DECLARED = {
    "test_chron.py": {
        "docs/research/P-*.md": "TestRealMigration: chron.protocol_files(ROOT) globs them (a live protocol file, when one exists)",
        "docs/archive/chronicle-2026-11-20/*": "TestRealMigration: chron.DEFAULT_SOURCES (JOURNAL, EXPERIMENTS) and P-*.md are read from these snapshots by chron.archive_map",
        "AGENTS.md": "test_cli_add_metric: a metric `src=AGENTS.md` is checked against the real repo (:522-535)",
        "docs/research/freeze/tk626-frozen.json": "test_cli_add_metric: `src=` of the first metric is checked against the real repo (:520)",
        "kb/*": ("TestRealMigration: chron.load_kb_nodes(ROOT) -> kb.load_cards loads EVERY card of kb/ (measured: 734 files opened)", "tools/chron.py", "def load_kb_nodes"),
        "src/breakout/keys.tsv": ("chron add / hyp / tr resolve the section context: chron.read_keymap opens it (measured)", "tools/chron.py", "def read_keymap"),
    },
    "test_chron_hyp.py": {
        "kb/task/*": ("chron.sec_ctx -> p42_tasks opens EVERY card of kb/task/ for its `links:` (measured: 440 files opened)", "tools/chron.py", "def p42_tasks"),
        "src/breakout/keys.tsv": ("chron.sec_ctx -> read_keymap (measured)", "tools/chron.py", "def read_keymap"),
    },
    "test_chron_tr.py": {
        "kb/task/*": ("chron.sec_ctx -> p42_tasks opens EVERY card of kb/task/ for its `links:` (measured: 440 files opened)", "tools/chron.py", "def p42_tasks"),
        "src/breakout/keys.tsv": ("chron.sec_ctx -> read_keymap (measured)", "tools/chron.py", "def read_keymap"),
        "tools/translate_units.py": ("the `chron tr` commands import translate_units / translate_check inside the function (a lazy import: no static closure sees it; measured)", "tools/chron.py", "import translate_units"),
        "tools/translate_check.py": ("the same lazy import (measured)", "tools/chron.py", "import translate_check"),
    },
    "test_order_sweep.py": {
        "kb/decision/*": ("the sweep takes the newest card of the REAL kb/decision (measured: 229 files opened)", "tools/order_sweep.py", "kb/decision"),
        ".claude/hooks/alpha_hooks.py": ("order_sweep loads the project hook for the owner-message filter (measured)", "tools/order_sweep.py", "alpha_hooks"),
        "tools/portable-workflow/hooks/*": ("alpha_hooks._load_base loads workflow_hooks.py, which loads its sibling modules by name (measured)", ".claude/hooks/alpha_hooks.py", "def _load_base"),
    },
    "test_alpha_hooks.py": {
        ".claude/agents/*.md": "test_agent_files_forbid_the_t3_tools globs them through a path relative to the hook",
        ".claude/hooks/land_gate.py": ("alpha_hooks loads the trunk gate next to itself (measured)", ".claude/hooks/alpha_hooks.py", "land_gate"),
    },
    "test_land.py": {
        "tools/portable-workflow/hooks/*": ("the landing tests run the hooks of the portable tree the land gate imports (measured: child_limit, owner_lexicon, shared_checks, workflow_hooks opened)", ".claude/hooks/alpha_hooks.py", "def _load_base"),
    },
    "test_land_select.py": {
        "tools/portable-workflow/hooks/*": ("it drives the landing through test_land's helpers, which load the hooks of the portable tree (measured)", ".claude/hooks/alpha_hooks.py", "def _load_base"),
    },
    "test_portable_land.py": {       # the installer copies these parts of the portable tree into the throw-away repo (measured: 24 files opened; README.md is not among them)
        pat: ("tools/portable-workflow/install.py copies the part with shutil (measured)", "tools/portable-workflow/install.py", "copytree")
        for pat in ("tools/portable-workflow/CLAUDE.md", "tools/portable-workflow/agents/*", "tools/portable-workflow/skills/*", "tools/portable-workflow/hooks/*", "tools/portable-workflow/bin/*")
    },
}
# a tracked name that a test holds only as a fake path of a scenario (a brief, a diff, a commit message, a banned-word list), never the file under test
NOT_READS = {
    ("test_child_limit.py", "tools/kb.py"): "text of a fake brief for the file-clash check",
    ("test_child_limit.py", "tools/land.sh"): "text of a fake brief for the file-clash check",
    ("test_land_select.py", "tools/kb.py"): "a row of the throw-away map of a temp repo",
    ("test_workflow_hooks.py", "tools/kb.py"): "a command line of the KEPT list (`python tools/kb.py check`) fed to the pretool hook as text for the secret-masking log check; the hook only parses it, nothing opens or runs kb.py",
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


WALKERS = {"walk", "listdir", "scandir", "glob", "iglob", "rglob", "iterdir", "copytree", "copy_tree", "rmtree", "make_archive"}   # a call that reads WHAT IS UNDER a directory


def const_str(node, consts):
    """The string a constant expression stands for, an unknown piece as `*`: a literal, a name bound to a literal, an f-string, `a + b`, `"x%s" % y`, `"x{}".format(y)`; None when the node is no string at all."""
    if isinstance(node, ast.Constant):
        return node.value.replace("\\", "/") if isinstance(node.value, str) else None
    if isinstance(node, ast.Name):
        v = consts.get(node.id)
        return v if v else None
    if isinstance(node, ast.JoinedStr):
        out = []
        for part in node.values:
            if isinstance(part, ast.Constant):
                out.append(str(part.value))
            else:
                out.append(const_str(part.value, consts) or "*" if isinstance(part, ast.FormattedValue) else "*")
        return "".join(out).replace("\\", "/")
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Add):
        a, b = const_str(node.left, consts), const_str(node.right, consts)
        return None if a is None and b is None else (a if a is not None else "*") + (b if b is not None else "*")
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Mod):
        a = const_str(node.left, consts)
        return None if a is None else re.sub(r"%[-+ #0]*\d*(?:\.\d+)?[sdifrx]", "*", a)
    if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute) and node.func.attr == "format":
        a = const_str(node.func.value, consts)
        return None if a is None else re.sub(r"\{[^{}]*\}", "*", a)
    return None


def string_consts(tree):
    """name -> the string it is bound to (a name bound to two different strings is unknown: `*`)."""
    out = {}
    for n in ast.walk(tree):
        if isinstance(n, ast.Assign) and len(n.targets) == 1 and isinstance(n.targets[0], ast.Name) and isinstance(n.value, (ast.Constant, ast.JoinedStr, ast.BinOp)):
            v = const_str(n.value, out)
            if v is not None:
                k = n.targets[0].id
                out[k] = v if out.get(k, v) == v else "*"
    return out


def rel_paths(node, env, consts):
    """The repo-relative paths (a set: a name bound twice has two) an expression stands for, built from `__file__`: `join(HERE, "..", "x")`, `ROOT / "kb"`, `Path(__file__).resolve().parents[2]`,
    `dirname(HOOK)`, a name bound to one of those. Unknown pieces are `*`. Empty set = not a path of the real repository (a temp directory, an argument ...). The repository root is "" ."""
    def norm(p):
        q = posixpath.normpath(p) if p else ""
        return "" if q == "." else (None if q.startswith("..") else q)

    def join(bases, parts):
        out = set()
        for b in bases:
            q = b
            for x in parts:
                q = (q + "/" + x) if q else x
            q = norm(q)
            if q is not None:
                out.add(q)
        return out

    def parent(bases):
        return {norm(posixpath.dirname(b)) or "" for b in bases}

    if isinstance(node, ast.Name):
        return set(env.get(node.id, ()))
    if isinstance(node, ast.Call):
        f = node.func
        fn = f.id if isinstance(f, ast.Name) else f.attr if isinstance(f, ast.Attribute) else ""
        if fn in ("abspath", "normpath", "realpath", "resolve", "absolute", "str", "fspath", "expanduser") and (node.args or isinstance(f, ast.Attribute)):
            base = rel_paths(node.args[0], env, consts) if node.args else rel_paths(f.value, env, consts)
            return base
        if fn == "dirname" and node.args:
            return parent(rel_paths(node.args[0], env, consts))
        if fn in ("join", "Path", "PurePath", "joinpath"):
            args = list(node.args)
            if isinstance(f, ast.Attribute) and fn == "joinpath":
                bases = rel_paths(f.value, env, consts)
            else:
                if not args:
                    return set()
                bases, args = rel_paths(args[0], env, consts), args[1:]
            if not bases:
                return set()
            return join(bases, [(const_str(a, consts) or "*") for a in args if not (isinstance(a, ast.Constant) and a.value in ("", "."))])
        return set()
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
        bases = rel_paths(node.left, env, consts)
        return join(bases, [const_str(node.right, consts) or "*"]) if bases else set()
    if isinstance(node, ast.Attribute) and node.attr == "parent":
        return parent(rel_paths(node.value, env, consts))
    if isinstance(node, ast.Subscript) and isinstance(node.value, ast.Attribute) and node.value.attr == "parents" and isinstance(node.slice, ast.Constant) and isinstance(node.slice.value, int):
        cur = rel_paths(node.value.value, env, consts)
        for _ in range(node.slice.value + 1):
            cur = parent(cur)
        return cur
    return set()


def path_env(tree, testfile):
    """name -> {repo-relative paths}, to a fixed point; `__file__` is this test file."""
    consts = string_consts(tree)
    env = {"__file__": {"tools/tests/" + os.path.basename(testfile)}}
    changed = True
    while changed:
        changed = False
        for n in ast.walk(tree):
            if isinstance(n, ast.Assign) and len(n.targets) == 1 and isinstance(n.targets[0], ast.Name):
                v = rel_paths(n.value, env, consts)
                if v and not v <= env.get(n.targets[0].id, set()):
                    env.setdefault(n.targets[0].id, set()).update(v)
                    changed = True
    return env, consts


def computed_reads(tree, testfile):
    """(exact, walked): the paths of the real repository the test BUILDS (a join / a `/` chain / `Path(...)` that resolves from `__file__`, with named constants, f-strings, `%` and `.format`
    resolved, an unknown piece as `*`), and the directories it WALKS (`os.walk(PW)`, `ROOT.glob(...)`, `shutil.copytree(...)`, `os.listdir(...)` of a path that resolves): everything under them is read."""
    env, consts = path_env(tree, testfile)
    exact, walked = set(), set()
    for n in ast.walk(tree):
        if isinstance(n, (ast.Call, ast.BinOp)):
            exact |= {p for p in rel_paths(n, env, consts) if p}
        if isinstance(n, ast.Call):
            f = n.func
            fn = f.id if isinstance(f, ast.Name) else f.attr if isinstance(f, ast.Attribute) else ""
            if fn in WALKERS:
                recv = [n.args[0]] if n.args else []
                if isinstance(f, ast.Attribute):
                    recv.append(f.value)
                for r in recv:
                    for d in rel_paths(r, env, consts):
                        if d and "*" not in d:
                            walked.add(d)
    return exact, walked


def candidates(path):
    """(anchored, mentions, helpers, computed, walked, imported) of one test file; computed / walked: see computed_reads (TK-1083); imported = the `import x` names that are no test module; helpers = the tools/tests/ modules it imports. anchored = paths built from the test's own location (`join(ROOT, ".claude", "agents")`, `PW / "hooks"`): they name the REAL repository.
    mentions = path tokens inside string constants and the module names of import statements: they may be fake paths of a temp repo, so only the tool / hook code classes are taken from them (see resolve)."""
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")      # a SyntaxWarning of the scanned file (an invalid escape in its regex) is that file's business
        tree = ast.parse(open(path, encoding="utf-8").read())
    names = anchored_names(tree)
    anchored, mentions, helpers, imported = set(), set(), set(), set()
    computed, walked = computed_reads(tree, path)
    doc = {id(n.body[0].value) for n in ast.walk(tree) if isinstance(n, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef))
           and n.body and isinstance(n.body[0], ast.Expr) and isinstance(n.body[0].value, ast.Constant)}   # a docstring talks about files, it does not read them
    for n in ast.walk(tree):
        if isinstance(n, ast.Constant) and isinstance(n.value, str) and id(n) not in doc:
            mentions.update(m.group(0) for m in TOKEN.finditer(n.value.replace("\\", "/")))
        mods = [x.name for x in n.names] if isinstance(n, ast.Import) else [n.module] if isinstance(n, ast.ImportFrom) and n.module and not n.level else []
        for m in mods:                                      # `import chron` with tools/ on sys.path reads tools/chron.py
            m = m.split(".")[0]
            if os.path.isfile(os.path.join(HERE, m + ".py")):
                helpers.add(m + ".py")
            else:
                mentions.add(m + ".py")
                imported.add(m + ".py")   # a module of tools/tests/ brings in what THAT file reads
        parts = chain_parts(n)
        if parts and path_expr(n, names):
            anchored.add("/".join(parts))
    return anchored, mentions, helpers, computed, walked, imported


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


def resolve_computed(computed, walked, files):
    """Groups for what the test builds or walks (exact base, so every match is a read; the files of tools/tests/ are the suite itself): a tracked file, a pattern with an unknown piece
    (`kb/task/TK-*.md`: any file it matches may be the one read, so all of them count), everything under a walked directory. A directory only NAMED (`PW = ROOT / "tools" / "portable-workflow"`,
    handed to an installer) is no read: what the code under test then reads is declared (DECLARED) and measured (trace_reads.py)."""
    out = []
    for c in sorted(computed):
        if "*" in c:
            if "/" in c and re.search(r"[^*/]", c.split("*", 1)[0]):          # a literal directory part before the first unknown piece
                out += [("all", {f}) for f in files if not f.startswith("tools/tests/") and fnmatch.fnmatchcase(f, c)]
        elif c in files:
            out.append(("all", {c}))
    for d in sorted(walked):
        out += [("all", {f}) for f in files if f.startswith(d + "/") and not f.startswith("tools/tests/")]
    return out


_IMPORTS = {}


def sibling_imports(rel, files):
    """The tracked files that the module `rel` imports at LOAD time from its own directory (`import translate_check` at the top of tools/translate_units.py, also inside a top-level
    try / if): a test that reads the module runs them too. An import inside a function runs only when the function is called: what a test makes it call is DECLARED."""
    if rel not in _IMPORTS:
        try:
            tree = ast.parse(open(os.path.join(ROOT, rel), encoding="utf-8").read())
        except (OSError, SyntaxError, ValueError):
            tree = None
        names, todo = set(), list(tree.body) if tree else []
        while todo:
            n = todo.pop()
            if isinstance(n, ast.Import):
                names.update(x.name.split(".")[0] for x in n.names)
            elif isinstance(n, ast.ImportFrom) and n.module and not n.level:
                names.add(n.module.split(".")[0])
            elif not isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef, ast.Lambda)):
                todo.extend(c for c in ast.iter_child_nodes(n) if isinstance(c, ast.stmt))
        d = posixpath.dirname(rel)
        _IMPORTS[rel] = sorted(f for f in ((d + "/" if d else "") + m + ".py" for m in names) if f in set(files))
    return _IMPORTS[rel]


def import_closure(groups, files):
    """Groups for the modules imported (transitively, from their own directory) by the .py files the groups name."""
    out, seen = [], {f for _, g in groups for f in g}
    todo = [f for f in sorted(seen) if f.endswith(".py") and not f.startswith("tools/tests/")]
    while todo:
        f = todo.pop()
        for m in sibling_imports(f, files):
            if m not in seen and not m.startswith("tools/tests/"):
                seen.add(m)
                out.append(("all", {m}))
                todo.append(m)
    return out


def reads(path, files, seen=()):
    return _reads(path, files, seen)[0]


def helper_modules(path, seen=()):
    """The test modules (files of tools/tests/) that a test file imports, transitively: its helpers."""
    out = set()
    for h in sorted(candidates(path)[2]):
        if h not in seen and os.path.join(HERE, h) != path:
            out.add(h)
            out |= helper_modules(os.path.join(HERE, h), seen + (os.path.basename(path), h))
    return out


def _reads(path, files, seen=()):
    """(groups, loaded): the groups a test file reads, and the part of them that it IMPORTS or loads by path (the seed of the import closure). A test module it imports as a HELPER adds its
    literal reads and its imports, not what the helper builds at run time: that belongs to the tests of the helper, not to every importer of one of its functions
    (measured: test_chron_hyp imports test_chron and never opens its kb cards through it)."""
    a, m, helpers, computed, walked, imported = candidates(path)
    out = resolve(a, files, True) + resolve(m, files, False)
    loaded = resolve(a, files, True) + resolve(imported, files, False)      # a bare name in a string is no import
    if not seen:
        out += resolve_computed(computed, walked, files)
    for h in sorted(helpers):
        if h not in seen and os.path.join(HERE, h) != path:
            o, l = _reads(os.path.join(HERE, h), files, seen + (os.path.basename(path),))
            out += o
            loaded += l
    if not seen:
        out += import_closure(loaded, files)
    return out, loaded


def routed(rules, path, test):
    """True when the map selects `test` for a CHANGE (an edit) of `path`: a row naming it, or @self for the test file itself. An `@AD:` row (an added / deleted path only) is no routing of an edit."""
    if any(r.search(path) for r in land_select.FORCE_FULL):     # test infrastructure: the whole suite runs
        return True
    for r in rules:
        rx, t = r[0], r[1]
        if r.only is None and rx.search(path) and (t == ["FULL"] or ("tools/tests/" + test) in t or (t == ["@self"] and path == "tools/tests/" + test)):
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

    def test_a_test_module_change_runs_every_test_that_imports_it(self):
        """test_land_select imports test_land (and test_land imports land_fakes), test_chron_hyp imports test_chron ...: an edit of the helper module changes what the importer does."""
        missing = []
        for t in self.tests:
            for h in sorted(helper_modules(os.path.join(HERE, t))):
                if not routed(self.rules, "tools/tests/" + h, t):
                    missing.append("%s imports %s - no map row selects %s for a change of it" % (t, h, t))
        self.assertEqual(missing, [], "add the importing test to the row of the helper module (^tools/tests/<module>.py => @self <importers>)")

    def test_every_test_change_runs_this_check(self):
        """A new or edited test is what introduces a new read: the map selects this file for every change inside tools/tests/."""
        self.assertTrue(routed(self.rules, "tools/tests/test_anything_new.py", "test_map_covers.py"))
        self.assertTrue(routed(self.rules, "tools/tests/land_fakes.py", "test_map_covers.py"))

    def test_declared_reads_and_not_reads_are_still_true(self):
        for t, d in DECLARED.items():
            self.assertIn(t, self.tests)
            for pat, why in d.items():
                reason, via = (why, None) if isinstance(why, str) else (why[0], why[1:])
                self.assertTrue([f for f in self.files if fnmatch.fnmatchcase(f, pat)], "DECLARED %s: %s matches no tracked file any more (%s)" % (t, pat, reason))
                if via:     # the mechanism that makes the read is still in the code under test
                    self.assertIn(via[0], self.files, "DECLARED %s %s: %s is gone" % (t, pat, via[0]))
                    self.assertIn(via[1], open(os.path.join(ROOT, via[0]), encoding="utf-8").read(), "DECLARED %s %s: `%s` is no longer in %s (%s)" % (t, pat, via[1], via[0], reason))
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

    def test_a_path_built_at_run_time_is_seen_and_a_missing_row_is_a_hole(self):
        """TK-1083 (gap B): joins through named constants, f-strings, `%`, `.format`, a `/` chain with a computed name, and a directory WALKED from the test's own location are resolved;
        what a test builds that way is a read, and a map without the row fails the check."""
        import tempfile
        src = ('import os\nfrom pathlib import Path\n'
               'ROOT = Path(__file__).resolve().parents[2]\nPW = ROOT / "tools" / "portable-workflow"\nKB = "kb"\nSUB = "task"\n'
               'def a(n):\n    return open(os.path.join(ROOT, KB, SUB, f"TK-{n}.md"))\n'             # names + an f-string
               'def b(n):\n    return (ROOT / "docs" / ("x%s.md" % n)).read_text()\n'                # `%`
               'def c(n):\n    return open(os.path.join(ROOT, "docs", "y{}.md".format(n)))\n'      # .format
               'def d():\n    return [f for _, _, fs in os.walk(PW) for f in fs]\n'                  # a walked directory under the test's own location
               'def e(tmp):\n    return open(os.path.join(tmp, "kb", "task", "TK-9.md"))\n')          # a temp directory: no read
        d = tempfile.mkdtemp()
        f = os.path.join(d, "test_fake.py")
        open(f, "w", encoding="utf-8").write(src)
        files = ["kb/task/TK-1.md", "kb/task/TK-2.md", "kb/decision/В-1.md", "docs/x1.md", "docs/y9.md", "docs/z.md", "tools/portable-workflow/a.md", "tools/portable-workflow/hooks/h.py", "tools/other/b.md"]
        found = {x for _, g in reads(f, files) for x in g}
        self.assertEqual(found, {"kb/task/TK-1.md", "kb/task/TK-2.md", "docs/x1.md", "docs/y9.md", "tools/portable-workflow/a.md", "tools/portable-workflow/hooks/h.py"})
        rules = land_select.parse_map("^kb/task/ => tools/tests/test_fake.py\n^tools/portable-workflow/ => tools/tests/test_fake.py\n")
        self.assertEqual(sorted(x for x in found if not routed(rules, x, "test_fake.py")), ["docs/x1.md", "docs/y9.md"])     # the two docs reads have no row: the guard would fail on them
        status = land_select.parse_map("@AD:^kb/ => tools/tests/test_fake.py\n")
        self.assertFalse(routed(status, "kb/task/TK-1.md", "test_fake.py"))                                                  # a status row routes no EDIT

    def test_the_import_closure_follows_load_time_imports_only(self):
        """A module a test reads imports its neighbours when it is loaded: they are read too. An import inside a function is not (what the test then calls is DECLARED)."""
        self.assertIn("tools/chron.py", [f for _, g in import_closure([("all", {"tools/chron_rebuild_cmp.py"})], self.files) for f in g])
        self.assertIn("tools/translate_check.py", [f for _, g in import_closure([("all", {"tools/translate_units.py"})], self.files) for f in g])
        self.assertNotIn("tools/chron_metrics.py", [f for _, g in import_closure([("all", {"tools/chron.py"})], self.files) for f in g])     # imported inside a function of chron.py

    def test_the_scanner_sees_what_it_must(self):
        """The scan is not blind: reads that are known (a join chain from __file__, a path under a directory it cannot see, a bare tool name, a declared read) are found."""
        self.assertIn(".claude/settings.json", self.paths("test_alpha_hooks.py"))
        self.assertIn(".claude/hooks/alpha_hooks.py", self.paths("test_land.py"))
        self.assertIn(".claude/agents/executor.md", self.paths("test_alpha_hooks.py"))       # `join(dirname(HOOK), "..", "agents", "*.md")`
        self.assertIn("tools/portable-workflow/hooks/child_limit.py", self.paths("test_child_limit.py"))
        self.assertIn("tools/kb.py", self.paths("test_kb.py"))
        self.assertIn("AGENTS.md", self.paths("test_chron.py"))                                # declared: the metric `src=AGENTS.md` is checked against the real repo
        self.assertIn("kb/task/TK-1078.md", self.paths("test_chron_hyp.py"))                    # declared: chron.p42_tasks opens every card of kb/task/ (measured)
        self.assertIn("tools/portable-workflow/agents/executor.md", self.paths("test_workflow_hooks.py"))   # walked: `os.walk(PW)`, PW = ROOT / "tools" / "portable-workflow"
        self.assertGreaterEqual(sum(len(self.found[t]) for t in self.tests), 50)              # a scan that finds nothing is a broken scan


if __name__ == "__main__":
    unittest.main()
