"""TK-1094: tools/land_remote.py (the landing tests on srv). Offline cases only: nothing here connects to srv.
The tree object (uncommitted, untracked, ignored files; the real index untouched), the shell scripts it sends (`bash -n`), the engine filter, and the loud refusal (exit 3) when srv is unreachable."""
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
LR = os.path.join(ROOT, "tools", "land_remote.py")
spec = importlib.util.spec_from_file_location("land_remote", LR)
lr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lr)
BASH = shutil.which("bash")


def git(d, *a):
    r = subprocess.run(["git", "-C", d, *a], capture_output=True, text=True, encoding="utf-8")
    assert r.returncode == 0, (a, r.stderr)
    return r.stdout.strip()


class TreeObject(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="lr-test-")
        git(self.d, "init", "-q")
        git(self.d, "config", "user.email", "t@t")
        git(self.d, "config", "user.name", "t")
        for name, text in (("a.txt", "a\n"), (".gitignore", "ign.txt\n")):
            with open(os.path.join(self.d, name), "w") as f:
                f.write(text)
        git(self.d, "add", "-A")
        git(self.d, "commit", "-qm", "base")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def test_tree_has_the_working_tree_not_the_ignored_and_leaves_the_index_alone(self):
        for name, text in (("a.txt", "changed\n"), ("new.txt", "untracked\n"), ("ign.txt", "ignored\n")):
            with open(os.path.join(self.d, name), "w") as f:
                f.write(text)
        before = git(self.d, "status", "--porcelain")
        tree = lr.tree_object(self.d)
        names = git(self.d, "ls-tree", "-r", "--name-only", tree).split()
        self.assertEqual(sorted(names), [".gitignore", "a.txt", "new.txt"])
        self.assertEqual(git(self.d, "show", tree + ":a.txt"), "changed")
        self.assertEqual(git(self.d, "status", "--porcelain"), before, "the real index / working tree must be untouched")
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "index.lock")))

    def test_a_merge_in_progress_is_in_the_tree(self):
        git(self.d, "checkout", "-q", "-b", "side")
        with open(os.path.join(self.d, "side.txt"), "w") as f:
            f.write("s\n")
        git(self.d, "add", "-A")
        git(self.d, "commit", "-qm", "side")
        git(self.d, "checkout", "-q", "-")
        git(self.d, "merge", "--no-ff", "--no-commit", "-q", "side")
        names = git(self.d, "ls-tree", "-r", "--name-only", lr.tree_object(self.d)).split()
        self.assertIn("side.txt", names)


@unittest.skipUnless(BASH, "bash is needed")
class Scripts(unittest.TestCase):
    def render(self, text, **kw):
        d = dict(pre=lr.MARK_PRE, base=lr.BASE, lock=lr.ENGINE_LOCK, eng=lr.ENGINE_PS, run="r1", runs=lr.RUNS, commit="0" * 40, jobs="8", jobsenv="", exit=lr.EXIT_MARK, keep="", args="-q x.py")
        d.update(kw)
        return text % d

    def test_the_scripts_are_valid_bash(self):
        for text in (lr.PRE, lr.RUN):
            p = subprocess.run([BASH, "-n"], input=self.render(text), capture_output=True, text=True)
            self.assertEqual(p.returncode, 0, p.stderr)

    def test_the_engine_filter_names_an_engine_and_not_a_shell_that_mentions_it(self):
        lines = "10 bash -c pgrep breakout tick\n11 /usr/bin/python3 -m pytest breakout tick\n12 ssh host breakout tick\n13 /data/p42/alpha breakout tick --jobs 8\n"
        p = subprocess.run([BASH, "-c", "printf '%s' \"$L\" | " + lr.ENGINE_FILTER], env=dict(os.environ, L=lines), capture_output=True, text=True)
        self.assertEqual(p.stdout.strip(), "13 /data/p42/alpha breakout tick --jobs 8", p.stderr)

    def test_the_run_script_cleans_up_and_runs_under_systemd_run_behind_the_engine_lock(self):
        s = self.render(lr.RUN)
        self.assertIn("rm -rf \"$D\"", s)
        self.assertIn("systemd-run", s)
        self.assertIn(lr.ENGINE_LOCK, s)


class Refusal(unittest.TestCase):
    def test_unreachable_srv_is_exit_3_and_never_a_pass(self):
        tree = tempfile.mkdtemp(prefix="lr-test-")
        try:
            p = subprocess.run([sys.executable, LR, "--host", "root@no-such-host.invalid", "--tree", tree, "-q", "x.py"], capture_output=True, text=True, encoding="utf-8", timeout=120)
        finally:
            shutil.rmtree(tree, ignore_errors=True)
        self.assertEqual(p.returncode, 3, p.stdout + p.stderr)
        self.assertIn("land_remote: REFUSED - srv unreachable", p.stdout)
        self.assertNotIn("PASS", p.stdout)


if __name__ == "__main__":
    unittest.main()
