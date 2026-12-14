#!/usr/bin/env python3
"""slaywf_export.py DEST [--ref REF] | --check DIR [--ref REF] - the standalone repository tree of the portable workflow (TK-1104, В-321).

alpha's `tools/portable-workflow/` stays the place where the workflow is edited and tested (alpha's landing gate); the private repository `slayfactory/slaywf` is its published export.
  DEST            writes the tree into an empty or absent DEST (a DEST that holds only `.git` is fine) from the commit REF (default HEAD). The files are read through git
                  (`ls-tree` + `cat-file`: what the commit holds, never the working tree), so an uncommitted or untracked file cannot leak. The tree is found by LISTING `tools/portable-workflow/`,
                  never by a fixed list: a file added there goes out by itself.
                  Out: the tree at the root (install.py, new_project.py, agents/, bin/, hooks/, skills/, CLAUDE.md, README.md + a section «Install on a new machine»), the portable tests under
                  tests/ with what they need (conftest, wfroot, fakes, fake clock), `.gitattributes` (LF for *.sh and the hooks), `.gitignore`, `SOURCE` (one line: the alpha commit).
  --check DIR     compares an existing slaywf checkout DIR with what REF would export: exit 0 = identical, exit 1 + one line per differing file (`differs` / `missing` / `extra`).
                  SOURCE is not compared (it names the exporting commit, not content); CRLF is read as LF; `.git`, `__pycache__`, `.pytest_cache`, `*.pyc` are not looked at.
Exit 2 = the export is refused (a forbidden string in an exported file, an export-time rewrite that no longer matches, DEST not empty): nothing is written.
Pure file work, no network, no clone of the repository: seconds."""
import argparse
import ast
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(HERE)                  # the alpha checkout this tool lives in
TREE = "tools/portable-workflow"              # where alpha keeps the workflow
TESTS = "tools/tests"                         # where alpha keeps its tests
# The portable tests, by file name (alpha's tests dir also holds tests of alpha's own tools). All must exist at REF.
PORTABLE_TESTS = ("test_portable_land.py", "test_workflow_hooks.py", "test_hook_launch.py", "test_child_limit.py", "test_subagent_start.py", "test_land_select.py", "test_new_project.py")
SUPPORT = ("conftest.py", "wfroot.py", "land_fakes.py", "fakeclock.py")     # what they import / need to run
# Nothing of these may stand in the exported text (a hit = the export is refused). A real hit in a portable file is a finding for the owner: the rule is never deleted here.
FORBIDDEN = ("5.231.25.224", "13.140.29.171", "storagebox", "Георгий", "@gmail", "BYBIT_", "alpha_hooks", "George Stern")

GENERATED = {
    ".gitattributes": "# TK-1104: the shell scripts and every hook file stay LF on every platform (a CRLF script does not run under macOS / Linux bash)\n"
                      "* text=auto\n*.sh text eol=lf\n*.py text eol=lf\nhooks/* text eol=lf\nbin/* text eol=lf\n",
    ".gitignore": "__pycache__/\n*.pyc\n.pytest_cache/\n",
}
INSTALL_SECTION = """## Install on a new machine

This repository is the published export of the workflow that alpha edits and tests (`tools/portable-workflow/` there): change it there, not here; `python tools/slaywf_export.py --check <this folder>` in alpha shows the drift. `SOURCE` names the commit it came from.

    git clone https://github.com/slayfactory/slaywf.git ~/slaywf && cd ~/slaywf
    python3 install.py              # once per machine (Windows: python install.py): the workflow into ~/.claude
    python3 new_project.py DIR      # per project: DIR becomes a project that works by the workflow from the first prompt
    python3 -m pytest tests -q      # optional: the tests of this tree (needs pytest)

The first landing needs an interpreter that can `import pytest`: check `python3 -c "import pytest"`; if it fails, make a venv (Homebrew's python refuses a plain `pip install`, PEP 668): `python3 -m venv ~/.venvs/wf && ~/.venvs/wf/bin/pip install pytest`, then put `~/.venvs/wf/bin` first on PATH.

Needs git and Python 3.9+; runs on macOS (bash 3.2), Linux and Windows.
"""

