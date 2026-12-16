"""TK-1115: the shared / exclusive engine lock (tools/p42/tk1054/engine_lock.py = the pure admission, engine-lock.sh = the flock part, tools/land_remote.py = the probe of the landing tests).
Owner (16.12.2026): «нагружай сервер по максимуму чтобы ускориться». The critic's conditions: at most 2 engine runs, MemoryMax at most 20G each, summed at most 48G, /data at least 15 GB free, timing proofs alone.
The shell tests use a temporary lock, queue and registry, never /data/p42-engine.lock; they need bash, flock and python3 (srv has all three) and are skipped elsewhere."""
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
import unittest.mock
from contextlib import redirect_stderr, redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
LOCKDIR = os.path.join(HERE, "..", "p42", "tk1054")
sys.path.insert(0, LOCKDIR)
sys.path.insert(0, os.path.join(HERE, ".."))
import engine_lock as el   # noqa: E402
import land_remote as lr   # noqa: E402

G = el.GIB
BASH = shutil.which("bash")
FLOCK = shutil.which("flock")
PY = shutil.which("python3") or (sys.executable if os.name != "nt" else None)
SHELL_OK = bool(BASH and FLOCK and PY and os.name != "nt")


class Parse(unittest.TestCase):
    def test_sizes_are_powers_of_1024(self):
        self.assertEqual(el.parse_mem("20G"), 20 * G)
        self.assertEqual(el.parse_mem("512M"), 512 << 20)
        self.assertEqual(el.parse_mem("1.5G"), int(1.5 * G))
        self.assertEqual(el.parse_mem("1048576"), 1048576)
        self.assertEqual(el.parse_mem(" 20g "), 20 * G)

    def test_unbounded_or_unreadable_is_none(self):
        for s in ("infinity", "max", "", None, "50%", "junk", "-1"):
            self.assertIsNone(el.parse_mem(s), s)


class Admit(unittest.TestCase):
    def test_a_free_server_admits_the_first_and_the_second(self):
        self.assertEqual(el.admit([], 20 * G, 100 * G), (True, []))
        self.assertEqual(el.admit([("a", 20 * G)], 20 * G, 100 * G), (True, []))

    def test_a_third_run_is_refused_with_the_count(self):
        ok, why = el.admit([("a", 10 * G), ("b", 10 * G)], 10 * G, 100 * G)
        self.assertFalse(ok)
        self.assertTrue(any("3 engine runs would run, limit 2" in w for w in why), why)

    def test_one_run_over_20g_is_refused_with_its_number(self):
        ok, why = el.admit([], 40 * G, 100 * G)
        self.assertFalse(ok)
        self.assertTrue(any("40.0 GiB" in w and "20.0 GiB each" in w for w in why), why)
        self.assertEqual(el.admit([], 20 * G, 100 * G)[0], True, "exactly 20G is admitted")
        self.assertEqual(el.admit([], 20 * G + 1, 100 * G)[0], False)

    def test_the_sum_is_refused_with_the_sum(self):
        ok, why = el.admit([("a", 20 * G), ("b", 20 * G)], 10 * G, 100 * G, max_runs=3)
        self.assertFalse(ok)
        self.assertTrue(any("summed MemoryMax 50.0 GiB" in w and "48.0 GiB" in w for w in why), why)
        self.assertEqual(el.admit([("a", 20 * G), ("b", 18 * G)], 10 * G, 100 * G, max_runs=3)[0], True, "48 GiB exactly")

    def test_a_run_with_no_memory_cap_cannot_be_checked(self):
        ok, why = el.admit([], None, 100 * G)
        self.assertFalse(ok)
        self.assertTrue(any("unknown or unbounded" in w for w in why), why)
        ok, why = el.admit([("a", None)], 10 * G, 100 * G)
        self.assertFalse(ok)
        self.assertTrue(any("no MemoryMax" in w and "a" in w for w in why), why)

    def test_the_disk_floor_is_15_gib(self):
        ok, why = el.admit([], 10 * G, 14 * G)
        self.assertFalse(ok)
        self.assertTrue(any("14.0 GiB is below 15.0 GiB" in w for w in why), why)
        self.assertTrue(el.admit([], 10 * G, 15 * G)[0])
        self.assertFalse(el.admit([], 10 * G, None)[0], "an unreadable disk is a refusal, not a pass")

    def test_every_failing_number_is_in_one_message(self):
        ok, why = el.admit([("a", 30 * G), ("b", 30 * G)], 30 * G, 1 * G)
        self.assertFalse(ok)
        self.assertEqual(len(why), 4, why)      # count, each, sum, disk


