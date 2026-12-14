"""TK-1101 (В-321): `tools/portable-workflow/new_project.py DIR` makes a folder a project that works by the workflow from the first prompt.
The proof is the last class: in a project made by the command, a branch with one commit and a verifier LAND record lands through the INSTALLED bin/land.sh, with the trunk guard in place.
Everything runs in a fake home (the installer writes `<home>/.claude`; land.sh and the hook read `~/.claude/land-records.jsonl`): the owner's own files are never touched."""
import hashlib
import importlib.util
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
PW = os.path.abspath(os.path.join(HERE, "..", "portable-workflow"))
NEW = os.path.join(PW, "new_project.py")
INSTALL = os.path.join(PW, "install.py")
FAKE_HOME = tempfile.mkdtemp()
WORK = os.path.join(FAKE_HOME, "w")    # projects live below the fake home: the hook's «project's own hook» walk stops there, never at the owner's real ~/.claude
os.makedirs(WORK, exist_ok=True)
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t", HOME=FAKE_HOME, USERPROFILE=FAKE_HOME)
for _k in ("LAND_TRUNK", "LAND_PUSH", "WORKFLOW_HOOKS", "CLAUDE_PROJECT_DIR", "GIT_DIR", "GIT_WORK_TREE"):
    ENV.pop(_k, None)
ENV["WORKFLOW_HOOK_LOG"] = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")


def find_bash():
    """Git Bash next to git (on Windows `bash` on PATH may be WSL)."""
    ep = os.path.normpath(subprocess.run(["git", "--exec-path"], stdout=subprocess.PIPE, universal_newlines=True).stdout.strip())
    for up in range(1, 5):
        base = ep
        for _ in range(up):
            base = os.path.dirname(base)
        for sub in ("bin/bash.exe", "usr/bin/bash.exe", "bin/bash"):
            if os.path.isfile(os.path.join(base, sub)):
                return os.path.join(base, sub)
    return shutil.which("bash")


BASH = find_bash()


def git(cwd, *a, env=None):
    r = subprocess.run(["git", *a], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True, env=env or ENV)
    if r.returncode:
        raise RuntimeError(" ".join(a) + ": " + r.stderr)
    return r.stdout.strip()


def new_dir(sub=None):
    d = tempfile.mkdtemp(dir=WORK)
    return os.path.join(d, sub) if sub else d


def run_new(d, *a, env=None):
    r = subprocess.run([sys.executable, NEW, d, "--home", FAKE_HOME, *a], stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True, env=env or ENV)
    return r.returncode, r.stdout, r.stderr


def read(d, rel):
    return open(os.path.join(d, *rel.split("/")), encoding="utf-8", newline="").read()


def snapshot(d):
    """Every file of the project (the .git directory included, minus the files git rewrites on its own) -> hash; plus HEAD and the work tree status."""
    out = {}
    for root, dirs, files in os.walk(d):
        for f in files:
            p = os.path.join(root, f)
            rel = os.path.relpath(p, d).replace("\\", "/")
            if rel in (".git/index", ".git/logs/HEAD") or rel.startswith(".git/logs/"):
                continue
            out[rel] = hashlib.sha1(open(p, "rb").read()).hexdigest()
    return out, git(d, "rev-parse", "HEAD"), git(d, "status", "--porcelain")


