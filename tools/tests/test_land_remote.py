"""TK-1094 / TK-1097: tools/land_remote.py (the landing tests on srv). Offline cases only: nothing here connects to srv.
The tree object (TRACKED content only: edits, staged new files, deletions, a merge in progress; never an untracked or ignored file; the real index untouched), the shell scripts it sends
(`bash -n`), the cleanup function of the run script (v2: the ref is deleted although the shell stands inside the removed directory), the engine filter, the loud refusal (exit 3) when srv is
unreachable, the exit marker that carries the run id (a line of the tests' own output is no exit code), the sweep of stale run refs / directories / locks (needs flock: skipped where it is missing),
the delta pack received through the session's stdin (SHIP), and the stalled handshake given up on."""
import contextlib
import importlib.util
import io
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
LR = os.path.join(ROOT, "tools", "land_remote.py")
spec = importlib.util.spec_from_file_location("land_remote", LR)
lr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lr)
BASH = shutil.which("bash")
FLOCK = shutil.which("flock")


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

    def test_tree_is_tracked_content_only_never_an_untracked_or_ignored_file(self):
        for name, text in (("a.txt", "changed\n"), ("untracked.txt", "u\n"), (".env", "SECRET=1\n"), ("ign.txt", "ignored\n"), ("staged.txt", "s\n")):
            with open(os.path.join(self.d, name), "w") as f:
                f.write(text)
        git(self.d, "add", "staged.txt")
        before = git(self.d, "status", "--porcelain")
        tree = lr.tree_object(self.d)
        names = git(self.d, "ls-tree", "-r", "--name-only", tree).split()
        self.assertEqual(sorted(names), [".gitignore", "a.txt", "staged.txt"], "an untracked file (a stray .env) must never be shipped")
        self.assertEqual(git(self.d, "show", tree + ":a.txt"), "changed")
        self.assertEqual(git(self.d, "status", "--porcelain"), before, "the real index / working tree must be untouched")
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "index.lock")))

    def test_a_tracked_file_deleted_in_the_working_tree_is_not_shipped(self):
        os.remove(os.path.join(self.d, "a.txt"))
        names = git(self.d, "ls-tree", "-r", "--name-only", lr.tree_object(self.d)).split()
        self.assertEqual(names, [".gitignore"])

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
        return text.replace("@BUSYFN@", lr.ENGINE_BUSY_FN).replace("@PHASES@", lr.PRE + lr.SHIP) % d

    def test_the_scripts_are_valid_bash(self):
        for text in (self.render(lr.PRE), self.render(lr.SHIP), self.render(lr.RUN), lr.SWEEP):      # SWEEP is plain bash (its % are git's), the others are templates
            p = subprocess.run([BASH, "-n"], input=text, capture_output=True, text=True)
            self.assertEqual(p.returncode, 0, p.stderr)

    def test_the_engine_filter_names_an_engine_and_not_a_shell_that_mentions_it(self):
        lines = "10 bash -c pgrep breakout tick\n11 /usr/bin/python3 -m pytest breakout tick\n12 ssh host breakout tick\n13 /data/p42/alpha breakout tick --jobs 8\n"
        p = subprocess.run([BASH, "-c", "printf '%s' \"$L\" | " + lr.ENGINE_FILTER], env=dict(os.environ, L=lines), capture_output=True, text=True)
        self.assertEqual(p.stdout.strip(), "13 /data/p42/alpha breakout tick --jobs 8", p.stderr)

    def test_cleanup_deletes_the_run_ref_although_the_shell_stands_in_the_removed_directory(self):
        """v2: `cd $D/tree` made git die with 128 after `rm -rf $D` (getcwd), so every run leaked a refs/runs/<id>. The real cleanup() of the script, run from inside the tree."""
        import re
        text = self.render(lr.RUN)
        fn = re.search(r"^cleanup\(\) \{.*\}$", text, re.M).group(0)
        base = tempfile.mkdtemp(prefix="lr-clean-")
        try:
            bare = os.path.join(base, "repo.git")
            subprocess.run(["git", "init", "-q", "--bare", bare], check=True)
            src = os.path.join(base, "src")
            subprocess.run(["git", "init", "-q", src], check=True)
            subprocess.run(["git", "-C", src, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "x"], check=True)
            subprocess.run(["git", "-C", src, "push", "-q", bare, "HEAD:refs/runs/r1", "HEAD:refs/runs/other"], check=True)
            d = os.path.join(base, "run", "r1")
            os.makedirs(os.path.join(d, "tree"))
            script = "B=%s; RUN=r1; D=%s; RC=0\n%s\ncd $D/tree\ncleanup\n" % (base.replace("\\", "/"), d.replace("\\", "/"), fn)
            p = subprocess.run([BASH, "-c", script], capture_output=True, text=True)
            self.assertIn(lr.EXIT_MARK + "r1 0", p.stdout, p.stdout + p.stderr)      # TK-1097 item 3: the marker names the run
            self.assertFalse(os.path.exists(d), "the run directory is removed")
            refs = subprocess.run(["git", "--git-dir=" + bare, "for-each-ref", "--format=%(refname)", "refs/runs"], capture_output=True, text=True).stdout.split()
            self.assertEqual(refs, ["refs/runs/other"], "its own ref is gone, a foreign one stays")
        finally:
            shutil.rmtree(base, ignore_errors=True)

    def test_no_find_on_srv_outside_systemd_run(self):
        self.assertNotIn("find ", self.render(lr.RUN))

    def test_the_run_script_cleans_up_and_runs_under_systemd_run_behind_the_engine_lock(self):
        s = self.render(lr.RUN)
        self.assertIn("rm -rf \"$D\"", s)
        self.assertIn("systemd-run", s)
        self.assertIn(lr.ENGINE_LOCK, s)