class Waiting(unittest.TestCase):
    def test_a_live_ticket_keeps_shared_takers_out_a_dead_one_does_not(self):
        alive = lambda pid: pid in (11, 33)
        self.assertEqual(el.exclusive_waiting(["0-100-11", "1-200-22", "1-300-33", "junk"], alive), ["0-100-11", "1-300-33"])
        self.assertEqual(el.exclusive_waiting([], alive), [])


class Cgroup(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="cg-")
        self.addCleanup(shutil.rmtree, self.root, True)

    def put(self, rel, val):
        d = os.path.join(self.root, *rel.split("/"))
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "memory.max"), "w") as f:
            f.write(val + "\n")

    def test_the_unit_limit(self):
        self.put("system.slice/x.service", str(20 * G))
        self.assertEqual(el.cgroup_memory_max("0::/system.slice/x.service\n", self.root), 20 * G)

    def test_a_slice_limit_is_never_the_runs(self):
        self.put("system.slice", str(8 * G))
        self.put("system.slice/x.service", "max")
        self.assertIsNone(el.cgroup_memory_max("0::/system.slice/x.service\n", self.root))

    def test_a_child_cgroup_of_the_unit_takes_the_unit_limit(self):
        self.put("system.slice/x.service", str(16 * G))
        self.put("system.slice/x.service/sub", "max")
        self.assertEqual(el.cgroup_memory_max("0::/system.slice/x.service/sub\n", self.root), 16 * G)

    def test_v1_lines_and_missing_files_give_none(self):
        self.assertIsNone(el.cgroup_memory_max("12:memory:/foo\n", self.root))
        self.assertIsNone(el.cgroup_memory_max("0::/system.slice/none.service\n", self.root))
        self.assertIsNone(el.cgroup_memory_max("", self.root))


