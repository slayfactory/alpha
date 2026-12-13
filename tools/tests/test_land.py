"""hooks-pack-b: `.claude/hooks/land_gate.py` (a raw `git merge` into master is refused) and `tools/land.sh` (refusals, the land, the cleanup)
on throwaway repos. Every rule: one case that refuses and one that passes."""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

from unittest import mock
# Nothing in os.environ or in a shared module is changed at import (a full `pytest tools/tests/` shares one process: test_alpha_hooks keeps its own
# ALPHA_ORDER_DIR / ALPHA_HOOK_LOG): every test class patches what it needs for its own duration (class Isolated).
FAKE_HOME = tempfile.mkdtemp()   # land.sh and the hook read ~/.claude/alpha-land-records.jsonl (a fixed path, no override variable): tests give them a fake home
RECS = os.path.join(FAKE_HOME, ".claude", "alpha-land-records.jsonl")
os.makedirs(os.path.dirname(RECS), exist_ok=True)
HERE = os.path.dirname(os.path.abspath(__file__))
HOOK = os.path.join(HERE, "..", "..", ".claude", "hooks", "alpha_hooks.py")
LAND = os.path.abspath(os.path.join(HERE, "..", "land.sh"))
spec = importlib.util.spec_from_file_location("alpha_hooks", HOOK)
H = importlib.util.module_from_spec(spec)
spec.loader.exec_module(H)
sys.path.insert(0, os.path.dirname(os.path.abspath(HOOK)))
import land_gate  # noqa: E402  (the module alpha_hooks lands calls: same object)
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t",
           LAND_NO_PUSH="1", LAND_KB_CMD="true", LAND_TEST_CMD="true", LAND_GH="false", HOME=FAKE_HOME, USERPROFILE=FAKE_HOME)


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


class Isolated(unittest.TestCase):
    """The hook state of one test: a private block log, order dir and LAND records (patched, restored after), the marker variable absent."""
    def setUp(self):
        env = mock.patch.dict(os.environ, {"ALPHA_HOOK_LOG": os.path.join(tempfile.mkdtemp(), "blocks.jsonl"), "ALPHA_ORDER_DIR": tempfile.mkdtemp()})
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("ALPHA_LAND", None)
        for obj, name, val in ((H, "BLOCK_LOG", os.environ["ALPHA_HOOK_LOG"]), (land_gate, "RECORDS", RECS)):   # read at import, so patched by attribute
            p = mock.patch.object(obj, name, val)
            p.start()
            self.addCleanup(p.stop)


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


def verdict(report, agent="verifier"):
    """A child's final report reaches the SubagentStop hook; a `verifier`'s `LAND <branch> <sha>` line becomes a record (the only evidence land.sh takes)."""
    H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": agent, "agent_id": "ag-1", "last_assistant_message": report})


def land(d, *a):
    r = subprocess.run([BASH, LAND, *a], cwd=d, capture_output=True, text=True, env=ENV)
    return r.returncode, r.stdout + r.stderr