class ExitMarker(unittest.TestCase):
    """TK-1097 item 3: the script's last line is `land_remote: EXIT <run id> <code>`; a line of the tests' own output that starts with the bare marker (a failing test of this very file prints it)
    must never be taken for the exit code."""
    def test_only_the_marker_with_this_runs_id_counts(self):
        self.assertEqual(lr.parse_exit("land_remote: EXIT r1 7\n", "r1"), 7)
        self.assertEqual(lr.parse_exit("land_remote: EXIT r1 0", "r1"), 0)
        self.assertIsNone(lr.parse_exit("land_remote: EXIT 0\n", "r1"), "the bare marker (test output) is no exit code")
        self.assertIsNone(lr.parse_exit("land_remote: EXIT r2 0\n", "r1"), "another run's marker is no exit code")
        self.assertIsNone(lr.parse_exit("land_remote: EXIT r10 0\n", "r1"), "an id that merely starts with this one is another run")
        self.assertIsNone(lr.parse_exit("  land_remote: EXIT r1 0\n", "r1"))


def _bare_with_runs(base, refs):
    """A bare repo `repo.git` under base with one commit per (id, age in s) in refs/runs/<id>, committed that many seconds ago."""
    bare = os.path.join(base, "repo.git")
    subprocess.run(["git", "init", "-q", "--bare", bare], check=True)
    src = os.path.join(base, "src")
    subprocess.run(["git", "init", "-q", src], check=True)
    now = int(time.time())
    for n, (rid, age) in enumerate(refs):
        env = dict(os.environ, GIT_COMMITTER_DATE="%d +0000" % (now - age), GIT_AUTHOR_DATE="%d +0000" % (now - age))
        subprocess.run(["git", "-C", src, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "c%d" % n], check=True, env=env)
        subprocess.run(["git", "-C", src, "push", "-q", bare, "HEAD:refs/runs/" + rid], check=True)
    return bare


def _runs(bare):
    return sorted(subprocess.run(["git", "--git-dir=" + bare, "for-each-ref", "--format=%(refname:lstrip=2)", "refs/runs"], capture_output=True, text=True).stdout.split())


