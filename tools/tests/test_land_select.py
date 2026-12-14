"""TK-1078: the landing runs the test files of the touched modules (tools/portable-workflow/bin/land_select.py + .claude/land-test-map), not the whole suite.
Unit cases of the selector in temp git repos, the same through tools/land.sh and the portable land.sh, and the guards on the real map."""
import os
import re
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import test_land as TL  # noqa: E402  (its repo / branch / land helpers; used as a module so pytest does not collect its classes twice)

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
SELECT = os.path.join(ROOT, "tools", "portable-workflow", "bin", "land_select.py")
MAP = """# test map
^tools/portable-workflow/hooks/ => tools/tests/test_hooks.py
^tools/kb\\.py$ => tools/tests/test_kb.py
^tools/tests/test_[^/]*\\.py$ => @self
^tools/old\\.py$ => -
"""
TESTS = ("test_hooks.py", "test_kb.py", "test_chron.py")


def git(d, *a):
    return TL.git(d, *a)


def sel_repo(map_text=MAP, tests=TESTS):
    """A repo whose trunk has the map and the test files; returns its path."""
    d = tempfile.mkdtemp()
    git(d, "init", "-q", "-b", "master")
    os.makedirs(os.path.join(d, ".claude"))
    os.makedirs(os.path.join(d, "tools", "tests"))
    open(os.path.join(d, ".claude", "land-test-map"), "w", newline="\n").write(map_text)
    for t in tests:
        open(os.path.join(d, "tools", "tests", t), "w").write("def test_ok():\n    pass\n")
    git(d, "add", "-A")
    git(d, "commit", "-qm", "init")
    return d


def edit(d, name, files, delete=()):
    git(d, "checkout", "-qb", name)
    for f, text in files.items():
        os.makedirs(os.path.dirname(os.path.join(d, f)) or d, exist_ok=True)
        open(os.path.join(d, f), "w", newline="\n").write(text)
    for f in delete:
        git(d, "rm", "-q", f)
    git(d, "add", "-A")
    git(d, "commit", "-qm", "work")
    git(d, "checkout", "-q", "master")


def select(d, branch, *extra):
    r = subprocess.run([sys.executable, "-S", SELECT, "master", branch, *extra], cwd=d, capture_output=True, text=True, env=TL.ENV)
    return r.returncode, r.stdout.strip(), r.stderr.strip()


