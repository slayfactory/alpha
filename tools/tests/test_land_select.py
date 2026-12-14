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
from wfroot import PW, ROOT  # noqa: E402  (TK-1104: the one place the tree is found; ROOT is the alpha checkout, the real map below is alpha's)
SELECT = os.path.join(PW, "bin", "land_select.py")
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

    def test_a_trunk_map_without_a_row_for_itself_keeps_the_whole_suite_for_a_map_edit(self):
        """TK-1096: the narrow map-edit run needs the trunk's own row for the map (its guard tests); without one the old rule stands: FULL."""
        d = sel_repo()
        edit(d, "b", {".claude/land-test-map": MAP + "^tools/newtool\\.py$ => -\n", "tools/newtool.py": "x = 1\n"})
        rc, out, err = select(d, "b")
        self.assertEqual((rc, out), (0, "FULL"), err)
        self.assertIn("no row that routes", err)
        edit(d, "c", {".claude/land-test-map": "^.* => -\n", "tools/kb.py": "k = 1\n"})
        self.assertEqual(select(d, "c")[1], "FULL")

    def test_test_infrastructure_forces_the_whole_suite(self):
        d = sel_repo()
        for i, f in enumerate(("tools/tests/conftest.py", "conftest.py", "pytest.ini", "tools/portable-workflow/bin/land_select.py", "tools/portable-workflow/bin/land_pytest.py",
                               ".claude/land-check", ".claude/land-kb")):
            edit(d, "b%d" % i, {f: "x = 1\n"})
            self.assertEqual(select(d, "b%d" % i)[:2], (0, "FULL"), f)
        sys.path.insert(0, os.path.dirname(SELECT))
        import land_select
        self.assertFalse(any(r.search(".claude/land-test-map") for r in land_select.FORCE_FULL))     # TK-1096: the map is not infrastructure any more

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


MAPF = ".claude/land-test-map"
GUARD = "^\\.claude/land-test-map$ => tools/tests/test_land_select.py tools/tests/test_map_covers.py\n"
GT = "tools/tests/test_land_select.py tools/tests/test_map_covers.py"


def map_repo(extra="", tests=TESTS + ("test_land_select.py", "test_map_covers.py")):
    """A trunk whose map has the guard row for itself; tools/old.py and tools/kb.py exist."""
    d = sel_repo(MAP + GUARD + extra, tests)
    for f in ("tools/old.py", "tools/kb.py"):
        open(os.path.join(d, f), "w").write("x = 1\n")
    git(d, "add", "-A")
    git(d, "commit", "-qm", "tools")
    return d