class Registry(unittest.TestCase):
    def setUp(self):
        self.reg = tempfile.mkdtemp(prefix="reg-")
        self.addCleanup(shutil.rmtree, self.reg, True)

    def entry(self, pid, mem, name="n"):
        with open(el.entry_path(self.reg, pid), "w") as f:
            json.dump({"pid": pid, "name": name, "mem": mem}, f)

    def test_dead_and_garbage_entries_are_dropped(self):
        self.entry(101, 5 * G, "live")
        self.entry(102, 5 * G, "dead")
        with open(os.path.join(self.reg, "x.run"), "w") as f:
            f.write("not json")
        got = el.read_registry(self.reg, alive=lambda p: p == 101)
        self.assertEqual(got, [("live", 5 * G, 101)])
        self.assertEqual(sorted(os.listdir(self.reg)), ["101.run"], "the dead and the garbage files are removed")

    def cli(self, pid, caps, env=None):
        """One `admit` of pid whose cgroup cap is caps[pid] (bytes or None = no capped unit); returns (rc, stdout, stderr)."""
        old = (el.pid_alive, el.taker_memory_max)
        el.pid_alive = lambda p: True
        el.taker_memory_max = lambda p, root=None: caps.get(p)
        self.addCleanup(lambda: (setattr(el, "pid_alive", old[0]), setattr(el, "taker_memory_max", old[1])))
        e = dict({"P42_TEST_DATA": self.reg, "P42_TEST_MIN_FREE_GB": "0"}, **(env or {}))
        out, err = io.StringIO(), io.StringIO()
        with unittest.mock.patch.dict(os.environ, e), redirect_stdout(out), redirect_stderr(err):
            rc = el.main(["admit", "--registry", self.reg, "--pid", str(pid)])
        return rc, out.getvalue(), err.getvalue()

    def test_the_cli_admits_two_refuses_the_third_and_release_frees_a_slot(self):
        caps = {p: 10 * G for p in (201, 202, 203, 204)}
        self.assertEqual(self.cli(201, caps)[0], 0)
        self.assertEqual(self.cli(202, caps)[0], 0)
        rc, out, err = self.cli(203, caps)
        self.assertEqual(rc, 1)
        self.assertIn("3 engine runs would run, limit 2", err)
        self.assertIn("REFUSED", err)
        self.assertFalse(os.path.exists(el.entry_path(self.reg, 203)), "a refused run is not registered")
        self.assertEqual(el.main(["release", "--registry", self.reg, "--pid", "201"]), 0)
        self.assertEqual(self.cli(204, caps)[0], 0)

    def test_the_cli_refuses_a_40g_run_with_its_number(self):
        rc, _, err = self.cli(301, {301: 40 * G})
        self.assertEqual(rc, 1)
        self.assertIn("40.0 GiB", err)
        self.assertIn("20.0 GiB each", err)
        self.assertFalse(os.path.exists(el.entry_path(self.reg, 301)))

    def test_the_cli_refuses_an_uncapped_run(self):
        rc, _, err = self.cli(302, {})
        self.assertEqual(rc, 1)
        self.assertIn("unknown or unbounded", err)
        self.assertFalse(os.path.exists(el.entry_path(self.reg, 302)))

    def test_a_declared_memory_max_is_never_read(self):
        """The verifier's finding: P42_MEMMAX=10G in the environment admitted an uncapped run and a 40G run. The cgroup is the cap that is enforced."""
        for caps, why in (({}, "unknown or unbounded"), ({303: 40 * G}, "40.0 GiB")):
            rc, _, err = self.cli(303, caps, env={"P42_MEMMAX": "10G"})
            self.assertEqual(rc, 1, err)
            self.assertIn(why, err)
        with self.assertRaises(SystemExit):      # the flag is gone too
            with redirect_stderr(io.StringIO()):
                el.main(["admit", "--registry", self.reg, "--pid", "1", "--mem", "10G"])

    def test_the_cli_disk_floor_refuses_with_the_number(self):
        rc, _, err = self.cli(304, {304: 1 * G}, env={"P42_TEST_MIN_FREE_GB": "99999999"})
        self.assertEqual(rc, 1)
        self.assertIn("below", err)


