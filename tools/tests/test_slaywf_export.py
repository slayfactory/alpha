"""TK-1104 (В-321): `tools/slaywf_export.py` builds the standalone repository tree (slaywf) from alpha's portable workflow.
Export from a throwaway git repo made of the committed files (never the working tree), the forbidden-string scan, `--check`, no leak of an uncommitted file, the README section, the
Python 3.9 / bash 3.2 static guards of the exported files (macOS), and a smoke run of exported tests from a copy OUTSIDE the alpha layout. SLAYWF_FULL=1 runs ALL exported tests that way."""
import ast
import importlib.util
import io
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ALPHA = os.path.abspath(os.path.join(HERE, "..", ".."))
spec = importlib.util.spec_from_file_location("slaywf_export", os.path.join(ALPHA, "tools", "slaywf_export.py"))
X = importlib.util.module_from_spec(spec)
spec.loader.exec_module(X)
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t")
for _k in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"):
    ENV.pop(_k, None)


def git(d, *a):
    r = subprocess.run(["git", "-C", d, *a], capture_output=True, text=True, env=ENV)
    assert r.returncode == 0, (a, r.stderr)
    return r.stdout.strip()


def put(d, rel, text, mode="w"):
    full = os.path.join(d, *rel.split("/"))
    os.makedirs(os.path.dirname(full), exist_ok=True)
    with open(full, mode, **({} if "b" in mode else {"encoding": "utf-8", "newline": "\n"})) as f:
        f.write(text)


def mini_repo():
    """A throwaway repo whose one commit holds exactly what the export reads from alpha's HEAD: the portable tree and the portable tests (`git archive`, so the committed text, not the working tree)."""
    paths = [X.TREE] + [X.TESTS + "/" + n for n in X.PORTABLE_TESTS + X.SUPPORT]
    tar = subprocess.run(["git", "-C", ALPHA, "archive", "--format=tar", "HEAD", "--", *paths], capture_output=True, env=ENV)
    assert tar.returncode == 0, tar.stderr
    d = tempfile.mkdtemp(prefix="slaywf-src-")
    with tarfile.open(fileobj=io.BytesIO(tar.stdout)) as t:
        t.extractall(d)
    git(d, "init", "-q", "-b", "master")
    git(d, "add", "-A")
    git(d, "commit", "-qm", "alpha HEAD, the exported part")
    return d


def run_tool(*args):
    r = subprocess.run([sys.executable, os.path.join(ALPHA, "tools", "slaywf_export.py"), *args], capture_output=True, text=True, env=ENV, timeout=120)
    return r.returncode, r.stdout, r.stderr


def tmp_dest():
    return os.path.join(tempfile.mkdtemp(prefix="slaywf-out-"), "slaywf")


def py_files(files):
    return {p: b.decode("utf-8") for p, b in files.items() if p.endswith(".py")}