class Selector(unittest.TestCase):
    def test_hooks_only_diff_runs_only_the_hook_tests(self):
        d = sel_repo()
        edit(d, "b", {"tools/portable-workflow/hooks/x.py": "x = 1\n"})
        self.assertEqual(select(d, "b")[:2], (0, "tools/tests/test_hooks.py"))

    def test_changed_test_file_is_added_and_a_deleted_one_is_not(self):
        d = sel_repo()
        edit(d, "b", {"tools/kb.py": "k = 1\n", "tools/tests/test_chron.py": "def test_ok():\n    assert True\n"})
        self.assertEqual(select(d, "b")[:2], (0, "tools/tests/test_chron.py tools/tests/test_kb.py"))
        edit(d, "c", {}, delete=["tools/tests/test_chron.py"])
        self.assertEqual(select(d, "c")[:2], (0, "NONE"))

    def test_unmapped_code_path_refuses_loudly(self):
        d = sel_repo()
        edit(d, "b", {"tools/newtool.py": "x = 1\n", "tools/kb.py": "k = 1\n"})
        rc, out, err = select(d, "b")
        self.assertEqual(rc, 1)
        self.assertEqual(out, "")
        self.assertIn("REFUSED", err)
        self.assertIn("tools/newtool.py", err)

    def test_docs_and_dash_rows_need_no_test(self):
        d = sel_repo()
        edit(d, "b", {"docs/a.md": "x\n", "kb/task/TK-1.md": "x\n", "tools/old.py": "x\n"})
        self.assertEqual(select(d, "b")[:2], (0, "NONE"))

    def test_a_branch_cannot_shrink_its_own_selection_by_editing_the_map(self):
        d = sel_repo()
        edit(d, "b", {".claude/land-test-map": MAP + "^tools/newtool\\.py$ => -\n", "tools/newtool.py": "x = 1\n"})
        rc, out, err = select(d, "b")
        self.assertEqual((rc, out), (0, "FULL"), err)       # the map comes from the trunk, and touching it forces the whole suite
        edit(d, "c", {".claude/land-test-map": "^.* => -\n", "tools/kb.py": "k = 1\n"})
        self.assertEqual(select(d, "c")[1], "FULL")

    def test_test_infrastructure_forces_the_whole_suite(self):
        d = sel_repo()
        for i, f in enumerate(("tools/tests/conftest.py", "conftest.py", "pytest.ini", "tools/portable-workflow/bin/land_select.py", "tools/portable-workflow/bin/land_pytest.py",
                               ".claude/land-check", ".claude/land-kb")):
            edit(d, "b%d" % i, {f: "x = 1\n"})
            self.assertEqual(select(d, "b%d" % i)[:2], (0, "FULL"), f)

    def test_full_flag_and_a_map_row_full(self):
        d = sel_repo(MAP + "^tools/big\\.py$ => FULL\n")
        edit(d, "b", {"tools/kb.py": "k = 1\n"})
        edit(d, "c", {"tools/big.py": "x\n"})
        self.assertEqual(select(d, "b", "--full")[1], "FULL")
        self.assertEqual(select(d, "c")[1], "FULL")

    def test_stale_map_naming_a_missing_test_refuses(self):
        d = sel_repo(MAP + "^tools/ghost\\.py$ => tools/tests/test_ghost.py\n")
        edit(d, "b", {"tools/ghost.py": "x\n"})
        rc, _, err = select(d, "b")
        self.assertEqual(rc, 1)
        self.assertIn("test_ghost.py", err)

    def test_a_test_file_the_trunk_added_after_the_branch_was_made_is_not_missing(self):
        """TK-1083: the landing checks the selection BEFORE the merge with `--exists-in <branch>`. The map is the trunk's; a test file that the trunk added together with its row
        (tools/tests/test_subagent_start.py) is not in a branch made before it. It exists in the tree that is tested (the merge), so the file is taken from the trunk too."""
        d = sel_repo()
        edit(d, "old", {"tools/portable-workflow/hooks/x.py": "x = 1\n"})           # the branch is made first ...
        newmap = MAP.replace("^tools/portable-workflow/hooks/ => tools/tests/test_hooks.py", "^tools/portable-workflow/hooks/ => tools/tests/test_hooks.py tools/tests/test_sub.py")
        self.assertNotEqual(newmap, MAP)
        open(os.path.join(d, ".claude", "land-test-map"), "w", newline="\n").write(newmap)    # ... then the trunk lands a new test file and its row
        open(os.path.join(d, "tools", "tests", "test_sub.py"), "w").write("def test_ok():\n    pass\n")
        git(d, "add", "-A")
        git(d, "commit", "-qm", "trunk adds test_sub.py and its row")
        rc, out, err = select(d, "old", "--exists-in", "old")                           # what land.sh runs before the merge
        self.assertEqual((rc, out), (0, "tools/tests/test_hooks.py tools/tests/test_sub.py"), err)
        rc, out, err = select(d, "old")                                                  # inside the merged tree (here: the trunk checkout has both files)
        self.assertEqual((rc, out), (0, "tools/tests/test_hooks.py tools/tests/test_sub.py"), err)

    def test_a_named_test_file_that_is_in_neither_the_branch_nor_the_trunk_still_refuses(self):
        d = sel_repo(MAP + "^tools/ghost\\.py$ => tools/tests/test_ghost.py\n")
        edit(d, "b", {"tools/ghost.py": "x\n"})
        rc, out, err = select(d, "b", "--exists-in", "b")
        self.assertEqual((rc, out), (1, ""))
        self.assertIn("test_ghost.py", err)
        self.assertIn("neither in b nor on master", err)
        self.assertEqual(select(d, "b")[0], 1)                                           # the current-tree check is as strict as before

    def test_no_map_on_the_trunk_and_a_broken_map_refuse(self):
        d = sel_repo()
        edit(d, "b", {"tools/kb.py": "k = 1\n"})
        git(d, "rm", "-q", ".claude/land-test-map")
        git(d, "commit", "-qm", "no map")
        self.assertEqual(select(d, "b")[0], 1)
        d = sel_repo("this line has no arrow\n")
        edit(d, "b", {"tools/kb.py": "k = 1\n"})
        self.assertEqual(select(d, "b")[0], 1)

    def test_a_rename_counts_both_paths(self):
        d = sel_repo()
        git(d, "checkout", "-qb", "mv")
        open(os.path.join(d, "tools", "kb.py"), "w").write("k = 1\n")
        git(d, "add", "-A")
        git(d, "commit", "-qm", "kb")
        git(d, "checkout", "-q", "master")
        git(d, "merge", "-q", "--ff-only", "mv")
        git(d, "checkout", "-qb", "mv2")
        git(d, "mv", "tools/kb.py", "tools/kb2.py")
        git(d, "commit", "-qm", "rename")
        git(d, "checkout", "-q", "master")
        rc, _, err = select(d, "mv2")       # the new name is unmapped: refused, though the old name is mapped
        self.assertEqual(rc, 1)
        self.assertIn("tools/kb2.py", err)


    def test_status_rows_apply_to_added_and_deleted_paths_only_and_never_classify(self):
        """TK-1083: `@AD:` rows are for the tests whose input is the LIST of tracked files; a modified path does not select them, and they never make a path «mapped»."""
        d = sel_repo(MAP + "@AD:^ => tools/tests/test_hooks.py\n")
        for f in ("old.py", "kb.py"):
            open(os.path.join(d, "tools", f), "w").write("x\n")
        git(d, "add", "-A")
        git(d, "commit", "-qm", "old")
        edit(d, "m", {"tools/kb.py": "k = 2\n"})                  # modified: the ordinary row only
        self.assertEqual(select(d, "m")[:2], (0, "tools/tests/test_kb.py"))
        edit(d, "a", {"docs/new.md": "x\n"})                        # added: the status row selects, docs stay exempt
        self.assertEqual(select(d, "a")[:2], (0, "tools/tests/test_hooks.py"))
        edit(d, "d", {}, delete=["tools/old.py"])                  # deleted: the same
        self.assertEqual(select(d, "d")[:2], (0, "tools/tests/test_hooks.py"))
        edit(d, "n", {"tools/newtool.py": "x = 1\n"})              # added code path with no ordinary row: still a refusal
        rc, _, err = select(d, "n")
        self.assertEqual(rc, 1)
        self.assertIn("tools/newtool.py", err)

    def test_a_status_row_cannot_say_dash_or_full(self):
        for tgt in ("-", "FULL", "@self"):
            d = sel_repo(MAP + "@AD:^ => %s\n" % tgt)
            edit(d, "b", {"tools/kb.py": "k = 1\n"})
            rc, _, err = select(d, "b")
            self.assertEqual(rc, 1, tgt)
            self.assertIn("test files only", err)