# Export-time rewrites of a test file: (old text, new text, count - None = at least one). A rewrite that no longer matches fails the export: the source moved, fix the table.
# Only the files whose owner is somebody else's task carry rewrites; the others find the tree through tests/wfroot.py (one place for both layouts).
REWRITES = {
    "test_hook_launch.py": [
        ('ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))', 'ROOT = os.path.abspath(os.path.join(HERE, ".."))', 1),
        ('os.path.join(ROOT, "tools", "portable-workflow", ', 'os.path.join(ROOT, ', None),
    ],
    "test_new_project.py": [
        ('os.path.join(HERE, "..", "portable-workflow")', 'os.path.join(HERE, "..")', 1),
    ],
    "test_land_select.py": [
        ("import test_land as TL  #", "import land_fakes as TL  #", 1),
    ],
    # alpha's hook is not in the export: the tests that run «both hooks» run the portable hook twice there (AH is WH); the tests of alpha's wiring are pruned below
    "test_child_limit.py": [
        ('    AH = load("alpha_hooks_t", os.path.join(ROOT, ".claude", "hooks", "alpha_hooks.py"))\n', "", 1),
        ('    WH = load("workflow_hooks_t", os.path.join(PW, "workflow_hooks.py"))\n',
         '    WH = load("workflow_hooks_t", os.path.join(PW, "workflow_hooks.py"))\n    AH = WH  # the export has no project hook: the tests of «both hooks» run the portable one on both sides\n', 1),
    ],
}
# Tests that need the alpha checkout (its hook, its settings, its agents, its map, its cards) stay in alpha. 'Cls', 'Cls.method', 'func' or 'CONST'; every name must exist.
PRUNE = {
    "test_hook_launch.py": ["Prefilter", "Commands", "Matchers", "Launcher.test_the_real_hook_gives_the_same_answer_cold_warm_and_without_the_cache",
                            "triggers", "python_leaves_early", "pre_command", "matchers", "PREFILTER", "ALPHA", "SETTINGS", "GEN"],
    "test_child_limit.py": ["Wiring"],
    "test_subagent_start.py": ["Wiring", "SETTINGS", "WorktreeCards.REAL_1073",
                               "WorktreeCards.test_real_case_1073_two_named_worktrees_with_identical_copies_give_that_copy",
                               "WorktreeCards.test_real_case_1073_two_named_worktrees_that_differ_fall_to_the_trunk",
                               "WorktreeCards.test_real_case_1073_two_named_worktrees_that_differ_and_no_trunk_card_are_ambiguous",
                               "WorktreeCards.test_identical_apart_from_line_endings_counts_as_identical"],
    "test_workflow_hooks.py": ["Silent.test_alpha_declares_its_hook_with_the_marker", "Sources.test_agent_models_match_alpha_project_files"],
    "test_land_select.py": ["ThroughLand", "RealMap"],
}
# In the exported TESTS (never in the tree itself) a name of alpha is renamed to a neutral one, the same way on both sides of every assertion: `alpha_hooks` stands in comments and docstrings that
# name alpha's hook test file; `BYBIT_` is the prefix of the example credential names the secret-masking tests feed the hook (the hook's own masks are generic: any `*KEY*`, `*SECRET*`, `*TOKEN*` name).
TOKEN_MAP = (("alpha_hooks", "project_hook"), ("BYBIT_", "SVC_"))
IGNORED_DIRS = (".git", "__pycache__", ".pytest_cache")


class ExportError(Exception):
    pass


def git(repo, *args, data=None):
    r = subprocess.run(["git", "-C", repo, *args], input=data, capture_output=True)
    if r.returncode:
        raise ExportError("git %s: %s" % (" ".join(args[:3]), r.stderr.decode("utf-8", "replace").strip()))
    return r.stdout


def ls_tree(repo, ref, pathspecs):
    """{path: (mode, sha)} of the files the commit `ref` holds under the pathspecs."""
    out = git(repo, "ls-tree", "-r", "-z", "--full-tree", ref, "--", *pathspecs).decode("utf-8")
    files = {}
    for rec in out.split("\0"):
        if not rec:
            continue
        meta, _, path = rec.partition("\t")
        mode, kind, sha = meta.split()
        if kind != "blob" or mode == "120000":
            raise ExportError("%s: a %s (mode %s) cannot be exported" % (path, kind, mode))
        files[path] = (mode, sha)
    return files


