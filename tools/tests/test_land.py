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


def record(d, line, on="master", name="tk1-verifier.md", commit=True):
    """The verifier's record line, committed on a branch (default master); commit=False = an untracked echo (a forgery)."""
    cur = git(d, "branch", "--show-current")
    git(d, "checkout", "-q", on)
    p = os.path.join(d, "docs", "research", "reviews")
    os.makedirs(p, exist_ok=True)
    open(os.path.join(p, name), "a").write(line + "\n")
    if commit:
        git(d, "add", "docs")
        git(d, "commit", "-qm", "record")
    git(d, "checkout", "-q", cur or "master")


def land(d, *a):
    r = subprocess.run([BASH, LAND, *a], cwd=d, capture_output=True, text=True, env=ENV)
    return r.returncode, r.stdout + r.stderr


def gate(cmd, cwd):
    return [h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": cwd})]


class Gate(unittest.TestCase):
    def setUp(self):
        self.d = repo()
        branch(self.d, "feature-x")
        self.elsewhere = tempfile.gettempdir()

    def blocked(self, cmd, cwd=None):
        self.assertTrue(gate(cmd, cwd or self.d), cmd)

    def passes(self, cmd, cwd=None):
        self.assertEqual(gate(cmd, cwd or self.d), [], cmd)

    def test_blocks_raw_merge_on_master(self):
        self.assertEqual(gate("git merge feature-x", self.d), ["raw-merge-on-trunk"])
        self.blocked("git merge --no-ff -m 'x' feature-x")
        self.blocked("git -C %s merge feature-x" % self.d, self.elsewhere)
        self.blocked("git -C %s -c user.name=x merge feature-x" % self.d, self.elsewhere)
        self.blocked("cd %s && git merge feature-x" % self.d, self.elsewhere)
        self.blocked("git checkout master && git merge feature-x", self.elsewhere)
        self.blocked("git.exe merge feature-x")

    def test_blocks_prefixes_and_wrappers(self):
        for cmd in ("env GIT_X=1 git merge feature-x", "FOO=1 BAR=2 git merge feature-x", "ALPHA_LAND=1 git merge feature-x",
                    "export ALPHA_LAND=1; git merge feature-x", "env -i git merge feature-x", "sudo git merge feature-x",
                    "time git merge feature-x", "(git merge feature-x)", "true && git merge feature-x",
                    "bash -c 'git merge feature-x'", 'bash -lc "git merge feature-x"', "sh -c \"cd %s && git merge feature-x\"" % self.d,
                    "eval 'git merge feature-x'", "powershell -NoProfile -Command \"git merge feature-x\"",
                    "bash -c \"env ALPHA_LAND=1 bash -c 'git merge feature-x'\""):
            self.blocked(cmd)

    def test_the_marker_is_not_a_bypass(self):
        os.environ["ALPHA_LAND"] = "1"      # even a marker in the hook's own environment opens nothing
        try:
            self.blocked("git merge feature-x")
        finally:
            del os.environ["ALPHA_LAND"]

    def test_blocks_other_ways_onto_master(self):
        for cmd in ("git pull . feature-x", "git pull origin feature-x", "git pull --ff-only . feature-x",
                    "git reset --hard feature-x", "git reset --hard origin/feature-x", "git reset --keep feature-x",
                    "git update-ref refs/heads/master feature-x", "git update-ref -m x refs/heads/master HEAD",
                    "git branch -f master feature-x", "git branch --force master feature-x",
                    "git checkout -B master feature-x", "git switch -C master feature-x",
                    "git push origin feature-x:master", "git push origin +feature-x:refs/heads/master", "git push origin :master",
                    "git push origin HEAD:master"):
            if cmd == "git push origin HEAD:master":
                git(self.d, "checkout", "-q", "feature-x")          # HEAD:master from a topic branch
                try:
                    self.blocked(cmd)
                finally:
                    git(self.d, "checkout", "-q", "master")
            else:
                self.blocked(cmd)

    def test_allows(self):
        git(self.d, "checkout", "-q", "feature-x")
        self.passes("git merge master")                                           # master INTO a feature branch
        self.passes("env FOO=1 git merge master")
        self.passes("bash -c 'git merge master'")
        self.passes("git pull origin master")
        self.passes("git reset --hard origin/feature-x")
        self.passes("git update-ref refs/heads/feature-x HEAD")
        self.passes("git branch -f other feature-x")
        self.passes("git push origin feature-x")
        git(self.d, "checkout", "-q", "master")
        self.passes("git merge --abort")
        self.passes("git merge-base master feature-x")
        self.passes("git commit -m 'merge notes'")
        self.passes("git log --merges")
        self.passes("git checkout feature-x && git merge master")
        self.passes("git checkout -- a.txt")
        self.passes("git pull")
        self.passes("git pull origin master")
        self.passes("git reset --hard HEAD~1")
        self.passes("git reset --hard origin/master")
        self.passes("git push origin master")
        self.passes("git push origin HEAD:master")                                # from master itself
        self.passes("git branch -f feature-x master")
        self.passes("git checkout -B feature-x master")
        self.passes("bash tools/land.sh feature-x TK-1")
        self.passes("git merge feature-x  # Owner decision: «слей руками»")

    def test_hook_entry_denies_with_one_line(self):
        out = H.on_pretool({"tool_name": "Bash", "tool_input": {"command": "git merge x"}, "cwd": self.d})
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
        self.refuses("feat-a", why="verifier LAND")

    def test_refuses_land_for_other_sha_or_return(self):
        record(self.d, "LAND feat-a 0123456789abcdef")
        self.refuses("feat-a", why="verifier LAND")
        record(self.d, "RETURN feat-a %s" % self.sha[:9])
        self.refuses("feat-a", why="verifier LAND")

    def test_untracked_echo_is_not_a_record(self):
        record(self.d, "LAND feat-a %s" % self.sha[:9], commit=False)      # `echo … >> docs/research/reviews/x.md` and nothing else
        self.refuses("feat-a", why="no committed verifier LAND")

    def test_record_on_the_branch_after_the_verified_sha(self):
        record(self.d, "LAND feat-a %s" % self.sha[:9], on="feat-a")       # the record commit itself moves the head: allowed (docs only)
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        sha2 = branch(self.d, "feat-b", {"c.txt": "c\n"})
        record(self.d, "LAND feat-b %s" % sha2[:9], on="feat-b")
        git(self.d, "checkout", "-q", "feat-b")
        open(os.path.join(self.d, "later.txt"), "w").write("code after the verdict\n")
        git(self.d, "add", "later.txt")
        git(self.d, "commit", "-qm", "more code")
        git(self.d, "checkout", "-q", "master")
        self.refuses("feat-b", why="no committed verifier LAND")           # a code commit after the verdict voids it

    def test_record_for_another_branch_name_does_not_count(self):
        record(self.d, "LAND some-other-branch %s" % self.sha[:9])
        self.refuses("feat-a", why="no committed verifier LAND")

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
        git(self.d, "add", "kb")
        git(self.d, "commit", "-qm", "card")
        self.refuses("refactor-x", "TK-7", why="not smaller")
        open(card, "w", encoding="utf-8").write("Lines: 100 → 80\n")
        git(self.d, "commit", "-qam", "card2")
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

    def test_cleanup_skips_worktree_unmerged_and_live(self):
        branch(self.d, "held-1", {"h1.txt": "1\n"})
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "held-1")
        git(self.d, "tag", "archive/held-1", "held-1")
        git(self.d, "worktree", "add", "-q", os.path.join(self.d, "wt"), "held-1")      # a live task branch: checked out elsewhere
        branch(self.d, "open-1", {"o.txt": "1\n"})                                      # commits not in master
        git(self.d, "tag", "archive/open-1", "open-1")
        branch(self.d, "done-1", {"d1.txt": "1\n"})
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "done-1")
        git(self.d, "tag", "archive/done-1", "done-1")
        rc, out = land(self.d, "--cleanup", "--apply")          # LAND_LIVE_DAYS unset: the fresh branches are «live» (< 7 d) and kept
        self.assertEqual(rc, 0, out)
        self.assertTrue(git(self.d, "branch", "--list", "done-1"))
        self.assertIn("live", out)
        ENV["LAND_LIVE_DAYS"] = "0"
        try:
            rc, out = land(self.d, "--cleanup", "--apply")
        finally:
            del ENV["LAND_LIVE_DAYS"]
        self.assertFalse(git(self.d, "branch", "--list", "done-1"))
        self.assertTrue(git(self.d, "branch", "--list", "held-1"))   # held by a worktree
        self.assertTrue(git(self.d, "branch", "--list", "open-1"))   # unmerged

    def test_cleanup_apply_fetches_and_prunes_first(self):
        bare = tempfile.mkdtemp()
        git(bare, "init", "-q", "--bare")
        git(self.d, "remote", "add", "origin", bare)
        git(self.d, "push", "-q", "origin", "master", "feat-a")
        git(self.d, "branch", "-r")
        git(bare, "branch", "-D", "feat-a")            # gone on the remote; the local remote-tracking ref is stale
        self.assertIn("origin/feat-a", git(self.d, "branch", "-r"))
        env = dict(ENV)
        env.pop("LAND_NO_PUSH")
        r = subprocess.run([BASH, LAND, "--cleanup", "--apply"], cwd=self.d, capture_output=True, text=True, env=env)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertNotIn("origin/feat-a", git(self.d, "branch", "-r"))

    def test_cleanup_dry_run_and_apply(self):
        branch(self.d, "old-1", {"o1.txt": "1\n"})
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "old-1")
        git(self.d, "tag", "archive/old-1", "old-1")
        branch(self.d, "old-2", {"o2.txt": "2\n"})                  # merged but no tag: kept
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "old-2")
        ENV["LAND_LIVE_DAYS"] = "0"
        try:
            rc, out = land(self.d, "--cleanup")
        finally:
            del ENV["LAND_LIVE_DAYS"]
        self.assertEqual(rc, 0, out)
        self.assertIn("would delete local old-1", out)
        self.assertNotIn("old-2", out)
        self.assertIn("(dry-run): local 1", out)
        self.assertTrue(git(self.d, "branch", "--list", "old-1"))
        ENV["LAND_LIVE_DAYS"] = "0"
        try:
            rc, out = land(self.d, "--cleanup", "--apply")
        finally:
            del ENV["LAND_LIVE_DAYS"]
        self.assertFalse(git(self.d, "branch", "--list", "old-1"))
        self.assertTrue(git(self.d, "branch", "--list", "old-2"))


if __name__ == "__main__":
    unittest.main()