class ThroughLand(TL.Isolated):
    """tools/land.sh: the check command sees LAND_TESTS; the map and the commands are the trunk's."""
    def setUp(self):
        super().setUp()
        open(TL.RECS, "w").close()
        self.d = TL.repo()
        self.out = os.path.join(self.d, "ran.txt").replace("\\", "/")
        TL.cmds(self.d, {"check": 'echo "[$LAND_TESTS]" > %s' % self.out})
        for t in ("test_a.py", "test_b.py"):
            os.makedirs(os.path.join(self.d, "tools", "tests"), exist_ok=True)
            open(os.path.join(self.d, "tools", "tests", t), "w").write("def test_ok():\n    pass\n")
        open(os.path.join(self.d, ".claude", "land-test-map"), "w", newline="\n").write(
            "^tools/a\\.py$ => tools/tests/test_a.py\n^tools/b\\.py$ => tools/tests/test_b.py\n^tools/tests/test_[^/]*\\.py$ => @self\n")
        git(self.d, "add", "-A")
        git(self.d, "commit", "-qm", "map and tests")

    def ran(self):
        return open(self.out).read().strip() if os.path.exists(self.out) else None

    def land_branch(self, name, files, *flags):
        sha = TL.branch(self.d, name, files)
        TL.verdict("LAND %s %s" % (name, sha[:9]))
        return TL.land(self.d, *flags, name)

    def test_the_landing_runs_only_the_selected_files(self):
        rc, out = self.land_branch("feat-a", {"tools/a.py": "x\n"})
        self.assertEqual(rc, 0, out)
        self.assertIn("tests: tools/tests/test_a.py", out)
        self.assertEqual(self.ran(), "[tools/tests/test_a.py]")

    def test_full_flag_runs_the_check_default_and_conftest_forces_it(self):
        rc, out = self.land_branch("feat-a", {"tools/a.py": "x\n"}, "--full")
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.ran(), "[]")              # empty LAND_TESTS = the check's own default (the whole suite)
        os.remove(self.out)
        rc, out = self.land_branch("feat-b", {"tools/b.py": "x\n", "tools/tests/conftest.py": "\n"})
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.ran(), "[]")

    def test_an_unmapped_path_refuses_before_the_merge_and_check_prints_the_selection(self):
        rc, out = self.land_branch("feat-a", {"tools/new.py": "x\n"})
        self.assertEqual(rc, 1, out)
        self.assertIn("tools/new.py", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.assertIsNone(self.ran())
        sha = TL.branch(self.d, "feat-b", {"tools/b.py": "x\n"})
        TL.verdict("LAND feat-b %s" % sha[:9])
        rc, out = TL.land(self.d, "--check", "feat-b")
        self.assertEqual(rc, 0, out)
        self.assertIn("tests: tools/tests/test_b.py", out)
        self.assertIsNone(self.ran())

    def test_a_diff_no_test_reads_runs_no_check(self):
        rc, out = self.land_branch("docs-x", {"docs/research/RULEBOOK.md": "x\n"})
        self.assertEqual(rc, 0, out)
        self.assertIsNone(self.ran())
        self.assertIn("no test file is touched", out)

    def test_without_a_map_the_check_runs_as_before(self):
        git(self.d, "rm", "-q", ".claude/land-test-map")
        git(self.d, "commit", "-qm", "no map")
        rc, out = self.land_branch("feat-a", {"tools/new.py": "x\n"})
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.ran(), "[]")