def gate(cmd, cwd):
    return [h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": cwd})]


class Gate(Isolated):
    def setUp(self):
        super().setUp()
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

    def test_trunk_takes_commits_only_from_land_sh(self):
        for cmd in ("git commit -m x", "git commit --amend --no-edit", "git -C %s commit -am x" % self.d, "git cherry-pick feature-x",
                    "git revert HEAD", "git am p.patch", "git rebase feature-x", "git rebase -i HEAD~3", "git add a && git commit -m x",
                    "env X=1 git commit -m x", "bash -c 'git commit -m x'"):
            self.blocked(cmd)
        for cmd in ("git rebase master", "git rebase --onto master a b", "git rebase origin/master"):     # a topic rebased onto master
            git(self.d, "checkout", "-q", "feature-x")
            try:
                self.blocked(cmd)
            finally:
                git(self.d, "checkout", "-q", "master")
        git(self.d, "checkout", "-q", "feature-x")
        for cmd in ("git commit -m x", "git cherry-pick master", "git revert HEAD", "git rebase feature-y", "git add a.txt"):
            self.passes(cmd)
        git(self.d, "checkout", "-q", "master")
        for cmd in ("git cherry-pick --abort", "git rebase --abort", "git status", "git diff"):
            self.passes(cmd)

    def test_no_escape_phrase_unlocks_the_gate(self):     # text typed into the command is the agent's own
        for cmd in ("git merge feature-x  # Owner decision: «слей руками»", "git commit -m x # Owner decision: ok", "git rebase feature-x\n# Owner decision: yes",
                    "echo 'Owner decision: merge' && git merge feature-x", "git cherry-pick feature-x #Owner decision:x"):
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
        self.passes("git log --grep 'merge notes'")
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
        self.passes("git log --grep 'Owner decision'")

    def test_hook_entry_denies_with_one_line(self):
        out = H.on_pretool({"tool_name": "Bash", "tool_input": {"command": "git merge x"}, "cwd": self.d})
        self.assertIn("land.sh", out["hookSpecificOutput"]["permissionDecisionReason"])
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"].count("\n"), 0)


class Records(Isolated):
    """The LAND records are written by the hook and by nobody's shell."""
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()

    def rows(self):
        return [json.loads(x) for x in open(RECS).read().splitlines()]

    def test_verifier_stop_writes_a_record(self):
        verdict("LAND feat-a 0123456789abcdef · reasons\nnot checked: x")
        r = self.rows()
        self.assertEqual((r[0]["verdict"], r[0]["branch"], r[0]["sha"], r[0]["agent_id"]), ("LAND", "feat-a", "0123456789abcdef", "ag-1"))
        self.assertTrue(r[0]["time"])
        verdict("**RETURN** feat-b abcdef012 · fix")
        self.assertEqual(self.rows()[1]["verdict"], "RETURN")

    def test_other_reports_write_nothing(self):
        verdict("LAND feat-a 0123456789abcdef", agent="critic")
        verdict("I would say LAND is likely for feat-a")
        verdict("Landed feat-a 0123456789abcdef")
        verdict("LAND feat-a not-a-sha")
        self.assertEqual(self.rows(), [])

    def test_transcript_fallback(self):
        f = tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False, encoding="utf-8")
        f.write(json.dumps({"message": {"role": "assistant", "content": [{"type": "text", "text": "LAND feat-a 0123456789abcdef · ok"}]}}) + "\n")
        f.close()
        H.on_subagent_stop({"hook_event_name": "SubagentStop", "agent_type": "verifier", "agent_transcript_path": f.name})
        self.assertEqual(len(self.rows()), 1)

    def test_a_shell_command_naming_the_file_is_blocked(self):
        for cmd in ("echo '{\"verdict\":\"LAND\",\"branch\":\"b\",\"sha\":\"x\"}' >> ~/.claude/alpha-land-records.jsonl",
                    "cp x.jsonl ~/.claude/alpha-land-records.jsonl", "python -c \"open('alpha-land-records.jsonl','a')\"",
                    "Add-Content $HOME\\.claude\\ALPHA-LAND-RECORDS.jsonl 'x'", "echo x > ~/.claude/alpha-land-*.jsonl",
                    "ALPHA_LAND_RECORDS=/tmp/mine.jsonl bash tools/land.sh b", "HOME=/tmp/fake bash tools/land.sh b",
                    "export USERPROFILE=/tmp/fake; bash tools/land.sh b", "$env:HOME='C:/x'; bash tools/land.sh b"):
            got = [h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": self.d})]
            self.assertIn("land-records", got, cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("NotebookEdit", "notebook_path")):
            got = [h[0] for h in H.pretool_verdict({"tool_name": tool, "tool_input": {key: "C:/Users/x/.claude/alpha-land-records.jsonl"}})]
            self.assertEqual(got, ["land-records"], tool)

    def test_ordinary_commands_about_land_pass(self):
        for cmd in ("bash tools/land.sh feat-a TK-1", "bash tools/land.sh --cleanup", "python -m unittest tools.tests.test_land",
                    "git add .claude/hooks/land_gate.py", "cat .claude/hooks/land_gate.py | head", "export HOME_DIR=x"):
            self.assertEqual([h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": self.d})
                              if h[0] == "land-records"], [], cmd)
        self.assertEqual(H.pretool_verdict({"tool_name": "Write", "tool_input": {"file_path": "C:/x/.claude/hooks/land_gate.py"}}), [])


class RealEntry(Isolated):
    """The same cases through the real hook entry: stdin JSON -> `python -S alpha_hooks.py` -> stdout (what Claude Code runs), not the functions."""
    def setUp(self):
        super().setUp()
        self.d = repo()
        branch(self.d, "feature-x")
        open(RECS, "w").close()
        self.env = dict(os.environ, HOME=FAKE_HOME, USERPROFILE=FAKE_HOME, ALPHA_HOOK_LOG=os.path.join(tempfile.mkdtemp(), "b.jsonl"),
                        ALPHA_ORDER_DIR=tempfile.mkdtemp())
        self.env.pop("ALPHA_LAND", None)

    def run_hook(self, payload):
        r = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(payload), capture_output=True, text=True, env=self.env, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        return json.loads(r.stdout) if r.stdout.strip() else None

    def shell(self, cmd, tool="Bash"):
        return self.run_hook({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": {"command": cmd}, "cwd": self.d})

    def denied(self, cmd, tool="Bash"):
        out = self.shell(cmd, tool)
        self.assertIsNotNone(out, cmd)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", cmd)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"].count("\n"), 0, cmd)

    def test_every_block_case_is_denied_by_the_real_entry(self):
        for cmd in ("git merge feature-x", "git merge --no-ff -m 'x' feature-x", "git -C %s merge feature-x" % self.d, "cd %s && git merge feature-x" % self.d,
                    "git checkout master && git merge feature-x", "GIT.EXE merge feature-x", "Git.exe merge feature-x", "git.exe -C %s merge x" % self.d,
                    "env GIT_X=1 git merge feature-x", "FOO=1 git merge feature-x", "bash -c 'git merge feature-x'", "sh -c \"git merge feature-x\"",
                    "eval 'git merge feature-x'", "powershell -NoProfile -Command \"git merge feature-x\"", "git merge feature-x  # Owner decision: «ok»",
                    "git pull . feature-x", "git pull origin feature-x", "git reset --hard feature-x", "git update-ref refs/heads/master feature-x",
                    "git branch -f master feature-x", "git checkout -B master feature-x", "git switch -C master feature-x", "git push origin feature-x:master",
                    "git push origin :master", "git commit -m x", "git commit --amend --no-edit", "git -C %s commit -am x" % self.d, "git cherry-pick feature-x",
                    "git revert HEAD", "git am p.patch", "git AM p.patch".replace("AM", "am"), "git -C %s am p.patch" % self.d, "git rebase -i HEAD~3",
                    "git add a && git commit -m x", "bash -c 'git commit -m x'"):
            self.denied(cmd)
        self.denied("git merge feature-x", tool="PowerShell")

    def test_records_file_is_denied_in_every_spelling(self):
        for cmd in ("echo x >> ~/.claude/alpha-land-records.jsonl", "echo x >> ~/.claude/ALPHA-LAND-RECORDS.JSONL", "cp x ~/.claude/alpha-land-*.jsonl",
                    "ALPHA_LAND_RECORDS=/tmp/mine.jsonl bash tools/land.sh b", "alpha_land_records=/tmp/mine.jsonl bash tools/land.sh b",
                    "HOME=/tmp/fake bash tools/land.sh b", "home=/tmp/fake bash tools/land.sh b", "export USERPROFILE=/tmp/f; bash tools/land.sh b"):
            self.denied(cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            out = self.run_hook({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": {key: "C:/Users/x/.claude/alpha-land-records.jsonl"}})
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)

    def test_ordinary_commands_pass_the_real_entry(self):
        git(self.d, "checkout", "-q", "feature-x")
        for cmd in ("git merge master", "env FOO=1 git merge master", "bash -c 'git merge master'", "git commit -m x", "git cherry-pick master",
                    "git status", "git pull origin master", "bash tools/land.sh feature-x TK-1", "git log --merges", "git merge-base master feature-x"):
            self.assertIsNone(self.shell(cmd), cmd)
        git(self.d, "checkout", "-q", "master")
        for cmd in ("git merge --abort", "git rebase --abort", "git diff", "git log --oneline", "ls", "bash tools/land.sh --cleanup"):
            self.assertIsNone(self.shell(cmd), cmd)

    def test_verifier_stop_through_the_real_entry_writes_the_record(self):
        self.run_hook({"hook_event_name": "SubagentStop", "agent_type": "verifier", "agent_id": "ag-9",    # the report may also be sent back for other reasons
                       "last_assistant_message": "LAND feat-a 0123456789abcdef · ok"})                    # (owner-rule lines): the record is written first
        rows = [json.loads(x) for x in open(RECS).read().splitlines()]
        self.assertEqual((rows[0]["verdict"], rows[0]["branch"], rows[0]["agent_id"]), ("LAND", "feat-a", "ag-9"))
        self.run_hook({"hook_event_name": "SubagentStop", "agent_type": "executor", "last_assistant_message": "LAND feat-b 0123456789abcdef"})
        self.assertEqual(len(open(RECS).read().splitlines()), 1)

    def test_the_settings_matcher_routes_file_tools_to_the_hook(self):
        cfg = json.load(open(os.path.join(HERE, "..", "..", ".claude", "settings.json"), encoding="utf-8"))
        matcher = cfg["hooks"]["PreToolUse"][0]["matcher"]
        for tool in ("Bash", "PowerShell", "Write", "Edit", "MultiEdit", "NotebookEdit"):
            self.assertRegex(tool, matcher)
        self.assertIn("alpha_hooks.py", cfg["hooks"]["SubagentStop"][0]["hooks"][0]["command"])


class Land(Isolated):
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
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
        verdict("LAND feat-a 0123456789abcdef")
        self.refuses("feat-a", why="verifier LAND")
        verdict("RETURN feat-a %s" % self.sha[:9])
        self.refuses("feat-a", why="verifier LAND")

    def test_committed_or_echoed_review_line_is_not_evidence(self):
        record(self.d, "LAND feat-a %s" % self.sha[:9], commit=False)      # an `echo … >> docs/research/reviews/x.md`
        self.refuses("feat-a", why="verifier LAND record")
        record(self.d, "LAND feat-a %s" % self.sha[:9])                    # even committed: documentation only
        self.refuses("feat-a", why="verifier LAND record")

    def test_a_new_commit_or_a_later_return_voids_the_record(self):
        verdict("LAND feat-a %s · ok" % self.sha[:9])
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        verdict("RETURN feat-a %s · fix X" % self.sha[:9])                 # the last row wins
        self.refuses("feat-a", why="verifier LAND record")
        verdict("LAND feat-a %s · fixed" % self.sha[:9])
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        record(self.d, "note", on="feat-a")                                # any new commit moves the head
        self.refuses("feat-a", why="verifier LAND record")

    def test_only_a_verifier_agent_makes_a_record(self):
        verdict("LAND feat-a %s" % self.sha[:9], agent="executor")
        verdict("LAND feat-a %s" % self.sha[:9], agent=None)
        self.refuses("feat-a", why="verifier LAND record")

    def test_env_override_of_the_records_file_is_ignored(self):
        forged = os.path.join(tempfile.mkdtemp(), "mine.jsonl")
        open(forged, "w").write(json.dumps({"verdict": "LAND", "branch": "feat-a", "sha": self.sha, "agent_id": "x", "time": "t"}) + "\n")
        old = dict(ENV)
        ENV["ALPHA_LAND_RECORDS"] = forged
        try:
            self.refuses("feat-a", why="verifier LAND record")
        finally:
            ENV.clear()
            ENV.update(old)
        other_home = tempfile.mkdtemp()      # HOME pointing at a forged file is the same forgery; the gate refuses the command that sets it
        os.makedirs(os.path.join(other_home, ".claude"))
        open(os.path.join(other_home, ".claude", "alpha-land-records.jsonl"), "w").write(open(forged).read())
        got = [h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": "HOME=%s bash tools/land.sh feat-a" % other_home}, "cwd": self.d})]
        self.assertIn("land-records", got)

    def test_record_for_another_branch_name_does_not_count(self):
        verdict("LAND some-other-branch %s" % self.sha[:9])
        self.refuses("feat-a", why="verifier LAND record")

    def test_refuses_off_trunk_and_dirty(self):
        verdict("LAND feat-a %s" % self.sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        self.refuses("feat-a", why="main checkout")
        git(self.d, "checkout", "-q", "master")
        open(os.path.join(self.d, "a.txt"), "w").write("dirty\n")
        self.refuses("feat-a", why="uncommitted")

    def test_refuses_red_ci(self):
        verdict("LAND feat-a %s" % self.sha[:9])
        gh = os.path.join(self.d, "gh.sh")
        open(gh, "w").write("#!/bin/sh\necho failure\n")
        os.chmod(gh, 0o755)
        ENV["LAND_GH"] = gh
        try:
            self.refuses("feat-a", why="CI is red")
        finally:
            ENV["LAND_GH"] = "false"

    def test_speedup_needs_equiv(self):
        sha0 = branch(self.d, "hooks-speed", {"hooks.py": "h\n"}, "Speed line check in the hook")  # speed word, no engine code: no Equiv needed
        verdict("LAND hooks-speed %s" % sha0[:9])
        rc, out = land(self.d, "--check", "hooks-speed")
        self.assertEqual(rc, 0, out)
        sha = branch(self.d, "perf-x", {"src/scan.rs": "p\n"}, "speed up the scan")
        verdict("LAND perf-x %s" % sha[:9])
        self.refuses("perf-x", why="Equiv:")
        record(self.d, "Equiv: %s deadbeef" % sha[:9])
        rc, out = land(self.d, "--check", "perf-x")
        self.assertEqual(rc, 0, out)

    def test_fix_needs_test_or_repro(self):
        sha = branch(self.d, "fix-x", {"src.py": "x\n"}, "fix the thing")
        verdict("LAND fix-x %s" % sha[:9])
        self.refuses("fix-x", why="Repro:")
        sha2 = branch(self.d, "fix-y", {"src.py": "y\n", "tests/test_y.py": "t\n"}, "fix the other thing")
        verdict("LAND fix-y %s" % sha2[:9])
        rc, out = land(self.d, "--check", "fix-y")
        self.assertEqual(rc, 0, out)

    def test_refactor_must_cut(self):
        sha = branch(self.d, "refactor-x", {"r.py": "1\n2\n3\n"}, "restructure")
        verdict("LAND refactor-x %s" % sha[:9])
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
        verdict("LAND feat-a %s" % self.sha[:9])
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
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(wt))
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))

    def test_kb_check_failure_aborts_merge(self):
        verdict("LAND feat-a %s" % self.sha[:9])
        ENV["LAND_KB_CMD"] = "false"
        try:
            self.refuses("feat-a", why="kb check")
        finally:
            ENV["LAND_KB_CMD"] = "true"
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def suite(self, cmd, allow=None):
        """land feat-a with the full-suite command `cmd` (and LAND_TEST_ALLOW `allow`); the env is restored after."""
        verdict("LAND feat-a %s" % self.sha[:9])
        saved = {k: ENV.get(k) for k in ("LAND_TEST_CMD", "LAND_TEST_ALLOW")}
        ENV["LAND_TEST_CMD"] = cmd
        if allow:
            ENV["LAND_TEST_ALLOW"] = allow
        try:
            return land(self.d, "feat-a")
        finally:
            for k, v in saved.items():
                ENV.pop(k, None) if v is None else ENV.__setitem__(k, v)

    def test_full_suite_failure_aborts_merge(self):
        rc, out = self.suite("echo 'FAILED tools/tests/test_x.py::T::test_a - boom'; exit 1")
        self.assertEqual(rc, 1, out)
        self.assertIn("full suite fails", out)
        self.assertIn("test_x.py::T::test_a", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_full_suite_error_row_or_unknown_failure_aborts(self):
        rc, out = self.suite("echo 'ERROR tools/tests/test_x.py - collect'; exit 2")
        self.assertEqual(rc, 1, out)
        rc, out = self.suite("echo 'FAILED tools/tests/test_ok.py::T::test_a - x'; echo 'FAILED tools/tests/test_x.py::T::test_b - y'; exit 1",
                             allow="tools/tests/test_ok.py::T::test_a")
        self.assertEqual(rc, 1, out)
        self.assertIn("test_x.py::T::test_b", out)
        self.assertNotIn("test_ok.py::T::test_a -", out.split("REFUSED")[-1])

    def test_full_suite_allowlisted_failure_lands(self):
        rc, out = self.suite("echo 'FAILED tools/tests/test_ok.py::T::test_a - x'; exit 1", allow="tools/tests/test_ok.py::T::test_a")
        self.assertEqual(rc, 0, out)
        self.assertIn("allowlisted", out)
        self.assertTrue(os.path.exists(os.path.join(self.d, "b.txt")))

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