class Fresh(unittest.TestCase):
    """An empty folder becomes a project."""

    def test_an_empty_folder_gets_the_files_the_guard_and_a_commit(self):
        d = new_dir()
        rc, out, err = run_new(d, "--name", "Demo")
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(git(d, "symbolic-ref", "--short", "HEAD"), "main")
        self.assertEqual(git(d, "rev-list", "--count", "HEAD"), "1")
        self.assertEqual(sorted(git(d, "ls-files").split()), [".claude/land-check", ".gitignore", "AGENTS.md", "CLAUDE.md"])
        self.assertEqual(git(d, "status", "--porcelain"), "")           # all committed, nothing left over
        self.assertEqual(read(d, ".claude/land-check").strip(), "no check")
        self.assertEqual(read(d, "CLAUDE.md").strip(), "@AGENTS.md")
        ignore = read(d, ".gitignore").split()
        self.assertIn(".claude/handoff*.md", ignore)
        self.assertIn(".claude/worktrees/", ignore)
        agents = read(d, "AGENTS.md")
        self.assertTrue(agents.startswith("# Demo\n"))
        self.assertIn("TODO", agents)
        self.assertIn(".claude/handoff.md", agents)
        self.assertIn("user level", agents)
        self.assertNotIn("alpha", agents.lower())
        self.assertNotIn("alpha", read(d, "CLAUDE.md").lower())
        self.assertFalse(os.path.exists(os.path.join(d, ".claude", "workflow-project-hook")))     # TK-1102: no hook of its own, no marker: the portable hook runs in a new project
        spec = importlib.util.spec_from_file_location("workflow_hooks_for_new_project", os.path.join(PW, "hooks", "workflow_hooks.py"))
        wh = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(wh)
        with mock.patch.dict(os.environ, {"HOME": FAKE_HOME, "USERPROFILE": FAKE_HOME}):     # the walk up from the project stops at the (fake) home: the installed copy there is the user level, never «the project's own»
            os.environ.pop("CLAUDE_PROJECT_DIR", None)
            os.environ.pop("WORKFLOW_HOOKS", None)
            self.assertFalse(wh.silent({"cwd": d}))
        self.assertEqual(open(os.path.join(FAKE_HOME, ".claude", "workflow-source"), encoding="utf-8").read(), PW.replace("\\", "/") + "\n")   # what land.sh reads in a project that carries no tree (TK-1102)
        hook = os.path.join(d, ".git", "hooks", "reference-transaction")
        self.assertIn("trunk-guard: managed by", read(d, ".git/hooks/reference-transaction"))
        self.assertIn("refs/heads/main", read(d, ".git/hooks/reference-transaction"))
        self.assertTrue(os.path.isfile(hook))
        for f in ("agents/executor.md", "bin/land.sh", "hooks/land_gate.py", "hooks/workflow_hooks.py"):     # the user level is in the fake home too
            self.assertTrue(os.path.isfile(os.path.join(FAKE_HOME, ".claude", *f.split("/"))), f)
        chk = subprocess.run([sys.executable, INSTALL, "--check", "--home", FAKE_HOME, "--repo", d], stdout=subprocess.PIPE, universal_newlines=True, env=ENV)
        self.assertEqual(chk.returncode, 0, chk.stdout)                # install.py itself says the copy and the guard are in sync
        for verb in ("write", "init", "commit", "install", "guard"):    # one line per action
            self.assertTrue([x for x in out.splitlines() if x.startswith(verb)], verb + "\n" + out)

    def test_the_default_name_is_the_folder_name_and_a_missing_folder_is_made(self):
        d = new_dir("My Shop")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertTrue(read(d, "AGENTS.md").startswith("# My Shop\n"))
        self.assertEqual(git(d, "rev-list", "--count", "HEAD"), "1")

    def test_a_second_run_changes_nothing(self):
        d = new_dir()
        self.assertEqual(run_new(d, "--name", "Demo")[0], 0)
        before = snapshot(d)
        home_before = snapshot_home()
        rc, out, err = run_new(d, "--name", "Other")                    # even another name: the files are never rewritten
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(snapshot(d), before)
        self.assertEqual(snapshot_home(), home_before)
        for verb in ("write", "init", "commit", "append", "make"):
            self.assertFalse([x for x in out.splitlines() if x.startswith(verb)], verb + "\n" + out)
        self.assertTrue(read(d, "AGENTS.md").startswith("# Demo\n"))


def snapshot_home():
    out = {}
    for root, _, files in os.walk(os.path.join(FAKE_HOME, ".claude")):
        if os.sep + "backups" in root or "__pycache__" in root:
            continue
        for f in files:
            p = os.path.join(root, f)
            if f.endswith((".pyc", ".marshal", ".jsonl")):
                continue
            out[p] = hashlib.sha1(open(p, "rb").read()).hexdigest()
    return out