# ---- the static guards of the exported files (a Mac: python3 3.9 is the oldest, bash is 3.2.57) --------------------------------------------------------------------------
def py39_problems(path, src):
    """Syntax 3.10+ (match, except*, ...), `X | Y` evaluated at runtime (an annotation without `from __future__ import annotations`, an isinstance argument), and a few 3.10+ names."""
    try:
        tree = ast.parse(src, feature_version=(3, 9))
    except SyntaxError as e:
        return ["%s:%s %s" % (path, e.lineno, e.msg)]
    out = []
    lazy = any(isinstance(n, ast.ImportFrom) and n.module == "__future__" and any(a.name == "annotations" for a in n.names) for n in tree.body)

    def union(n):
        return any(isinstance(y, ast.BinOp) and isinstance(y.op, ast.BitOr) for y in ast.walk(n))
    for n in ast.walk(tree):
        anns = []
        if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef)):
            a = n.args
            anns = [x.annotation for x in a.posonlyargs + a.args + a.kwonlyargs + [a.vararg, a.kwarg] if x is not None and x.annotation] + ([n.returns] if n.returns else [])
        elif isinstance(n, ast.AnnAssign):
            anns = [n.annotation]
        if not lazy:
            out += ["%s:%d `X | Y` in an annotation is evaluated when the def runs: 3.10+" % (path, a.lineno) for a in anns if union(a)]
        if isinstance(n, ast.Call):
            f = n.func
            if isinstance(f, ast.Name) and f.id in ("isinstance", "issubclass") and len(n.args) == 2 and union(n.args[1]):
                out.append("%s:%d isinstance with `X | Y`: 3.10+" % (path, n.lineno))
            if isinstance(f, ast.Name) and f.id == "zip" and any(k.arg == "strict" for k in n.keywords):
                out.append("%s:%d zip(strict=): 3.10+" % (path, n.lineno))
            if isinstance(f, ast.Attribute) and f.attr in ("bit_count", "pairwise"):
                out.append("%s:%d .%s(): 3.10+" % (path, n.lineno, f.attr))
        if isinstance(n, (ast.Import, ast.ImportFrom)):
            mods = [n.module or ""] if isinstance(n, ast.ImportFrom) else [a.name for a in n.names]
            out += ["%s:%d import %s: 3.11+" % (path, n.lineno, m) for m in mods if m.split(".")[0] == "tomllib"]
    return out


BASH32 = [(r"\bmapfile\b|\breadarray\b", "mapfile / readarray (bash 4)"), (r"\$\{[A-Za-z_]\w*(,,?|\^\^?)[^}]*\}", "${v,,} / ${v^^} case change (bash 4)"),
          (r"\bread\b[^|;\n]*\s-[A-Za-z]*N", "read -N (bash 4.1+)"), (r"\bdeclare\s+-[A-Za-z]*A", "declare -A (bash 4)"), (r"\blocal\s+-[A-Za-z]*[nA]\b", "local -n / -A (bash 4.3 / 4)"),
          (r"\[\[\s+-v\s", "[[ -v var ]] (bash 4.2)"), (r"\bcoproc\b", "coproc (bash 4)"), (r"\bwait\s+-n", "wait -n (bash 4.3)"), (r"\|&", "|& (bash 4)"), (r"&>>", "&>> (bash 4)"),
          (r";;&|;&", "case ;;& / ;& (bash 4)"), (r"\$\{\w+@[QEPAa]\}", "${v@Q} (bash 4.4)"), (r"\bshopt\s+-s\s+(globstar|lastpipe|nocasematch)", "shopt globstar / lastpipe / nocasematch (bash 4)"),
          (r"\$EPOCH(SECONDS|REALTIME)\b", "$EPOCHSECONDS (bash 5)"), (r"\bread\b[^|;\n]*-t\s*[0-9]*\.[0-9]", "read -t with a fraction (bash 4)")]


def is_shell(path, raw):
    return path.endswith(".sh") or raw.startswith(b"#!/usr/bin/env bash") or raw.startswith(b"#!/bin/bash")


def bash32_problems(path, text):
    out = []
    for i, ln in enumerate(text.split("\n"), 1):
        if ln.lstrip().startswith("#"):
            continue
        out += ["%s:%d %s" % (path, i, why) for rx, why in BASH32 if re.search(rx, ln)]
    return out