class RealMap(unittest.TestCase):
    """The committed map against the committed repo: nothing unclassified, nothing stale, no test that mentions a tool left out of that tool's row."""
    @classmethod
    def setUpClass(cls):
        sys.path.insert(0, os.path.dirname(SELECT))
        import land_select
        cls.LS = land_select
        cls.rules = land_select.parse_map(open(os.path.join(ROOT, ".claude", "land-test-map"), encoding="utf-8").read())
        cls.files = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8").stdout.split("\0")
        cls.files = [f for f in cls.files if f and os.path.exists(os.path.join(ROOT, f))]

    def targets(self, path):
        out = set()
        for r in self.rules:
            if r.only is None and r[0].search(path):      # an `@AD:` row selects tests for an added / deleted path, it classifies nothing
                out.update(r[1])
        return out

    def picked(self, status, *paths):
        return set(self.LS.select([(status, p) for p in paths], self.rules)[1])

    def test_every_tracked_path_is_classified(self):
        bad = [f for f in self.files if not f.startswith(self.LS.DOCS_ROOTS) and not self.targets(f) and not any(r.search(f) for r in self.LS.FORCE_FULL)]
        self.assertEqual(bad, [], "paths with no row in .claude/land-test-map (a new tool needs a row: its tests, or `-`)")

    def test_a_kb_card_change_selects_every_test_that_reads_kb_cards(self):
        """TK-1083 (gap A), on the REAL map: the chronicle tests load the cards of kb/ through chron.py (measured by tools/tests/trace_reads.py), the sweep reads the decision cards."""
        t = "tools/tests/"
        self.assertEqual(self.picked("M", "kb/protocol/x.md"), {t + "test_chron.py"})
        self.assertEqual(self.picked("M", "kb/task/TK-1.md"), {t + "test_chron.py", t + "test_chron_hyp.py", t + "test_chron_tr.py"})
        self.assertEqual(self.picked("M", "kb/decision/В-1.md"), {t + "test_chron.py", t + "test_order_sweep.py"})
        self.assertIn(t + "test_chron.py", self.picked("M", "src/breakout/keys.tsv"))
        self.assertEqual(self.picked("A", "kb/task/TK-9999.md") - self.picked("M", "kb/task/TK-9999.md"), {t + "test_map_covers.py"})   # a new card: the list of tracked files changed
        self.assertEqual(self.LS.select([("M", "docs/ARCHITECTURE.md")], self.rules)[0], "NONE")                                    # what no test reads stays free

    def test_adding_or_deleting_a_path_runs_the_tests_of_the_tracked_file_list(self):
        t = "tools/tests/"
        self.assertEqual(self.picked("A", "tools/p42/tk9999/run.py"), {t + "test_map_covers.py", t + "test_land_select.py"})
        self.assertEqual(self.picked("D", "docs/old.md"), {t + "test_map_covers.py"})          # docs are exempt from the classification test
        self.assertEqual(self.picked("M", "tools/p42/tk9999/run.py"), set())                    # an edit of a script no test reads: nothing

    def test_every_named_test_file_exists(self):
        for _, t in self.rules:
            for f in t:
                if f not in ("-", "FULL", "@self"):
                    self.assertTrue(os.path.isfile(os.path.join(ROOT, f)), f)


if __name__ == "__main__":
    unittest.main()