def blobs(repo, shas):
    out = git(repo, "cat-file", "--batch", data=("\n".join(shas) + "\n").encode())
    res, pos = [], 0
    for sha in shas:
        nl = out.index(b"\n", pos)
        head = out[pos:nl].split()
        if len(head) != 3 or head[1] != b"blob":
            raise ExportError("object %s is not a blob" % sha)
        size = int(head[2])
        res.append(out[nl + 1:nl + 1 + size])
        pos = nl + 1 + size + 1
    return res


def _names(node):
    if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
        return [node.name]
    if isinstance(node, ast.Assign):
        return [n.id for t in node.targets for n in ast.walk(t) if isinstance(n, ast.Name)]
    if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
        return [node.target.id]
    return []


def prune(src, names, label):
    """The source without the named top-level / class-level definitions (and the comment lines glued above them). Every name must exist."""
    tree = ast.parse(src)
    lines = src.split("\n")
    cut, seen = [], set()

    def visit(body, prefix):
        for n in body:
            hit = [prefix + t for t in _names(n) if prefix + t in names]
            if hit:
                seen.update(hit)
                cut.append(n)
            elif isinstance(n, ast.ClassDef):
                visit(n.body, prefix + n.name + ".")
            elif isinstance(n, ast.With) and not prefix:      # a module-level `with`: its statements are module-level
                visit(n.body, prefix)
    visit(tree.body, "")
    if set(names) - seen:
        raise ExportError("%s: nothing named %s (the export table PRUNE of tools/slaywf_export.py is out of date)" % (label, sorted(set(names) - seen)))
    drop = set()
    for n in cut:
        start = min([n.lineno] + [d.lineno for d in getattr(n, "decorator_list", [])])
        while start > 1 and lines[start - 2].strip().startswith("#"):
            start -= 1
        drop.update(range(start - 1, n.end_lineno))
    out = "\n".join(ln for i, ln in enumerate(lines) if i not in drop)
    try:
        ast.parse(out)
    except SyntaxError as e:
        raise ExportError("%s: the pruned file does not parse (%s): prune the whole class or the statement around it" % (label, e))
    return out


def rewrite(name, text):
    for old, new, count in REWRITES.get(name, ()):
        n = text.count(old)
        if n < 1 or (count is not None and n != count):
            raise ExportError("%s: the export rewrite %r matched %d times (wanted %s): the source moved, fix REWRITES of tools/slaywf_export.py" % (name, old, n, count or ">= 1"))
        text = text.replace(old, new)
    if name in PRUNE:
        text = prune(text, PRUNE[name], name)
    for old, new in TOKEN_MAP:
        text = text.replace(old, new)
    return text


def readme(text):
    """The live README, its command lines for the repository root, and the section «Install on a new machine» after the introduction."""
    text = "\n".join(re.sub(r"tools/portable-workflow/", "", ln) if re.match(r"    python3? ", ln) else ln for ln in text.split("\n"))
    parts = text.split("\n\n", 2)
    if len(parts) == 3 and parts[0].startswith("# "):
        return parts[0] + "\n\n" + parts[1] + "\n\n" + INSTALL_SECTION + "\n" + parts[2]
    return text.rstrip("\n") + "\n\n" + INSTALL_SECTION


def build(repo, ref="HEAD"):
    """(files {path: bytes}, modes {path: octal str}, sha) of what the commit `ref` of `repo` exports."""
    sha = git(repo, "rev-parse", "--verify", ref + "^{commit}").decode().strip()
    tree = ls_tree(repo, sha, [TREE + "/"])
    if not tree:
        raise ExportError("%s/ holds no file at %s" % (TREE, ref))
    want = [TESTS + "/" + n for n in PORTABLE_TESTS + SUPPORT]
    tests = ls_tree(repo, sha, want)
    if set(want) - set(tests):
        raise ExportError("missing at %s: %s" % (ref, ", ".join(sorted(set(want) - set(tests)))))
    src = {}                                        # exported path -> alpha path
    for p in tree:
        src[p[len(TREE) + 1:]] = p
    for p in tests:
        src["tests/" + p[len(TESTS) + 1:]] = p
    for name in GENERATED:
        if name in src or name == "SOURCE":
            raise ExportError("%s is generated by the export and also tracked in %s/" % (name, TREE))
    if "SOURCE" in src:
        raise ExportError("SOURCE is generated by the export and also tracked in %s/" % TREE)
    allf = {**tree, **tests}
    order = sorted(src)
    data = dict(zip(order, blobs(repo, [allf[src[o]][1] for o in order])))
    files, modes = {}, {}
    for path in order:
        raw = data[path]
        mode = allf[src[path]][0]
        if path.startswith("tests/") and path.endswith(".py") or path == "README.md":
            text = raw.decode("utf-8")
            text = readme(text) if path == "README.md" else rewrite(os.path.basename(path), text)
            raw = text.encode("utf-8")
        files[path], modes[path] = raw, mode
    for name, text in GENERATED.items():
        files[name], modes[name] = text.encode("utf-8"), "100644"
    files["SOURCE"], modes["SOURCE"] = (sha + "\n").encode(), "100644"
    return files, modes, sha