class Export(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.repo = mini_repo()
        cls.files, cls.modes, cls.sha = X.build(cls.repo)

    def fresh(self):
        """A private copy of the throwaway repo for a test that commits or edits (the class repo stays as setUpClass made it)."""
        d = os.path.join(tempfile.mkdtemp(prefix="slaywf-src-"), "r")
        shutil.copytree(self.repo, d)
        return d

    # ---- what goes out ------------------------------------------------------------------------------------------------------------------------------------------------
    def test_the_tree_the_tests_and_the_generated_files_go_out_and_nothing_of_alpha(self):
        dest = tmp_dest()
        rc, out, err = run_tool(dest, "--repo", self.repo)
        self.assertEqual(rc, 0, err)
        got = {os.path.relpath(os.path.join(b, n), dest).replace(os.sep, "/") for b, _, ns in os.walk(dest) for n in ns}
        for must in ("install.py", "new_project.py", "CLAUDE.md", "README.md", "hooks/launch.py", "hooks/workflow_hooks.py", "bin/land.sh", "bin/land_select.py", "agents/executor.md",
                     "skills/poteto-portable/SKILL.md", "tests/conftest.py", "tests/wfroot.py", "tests/fakeclock.py", "tests/land_fakes.py", "tests/test_workflow_hooks.py",
                     "tests/test_new_project.py", ".gitattributes", ".gitignore", "SOURCE"):
            self.assertIn(must, got)
        self.assertEqual(open(os.path.join(dest, "SOURCE"), encoding="utf-8").read(), git(self.repo, "rev-parse", "HEAD") + "\n")
        self.assertEqual(len(open(os.path.join(dest, "SOURCE"), encoding="utf-8").read().splitlines()), 1)
        for p in got:
            self.assertFalse(p.startswith(("kb/", "tools/", ".claude/", "docs/")), p)
            self.assertNotIn("alpha_hooks", p)
            self.assertNotIn("land-test-map", p)
        self.assertEqual(X.scan(self.files), [], "the exported text holds a forbidden string")
        self.assertTrue(os.access(os.path.join(dest, "bin", "land.sh"), os.X_OK) or os.name == "nt")

    def test_the_tree_is_listed_never_taken_from_a_fixed_list(self):
        tracked = {p[len(X.TREE) + 1:] for p in git(self.repo, "ls-files", X.TREE).split("\n")}
        got = {p for p in self.files if not p.startswith("tests/") and p not in X.GENERATED and p != "SOURCE"}
        self.assertEqual(got, tracked)
        repo = self.fresh()
        put(repo, X.TREE + "/hooks/newly_added.py", "X = 1\n")
        put(repo, X.TREE + "/extra/note.md", "a note\n")
        git(repo, "add", "-A")
        git(repo, "commit", "-qm", "two new files")
        files, _, _ = X.build(repo)
        self.assertIn("hooks/newly_added.py", files)
        self.assertIn("extra/note.md", files)

    def test_an_uncommitted_or_staged_or_untracked_file_does_not_leak(self):
        repo = self.fresh()
        before, _, _ = X.build(repo)
        put(repo, X.TREE + "/hooks/untracked_leak.py", "LEAK = 1\n")
        put(repo, X.TREE + "/staged_leak.md", "staged\n")
        git(repo, "add", X.TREE + "/staged_leak.md")
        install = X.TREE + "/install.py"
        committed = open(os.path.join(repo, install), encoding="utf-8", newline="").read()
        put(repo, install, "# edited, not committed\n" + committed)
        put(repo, X.TESTS + "/test_workflow_hooks.py", "# edited, not committed\n")
        put(repo, X.TESTS + "/test_untracked_new.py", "def test_x():\n    pass\n")
        dest = tmp_dest()
        rc, out, err = run_tool(dest, "--repo", repo)
        self.assertEqual(rc, 0, err)
        have = X.read_dir(dest)
        self.assertEqual(set(have), set(before))
        for p in set(before) - {"SOURCE"}:
            self.assertEqual(have[p], before[p], p)
        for gone in ("hooks/untracked_leak.py", "staged_leak.md", "tests/test_untracked_new.py"):
            self.assertNotIn(gone, have)

    def test_ref_exports_that_commit(self):
        repo = self.fresh()
        first = git(repo, "rev-parse", "HEAD")
        put(repo, X.TREE + "/hooks/later.py", "X = 1\n")
        git(repo, "add", "-A")
        git(repo, "commit", "-qm", "later")
        old, _, sha = X.build(repo, first)
        self.assertEqual(sha, first)
        self.assertNotIn("hooks/later.py", old)
        self.assertIn("hooks/later.py", X.build(repo, "HEAD")[0])

    def test_a_dest_that_holds_something_is_refused_and_a_clone_shell_is_fine(self):
        dest = tmp_dest()
        os.makedirs(dest)
        put(dest, "mine.txt", "keep\n")
        rc, out, err = run_tool(dest, "--repo", self.repo)
        self.assertEqual(rc, 2)
        self.assertIn("not empty", err)
        self.assertEqual(os.listdir(dest), ["mine.txt"])
        shell = tmp_dest()
        os.makedirs(os.path.join(shell, ".git"))
        self.assertEqual(run_tool(shell, "--repo", self.repo)[0], 0)
        self.assertTrue(os.path.isfile(os.path.join(shell, "install.py")))

    # ---- the scan -------------------------------------------------------------------------------------------------------------------------------------------------------
    def test_the_scan_catches_every_forbidden_string_and_the_real_tree_is_clean(self):
        self.assertEqual(X.scan(self.files), [])
        for tok in X.FORBIDDEN:
            planted = dict(self.files)
            planted["hooks/planted.py"] = ("x = 1\n# see %s\n" % tok).encode("utf-8")
            self.assertEqual([(p, ln, t) for p, ln, t in X.scan(planted)], [("hooks/planted.py", 2, tok)], tok)

    def test_the_scan_is_case_insensitive_for_every_forbidden_string(self):
        # TK-1105: `StorageBox` / `bybit_` passed the case-sensitive scan; every spelling of every entry is one hit, reported under the FORBIDDEN entry
        for tok in X.FORBIDDEN:
            for spelling in (tok.upper(), tok.lower(), tok.swapcase(), "".join(c.upper() if i % 2 else c.lower() for i, c in enumerate(tok))):
                planted = dict(self.files)
                planted["hooks/planted.py"] = ("x = 1\n# see %s\n" % spelling).encode("utf-8")
                self.assertEqual(X.scan(planted), [("hooks/planted.py", 2, tok)], repr(spelling))
        for spelling in ("StorageBox", "bybit_key", "George stern", "SK-ANT-api03", "-----begin rsa"):
            self.assertEqual(len(X.scan({"a.py": ("# %s\n" % spelling).encode("utf-8")})), 1, spelling)
        self.assertEqual(X.scan({"a.py": b"# storage box, a bybit client, a george\n"}), [], "a near miss is not a hit")

    def test_a_mixed_case_planted_string_refuses_the_export_and_writes_nothing(self):
        repo = self.fresh()
        put(repo, X.TREE + "/hooks/planted.py", "# the StorageBox of the srv\nKEY = BybIT_SECRET\n")
        git(repo, "add", "-A")
        git(repo, "commit", "-qm", "planted, mixed case")
        dest = tmp_dest()
        rc, out, err = run_tool(dest, "--repo", repo)
        self.assertEqual(rc, 2)
        self.assertIn("hooks/planted.py:1", err)
        self.assertIn("hooks/planted.py:2", err)
        self.assertIn("storagebox", err)
        self.assertIn("BYBIT_", err)
        self.assertIn("2 forbidden string(s)", err)
        self.assertFalse(os.path.exists(dest), "nothing written")

    def test_a_planted_string_refuses_the_export_and_writes_nothing(self):
        repo = self.fresh()
        put(repo, X.TREE + "/hooks/planted.py", "# ssh root@" + X.FORBIDDEN[0] + "\n")
        git(repo, "add", "-A")
        git(repo, "commit", "-qm", "planted")
        dest = tmp_dest()
        rc, out, err = run_tool(dest, "--repo", repo)
        self.assertEqual(rc, 2)
        self.assertIn("hooks/planted.py:1", err)
        self.assertIn(X.FORBIDDEN[0], err)
        self.assertFalse(os.path.exists(dest))
        rc, out, err = run_tool("--check", tempfile.mkdtemp(), "--repo", repo)
        self.assertEqual(rc, 2)    # a check against a tree that cannot be exported is no «identical»

    def test_a_stale_prune_or_rewrite_table_fails_the_export_loudly(self):
        sel = X.TESTS + "/test_land_select.py"
        for old, new, word in (("class RealMap(", "class RealMapRenamed(", "RealMap"), ("import test_land as TL  #", "import test_land_x as TL  #", "export rewrite")):
            repo = self.fresh()
            text = open(os.path.join(repo, sel), encoding="utf-8", newline="").read()
            self.assertIn(old, text)
            put(repo, sel, text.replace(old, new))
            git(repo, "add", "-A")
            git(repo, "commit", "-qm", "moved")
            rc, out, err = run_tool(tmp_dest(), "--repo", repo)
            self.assertEqual(rc, 2, err)
            self.assertIn(word, err)

    def test_a_missing_portable_test_is_refused(self):
        repo = self.fresh()
        git(repo, "rm", "-q", X.TESTS + "/test_child_limit.py")
        git(repo, "commit", "-qm", "drop a test")
        rc, out, err = run_tool(tmp_dest(), "--repo", repo)
        self.assertEqual(rc, 2)
        self.assertIn("test_child_limit.py", err)

    # ---- --check ------------------------------------------------------------------------------------------------------------------------------------------------------
    def test_check_is_0_on_a_fresh_export_and_1_after_one_changed_byte(self):
        dest = tmp_dest()
        self.assertEqual(run_tool(dest, "--repo", self.repo)[0], 0)
        rc, out, err = run_tool("--check", dest, "--repo", self.repo)
        self.assertEqual((rc, err), (0, ""), out)
        self.assertIn("IDENTICAL", out)
        victim = os.path.join(dest, "hooks", "launch.py")
        raw = open(victim, "rb").read()
        open(victim, "wb").write(raw[:-1] + (b"#" if raw[-1:] != b"#" else b"!"))     # one changed byte
        rc, out, err = run_tool("--check", dest, "--repo", self.repo)
        self.assertEqual(rc, 1)
        self.assertEqual([ln for ln in out.splitlines() if ln.startswith(("differs", "missing", "extra"))], ["differs: hooks/launch.py"])
        open(victim, "wb").write(raw)
        self.assertEqual(run_tool("--check", dest, "--repo", self.repo)[0], 0)

    def test_check_lists_a_missing_and_an_extra_file_and_ignores_crlf_git_and_caches(self):
        dest = tmp_dest()
        self.assertEqual(run_tool(dest, "--repo", self.repo)[0], 0)
        os.remove(os.path.join(dest, "agents", "light.md"))
        put(dest, "stray.txt", "x\n")
        rc, out, err = run_tool("--check", dest, "--repo", self.repo)
        self.assertEqual(rc, 1)
        self.assertEqual(sorted(ln for ln in out.splitlines() if ln.startswith(("differs", "missing", "extra"))), ["extra: stray.txt", "missing: agents/light.md"])
        os.remove(os.path.join(dest, "stray.txt"))
        with open(os.path.join(dest, "agents", "light.md"), "wb") as f:                                   # a Windows checkout (autocrlf) of the same text
            f.write(self.files["agents/light.md"].replace(b"\n", b"\r\n"))
        put(dest, ".git/HEAD", "ref: refs/heads/main\n")
        put(dest, "__pycache__/x.pyc", "junk")
        put(dest, ".pytest_cache/README", "junk")
        put(dest, "SOURCE", "0" * 40 + "\n")                                                              # another exporting commit, same content
        rc, out, err = run_tool("--check", dest, "--repo", self.repo)
        self.assertEqual(rc, 0, out)

    def test_a_written_tree_compares_equal_to_its_export(self):
        dest = tmp_dest()
        X.write(dest, self.files, self.modes)
        self.assertEqual(X.compare(self.files, X.read_dir(dest)), [])

    # ---- the README ---------------------------------------------------------------------------------------------------------------------------------------------------
    def test_the_readme_gets_the_install_section_and_the_live_file_does_not(self):
        readme = self.files["README.md"].decode("utf-8")
        live = open(os.path.join(self.repo, X.TREE, "README.md"), encoding="utf-8").read()
        self.assertNotIn("Install on a new machine", live, "the section is generated by the export, never edited into the live README")
        self.assertEqual(readme.count("## Install on a new machine"), 1)
        self.assertIn(X.INSTALL_SECTION, readme)
        section = X.INSTALL_SECTION.strip("\n").split("\n")
        self.assertLessEqual(len(section), 15)
        text = "\n".join(section)
        for must in ("git clone", "python3 install.py", "Windows: python", "python3 new_project.py DIR", 'python3 -c "import pytest"', "venv", "PEP 668", "alpha"):
            self.assertIn(must, text)
        self.assertTrue(all("tools/portable-workflow/" not in ln for ln in readme.split("\n") if re.match(r"    python3? ", ln)))

    # ---- the exported tests find the tree in one place -----------------------------------------------------------------------------------------------------------------------
    def test_no_exported_test_climbs_out_of_the_tree_and_each_parses(self):
        for p, src in py_files(self.files).items():
            if not p.startswith("tests/"):
                continue
            ast.parse(src)
            if p != "tests/wfroot.py":
                self.assertIsNone(re.search(r"""["']\.\.["']\s*,\s*["']\.\.["']""", src), p + ": a path of two `..` leaves the exported tree (take the root from wfroot)")

    def test_the_alpha_only_tests_are_not_in_the_export(self):
        t = self.files["tests/test_hook_launch.py"].decode("utf-8")
        self.assertIn("class Launcher", t)
        for gone in ("class Prefilter", "class Commands", "class Matchers"):
            self.assertNotIn(gone, t)
        ls = self.files["tests/test_land_select.py"].decode("utf-8")
        self.assertIn("class Selector", ls)
        self.assertNotIn("class RealMap", ls)
        self.assertNotIn("class ThroughLand", ls)
        self.assertNotIn("import test_land ", ls)

    # ---- macOS: python3 3.9 and bash 3.2 --------------------------------------------------------------------------------------------------------------------------------
    def test_python_39_syntax_of_every_exported_py_file(self):
        bad = []
        for p, src in sorted(py_files(self.files).items()):
            bad += py39_problems(p, src)
        self.assertEqual(bad, [], "3.10+ in an exported .py file: macOS runs python3 3.9 (finding for the owner)")

    def test_the_python_39_check_bites(self):
        for src in ("match x:\n    case 1:\n        pass\n", "def f(x: int | None):\n    return x\n", "isinstance(1, int | str)\n", "for a, b in zip([1], [2], strict=True):\n    pass\n",
                    "try:\n    pass\nexcept* ValueError:\n    pass\n", "import tomllib\n", "x = (5).bit_count()\n"):
            self.assertNotEqual(py39_problems("p.py", src), [], src)
        for src in ("from __future__ import annotations\ndef f(x: int | None):\n    return x\n", "x = {1} | {2}\n", "def f(x):\n    return isinstance(x, (int, str))\n"):
            self.assertEqual(py39_problems("p.py", src), [], src)

    def test_bash_32_constructs_in_the_exported_shell_files(self):
        bad, seen = [], 0
        for p, raw in sorted(self.files.items()):
            if is_shell(p, raw):
                seen += 1
                bad += bash32_problems(p, raw.decode("utf-8"))
        self.assertGreaterEqual(seen, 3)    # land.sh, land_lib.sh, reference-transaction.sh
        self.assertEqual(bad, [], "bash 4+ in an exported shell file: macOS ships bash 3.2.57 (finding for the owner)")

    def test_the_bash_32_check_bites(self):
        for ln in ("mapfile -t a < f", "v=${x,,}", 'echo "${x^^}"', "read -N 3 v", "declare -A m", "local -n r=x", "[[ -v X ]]", "cmd |& tee f", "cmd &>> f", "echo ${x@Q}", "echo $EPOCHSECONDS"):
            self.assertNotEqual(bash32_problems("x.sh", ln + "\n"), [], ln)
        for ln in ("# mapfile in a comment", 'a=(); a+=(1); echo ${a[@]+"${a[@]}"}', "v=${x:-default}", "v=${x#pre}", "read -r line", "case $x in a) y;; esac", "echo a,b,c | tr , ' '"):
            self.assertEqual(bash32_problems("x.sh", ln + "\n"), [], ln)

    def test_every_exported_shell_file_parses(self):
        bash = shutil.which("bash")
        if not bash:
            self.skipTest("no bash")
        for p, raw in sorted(self.files.items()):
            if is_shell(p, raw):
                r = subprocess.run([bash, "-n"], input=raw, capture_output=True)
                self.assertEqual(r.returncode, 0, p + ": " + r.stderr.decode("utf-8", "replace"))

    def test_gitattributes_keeps_shell_and_hooks_lf(self):
        ga = self.files[".gitattributes"].decode("utf-8")
        for rule in ("*.sh text eol=lf", "hooks/* text eol=lf", "bin/* text eol=lf"):
            self.assertIn(rule, ga)
        for p, raw in self.files.items():
            if is_shell(p, raw) or p.startswith(("hooks/", "bin/")):
                self.assertNotIn(b"\r\n", raw, p)


class Proof(unittest.TestCase):
    """The exported tests run from a copy of the export that sits OUTSIDE the alpha layout (no tools/, no .claude/, no kb/ around it)."""
    @classmethod
    def setUpClass(cls):
        cls.repo = mini_repo()
        cls.dest = tmp_dest()
        assert run_tool(cls.dest, "--repo", cls.repo)[0] == 0

    def pytest(self, *args):
        env = {k: v for k, v in os.environ.items() if k not in ("PYTEST_CURRENT_TEST", "CLAUDE_PROJECT_DIR")}
        env["PYTHONDONTWRITEBYTECODE"] = "1"
        return subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", *args], cwd=self.dest, capture_output=True, text=True, env=env, timeout=1500)

    def test_every_exported_test_file_imports_in_the_exported_layout(self):
        """Collection only (seconds): an alpha-coupled name left at module level (a constant that loads alpha's file) breaks the import of the whole file - caught at the landing, not at the next export."""
        r = self.pytest("tests", "--collect-only")      # -q is already in self.pytest: with two, pytest prints «file: count» lines, with one the ids and «N tests collected»
        self.assertEqual(r.returncode, 0, r.stdout[-3000:] + r.stderr[-1000:])
        m = re.search(r"(\d+) tests? collected", r.stdout)
        n = int(m.group(1)) if m else sum(int(x) for x in re.findall(r"^tests/\S+: (\d+)$", r.stdout, re.M))
        self.assertGreater(n, 300, r.stdout[-500:])

    def test_the_exported_selector_and_child_limit_tests_pass_in_the_exported_layout(self):
        self.assertFalse(os.path.exists(os.path.join(self.dest, "tools")))
        r = self.pytest("tests/test_land_select.py", "tests/test_child_limit.py")
        self.assertEqual(r.returncode, 0, r.stdout[-3000:] + r.stderr[-1000:])
        self.assertRegex(r.stdout, r"\d+ passed")

    @unittest.skipUnless(os.environ.get("SLAYWF_FULL") == "1", "the full proof run: SLAYWF_FULL=1 (srv); the landing runs the smoke above")
    def test_every_exported_test_passes_in_the_exported_layout(self):
        r = self.pytest("tests")
        print(r.stdout[-600:])
        self.assertEqual(r.returncode, 0, r.stdout[-3000:] + r.stderr[-1000:])


if __name__ == "__main__":
    unittest.main()