class Existing(unittest.TestCase):
    """A folder that already has something."""

    def test_an_existing_agents_md_is_kept(self):
        d = new_dir()
        open(os.path.join(d, "AGENTS.md"), "w", newline="\n").write("mine\n")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(read(d, "AGENTS.md"), "mine\n")
        self.assertEqual(read(d, "CLAUDE.md").strip(), "@AGENTS.md")
        self.assertIn("kept", [x for x in out.splitlines() if "AGENTS.md" in x][0])
        self.assertEqual(git(d, "show", "HEAD:AGENTS.md"), "mine")      # the first commit takes the file the user had

    def test_an_existing_land_check_and_claude_md_are_kept(self):
        d = new_dir()
        os.makedirs(os.path.join(d, ".claude"))
        open(os.path.join(d, ".claude", "land-check"), "w", newline="\n").write("pytest -q\n")
        open(os.path.join(d, "CLAUDE.md"), "w", newline="\n").write("# my rules\n")
        self.assertEqual(run_new(d)[0], 0)
        self.assertEqual(read(d, ".claude/land-check"), "pytest -q\n")
        self.assertEqual(read(d, "CLAUDE.md"), "# my rules\n")

    def test_gitignore_gets_only_the_missing_lines_and_its_line_ends_stay(self):
        d = new_dir()
        open(os.path.join(d, ".gitignore"), "wb").write(b"node_modules/\r\n.claude/worktrees/")     # CRLF, no final newline, one of our lines already there
        self.assertEqual(run_new(d)[0], 0)
        self.assertEqual(open(os.path.join(d, ".gitignore"), "rb").read(), b"node_modules/\r\n.claude/worktrees/\r\n.claude/handoff*.md\r\n")
        self.assertEqual(run_new(d)[0], 0)
        self.assertEqual(open(os.path.join(d, ".gitignore"), "rb").read().count(b".claude/handoff*.md"), 1)

    def test_an_empty_repository_keeps_its_own_trunk_name(self):
        d = new_dir()
        git(d, "init", "-q")
        git(d, "symbolic-ref", "HEAD", "refs/heads/master")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(git(d, "symbolic-ref", "--short", "HEAD"), "master")
        self.assertEqual(git(d, "rev-list", "--count", "master"), "1")
        self.assertIn("refs/heads/master", read(d, ".git/hooks/reference-transaction"))
        self.assertNotIn("refs/heads/main", read(d, ".git/hooks/reference-transaction"))

    def test_the_first_commit_does_not_take_the_other_files_of_the_folder(self):
        d = new_dir()
        open(os.path.join(d, "notes.txt"), "w").write("private\n")
        self.assertEqual(run_new(d)[0], 0)
        self.assertNotIn("notes.txt", git(d, "ls-files"))
        self.assertIn("notes.txt", git(d, "status", "--porcelain"))


def make_branch(d, name="feat-a", trunk="main"):
    """A branch with one commit (b.txt) off the checked-out trunk; back on the trunk. -> its head sha."""
    git(d, "checkout", "-qb", name)
    open(os.path.join(d, "b.txt"), "w").write("b\n")
    git(d, "add", "b.txt")
    git(d, "commit", "-qm", "work")
    sha = git(d, "rev-parse", name)
    git(d, "checkout", "-q", trunk)
    return sha


def land_branch(d, name="feat-a", trunk="main"):
    """The verifier's LAND record (the installed gate, fake home), then the INSTALLED land.sh. -> (exit code, output)."""
    sha = make_branch(d, name, trunk)
    lg = load_installed_gate()
    open(lg.RECORDS, "w").close()
    lg.record_verdict({"hook_event_name": "SubagentStop", "agent_type": "verifier", "agent_id": "ag-1", "cwd": d, "last_assistant_message": "LAND %s %s" % (name, sha[:9])})
    r = subprocess.run([BASH, os.path.join(FAKE_HOME, ".claude", "bin", "land.sh"), name], cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, env=ENV)
    return r.returncode, r.stdout


def repo_with_commit(branch="main"):
    """A repository of the owner's: one commit of its own (code.txt), HEAD on `branch`."""
    d = new_dir()
    git(d, "init", "-q")
    git(d, "symbolic-ref", "HEAD", "refs/heads/" + branch)
    open(os.path.join(d, "code.txt"), "w").write("x\n")
    git(d, "add", "code.txt")
    git(d, "commit", "-qm", "mine")
    return d


