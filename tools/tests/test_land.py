"""hooks-pack-b: `.claude/hooks/land_gate.py` (a raw `git merge` into master is refused) and `tools/land.sh` (refusals, the land, the cleanup)
on throwaway repos. Every rule: one case that refuses and one that passes."""
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

os.environ["ALPHA_HOOK_LOG"] = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")
os.environ["ALPHA_ORDER_DIR"] = tempfile.mkdtemp()
os.environ.pop("ALPHA_LAND", None)
HERE = os.path.dirname(os.path.abspath(__file__))
HOOK = os.path.join(HERE, "..", "..", ".claude", "hooks", "alpha_hooks.py")
LAND = os.path.abspath(os.path.join(HERE, "..", "land.sh"))
spec = importlib.util.spec_from_file_location("alpha_hooks", HOOK)
H = importlib.util.module_from_spec(spec)
spec.loader.exec_module(H)
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t",
           LAND_NO_PUSH="1", LAND_KB_CMD="true", LAND_GH="false")


def find_bash():
    """Git Bash next to git (on Windows `bash` on PATH may be WSL)."""
    ep = os.path.normpath(subprocess.run(["git", "--exec-path"], capture_output=True, text=True).stdout.strip())
    for up in range(1, 5):
        base = ep
        for _ in range(up):
            base = os.path.dirname(base)
        for sub in ("bin/bash.exe", "usr/bin/bash.exe", "bin/bash"):
            if os.path.isfile(os.path.join(base, sub)):
                return os.path.join(base, sub)
    return shutil.which("bash")


BASH = find_bash()


def git(cwd, *a, check=True):
    r = subprocess.run(["git", *a], cwd=cwd, capture_output=True, text=True, env=ENV)
    if check and r.returncode:
        raise RuntimeError(r.stderr)
    return r.stdout.strip()


def repo():
    d = tempfile.mkdtemp()
    git(d, "init", "-q", "-b", "master")
    open(os.path.join(d, "a.txt"), "w").write("a\n")
    git(d, "add", "a.txt")
    git(d, "commit", "-qm", "init")
    return d


def branch(d, name, files=None, msg="work"):
    git(d, "checkout", "-qb", name)
    for f, text in (files or {"b.txt": "b\n"}).items():
        os.makedirs(os.path.dirname(os.path.join(d, f)) or d, exist_ok=True)
        open(os.path.join(d, f), "w").write(text)
        git(d, "add", f)
    git(d, "commit", "-qm", msg)
    git(d, "checkout", "-q", "master")
    return git(d, "rev-parse", name)


def record(d, line, name="tk1-verifier.md"):
    p = os.path.join(d, "docs", "research", "reviews")
    os.makedirs(p, exist_ok=True)
    open(os.path.join(p, name), "a").write(line + "\n")


def land(d, *a):
    r = subprocess.run([BASH, LAND, *a], cwd=d, capture_output=True, text=True, env=ENV)
    return r.returncode, r.stdout + r.stderr