class MapEdit(unittest.TestCase):
    """TK-1096: an edit of the map runs the tests of the rows it adds / changes + the guard tests of the map's own row - not the whole suite; the stale-row edit is refused."""

    def test_a_map_only_edit_runs_the_added_rows_and_the_guard_tests(self):
        d = map_repo()
        edit(d, "br-b", {MAPF: MAP + GUARD + "^tools/newtool\\.py$ => tools/tests/test_chron.py\n"})
        rc, out, err = select(d, "br-b")
        self.assertEqual((rc, out), (0, "tools/tests/test_chron.py " + GT), err)
        edit(d, "br-c", {MAPF: MAP + GUARD + "^tools/newtool\\.py$ => -\n"})                      # a `-` row adds no test
        self.assertEqual(select(d, "br-c")[:2], (0, GT))
        edit(d, "br-e", {MAPF: MAP + GUARD + "# only a comment\n"})                                # nothing added: the guard tests
        self.assertEqual(select(d, "br-e")[:2], (0, GT))

    def test_a_new_path_is_classified_by_a_row_the_same_branch_adds_and_the_trunk_rules_stay(self):
        d = map_repo()
        edit(d, "br-b", {MAPF: MAP + GUARD + "^tools/newtool\\.py$ => -\n", "tools/newtool.py": "x = 1\n"})
        rc, out, err = select(d, "br-b")
        self.assertEqual((rc, out), (0, GT), err)                                                # not refused as unmapped, not FULL
        # an added `-` row never shrinks a path the trunk maps: the rows are united
        edit(d, "br-c", {MAPF: MAP + GUARD + "^tools/kb\\.py$ => -\n", "tools/kb.py": "k = 2\n"})
        self.assertEqual(select(d, "br-c")[:2], (0, "tools/tests/test_kb.py " + GT))
        # without any row a new path is still refused, with the map edited in the same branch
        edit(d, "br-e", {MAPF: MAP + GUARD + "# no row\n", "tools/unknown.py": "x = 1\n"})
        rc, out, err = select(d, "br-e")
        self.assertEqual(rc, 1)
        self.assertIn("tools/unknown.py", err)

    def test_the_map_edit_run_does_not_hide_the_changes_made_beside_it(self):
        d = map_repo()
        edit(d, "br-b", {MAPF: MAP + GUARD + "^tools/newtool\\.py$ => tools/tests/test_chron.py\n", "tools/kb.py": "k = 2\n"})
        self.assertEqual(select(d, "br-b")[:2], (0, "tools/tests/test_chron.py tools/tests/test_kb.py " + GT))

    def test_a_new_row_that_says_full_a_dropped_guard_and_a_deleted_map_run_everything(self):
        d = map_repo()
        edit(d, "br-a", {MAPF: MAP + GUARD + "^tools/big\\.py$ => FULL\n"})
        self.assertEqual(select(d, "br-a")[:2], (0, "FULL"))
        edit(d, "br-b", {MAPF: MAP})                                                                  # the guard row removed
        rc, out, err = select(d, "br-b")
        self.assertEqual((rc, out), (0, "FULL"), err)
        self.assertIn("drops a test", err)
        edit(d, "br-c", {MAPF: MAP + "^\\.claude/land-test-map$ => tools/tests/test_land_select.py\n"})   # the guard row cut to one test
        self.assertEqual(select(d, "br-c")[:2], (0, "FULL"))
        edit(d, "br-e", {MAPF: MAP + GUARD + "^\\.claude/land-test-map$ => -\n"})                       # a `-` beside the guard row adds nothing, drops nothing
        self.assertEqual(select(d, "br-e")[:2], (0, GT))
        git(d, "checkout", "-qb", "br-f")
        git(d, "rm", "-q", MAPF)
        git(d, "commit", "-qm", "no map")
        git(d, "checkout", "-q", "master")
        self.assertEqual(select(d, "br-f")[:2], (0, "FULL"))

    def test_an_added_or_changed_gate_row_runs_everything_and_a_deleted_one_does_not(self):
        """TK-1096 v2: `@ONLY:^never$ => test_a test_b` would switch those tests off for every later landing: the landing that adds or changes such a row runs the whole suite."""
        d = map_repo()
        edit(d, "br-a", {MAPF: MAP + GUARD + "@ONLY:^never$ => tools/tests/test_hooks.py tools/tests/test_kb.py\n"})
        rc, out, err = select(d, "br-a")
        self.assertEqual((rc, out), (0, "FULL"), err)
        self.assertIn("@ONLY", err)
        d = map_repo("@ONLY:^tools/gate\\.py$ => tools/tests/test_hooks.py\n")
        edit(d, "br-b", {MAPF: MAP + GUARD + "@ONLY:^tools/other\\.py$ => tools/tests/test_hooks.py\n"})              # a CHANGED gate row
        self.assertEqual(select(d, "br-b")[:2], (0, "FULL"))
        edit(d, "br-c", {MAPF: MAP + GUARD})                                                                           # the gate row deleted: more tests run, never fewer
        self.assertEqual(select(d, "br-c")[:2], (0, GT))
        edit(d, "br-d", {MAPF: MAP + GUARD + "@ONLY:^tools/gate\\.py$ => tools/tests/test_hooks.py\n# a comment\n"})    # an unchanged gate row stays a plain map edit
        self.assertEqual(select(d, "br-d")[:2], (0, GT))

    def test_a_deleted_or_changed_row_that_leaves_a_tracked_file_without_a_row_is_refused(self):
        d = map_repo()
        edit(d, "br-b", {MAPF: (MAP + GUARD).replace("^tools/old\\.py$ => -\n", "")})            # the row of tools/old.py is gone, the file is still there
        rc, out, err = select(d, "br-b")
        self.assertEqual((rc, out), (1, ""))
        self.assertIn("tools/old.py", err)
        self.assertIn("REFUSED", err)
        edit(d, "br-c", {MAPF: (MAP + GUARD).replace("^tools/kb\\.py$ =>", "^tools/kb2\\.py$ =>")})   # a CHANGED row is a deleted row + an added one
        rc, out, err = select(d, "br-c")
        self.assertEqual(rc, 1)
        self.assertIn("tools/kb.py", err)
        # the file goes with its row: nothing is left unclassified
        edit(d, "br-e", {MAPF: (MAP + GUARD).replace("^tools/old\\.py$ => -\n", "")}, delete=("tools/old.py",))
        self.assertEqual(select(d, "br-e")[:2], (0, GT))
        # another row may take the file over
        edit(d, "br-f", {MAPF: (MAP + GUARD).replace("^tools/old\\.py$ => -\n", "^tools/(old|older)\\.py$ => -\n")})
        self.assertEqual(select(d, "br-f")[:2], (0, GT))
        # a docs path needs no row
        edit(d, "br-g", {MAPF: MAP + GUARD + "^docs/gone\\.md$ => -\n"})
        self.assertEqual(select(d, "br-g")[0], 0)

    def test_a_malformed_branch_map_is_refused_and_a_missing_test_file_is_refused(self):
        d = map_repo()
        edit(d, "br-b", {MAPF: MAP + GUARD + "this line has no arrow\n"})
        rc, out, err = select(d, "br-b")
        self.assertEqual(rc, 1)
        self.assertIn("this line has no arrow", err)
        edit(d, "br-c", {MAPF: MAP + GUARD + "^tools/newtool\\.py$ => tools/tests/test_ghost.py\n"})
        rc, out, err = select(d, "br-c")
        self.assertEqual(rc, 1)
        self.assertIn("test_ghost.py", err)

    def test_land_pytest_or_the_selector_with_the_map_is_still_the_whole_suite(self):
        d = map_repo()
        for i, f in enumerate(("tools/portable-workflow/bin/land_pytest.py", "tools/portable-workflow/bin/land_select.py")):
            edit(d, "br-b%d" % i, {f: "x = 1\n", MAPF: MAP + GUARD + "^tools/newtool\\.py$ => -\n"})
            self.assertEqual(select(d, "br-b%d" % i)[:2], (0, "FULL"), f)