STARTER = [".claude/land-check", ".gitignore", "AGENTS.md", "CLAUDE.md"]


class ExistingRepoWithCommits(unittest.TestCase):
    """TK-1101 RETURN 1: a repository that already has commits must not end up stuck (files uncommitted, the guard refusing exactly their commit)."""

    def guard(self, d):
        return os.path.isfile(os.path.join(d, ".git", "hooks", "reference-transaction"))

    def test_one_commit_of_just_the_files_then_a_branch_lands(self):
        d = repo_with_commit()
        old = git(d, "rev-parse", "HEAD")
        open(os.path.join(d, "notes.txt"), "w").write("private\n")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(git(d, "rev-parse", "HEAD~1"), old)
        self.assertEqual(sorted(git(d, "show", "--name-only", "--format=", "HEAD").split()), STARTER)
        self.assertEqual(git(d, "status", "--porcelain"), "?? notes.txt")      # the owner's own file is still only his
        self.assertTrue(self.guard(d))
        rc, out = land_branch(d)
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.isfile(os.path.join(d, "b.txt")))
        self.assertEqual(run_new(d)[0], 0)                                      # idempotent after the landing too

    def test_the_owners_unstaged_edit_is_never_touched_or_committed(self):
        d = repo_with_commit()
        open(os.path.join(d, "code.txt"), "w").write("changed\n")           # a tracked file with an unstaged edit
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(sorted(git(d, "show", "--name-only", "--format=", "HEAD").split()), STARTER)
        self.assertEqual(git(d, "status", "--porcelain"), "M code.txt")
        self.assertEqual(read(d, "code.txt").strip(), "changed")

    def test_a_staged_change_skips_the_guard_and_says_what_to_do(self):
        d = repo_with_commit()
        open(os.path.join(d, "code.txt"), "w").write("changed\n")
        git(d, "add", "code.txt")
        old = git(d, "rev-parse", "HEAD")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 3, out + err)
        self.assertEqual(git(d, "rev-parse", "HEAD"), old)
        self.assertEqual(git(d, "diff", "--cached", "--name-only"), "code.txt")  # only his change is staged
        self.assertFalse(self.guard(d))
        skip = " ".join(x for x in out.splitlines() if x.startswith("skip"))
        self.assertIn("staged", skip)
        self.assertIn("commit .claude/land-check", skip)
        self.assertIn("on main, then run this command again", skip)
        git(d, "add", "-A")                                                     # the note, followed: commit on the trunk ...
        git(d, "commit", "-qm", "his change and the starter files")
        rc, out, err = run_new(d)                                               # ... and run again
        self.assertEqual(rc, 0, out + err)
        self.assertTrue(self.guard(d))
        rc, out = land_branch(d)
        self.assertEqual(rc, 0, out)

    def test_head_off_the_trunk_skips_the_guard_and_the_note_followed_to_the_end_lands_a_branch(self):
        d = repo_with_commit()
        git(d, "checkout", "-qb", "work")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 3, out + err)
        self.assertFalse(self.guard(d))
        self.assertEqual(git(d, "rev-list", "--count", "main"), "1")            # nothing was committed anywhere
        skip = " ".join(x for x in out.splitlines() if x.startswith("skip"))
        self.assertIn("HEAD is work, not the trunk", skip)
        self.assertIn("on main, then run this command again", skip)
        self.assertTrue(os.path.isfile(os.path.join(FAKE_HOME, ".claude", "bin", "land.sh")))     # the user level went in anyway
        git(d, "checkout", "-q", "main")                                        # the note, followed: commit these on the trunk ...
        git(d, "add", "--", *STARTER)
        git(d, "commit", "-qm", "starter files")                                # (no guard yet: this is the commit the note asks for)
        rc, out, err = run_new(d)                                               # ... then run again
        self.assertEqual(rc, 0, out + err)
        self.assertTrue(self.guard(d))
        self.assertEqual(git(d, "rev-list", "--count", "main"), "2")            # the second run committed nothing
        rc, out = land_branch(d)
        self.assertEqual(rc, 0, out)

    def test_a_land_check_that_was_never_committed_is_committed_with_the_rest(self):
        d = repo_with_commit()
        os.makedirs(os.path.join(d, ".claude"))
        open(os.path.join(d, ".claude", "land-check"), "w", newline="\n").write("pytest -q\n")      # his own, untracked: the trunk needs it
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(git(d, "show", "HEAD:.claude/land-check"), "pytest -q")