@unittest.skipUnless(SHELL_OK, "bash, flock and python3 are needed (srv has them)")
class Shell(unittest.TestCase):
    """The flock part on a temporary lock: shared beside shared, never beside exclusive, a waiting exclusive blocks new shared takers, the registry follows the holders."""
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="elock-")
        self.addCleanup(shutil.rmtree, self.d, True)
        self.procs = []
        self.addCleanup(self.reap)
        self.env = dict(os.environ, P42_LOCK=self.d + "/lock", P42_Q=self.d + "/q", P42_SHARED=self.d + "/shared", P42_LOCKPY=os.path.join(LOCKDIR, "engine_lock.py"),
                        P42_TEST_DATA=self.d, P42_TEST_MIN_FREE_GB="0", P42_TEST_CGROUP_ROOT=self.d + "/cg")
        self.env.pop("PRIORITY", None)
        self.env.pop("P42_MEMMAX", None)
        self.cap(10 * G)

    def cap(self, val):
        """The fixture cgroup tree: the unit this very test runs in (the holders are its children) gets memory.max = val (bytes, or the text `max`)."""
        comps = []
        with open("/proc/self/cgroup") as f:
            for ln in f:
                if ln.startswith("0::"):
                    comps = [c for c in ln.strip()[3:].split("/") if c]
        unit = [c for c in comps if not c.endswith(".slice")]
        if not unit:
            self.skipTest("the test process runs in no unit / scope cgroup (cgroup v2 needed)")
        d = os.path.join(self.d, "cg", *comps[:comps.index(unit[-1]) + 1])
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "memory.max"), "w") as f:
            f.write(str(val) + "\n")

    def reap(self):
        for p in self.procs:
            if p.poll() is None:
                p.kill()
            p.wait()

    def script(self, mode, body, wait=None):
        pre = ". %s/engine-lock.sh; P42_MODE=%s " % (LOCKDIR, mode)
        e = dict(self.env)
        if wait is not None:
            e["LOCK_WAIT"] = str(wait)
        return pre + "p42_lock_acquire || { echo REFUSED-RC=$?; exit 1; }; echo GOT; " + body, e

    def start(self, mode, body, wait=None):
        s, e = self.script(mode, body, wait)
        p = subprocess.Popen([BASH, "-c", s], env=e, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        self.procs.append(p)
        return p

    def got(self, p, timeout=5):
        """True when the process printed GOT within the timeout (it then keeps running its body)."""
        t0 = time.time()
        while time.time() - t0 < timeout:
            line = p.stdout.readline()
            if line.strip() == "GOT":
                return True
            if not line and p.poll() is not None:
                return False
        return False

    def finish(self, p, timeout=15):
        out, err = p.communicate(timeout=timeout)
        return p.returncode, out, err

    def test_two_shared_run_side_by_side_the_third_is_refused_with_the_count(self):
        a = self.start("shared", "sleep 6")
        b = self.start("shared", "sleep 6")
        self.assertTrue(self.got(a) and self.got(b), "two shared holders at once")
        c = self.start("shared", "echo never", wait=1)
        rc, out, err = self.finish(c)
        self.assertEqual(rc, 1, out + err)
        self.assertIn("3 engine runs would run, limit 2", err)
        self.assertEqual(len(os.listdir(self.d + "/shared")), 2, "only the admitted are registered")

    def test_a_shared_taker_waits_beside_an_exclusive_holder(self):
        x = self.start("exclusive", "sleep 6")
        self.assertTrue(self.got(x))
        s = self.start("shared", "echo never", wait=1)
        rc, out, err = self.finish(s)
        self.assertEqual(rc, 1, out + err)
        self.assertIn("shared take waits", err)

    def test_an_exclusive_waits_for_the_shared_holders_and_blocks_new_shared_takers(self):
        h = self.start("shared", "sleep 4")
        self.assertTrue(self.got(h))
        x = self.start("exclusive", "sleep 1", wait=20)       # waits: a shared holder holds the lock
        t0 = time.time()
        while not os.path.isdir(self.d + "/q") or not os.listdir(self.d + "/q"):
            self.assertLess(time.time() - t0, 5, "the exclusive taker never queued")
            time.sleep(0.1)
        s = self.start("shared", "echo never", wait=1)         # the lock is free for sharing, yet a timing proof waits: not admitted
        rc, out, err = self.finish(s)
        self.assertEqual(rc, 1, out + err)
        self.assertIn("shared take waits", err)
        self.assertTrue(self.got(x, timeout=10), "the exclusive taker gets the lock when the shared holder is done")

    def test_the_registry_follows_the_holders(self):
        a = self.start("shared", "sleep 1")
        self.assertTrue(self.got(a))
        self.assertEqual(len(os.listdir(self.d + "/shared")), 1)
        self.finish(a)
        self.assertEqual(os.listdir(self.d + "/shared"), [], "the EXIT trap removes the entry")
        b = self.start("shared", "sleep 1")        # the slot is free again
        self.assertTrue(self.got(b))

    def refused(self, **env):
        s, e = self.script("shared", "echo never", 1)
        e.update(env)
        return subprocess.run([BASH, "-c", s], env=e, capture_output=True, text=True, timeout=20)

    def test_a_run_without_a_memory_cap_is_refused(self):
        self.cap("max")
        p = self.refused()
        self.assertEqual(p.returncode, 1)
        self.assertIn("unknown or unbounded", p.stderr)
        self.assertNotIn("GOT", p.stdout)

    def test_a_declared_memory_max_does_not_admit_an_uncapped_or_a_40g_run(self):
        """The verifier's finding on beba88418: P42_MEMMAX=10G admitted both."""
        for val, why in (("max", "unknown or unbounded"), (40 * G, "40.0 GiB")):
            self.cap(val)
            p = self.refused(P42_MEMMAX="10G")
            self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
            self.assertIn(why, p.stderr)
            self.assertNotIn("GOT", p.stdout)
        self.assertEqual(os.listdir(self.d + "/shared"), [], "a refused run is not registered")

    def test_an_unknown_mode_is_refused(self):
        s, e = self.script("sharde", "echo never", 1)
        p = subprocess.run([BASH, "-c", s], env=e, capture_output=True, text=True, timeout=20)
        self.assertEqual(p.returncode, 1)
        self.assertIn("neither exclusive nor shared", p.stderr)


@unittest.skipUnless(SHELL_OK, "bash, flock and python3 are needed (srv has them)")
class LandProbe(unittest.TestCase):
    """land_remote's engine_busy(): the landing tests may run beside a shared holder, never beside an exclusive one (a held lock or a queued timing proof)."""
    def setUp(self):
        self.d = tempfile.mkdtemp(prefix="lprobe-")
        self.addCleanup(shutil.rmtree, self.d, True)
        self.procs = []
        self.addCleanup(lambda: [p.kill() for p in self.procs if p.poll() is None])
        self.fn = lr.ENGINE_BUSY_FN.replace("%%", "%").replace(lr.ENGINE_LOCK, self.d + "/lock").replace(lr.ENGINE_QUEUE, self.d + "/q").replace(lr.ENGINE_PS, "true")
        open(self.d + "/lock", "w").close()
        os.makedirs(self.d + "/q")

    def hold(self, flag):
        """A process that holds the lock (flag -s shared / -x exclusive) until killed."""
        p = subprocess.Popen([BASH, "-c", "exec 9>>%s/lock; flock %s 9; echo HELD; sleep 30" % (self.d, flag)], stdout=subprocess.PIPE, text=True)
        self.procs.append(p)
        self.assertEqual(p.stdout.readline().strip(), "HELD")

    def busy(self):
        p = subprocess.run([BASH, "-c", self.fn + "\nengine_busy"], capture_output=True, text=True, timeout=20)
        self.assertEqual(p.returncode, 0, p.stderr)
        return p.stdout.strip()

    def test_a_free_lock_is_not_busy(self):
        self.assertEqual(self.busy(), "")

    def test_an_exclusive_holder_is_busy(self):
        self.hold("-x")
        self.assertIn("held exclusively", self.busy())

    def test_a_shared_holder_is_not_busy(self):
        self.hold("-s")
        self.assertEqual(self.busy(), "")

    def test_a_queued_timing_proof_is_busy_even_beside_a_shared_holder(self):
        self.hold("-s")
        w = subprocess.Popen([BASH, "-c", "sleep 30"])
        self.procs.append(w)
        with open("%s/q/0-1-%d" % (self.d, w.pid), "w") as f:
            f.write("x")
        self.assertIn("exclusive taker", self.busy())
        os.remove("%s/q/0-1-%d" % (self.d, w.pid))
        with open("%s/q/0-1-999999999" % self.d, "w") as f:      # a ticket of a dead process is no taker
            f.write("x")
        self.assertEqual(self.busy(), "")

    def test_a_lockless_engine_process_still_counts_when_the_lock_is_free(self):
        fn = self.fn.replace("X=$(true)", "X=$(echo 1234 alpha breakout tick)")
        self.assertIn("X=$(echo 1234", fn)
        p = subprocess.run([BASH, "-c", fn + "\nengine_busy"], capture_output=True, text=True, timeout=20)
        self.assertIn("a breakout tick process is running", p.stdout)
        self.hold("-s")
        p = subprocess.run([BASH, "-c", fn + "\nengine_busy"], capture_output=True, text=True, timeout=20)
        self.assertEqual(p.stdout.strip(), "", "beside a shared holder the engines are expected")


if __name__ == "__main__":
    unittest.main()