def gate(cmd, cwd):
    return [h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": cwd})]


class Gate(unittest.TestCase):
    def test_blocks_raw_merge_on_master(self):
        d = repo()
        self.assertEqual(gate("git merge feature-x", d), ["raw-merge-on-trunk"])
        self.assertEqual(gate("git merge --no-ff -m 'x' feature-x", d), ["raw-merge-on-trunk"])
        self.assertEqual(gate("git -C %s merge feature-x" % d, tempfile.gettempdir()), ["raw-merge-on-trunk"])
        self.assertEqual(gate("git checkout master && git merge feature-x", tempfile.gettempdir()), ["raw-merge-on-trunk"])

    def test_allows(self):
        d = repo()
        branch(d, "feature-x")
        git(d, "checkout", "-q", "feature-x")
        self.assertEqual(gate("git merge master", d), [])                      # master INTO a feature branch
        git(d, "checkout", "-q", "master")
        self.assertEqual(gate("git merge --abort", d), [])
        self.assertEqual(gate("git merge-base master feature-x", d), [])
        self.assertEqual(gate("git commit -m 'merge notes'", d), [])
        self.assertEqual(gate("git log --merges", d), [])
        self.assertEqual(gate("bash tools/land.sh feature-x TK-1", d), [])
        self.assertEqual(gate("git merge feature-x  # Owner decision: «слей руками»", d), [])
        os.environ["ALPHA_LAND"] = "1"
        try:
            self.assertEqual(gate("git merge feature-x", d), [])               # land.sh's marker
        finally:
            del os.environ["ALPHA_LAND"]

    def test_hook_entry_denies_with_one_line(self):
        d = repo()
        out = H.on_pretool({"tool_name": "Bash", "tool_input": {"command": "git merge x"}, "cwd": d})
        self.assertIn("land.sh", out["hookSpecificOutput"]["permissionDecisionReason"])
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"].count("\n"), 0)


class Land(unittest.TestCase):
    def setUp(self):
        self.d = repo()
        self.sha = branch(self.d, "feat-a")

    def refuses(self, *a, why):
        rc, out = land(self.d, *a)
        self.assertEqual(rc, 1, out)
        self.assertIn("REFUSED", out)
        self.assertIn(why, out)

    def test_refuses_without_land_record(self):
        self.refuses("feat-a", why="no verifier LAND")

    def test_refuses_land_for_other_sha_or_return(self):
        record(self.d, "LAND feat-a 0123456789abcdef")
        self.refuses("feat-a", why="no verifier LAND")
        record(self.d, "RETURN feat-a %s" % self.sha[:9])
        self.refuses("feat-a", why="no verifier LAND")

    def test_refuses_off_trunk_and_dirty(self):
        record(self.d, "LAND feat-a %s" % self.sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        self.refuses("feat-a", why="main checkout")
        git(self.d, "checkout", "-q", "master")
        open(os.path.join(self.d, "a.txt"), "w").write("dirty\n")
        self.refuses("feat-a", why="uncommitted")

    def test_refuses_red_ci(self):
        record(self.d, "LAND feat-a %s" % self.sha[:9])
        gh = os.path.join(self.d, "gh.sh")
        open(gh, "w").write("#!/bin/sh\necho failure\n")
        os.chmod(gh, 0o755)
        ENV["LAND_GH"] = gh
        try:
            self.refuses("feat-a", why="CI is red")
        finally:
            ENV["LAND_GH"] = "false"

    def test_speedup_needs_equiv(self):
        sha = branch(self.d, "perf-x", {"p.txt": "p\n"}, "speed up the scan")
        record(self.d, "LAND perf-x %s" % sha[:9])
        self.refuses("perf-x", why="Equiv:")
        record(self.d, "Equiv: %s deadbeef" % sha[:9])
        rc, out = land(self.d, "--check", "perf-x")
        self.assertEqual(rc, 0, out)

    def test_fix_needs_test_or_repro(self):
        sha = branch(self.d, "fix-x", {"src.py": "x\n"}, "fix the thing")
        record(self.d, "LAND fix-x %s" % sha[:9])
        self.refuses("fix-x", why="Repro:")
        sha2 = branch(self.d, "fix-y", {"src.py": "y\n", "tests/test_y.py": "t\n"}, "fix the other thing")
        record(self.d, "LAND fix-y %s" % sha2[:9])
        rc, out = land(self.d, "--check", "fix-y")
        self.assertEqual(rc, 0, out)

    def test_refactor_must_cut(self):
        sha = branch(self.d, "refactor-x", {"r.py": "1\n2\n3\n"}, "restructure")
        record(self.d, "LAND refactor-x %s" % sha[:9])
        self.refuses("refactor-x", why="card")
        os.makedirs(os.path.join(self.d, "kb", "task"))
        card = os.path.join(self.d, "kb", "task", "TK-7.md")
        open(card, "w", encoding="utf-8").write("Lines: 100 → 120\n")
        self.refuses("refactor-x", "TK-7", why="not smaller")
        open(card, "w", encoding="utf-8").write("Lines: 100 → 80\n")
        self.refuses("refactor-x", "TK-7", why="not a cut")      # the diff adds 3 lines and deletes none

    def test_lands_and_cleans(self):
        wt = os.path.join(self.d, "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        record(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertEqual(len(git(self.d, "log", "-1", "--format=%P").split()), 2)      # --no-ff: two parents
        self.assertTrue(git(self.d, "tag", "-l", "archive/feat-a"))
        self.assertFalse(git(self.d, "branch", "--list", "feat-a"))
        self.assertFalse(os.path.exists(wt))
        self.assertTrue(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_dirty_worktree_is_kept(self):
        wt = os.path.join(self.d, "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        open(os.path.join(wt, "junk.txt"), "w").write("x\n")
        record(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(wt))
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))

    def test_kb_check_failure_aborts_merge(self):
        record(self.d, "LAND feat-a %s" % self.sha[:9])
        ENV["LAND_KB_CMD"] = "false"
        try:
            self.refuses("feat-a", why="kb check")
        finally:
            ENV["LAND_KB_CMD"] = "true"
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_cleanup_dry_run_and_apply(self):
        branch(self.d, "old-1", {"o1.txt": "1\n"})
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "old-1")
        git(self.d, "tag", "archive/old-1", "old-1")
        branch(self.d, "old-2", {"o2.txt": "2\n"})                  # merged but no tag: kept
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "old-2")
        rc, out = land(self.d, "--cleanup")
        self.assertEqual(rc, 0, out)
        self.assertIn("would delete local old-1", out)
        self.assertNotIn("old-2", out)
        self.assertIn("(dry-run): local 1", out)
        self.assertTrue(git(self.d, "branch", "--list", "old-1"))
        rc, out = land(self.d, "--cleanup", "--apply")
        self.assertFalse(git(self.d, "branch", "--list", "old-1"))
        self.assertTrue(git(self.d, "branch", "--list", "old-2"))


if __name__ == "__main__":
    unittest.main()