class GitFailures(unittest.TestCase):
    """TK-1101 RETURN 2: git's own words for a failed step, the identity advice only for an identity error, nothing left staged."""

    def test_an_ignored_claude_dir_shows_the_rule_writes_nothing_and_gives_no_identity_advice(self):
        d = new_dir()
        git(d, "init", "-q")
        open(os.path.join(d, ".gitignore"), "w").write(".claude/\n")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 1, out + err)
        self.assertIn(".gitignore:1:.claude/", err)
        self.assertIn(".claude/land-check is ignored", err)
        self.assertNotIn("git config", err)
        self.assertNotIn("warning:", err)
        self.assertEqual(git(d, "ls-files"), "")                                # nothing staged
        self.assertFalse(os.path.exists(os.path.join(d, "AGENTS.md")))          # nothing written
        self.assertFalse(os.path.exists(os.path.join(d, ".git", "hooks", "reference-transaction")))
        open(os.path.join(d, ".gitignore"), "w").write("")                      # the rule changed: the same command finishes
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)

    def test_a_failing_commit_hook_is_shown_as_it_is_not_as_an_identity_problem_and_nothing_stays_staged(self):
        d = new_dir()
        git(d, "init", "-q")
        hook = os.path.join(d, ".git", "hooks", "pre-commit")
        open(hook, "w", newline="\n").write("#!/bin/sh\necho 'house rule: no commits today' >&2\nexit 1\n")
        os.chmod(hook, 0o755)
        rc, out, err = run_new(d)
        self.assertEqual(rc, 1, out + err)
        self.assertIn("house rule: no commits today", err)
        self.assertNotIn("git config", err)
        self.assertEqual(git(d, "ls-files"), "")
        os.remove(hook)
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)


class Refusals(unittest.TestCase):
    def test_a_file_in_place_of_the_folder_is_refused(self):
        f = os.path.join(new_dir(), "afile")
        open(f, "w").write("x")
        rc, out, err = run_new(f)
        self.assertEqual(rc, 1)
        self.assertIn("is a file", err)

    def test_core_hooks_path_refuses_the_guard_with_exit_2_and_a_rerun_after_the_fix_completes_it(self):
        d = new_dir()
        git(d, "init", "-q")
        git(d, "config", "core.hooksPath", "somewhere")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 2, out + err)
        self.assertIn("core.hooksPath", err)
        self.assertFalse(os.path.exists(os.path.join(d, ".git", "hooks", "reference-transaction")))
        self.assertEqual(git(d, "rev-list", "--count", "HEAD"), "1")    # the files and the commit stay
        git(d, "config", "--unset", "core.hooksPath")
        rc, out, err = run_new(d)
        self.assertEqual(rc, 0, out + err)
        self.assertTrue(os.path.isfile(os.path.join(d, ".git", "hooks", "reference-transaction")))
        self.assertEqual(git(d, "rev-list", "--count", "HEAD"), "1")

    def test_a_git_without_identity_names_the_cure_and_installs_no_guard(self):
        home = tempfile.mkdtemp(dir=WORK)
        open(os.path.join(home, ".gitconfig"), "w").write("[user]\n\tuseConfigOnly = true\n")      # git then refuses to guess a name from the machine
        env = dict(ENV, HOME=home, USERPROFILE=home, GIT_CONFIG_NOSYSTEM="1")
        for k in ("GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_COMMITTER_NAME", "GIT_COMMITTER_EMAIL"):
            env.pop(k)
        d = new_dir()
        rc, out, err = run_new(d, env=env)
        self.assertEqual(rc, 1, out + err)
        self.assertIn("git config --global user.name", err)
        self.assertFalse(os.path.exists(os.path.join(d, ".git", "hooks", "reference-transaction")))      # the guard would refuse the creation of the trunk
        self.assertEqual(git(d, "ls-files"), "")                           # nothing left staged
        self.assertNotIn("warning:", err)                                  # git's CRLF notices are not the error
        rc, out, err = run_new(d)                                          # identity given: the same command finishes the job
        self.assertEqual(rc, 0, out + err)
        self.assertEqual(git(d, "rev-list", "--count", "HEAD"), "1")
        self.assertTrue(os.path.isfile(os.path.join(d, ".git", "hooks", "reference-transaction")))