@unittest.skipUnless(BASH and FLOCK, "bash and flock are needed (srv has both)")
class Sweep(unittest.TestCase):
    """TK-1097 item 1: what a killed / dropped run left (refs/runs/<id>, its directory, its lock) is swept by the NEXT run unless a live run holds it; a live run holds an flock on locks/<id>.lock."""
    def setUp(self):
        self.base = tempfile.mkdtemp(prefix="lr-sweep-")
        self.addCleanup(shutil.rmtree, self.base, ignore_errors=True)
        self.holders = []
        self.addCleanup(lambda: [h.kill() for h in self.holders])
        self.runs = os.path.join(self.base, "runs")
        os.makedirs(os.path.join(self.base, "locks"))
        os.makedirs(self.runs)

    def hold(self, rid):
        """A live run: a process holding the flock on its lock file."""
        path = os.path.join(self.base, "locks", rid + ".lock")
        self.holders.append(subprocess.Popen([FLOCK, path, "sleep", "60"]))
        for _ in range(100):
            if subprocess.run([FLOCK, "-n", path, "true"]).returncode != 0:
                return
            time.sleep(0.05)
        self.fail("the lock of %s was never taken" % rid)

    def old_dir(self, rid, age):
        d = os.path.join(self.runs, rid)
        os.makedirs(d)
        t = time.time() - age
        os.utime(d, (t, t))
        return d

    def sweep(self, run="me", **env):
        b = self.base.replace("\\", "/")
        script = "set -u\nB=%s; RUNS=%s/runs; RUN=%s\nland_gc() { echo GC-STARTED; }\n%s\nland_sweep\n" % (b, b, run, lr.SWEEP)
        return subprocess.run([BASH, "-c", script], capture_output=True, text=True, env=dict(os.environ, **env))

    def test_a_ref_nobody_holds_is_swept_a_live_a_young_and_an_own_one_stay(self):
        bare = _bare_with_runs(self.base, [("dead", 3000), ("live", 3000), ("young", 30), ("me", 3000), ("ancient-held", 20000)])
        self.hold("live")
        self.hold("ancient-held")
        p = self.sweep()
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual(_runs(bare), ["live", "me", "young"], p.stdout + p.stderr)      # past 3 h nothing is live any more: ancient-held goes although a lock is held
        self.assertIn("swept the stale ref runs/dead", p.stdout)

    def test_a_directory_nobody_holds_is_swept_and_a_lock_with_no_run_behind_it(self):
        _bare_with_runs(self.base, [("me", 3000)])
        gone, live, young, me = (self.old_dir("gone", 3000), self.old_dir("live", 3000), self.old_dir("young", 30), self.old_dir("me", 3000))
        self.hold("live")
        orphan = os.path.join(self.base, "locks", "orphan.lock")
        open(orphan, "w").close()
        t = time.time() - 3000
        os.utime(orphan, (t, t))
        p = self.sweep()
        self.assertEqual(p.returncode, 0, p.stderr)
        self.assertEqual([os.path.exists(x) for x in (gone, live, young, me)], [False, True, True, True], p.stdout + p.stderr)
        self.assertFalse(os.path.exists(orphan), "a stale lock file of a run that is gone")
        self.assertTrue(os.path.exists(os.path.join(self.base, "locks", "live.lock")), "the lock of a live run stays")

    def test_a_repo_past_the_size_or_pack_bound_starts_the_gc_and_a_small_one_does_not(self):
        _bare_with_runs(self.base, [("me", 3000)])
        self.assertNotIn("GC-STARTED", self.sweep().stdout)
        p = self.sweep(GCKIB="1")
        self.assertIn("GC-STARTED", p.stdout, p.stdout + p.stderr)
        self.assertIn("past the bound", p.stdout)
        self.assertIn("GC-STARTED", self.sweep(MAXPACKS="-1").stdout, "the pack-count bound")