def scan(files):
    """[(path, line, forbidden string)] - every place an exported text holds one of FORBIDDEN."""
    hits = []
    for path in sorted(files):
        raw = files[path]
        if b"\0" in raw:
            continue
        for i, line in enumerate(raw.decode("utf-8", "replace").split("\n"), 1):
            hits += [(path, i, tok) for tok in FORBIDDEN if tok in line]
    return hits


def write(dest, files, modes):
    if os.path.isdir(dest) and [n for n in os.listdir(dest) if n != ".git"]:
        raise ExportError("%s is not empty" % dest)
    for path, raw in files.items():
        full = os.path.join(dest, *path.split("/"))
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "wb") as f:
            f.write(raw)
        if modes[path] == "100755":
            os.chmod(full, 0o755)


def read_dir(root):
    out = {}
    for base, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in IGNORED_DIRS]
        for n in names:
            if n.endswith(".pyc"):
                continue
            full = os.path.join(base, n)
            with open(full, "rb") as f:
                out[os.path.relpath(full, root).replace(os.sep, "/")] = f.read()
    return out


def compare(files, have):
    """[(kind, path)] of what differs; SOURCE is the exporting commit, not content, so only its presence counts."""
    def norm(b):
        return b if b"\0" in b else b.replace(b"\r\n", b"\n")
    diff = []
    for p in sorted(set(files) | set(have)):
        if p not in have:
            diff.append(("missing", p))
        elif p not in files:
            diff.append(("extra", p))
        elif p != "SOURCE" and norm(files[p]) != norm(have[p]):
            diff.append(("differs", p))
    return diff


def main(argv=None):
    ap = argparse.ArgumentParser(prog="slaywf_export.py", description="Build or check the standalone slaywf repository tree from alpha's portable workflow.")
    ap.add_argument("dest", nargs="?", help="empty or absent folder to write the tree into")
    ap.add_argument("--check", metavar="DIR", help="compare the slaywf checkout DIR with what REF would export (exit 1 = drift)")
    ap.add_argument("--ref", default="HEAD", help="the alpha commit to export (default HEAD)")
    ap.add_argument("--repo", default=REPO, help="the alpha checkout to read (default: the one this tool is in)")
    a = ap.parse_args(argv)
    if bool(a.dest) == bool(a.check):
        ap.error("give DEST (export) or --check DIR")
    try:
        files, modes, sha = build(a.repo, a.ref)
        hits = scan(files)
        if hits:
            for path, line, tok in hits[:40]:
                print("slaywf_export: REFUSED - %s:%d holds %r" % (path, line, tok), file=sys.stderr)
            raise ExportError("%d forbidden string(s) in the exported text (list FORBIDDEN in tools/slaywf_export.py); nothing written" % len(hits))
        if a.check:
            if not os.path.isdir(a.check):
                raise ExportError("%s is not a folder" % a.check)
            have = read_dir(a.check)
            diff = compare(files, have)
            for kind, path in diff:
                print("%s: %s" % (kind, path))
            old = have.get("SOURCE", b"").decode("utf-8", "replace").strip()
            print("slaywf_export: %s is %s (SOURCE %s, ref %s)" % (a.check, "IDENTICAL" if not diff else "DIFFERENT in %d file(s)" % len(diff), old[:9] or "none", sha[:9]))
            return 1 if diff else 0
        write(a.dest, files, modes)
        print("slaywf_export: %d files from %s into %s" % (len(files), sha[:9], a.dest))
        return 0
    except ExportError as e:
        print("slaywf_export: REFUSED - %s" % e, file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