class GateRows(unittest.TestCase):
    """TK-1096: `@ONLY:` - the slow tests run only when the machinery they test changes (test_land.py + test_portable_land.py were 80 % of the suite's test time)."""
    GM = (MAP + "^tools/land\\.sh$ => tools/tests/test_kb.py\n^tools/portable-workflow/hooks/ => tools/tests/test_hooks.py tools/tests/test_land.py\n"
          "^tools/tests/land_fakes\\.py$ => tools/tests/test_kb.py\n^tools/only_slow\\.py$ => tools/tests/test_land.py\n"
          "@ONLY:^(tools/land\\.sh|tools/tests/(test_land|land_fakes)\\.py)$ => tools/tests/test_land.py tools/tests/test_portable_land.py\n")
    T = TESTS + ("test_land.py", "test_portable_land.py")

    def sel(self, files):
        d = sel_repo(self.GM, self.T)
        edit(d, "br-b", files)
        return select(d, "br-b")

    def test_a_hook_only_edit_skips_the_slow_tests_and_says_so(self):
        rc, out, err = self.sel({"tools/portable-workflow/hooks/x.py": "x = 1\n"})
        self.assertEqual((rc, out), (0, "tools/tests/test_hooks.py"), err)
        self.assertIn("machinery-gated", err)
        self.assertIn("test_land.py", err)

    def test_a_change_of_the_machinery_runs_them_with_the_rows_of_the_path(self):
        rc, out, err = self.sel({"tools/land.sh": "x\n"})
        self.assertEqual((rc, out), (0, "tools/tests/test_kb.py tools/tests/test_land.py tools/tests/test_portable_land.py"), err)
        rc, out, err = self.sel({"tools/portable-workflow/hooks/x.py": "x = 1\n", "tools/tests/land_fakes.py": "x = 1\n"})
        self.assertEqual(out, "tools/tests/test_hooks.py tools/tests/test_kb.py tools/tests/test_land.py tools/tests/test_portable_land.py", err)

    def test_an_edited_slow_test_file_runs_itself(self):
        rc, out, err = self.sel({"tools/tests/test_land.py": "def test_ok():\n    assert True\n"})
        self.assertIn("tools/tests/test_land.py", out.split())
        rc, out, err = self.sel({"tools/tests/test_portable_land.py": "def test_ok():\n    assert True\n"})
        self.assertEqual(out.split(), ["tools/tests/test_portable_land.py"], err)               # a test file outside the gate regex is its own row's `@self`, never dropped
        self.assertNotIn("machinery-gated", err)

    def test_a_path_that_only_gated_tests_read_selects_nothing_and_says_why(self):
        rc, out, err = self.sel({"tools/only_slow.py": "x = 1\n"})
        self.assertEqual((rc, out), (0, "NONE"), err)
        self.assertIn("only machinery-gated tests", err)

    def test_a_gate_row_names_test_files_only_and_never_classifies(self):
        d = sel_repo(MAP + "@ONLY:^tools/x\\.py$ => -\n", TESTS)
        edit(d, "br-b", {"tools/kb.py": "k = 1\n"})
        self.assertEqual(select(d, "br-b")[0], 1)
        d = sel_repo(MAP + "@ONLY:^tools/x\\.py$ => tools/tests/test_kb.py\n", TESTS)
        edit(d, "br-b", {"tools/x.py": "k = 1\n"})
        rc, out, err = select(d, "br-b")
        self.assertEqual(rc, 1)                                                                   # the gate row does not classify tools/x.py: no ordinary row, refused
        self.assertIn("tools/x.py", err)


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

    def test_a_map_edit_runs_the_rows_it_adds_and_the_guard_row_tests_not_the_suite(self):
        """TK-1096 through tools/land.sh: the trunk map has the row for the map itself; the branch adds a row."""
        mp = os.path.join(self.d, ".claude", "land-test-map")
        trunk_map = open(mp, newline="").read() + "^\\.claude/land-test-map$ => tools/tests/test_a.py\n"
        open(mp, "w", newline="\n").write(trunk_map)
        git(self.d, "add", "-A")
        git(self.d, "commit", "-qm", "guard row")
        rc, out = self.land_branch("map-x", {".claude/land-test-map": trunk_map + "^tools/c\\.py$ => tools/tests/test_b.py\n"})
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.ran(), "[tools/tests/test_a.py tools/tests/test_b.py]")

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

    def test_a_map_edit_runs_the_guard_tests_and_the_landing_tests_only_for_the_landing_machinery(self):
        """TK-1096, on the REAL map."""
        t = "tools/tests/"
        guard = {t + "test_land_select.py", t + "test_map_covers.py"}
        slow = {t + "test_land.py", t + "test_portable_land.py"}
        self.assertEqual(self.picked("M", ".claude/land-test-map"), guard)                      # a map edit alone: the map's guard
        self.assertEqual(self.LS.select([("M", ".claude/land-test-map")], self.rules)[0], "LIST")
        for p in (".claude/hooks/alpha_hooks.py", "tools/kb.py", "tools/portable-workflow/hooks/alpha_hooks.py",
                  "tools/portable-workflow/agents/x.md", ".claude/agents/x.md", "kb/task/TK-1.md", "kb/decision/x.md"):
            self.assertFalse(self.picked("M", p) & slow, p)                                    # no hook / kb / chron edit pays the ~430 s of the two landing suites
        remote = "tools/land_remote" + chr(46) + "py"      # built, not written: test_map_covers routes every tracked path a test NAMES to that test (land_remote.py has its own row)
        for p in ("tools/land.sh", remote, "tools/portable-workflow/bin/land.sh", "tools/portable-workflow/bin/land_lib.sh",
                  "tools/portable-workflow/bin/land_weight.py", "tools/portable-workflow/install.py", "tools/tests/land_fakes.py",
                  # the trunk guard, the LAND-record gate and the hook wiring (verifier's probe: reference-transaction.sh + land_gate.py alone skipped both suites)
                  "tools/portable-workflow/hooks/land_gate.py", "tools/portable-workflow/hooks/reference-transaction.sh", ".claude/hooks/land_gate.py", ".claude/settings.json"):
            self.assertTrue(slow <= self.picked("M", p), p)                                    # the machinery itself runs them
        self.assertEqual(self.picked("M", ".claude/hooks/land_gate.py") & slow, slow)
        for p in ("tools/portable-workflow/bin/land_pytest.py", "tools/portable-workflow/bin/land_select.py", ".claude/land-check", ".claude/land-check-allow"):
            self.assertEqual(self.LS.select([("M", p)], self.rules)[0], "FULL", p)
        self.assertTrue(self.LS.select([("M", ".claude/land-test-map")], self.rules)[0] != "FULL")

    def test_gate_rows_name_only_the_two_landing_suites(self):
        """TK-1096 v2: an `@ONLY:` row switches tests off for every later landing, so the real map may gate only the two landing suites (a new gate row is also FULL for its own landing)."""
        gates = [r for r in self.rules if r.gate]
        self.assertTrue(gates)
        for r in gates:
            self.assertEqual(set(r[1]), {"tools/tests/test_land.py", "tools/tests/test_portable_land.py"}, r.key[0][:60])

    def test_every_named_test_file_exists(self):
        for _, t in self.rules:
            for f in t:
                if f not in ("-", "FULL", "@self"):
                    self.assertTrue(os.path.isfile(os.path.join(ROOT, f)), f)


if __name__ == "__main__":
    unittest.main()