@unittest.skipUnless(BASH, "bash is needed")
class Ship(unittest.TestCase):
    """TK-1097 item 6: the SHIP part of the session script receives ONE frame `<bytes>\\n<thin pack>` on stdin, indexes it and holds it with refs/runs/<run>."""
    def setUp(self):
        self.base = tempfile.mkdtemp(prefix="lr-ship-")
        self.addCleanup(shutil.rmtree, self.base, ignore_errors=True)
        self.src = os.path.join(self.base, "client")
        self.bare = os.path.join(self.base, "srv", "repo.git")
        subprocess.run(["git", "init", "-q", self.src], check=True)
        subprocess.run(["git", "init", "-q", "--bare", self.bare], check=True)
        self.a = self.commit("a.txt", "first\n" * 50)
        subprocess.run(["git", "-C", self.src, "push", "-q", self.bare, self.a + ":refs/keep/last"], check=True)    # srv has A (its refs/keep/last)
        self.b = self.commit("a.txt", "first\n" * 50 + "second\n")

    def commit(self, name, text):
        with open(os.path.join(self.src, name), "w", newline="\n") as f:
            f.write(text)
        subprocess.run(["git", "-C", self.src, "add", name], check=True)
        subprocess.run(["git", "-C", self.src, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", name], check=True)
        return subprocess.run(["git", "-C", self.src, "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()

    def ship(self, frame):
        script = "set -u\nB=%s; RUN=r9; C=%s; LAST=%s\n%s\n" % (os.path.dirname(self.bare).replace("\\", "/"), self.b, self.a, self.render())
        return subprocess.run([BASH, "-c", script], input=frame, capture_output=True)

    def render(self):
        return lr.SHIP % {"pre": lr.MARK_PRE}

    def test_a_delta_pack_against_the_last_commit_is_indexed_and_held_by_a_run_ref(self):
        path = lr.make_pack(self.src, self.b, self.a)
        self.assertTrue(path)
        try:
            data = open(path, "rb").read()
        finally:
            os.remove(path)
        full = lr.make_pack(self.src, self.b, None)
        self.assertLess(len(data), os.path.getsize(full), "the delta is smaller than the whole history")
        os.remove(full)
        p = self.ship(b"%d\n" % len(data) + data)
        out = p.stdout.decode()
        self.assertIn(lr.MARK_PRE + "ready=1", out)
        self.assertIn(lr.MARK_PRE + "ship=ok", out, out + p.stderr.decode())
        ref = subprocess.run(["git", "--git-dir=" + self.bare, "rev-parse", "refs/runs/r9"], capture_output=True, text=True).stdout.strip()
        self.assertEqual(ref, self.b)
        self.assertEqual(subprocess.run(["git", "--git-dir=" + self.bare, "cat-file", "-t", self.b], capture_output=True, text=True).stdout.strip(), "commit")

    def test_garbage_is_ship_failed_and_no_ref_is_made(self):
        p = self.ship(b"10\n0123456789")
        self.assertIn(lr.MARK_PRE + "ship=failed", p.stdout.decode())
        self.assertEqual(subprocess.run(["git", "--git-dir=" + self.bare, "for-each-ref", "refs/runs"], capture_output=True, text=True).stdout.strip(), "")

    def test_a_pack_that_does_not_connect_is_ship_failed(self):
        """A pack made against an older base than srv's last commit lacks objects srv does not have: rev-list over the delta must catch it."""
        c = self.commit("c.txt", "c\n")
        self.b = c
        path = lr.make_pack(self.src, c, c)          # an empty pack: C itself is not in the bare repo
        try:
            data = open(path, "rb").read()
        finally:
            os.remove(path)
        out = self.ship(b"%d\n" % len(data) + data).stdout.decode()
        self.assertIn(lr.MARK_PRE + "ship=failed", out)

    def test_zero_bytes_means_push(self):
        out = self.ship(b"0\n").stdout.decode()
        self.assertIn(lr.MARK_PRE + "ship=push", out)


class Stall(unittest.TestCase):
    """TK-1097 item 6: a handshake that stalls (measured: 20.8 s, then «Connection reset») is given up on after FIRST_LINE_S and retried; ConnectTimeout does not cover it."""
    def test_a_session_that_prints_nothing_is_killed_and_flagged_stalled(self):
        """The runner (300 KB here: more than a pipe holds) is written while ssh is not even connected: that write must not hold the watchdog back (it did, until ssh gave up by itself at ~20 s)."""
        saved = lr.FIRST_LINE_S
        lr.FIRST_LINE_S = 1
        try:
            t0 = time.time()
            r = lr.session([sys.executable, "-c", "import time; time.sleep(60)"], ".", "0" * 40, b"x" * 300000, ["-q"], {"jobs": "auto", "dist": "", "keep": False, "host": "h"}, "stream", "r1")
        finally:
            lr.FIRST_LINE_S = saved
        self.assertTrue(r["stalled"])
        self.assertEqual(r["got"], 0)
        self.assertLess(time.time() - t0, 30, "the stuck ssh was killed, not waited for")

    def test_ssh_noise_before_any_line_is_not_output_of_the_script(self):
        code = "import sys; sys.stderr.write('kex_exchange_identification: read: Connection reset by peer\\n'); sys.exit(255)"
        r = lr.session([sys.executable, "-c", code], ".", "0" * 40, b"x", ["-q"], {"jobs": "auto", "dist": "", "keep": False, "host": "h"}, "stream", "r1")
        self.assertEqual((r["got"], r["ssh_rc"], r["rc"]), (0, 255, None))
        self.assertIn("kex_exchange_identification", r["noise"])


class Defaults(unittest.TestCase):
    """TK-1097 item 7: the measured srv default (xdist workers + --dist mode) reaches the unit's environment; an explicit `--jobs auto` / empty dist drops it."""
    def script_of(self, mode="stream", **o):
        opts = dict({"jobs": lr.DEFAULT_JOBS, "dist": lr.DEFAULT_DIST, "keep": False, "host": "h"}, **o)
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            lr.session([sys.executable, "-c", "import sys; print(sys.argv[-1])"], ".", "0" * 40, b"x", ["-q"], opts, mode, "r1")
        return buf.getvalue()

    def test_a_session_that_only_runs_says_something_at_once(self):
        """The fallback session (mode "have", after `git push`) has no preflight lines: a run waiting in srv's queue was killed by the 5 s watchdog and reported as «srv unreachable»."""
        out = self.script_of(mode="have")
        self.assertNotIn(lr.MARK_PRE + "nproc", out, "mode have has no preflight")
        self.assertLess(out.index(lr.MARK_PRE + "start=1"), out.index("read -r N0"), "the first line comes before the script waits for anything")
        self.assertLess(out.index(lr.MARK_PRE + "start=1"), out.index("flock -w 1800"), "and before the queue")

    def test_the_default_sets_jobs_and_dist(self):
        out = self.script_of()
        self.assertIn("-E LAND_PYTEST_JOBS=%s" % lr.DEFAULT_JOBS, out)
        self.assertIn("-E LAND_PYTEST_DIST=%s" % lr.DEFAULT_DIST, out)
        self.assertEqual(lr.DEFAULT_DIST, "worksteal")

    def test_auto_and_empty_dist_leave_the_runner_defaults(self):
        out = self.script_of(jobs="auto", dist="")
        self.assertNotIn("LAND_PYTEST_JOBS", out)
        self.assertNotIn("LAND_PYTEST_DIST", out)


class MidRunDrop(unittest.TestCase):
    """The connection drops after the script started (ssh exit 255, no exit code): the run is repeated ONCE, never taken for a pass; a second drop is a refusal."""
    FAKE = ("import os, re, sys\n"
            "counter = %r\n"
            "n = int(open(counter).read() or 0) + 1 if os.path.exists(counter) else 1\n"
            "open(counter, 'w').write(str(n))\n"
            "script = sys.argv[-1]\n"
            "run = re.search(r'RUN=(\\S+);', script).group(1)\n"
            "print('land_remote: queue wait 0 s')\n"
            "if n >= %d:\n"
            "    print('land_remote: EXIT ' + run + ' 0')\n"
            "    sys.exit(0)\n"
            "sys.exit(255)\n")

    def go(self, ok_from):
        work = tempfile.mkdtemp(prefix="lr-drop-")
        self.addCleanup(shutil.rmtree, work, ignore_errors=True)
        tree = os.path.join(work, "tree")
        os.makedirs(tree)
        git(tree, "init", "-q")
        with open(os.path.join(tree, "a.txt"), "w") as f:
            f.write("a\n")
        git(tree, "add", "a.txt")
        git(tree, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")
        counter = os.path.join(work, "count.txt").replace("\\", "/")
        fake = os.path.join(work, "fake_ssh.py")
        with open(fake, "w", encoding="utf-8") as f:
            f.write(self.FAKE % (counter, ok_from))
        saved = lr.ssh_base
        lr.ssh_base = lambda key, known: [sys.executable, fake]
        buf = io.StringIO()
        try:
            with contextlib.redirect_stdout(buf):
                try:
                    rc = lr.main(["--tree", tree, "-q", "x.py"])
                except SystemExit as e:
                    rc = e.code
        finally:
            lr.ssh_base = saved
        return rc, buf.getvalue(), int(open(counter).read())

    def test_one_drop_is_repeated_once_and_the_second_run_decides(self):
        rc, out, calls = self.go(ok_from=2)
        self.assertEqual((rc, calls), (0, 2), out)
        self.assertIn("connection dropped mid-run", out)

    def test_two_drops_are_a_refusal_never_a_pass(self):
        rc, out, calls = self.go(ok_from=99)
        self.assertEqual((rc, calls), (3, 2), out)
        self.assertIn("land_remote: REFUSED - the transport broke", out)


class Refusal(unittest.TestCase):
    def test_unreachable_srv_is_exit_3_and_never_a_pass(self):
        tree = tempfile.mkdtemp(prefix="lr-test-")      # the tree is built before any connection (TK-1097 item 6): a real, if tiny, repository
        git(tree, "init", "-q")
        open(os.path.join(tree, "a.txt"), "w").write("a\n")
        git(tree, "add", "a.txt")
        git(tree, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")
        try:
            p = subprocess.run([sys.executable, LR, "--host", "root@no-such-host.invalid", "--tree", tree, "-q", "x.py"], capture_output=True, text=True, encoding="utf-8", timeout=120)
        finally:
            shutil.rmtree(tree, ignore_errors=True)
        self.assertEqual(p.returncode, 3, p.stdout + p.stderr)
        self.assertIn("land_remote: REFUSED - srv unreachable", p.stdout)
        self.assertNotIn("PASS", p.stdout)


if __name__ == "__main__":
    unittest.main()