def load_installed_gate():
    """The land_gate.py of the FAKE HOME's install (what the SubagentStop hook runs), its records file pointed at the fake home."""
    path = os.path.join(FAKE_HOME, ".claude", "hooks", "land_gate.py")
    sys.path.insert(0, os.path.dirname(path))      # its siblings (shared_checks) are imported by name
    try:
        spec = importlib.util.spec_from_file_location("land_gate_new_project", path)
        lg = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(lg)
    finally:
        sys.path.remove(os.path.dirname(path))
    lg.RECORDS = os.path.join(FAKE_HOME, ".claude", "land-records.jsonl")
    return lg


class LandsThroughTheInstalledScript(unittest.TestCase):
    """The real proof: the project the command made lands a branch with the installed bin/land.sh (verifier record, trunk guard, `no check`)."""

    @classmethod
    def setUpClass(cls):
        cls.proto = new_dir()      # made once by the command; every test works in its own copy (the command itself costs seconds on Windows)
        rc, out, err = run_new(cls.proto, "--name", "Demo")
        assert rc == 0, out + err

    def setUp(self):
        self.d = new_dir()
        shutil.rmtree(self.d)
        shutil.copytree(self.proto, self.d)
        self.lg = load_installed_gate()
        open(self.lg.RECORDS, "w").close()
        git(self.d, "checkout", "-qb", "feat-a")
        open(os.path.join(self.d, "b.txt"), "w").write("b\n")
        git(self.d, "add", "b.txt")
        git(self.d, "commit", "-qm", "work")
        self.sha = git(self.d, "rev-parse", "feat-a")
        git(self.d, "checkout", "-q", "main")
        self.land = os.path.join(FAKE_HOME, ".claude", "bin", "land.sh")

    def run_land(self, *a):
        r = subprocess.run([BASH, self.land, *a], cwd=self.d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, universal_newlines=True, env=ENV)
        return r.returncode, r.stdout

    def verdict(self, text):
        return self.lg.record_verdict({"hook_event_name": "SubagentStop", "agent_type": "verifier", "agent_id": "ag-1", "cwd": self.d, "last_assistant_message": text})

    def test_without_a_verifier_record_the_landing_is_refused(self):
        rc, out = self.run_land("feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("no verifier LAND record", out)
        self.assertEqual(git(self.d, "rev-list", "--count", "main"), "1")

    def test_a_branch_with_one_commit_and_a_record_lands(self):
        self.verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = self.run_land("feat-a")
        self.assertEqual(rc, 0, out)
        self.assertEqual(len(git(self.d, "log", "-1", "--format=%P").split()), 2)       # --no-ff: a merge of the branch into the trunk
        self.assertTrue(git(self.d, "tag", "-l", "archive/feat-a"))
        self.assertFalse(git(self.d, "branch", "--list", "feat-a"))
        self.assertTrue(os.path.isfile(os.path.join(self.d, "b.txt")))
        self.assertEqual(git(self.d, "branch", "--show-current"), "main")
        self.assertIn("no check", out)                                                 # the starter land-check was read from the trunk and said aloud

    def test_the_guard_refuses_a_move_of_the_trunk_by_hand(self):
        r = subprocess.run(["git", "update-ref", "refs/heads/main", self.sha], cwd=self.d, stdout=subprocess.PIPE, stderr=subprocess.PIPE, universal_newlines=True, env=ENV)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("trunk guard: REFUSED", r.stderr)
        self.assertEqual(git(self.d, "rev-list", "--count", "main"), "1")


if __name__ == "__main__":
    unittest.main()
