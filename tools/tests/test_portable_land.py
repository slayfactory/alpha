"""Portable land: `tools/portable-workflow/hooks/land_gate.py` (the gate + the verifier's LAND records) and `bin/land.sh`, on throwaway repos whose
default branch is master or main. Every rule: one case that refuses and one that passes. Same cases as tools/tests/test_land.py (alpha's own), generalised."""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

FAKE_HOME = tempfile.mkdtemp()   # land.sh and the hook read ~/.claude/land-records.jsonl (a fixed path, no override variable): tests give them a fake home
RECS = os.path.join(FAKE_HOME, ".claude", "land-records.jsonl")
os.makedirs(os.path.dirname(RECS), exist_ok=True)
WORK = os.path.join(FAKE_HOME, "w")   # repos live below the fake home: the hook's «project's own hook» walk stops at it, never at the owner's real ~/.claude
os.makedirs(WORK, exist_ok=True)
HERE = os.path.dirname(os.path.abspath(__file__))
PW = os.path.abspath(os.path.join(HERE, "..", "portable-workflow"))
HOOK = os.path.join(PW, "hooks", "workflow_hooks.py")
GATE = os.path.join(PW, "hooks", "land_gate.py")
LAND = os.path.join(PW, "bin", "land.sh")
spec = importlib.util.spec_from_file_location("land_gate", GATE)
LG = importlib.util.module_from_spec(spec)
spec.loader.exec_module(LG)
from land_fakes import fake_pythons  # noqa: E402  (tools/tests/land_fakes.py)
LG.RECORDS = RECS  # in this process the records go to the fake home, never the owner's file
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t", HOME=FAKE_HOME, USERPROFILE=FAKE_HOME)
for k in ("LAND_TRUNK", "LAND_PUSH", "WORKFLOW_HOOKS", "CLAUDE_PROJECT_DIR"):
    ENV.pop(k, None)
os.environ.pop("LAND_TRUNK", None)
ENV["WORKFLOW_HOOK_LOG"] = os.path.join(tempfile.mkdtemp(), "blocks.jsonl")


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


def repo(trunk="master"):
    d = tempfile.mkdtemp(dir=WORK)
    git(d, "init", "-q", "-b", trunk)
    open(os.path.join(d, "a.txt"), "w").write("a\n")
    os.makedirs(os.path.join(d, ".claude"))
    open(os.path.join(d, ".claude", "land-check"), "w").write("true\n")      # a repo without a trunk check is refused: every test repo declares one
    git(d, "add", "a.txt", ".claude")
    git(d, "commit", "-qm", "init")
    return d


def break_git_link(wt, d):
    """The worktree's `.git` file now points nowhere: `git status` there exits non-zero (a hidden file on Windows: removed first, not overwritten)."""
    p = os.path.join(wt, ".git")
    os.remove(p)
    open(p, "w").write("gitdir: %s\n" % os.path.join(d, "no-such-gitdir"))


def branch(d, name, trunk="master", files=None, msg="work"):
    git(d, "checkout", "-qb", name)
    for f, text in (files or {"b.txt": "b\n"}).items():
        os.makedirs(os.path.dirname(os.path.join(d, f)) or d, exist_ok=True)
        open(os.path.join(d, f), "w").write(text)
        git(d, "add", f)
    git(d, "commit", "-qm", msg)
    git(d, "checkout", "-q", trunk)
    return git(d, "rev-parse", name)


def verdict(d, report, agent="verifier"):
    """A child's final report reaches the SubagentStop hook; a `verifier`'s `LAND <branch> <sha>` line becomes a record (the only evidence land.sh takes)."""
    return LG.record_verdict({"hook_event_name": "SubagentStop", "agent_type": agent, "agent_id": "ag-1", "cwd": d, "last_assistant_message": report})


def kill_tree(p):
    """A hard kill of the landing AND everything it started (what a T3 restart does): `Popen.kill` alone kills only Git Bash's launcher stub on Windows and the real land.sh runs on."""
    if sys.platform == "win32":
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(p.pid)], capture_output=True)
    else:
        import signal
        os.killpg(p.pid, signal.SIGKILL)
    p.wait()


def land(d, *a, env=None, script=LAND):
    r = subprocess.run([BASH, script, *a], cwd=d, capture_output=True, text=True, env=env or ENV)
    return r.returncode, r.stdout + r.stderr


def gate(cmd, cwd):
    return [h[0] for h in LG.pretool({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": cwd})]


class GateMaster(unittest.TestCase):
    TRUNK = "master"

    def setUp(self):
        self.t = self.TRUNK
        self.d = repo(self.t)
        branch(self.d, "feature-x", self.t)
        self.elsewhere = tempfile.gettempdir()

    def blocked(self, cmd, cwd=None):
        self.assertTrue(gate(cmd, cwd or self.d), cmd)

    def passes(self, cmd, cwd=None):
        self.assertEqual(gate(cmd, cwd or self.d), [], cmd)

    def test_blocks_raw_merge_on_trunk(self):
        t, d = self.t, self.d
        self.assertEqual(gate("git merge feature-x", d), ["raw-merge-on-trunk"])
        self.blocked("git merge --no-ff -m 'x' feature-x")
        self.blocked("git -C %s merge feature-x" % d, self.elsewhere)
        self.blocked("git -C %s -c user.name=x merge feature-x" % d, self.elsewhere)
        self.blocked("cd %s && git merge feature-x" % d, self.elsewhere)
        self.blocked("git checkout %s && git merge feature-x" % t, self.elsewhere)
        self.blocked("git.exe merge feature-x")
        self.blocked("GIT MERGE feature-x")

    def test_blocks_prefixes_and_wrappers(self):
        for cmd in ("env GIT_X=1 git merge feature-x", "FOO=1 BAR=2 git merge feature-x", "LAND=1 git merge feature-x",
                    "export LAND=1; git merge feature-x", "env -i git merge feature-x", "sudo git merge feature-x",
                    "time git merge feature-x", "(git merge feature-x)", "true && git merge feature-x",
                    "bash -c 'git merge feature-x'", 'bash -lc "git merge feature-x"', "sh -c \"cd %s && git merge feature-x\"" % self.d,
                    "eval 'git merge feature-x'", "powershell -NoProfile -Command \"git merge feature-x\"",
                    "bash -c \"env LAND=1 bash -c 'git merge feature-x'\""):
            self.blocked(cmd)

    def test_first_commit_of_an_empty_repo_is_allowed(self):
        e = tempfile.mkdtemp(dir=WORK)
        git(e, "init", "-q", "-b", self.t)  # the default branch does not exist yet
        self.assertEqual(gate("git commit -m first", e), [])
        self.assertEqual(gate("git add a && git commit -m first", e), [])
        open(os.path.join(e, "a.txt"), "w").write("a\n")
        git(e, "add", "a.txt")
        git(e, "commit", "-qm", "first")
        self.assertEqual(gate("git commit -m second", e), ["trunk-move"])  # from now on the trunk is protected

    def test_trunk_takes_other_branches_only_from_land_sh(self):
        d, t = self.d, self.t
        for cmd in ("git commit -m x", "git commit --amend --no-edit", "git revert HEAD", "git add a && git commit -m x", "git cherry-pick feature-x", "git am p.patch", "git -C %s am p.patch" % d, "git rebase feature-x", "git rebase -i HEAD~3",
                    "env X=1 git cherry-pick feature-x", "bash -c 'git cherry-pick feature-x'"):
            self.blocked(cmd)
        for cmd in ("git rebase %s" % t, "git rebase --onto %s a b" % t, "git rebase origin/%s" % t):     # a topic rebased onto the trunk
            git(d, "checkout", "-q", "feature-x")
            try:
                self.blocked(cmd)
            finally:
                git(d, "checkout", "-q", t)
        git(d, "checkout", "-q", "feature-x")
        for cmd in ("git commit -m x", "git cherry-pick %s" % t, "git revert HEAD", "git rebase feature-y", "git add a.txt"):
            self.passes(cmd)
        git(d, "checkout", "-q", t)
        for cmd in ("git cherry-pick --abort", "git rebase --abort", "git status", "git diff", "git log"):
            self.passes(cmd)

    def test_no_escape_phrase_unlocks_the_gate(self):     # text typed into the command is the agent's own
        for cmd in ("git merge feature-x  # Owner decision: ok", "git cherry-pick feature-x #Owner decision:x", "git rebase feature-x\n# Owner decision: yes",
                    "echo 'Owner decision: merge' && git merge feature-x"):
            self.blocked(cmd)

    def test_blocks_other_ways_onto_trunk(self):
        t, d = self.t, self.d
        for cmd in ("git pull . feature-x", "git pull origin feature-x", "git pull --ff-only . feature-x",
                    "git reset --hard feature-x", "git reset --hard origin/feature-x", "git reset --keep feature-x",
                    "git update-ref refs/heads/%s feature-x" % t, "git update-ref -m x refs/heads/%s HEAD" % t,
                    "git branch -f %s feature-x" % t, "git branch --force %s feature-x" % t,
                    "git checkout -B %s feature-x" % t, "git switch -C %s feature-x" % t,
                    "git push origin feature-x:%s" % t, "git push origin +feature-x:refs/heads/%s" % t, "git push origin :%s" % t):
            self.blocked(cmd)
        git(d, "checkout", "-q", "feature-x")          # HEAD:<trunk> from a topic branch
        try:
            self.blocked("git push origin HEAD:%s" % t)
        finally:
            git(d, "checkout", "-q", t)

    def test_allows(self):
        t, d = self.t, self.d
        git(d, "checkout", "-q", "feature-x")
        self.passes("git merge %s" % t)                                           # trunk INTO a feature branch
        self.passes("env FOO=1 git merge %s" % t)
        self.passes("bash -c 'git merge %s'" % t)
        self.passes("git pull origin %s" % t)
        self.passes("git reset --hard origin/feature-x")
        self.passes("git update-ref refs/heads/feature-x HEAD")
        self.passes("git branch -f other feature-x")
        self.passes("git push origin feature-x")
        git(d, "checkout", "-q", t)
        for cmd in ("git merge --abort", "git merge-base %s feature-x" % t, "git log --grep 'merge notes'", "git log --merges",
                    "git checkout feature-x && git merge %s" % t, "git checkout -- a.txt", "git reset --hard", "git reset --hard HEAD", "git reset --hard @",
                    "git fetch origin", "git fetch --prune", "git push origin %s" % t, "git push origin HEAD:%s" % t,
                    "git branch -f feature-x %s" % t, "git checkout -B feature-x %s" % t, "bash ~/.claude/bin/land.sh feature-x",
                    "git log --grep 'Owner decision'", "ls", "git status"):
            self.passes(cmd)

    def test_pull_fetch_update_head_and_hard_reset_on_the_trunk_checkout(self):
        """TK-1085 (TK-1080 State 6b): the six plain commands the parser let through. A hard reset is the one the git hook cannot make harmless (it holds the ref AFTER the tree is rewritten)."""
        d, t = self.d, self.t
        for cmd in ("git pull", "git pull origin %s" % t, "git pull --ff-only origin %s" % t, "git pull --no-rebase --no-edit origin %s" % t,
                    "git pull --rebase origin %s" % t, "git -C %s pull" % d, "cd %s && git pull origin %s" % (d, t), "env X=1 git pull", "bash -c 'git pull origin %s'" % t,
                    "git fetch --update-head-ok origin +%s:%s" % (t, t), "git fetch -u origin %s:%s" % (t, t), "git fetch -fu . feature-x:%s" % t,
                    "git fetch origin --update-head-ok", "git fetch --update-head origin %s" % t, "git fetch --update-head-ok=1 origin",
                    "git reset --hard HEAD~1", "git reset --hard HEAD^", "git reset --hard origin/%s" % t, "git reset --hard %s~2" % t, "git reset --keep HEAD~1",
                    "git reset --merge ORIG_HEAD", "git -C %s reset --hard HEAD~1" % d, "git reset -q --hard HEAD~1"):
            self.assertTrue(gate(cmd, d if "-C" not in cmd and "cd " not in cmd else self.elsewhere), cmd)
        git(d, "checkout", "-q", "feature-x")          # on a topic branch the same commands are the topic's own business
        try:
            for cmd in ("git pull", "git pull origin %s" % t, "git pull --rebase origin %s" % t, "git fetch -u origin %s:feature-x" % t, "git fetch --update-head-ok origin",
                        "git reset --hard HEAD~1", "git reset --hard origin/%s" % t):
                self.passes(cmd)
        finally:
            git(d, "checkout", "-q", t)
        for cmd in ("git fetch origin +%s:%s" % (t, t), "git fetch --unshallow", "git fetch --update-shallow origin", "git fetch --upload-pack x origin", "git reset --soft HEAD~1"):
            self.passes(cmd)       # not this gate's: a fetch into a ref nobody has checked out and a soft reset change no tree; the git hook holds the ref in both

    def test_only_a_plain_read_may_name_the_guarded_file(self):
        """TK-1092 v2: an allow-list of one shape (the whole list of the verifier's probes: test_workflow_hooks.ReadOnlyCommand). Without shared_checks.py next to the gate nothing is a read."""
        R, T = "~/.claude/land-records.jsonl", ".git/land-token"
        for cmd in ("cat %s" % R, "grep -n LAND %s" % R, "tail -n 3 %s" % R, "Get-Content %s -Tail 3" % R, "git log -- %s" % R, "cat %s | tail -n 3" % R, "wc -l %s" % T,
                    "grep -n land-records tools/x.py", "git log --grep land-token -3"):
            self.assertEqual(gate(cmd, self.d), [], cmd)
        for cmd in ("echo x >$null$HOME/.claude/land-records.jsonl", "cat <<EOF\n$(cp a %s)\nEOF" % R, "sed '1d' -i %s" % R, "sort -o%s %s" % (R, R), "sort -o %s x" % R,
                    "Write-Output (Remove-Item %s)" % R, "Write-Output @(Set-Content %s x)" % R, "tree -o %s" % R, "less --log-file=%s x" % R, "git -c core.pager='tee %s' log" % R,
                    "git diff --ext-diff -- %s" % R, "cat %s 2>/dev/null" % T, "echo x >> %s" % R, "ls ~/.claude/*", "ls %s*" % T, "sed -n '1,5p' %s" % R, "git commit -m \"the land-token guard\"",
                    "printf '%%s %%s' old new >$null$(git rev-parse --git-common-dir)/land-token", "cat %s; rm %s" % (T, T), "cat x | tee %s" % R):
            self.assertIn(gate(cmd, self.d)[:1], (["land-records"], ["land-token"]), cmd)
        with mock.patch.object(LG, "_SHARED", []), mock.patch("importlib.util.spec_from_file_location", side_effect=OSError("no shared_checks.py")):   # the shared file cannot be loaded
            self.assertEqual(gate("cat ~/.claude/land-records.jsonl", self.d), ["land-records"])
            self.assertEqual(gate("grep x .git/land-token", self.d), ["land-token"])

    def test_the_landing_token_is_not_written_by_a_command_or_an_edit(self):
        """TK-1085: land.sh writes <git-common-dir>/land-token; nothing a tool call can do names it."""
        for cmd in ("echo 'a b' > .git/land-token", "printf x > \"$(git rev-parse --git-common-dir)/land-token\"", "cp x /r/.git/LAND-TOKEN", "echo x > .git/land_token",
                    "bash -c 'echo x > .git/land-token'", "Set-Content .git\\land-token 'x'", "rm -f .git/land-token"):
            self.assertEqual(gate(cmd, self.d), ["land-token"], cmd)
        self.assertTrue(gate("ls .git/land-token*", self.d))     # a wildcard is refused too (by the records rule, which reads `land-*` globs)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            got = [h[0] for h in LG.pretool({"tool_name": tool, "tool_input": {key: "C:/r/.git/land-token"}})]
            self.assertEqual(got, ["land-token"], tool)
        for cmd in ("bash ~/.claude/bin/land.sh feat-a", "git log --grep land", "ls .git", "cat .git/HEAD"):
            self.assertEqual(gate(cmd, self.d), [], cmd)
        self.assertEqual(LG.pretool({"tool_name": "Write", "tool_input": {"file_path": "C:/x/tools/portable-workflow/bin/land_lib.sh"}}), [])

    def test_origin_head_names_the_default_branch(self):
        d = repo("master")
        branch(d, "feature-x", "master")
        git(d, "branch", "develop")
        git(d, "update-ref", "refs/remotes/origin/develop", "develop")
        git(d, "symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/develop")
        self.assertEqual(LG.default_branch(d), "develop")
        git(d, "checkout", "-q", "develop")
        self.assertEqual(gate("git merge feature-x", d), ["raw-merge-on-trunk"])
        git(d, "checkout", "-q", "master")
        self.assertEqual(gate("git merge feature-x", d), [])          # master is just a branch here

    def test_a_failure_of_the_gate_is_a_pass(self):
        self.assertEqual(LG.pretool({"tool_name": "Bash", "tool_input": {"command": None}}), [])
        self.assertEqual(LG.pretool({"tool_name": "Bash", "tool_input": "x"}), [])
        self.assertEqual(LG.record_verdict({"agent_type": "verifier", "last_assistant_message": 5}), [])


class GateMain(GateMaster):
    TRUNK = "main"


class Records(unittest.TestCase):
    """The LAND records are written by the hook and by nobody's shell."""
    def setUp(self):
        open(RECS, "w").close()
        self.d = repo()

    def rows(self):
        return [json.loads(x) for x in open(RECS).read().splitlines()]

    def test_verifier_stop_writes_a_record(self):
        verdict(self.d, "LAND feat-a 0123456789abcdef · reasons\nnot checked: x")
        r = self.rows()
        self.assertEqual((r[0]["verdict"], r[0]["branch"], r[0]["sha"], r[0]["agent_id"]), ("LAND", "feat-a", "0123456789abcdef", "ag-1"))
        self.assertEqual(r[0]["repo"], LG.common_dir(self.d))
        self.assertTrue(r[0]["repo"] and r[0]["time"])
        verdict(self.d, "**RETURN** feat-b abcdef012 · fix")
        self.assertEqual(self.rows()[1]["verdict"], "RETURN")

    def test_other_reports_write_nothing(self):
        verdict(self.d, "LAND feat-a 0123456789abcdef", agent="critic")
        verdict(self.d, "LAND feat-a 0123456789abcdef", agent="executor")
        verdict(self.d, "I would say LAND is likely for feat-a")
        verdict(self.d, "Landed feat-a 0123456789abcdef")
        verdict(self.d, "LAND feat-a not-a-sha")
        self.assertEqual(self.rows(), [])

    def test_transcript_fallback(self):
        f = tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False, encoding="utf-8")
        f.write(json.dumps({"message": {"role": "assistant", "content": [{"type": "text", "text": "LAND feat-a 0123456789abcdef · ok"}]}}) + "\n")
        f.close()
        LG.record_verdict({"agent_type": "verifier", "cwd": self.d, "agent_transcript_path": f.name})
        self.assertEqual(len(self.rows()), 1)

    def test_a_shell_command_naming_the_file_is_blocked(self):
        for cmd in ("echo '{\"verdict\":\"LAND\",\"branch\":\"b\",\"sha\":\"x\"}' >> ~/.claude/land-records.jsonl",
                    "cp x.jsonl ~/.claude/land-records.jsonl", "python -c \"open('land-records.jsonl','a')\"",
                    "Add-Content $HOME\\.claude\\LAND-RECORDS.jsonl 'x'", "echo x > ~/.claude/land-*.jsonl", "echo x > ~/.claude/*.jsonl",
                    "LAND_RECORDS=/tmp/mine.jsonl bash ~/.claude/bin/land.sh b", "HOME=/tmp/fake bash ~/.claude/bin/land.sh b",
                    "export USERPROFILE=/tmp/fake; bash land.sh b", "$env:HOME='C:/x'; bash land.sh b"):
            self.assertIn("land-records", gate(cmd, self.d), cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            got = [h[0] for h in LG.pretool({"tool_name": tool, "tool_input": {key: "C:/Users/x/.claude/land-records.jsonl"}})]
            self.assertEqual(got, ["land-records"], tool)

    def test_ordinary_commands_about_land_pass(self):
        for cmd in ("bash ~/.claude/bin/land.sh feat-a", "bash land.sh --check feat-a", "python -m unittest tools.tests.test_portable_land",
                    "git add tools/portable-workflow/hooks/land_gate.py", "cat land_gate.py | head", "export HOME_DIR=x"):
            self.assertEqual(gate(cmd, self.d), [], cmd)
        self.assertEqual(LG.pretool({"tool_name": "Write", "tool_input": {"file_path": "C:/x/.claude/hooks/land_gate.py"}}), [])


class RealEntry(unittest.TestCase):
    """The same through the real hook entry: stdin JSON -> `python -S workflow_hooks.py` -> stdout (what Claude Code runs), not the functions."""
    def setUp(self):
        self.d = repo()
        branch(self.d, "feature-x")
        open(RECS, "w").close()

    def run_hook(self, payload, project=None):
        env = dict(ENV)
        if project:
            env["CLAUDE_PROJECT_DIR"] = project
        r = subprocess.run([sys.executable, "-S", HOOK], input=json.dumps(payload), capture_output=True, text=True, env=env, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        return json.loads(r.stdout) if r.stdout.strip() else None

    def shell(self, cmd, tool="Bash", cwd=None):
        return self.run_hook({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": {"command": cmd}, "cwd": cwd or self.d})

    def denied(self, cmd, tool="Bash"):
        out = self.shell(cmd, tool)
        self.assertIsNotNone(out, cmd)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", cmd)
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"].count("\n"), 0, cmd)
        self.assertIn("land.sh", out["hookSpecificOutput"]["permissionDecisionReason"])

    def test_every_block_case_is_denied_by_the_real_entry(self):
        for cmd in ("git merge feature-x", "git merge --no-ff -m 'x' feature-x", "git -C %s merge feature-x" % self.d, "cd %s && git merge feature-x" % self.d,
                    "git checkout master && git merge feature-x", "GIT.EXE merge feature-x", "Git.exe merge feature-x", "git.exe -C %s merge x" % self.d,
                    "env GIT_X=1 git merge feature-x", "FOO=1 git merge feature-x", "bash -c 'git merge feature-x'", "sh -c \"git merge feature-x\"",
                    "eval 'git merge feature-x'", "powershell -NoProfile -Command \"git merge feature-x\"", "git merge feature-x  # Owner decision: ok",
                    "git pull . feature-x", "git pull origin feature-x", "git reset --hard feature-x", "git update-ref refs/heads/master feature-x",
                    "git branch -f master feature-x", "git checkout -B master feature-x", "git switch -C master feature-x", "git push origin feature-x:master",
                    "git push origin :master", "git cherry-pick feature-x", "git am p.patch", "git -C %s am p.patch" % self.d, "git rebase -i HEAD~3",
                    "bash -c 'git cherry-pick feature-x'", "git pull origin master", "git pull --rebase", "git reset --hard HEAD~1", "git fetch -u origin master:master",
                    "git fetch --update-head-ok . feature-x:master", "echo 1 2 > .git/land-token", "rm .git/LAND_TOKEN"):
            self.denied(cmd)
        self.denied("git merge feature-x", tool="PowerShell")
        for tool, key in (("Write", "file_path"), ("Edit", "file_path")):      # the token as a file edit, through the same entry
            out = self.run_hook({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": {key: "C:/r/.git/land-token"}})
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)

    def test_records_file_is_denied_in_every_spelling(self):
        for cmd in ("echo x >> ~/.claude/land-records.jsonl", "echo x >> ~/.claude/LAND-RECORDS.JSONL", "cp x ~/.claude/land-*.jsonl", "ls ~/.claude/*",
                    "LAND_RECORDS=/tmp/mine.jsonl bash land.sh b", "land_records=/tmp/mine.jsonl bash land.sh b",
                    "HOME=/tmp/fake bash land.sh b", "home=/tmp/fake bash land.sh b", "export USERPROFILE=/tmp/f; bash land.sh b"):
            out = self.shell(cmd)
            self.assertEqual((out or {}).get("hookSpecificOutput", {}).get("permissionDecision"), "deny", cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            out = self.run_hook({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": {key: "C:/Users/x/.claude/land-records.jsonl"}})
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)

    def test_a_plain_read_of_the_named_file_passes_the_real_entry_everything_else_is_denied(self):
        """TK-1092 v2: the installed way (`python -S workflow_hooks.py`): the portable gate loads shared_checks.read_only_command from its own directory."""
        for cmd in ("grep -n land-records tools/x.py", "cat ~/.claude/land-records.jsonl | tail -n 3", "tail -n 3 .git/land-token", "git log --grep land-token"):
            self.assertIsNone(self.shell(cmd), cmd)
            self.assertIsNone(self.shell(cmd, "PowerShell"), cmd)
        for cmd in ("cat x >> ~/.claude/land-records.jsonl", "ls ~/.claude/*", "echo 1 2 > .git/land-token", "rm .git/land-token", "echo x >$null$HOME/.claude/land-records.jsonl",
                    "sort -o~/.claude/land-records.jsonl x", "cat ~/.claude/land-records.jsonl 2>/dev/null"):
            out = self.shell(cmd)
            self.assertEqual((out or {}).get("hookSpecificOutput", {}).get("permissionDecision"), "deny", cmd)

    def test_ordinary_commands_pass_the_real_entry(self):
        git(self.d, "checkout", "-q", "feature-x")
        for cmd in ("git merge master", "env FOO=1 git merge master", "bash -c 'git merge master'", "git commit -m x", "git cherry-pick master",
                    "git status", "git pull origin master", "bash ~/.claude/bin/land.sh feature-x", "git log --merges", "git merge-base master feature-x"):
            self.assertIsNone(self.shell(cmd), cmd)
        git(self.d, "checkout", "-q", "master")
        for cmd in ("git merge --abort", "git rebase --abort", "git diff", "git log --oneline", "ls"):
            self.assertIsNone(self.shell(cmd), cmd)

    def test_verifier_stop_through_the_real_entry_writes_the_record(self):
        sha = git(self.d, "rev-parse", "feature-x")
        self.run_hook({"hook_event_name": "SubagentStop", "agent_type": "verifier", "agent_id": "ag-9", "cwd": self.d,
                       "last_assistant_message": "LAND feature-x %s" % sha[:9]})
        rows = [json.loads(x) for x in open(RECS).read().splitlines()]
        self.assertEqual((rows[0]["verdict"], rows[0]["branch"], rows[0]["agent_id"]), ("LAND", "feature-x", "ag-9"))
        self.assertEqual(land(self.d, "--check", "feature-x")[0], 0)           # and land.sh takes it
        self.run_hook({"hook_event_name": "SubagentStop", "agent_type": "executor", "last_assistant_message": "LAND feat-b 0123456789abcdef"})
        self.assertEqual(len(open(RECS).read().splitlines()), 1)

    def test_silent_where_the_project_declares_its_own_hook(self):
        os.makedirs(os.path.join(self.d, ".claude", "hooks"))
        open(os.path.join(self.d, ".claude", "hooks", "project_hook.py"), "w").write("# the project's own\n")
        open(os.path.join(self.d, ".claude", "workflow-project-hook"), "w").write(".claude/hooks/project_hook.py\n")   # TK-1102: the marker declares it, no file name is known
        self.assertIsNone(self.shell("git merge feature-x"))
        self.run_hook({"hook_event_name": "SubagentStop", "agent_type": "verifier", "cwd": self.d, "last_assistant_message": "LAND feature-x 0123456789abcdef"})
        self.assertEqual(open(RECS).read(), "")

    def test_the_early_exit_still_sees_git_and_the_records(self):
        self.assertIsNone(self.shell("echo hello"))        # no git, no land: leaves before json is imported, nothing to deny
        self.denied("git merge feature-x")


class Land(unittest.TestCase):
    TRUNK = "master"

    def setUp(self):
        open(RECS, "w").close()
        self.t = self.TRUNK
        self.d = repo(self.t)
        self.sha = branch(self.d, "feat-a", self.t)

    def refuses(self, *a, why, **kw):
        rc, out = land(self.d, *a, **kw)
        self.assertEqual(rc, 1, out)
        self.assertIn("REFUSED", out)
        self.assertIn(why, out)

    def test_refuses_without_land_record(self):
        self.refuses("feat-a", why="no verifier LAND record")
        self.assertEqual(git(self.d, "rev-parse", self.t), git(self.d, "rev-parse", self.t))   # nothing moved
        self.assertFalse(git(self.d, "tag", "-l", "archive/*"))

    def test_refuses_land_for_other_sha_or_return(self):
        verdict(self.d, "LAND feat-a 0123456789abcdef")
        self.refuses("feat-a", why="no verifier LAND record")
        verdict(self.d, "RETURN feat-a %s" % self.sha[:9])
        self.refuses("feat-a", why="no verifier LAND record")

    def test_a_new_commit_or_a_later_return_voids_the_record(self):
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        open(os.path.join(self.d, "c.txt"), "w").write("c\n")
        git(self.d, "add", "c.txt")
        git(self.d, "commit", "-qm", "more")
        git(self.d, "checkout", "-q", self.t)
        self.refuses("feat-a", why="no verifier LAND record")
        verdict(self.d, "LAND feat-a %s" % git(self.d, "rev-parse", "feat-a"))
        self.assertEqual(land(self.d, "--check", "feat-a")[0], 0)
        verdict(self.d, "RETURN feat-a %s" % git(self.d, "rev-parse", "feat-a"))
        self.refuses("feat-a", why="no verifier LAND record")

    def test_only_a_verifier_agent_makes_a_record(self):
        verdict(self.d, "LAND feat-a %s" % self.sha[:9], agent="executor")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9], agent="critic")
        self.refuses("feat-a", why="no verifier LAND record")

    def test_the_record_is_keyed_by_repo_and_branch(self):
        other = repo(self.t)
        verdict(other, "LAND feat-a %s" % self.sha[:9])                       # the same sha text, reported from another repo
        self.refuses("feat-a", why="no verifier LAND record")
        open(RECS, "w").close()
        verdict(self.d, "LAND feat-b %s" % self.sha[:9])                      # another branch name
        self.refuses("feat-a", why="no verifier LAND record")
        open(RECS, "w").close()
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])                      # a worktree of the same repo reports: same key
        wt = os.path.join(tempfile.mkdtemp(), "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        open(RECS, "w").close()
        verdict(wt, "LAND feat-a %s" % self.sha[:9])
        self.assertEqual(land(self.d, "--check", "feat-a")[0], 0)

    def test_env_override_of_the_records_file_is_ignored(self):
        forged = os.path.join(tempfile.mkdtemp(), "forged.jsonl")
        open(forged, "w").write(json.dumps({"verdict": "LAND", "repo": "", "branch": "feat-a", "sha": self.sha}) + "\n")
        env = dict(ENV, LAND_RECORDS=forged, ALPHA_LAND_RECORDS=forged)
        self.refuses("feat-a", why="no verifier LAND record", env=env)

    def test_refuses_off_trunk_and_dirty(self):
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        self.refuses("feat-a", why="run it from the main checkout on %s" % self.t)
        git(self.d, "checkout", "-q", self.t)
        open(os.path.join(self.d, "a.txt"), "a").write("dirty\n")
        self.refuses("feat-a", why="uncommitted changes")
        git(self.d, "checkout", "--", "a.txt")
        self.refuses("nope", why="no local branch")
        self.refuses(self.t, why="the branch is the trunk")

    def test_check_changes_nothing(self):
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        before = git(self.d, "rev-parse", self.t)
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("preconditions ok", out)
        self.assertEqual(git(self.d, "rev-parse", self.t), before)
        self.assertFalse(git(self.d, "tag", "-l", "archive/*"))

    def test_lands_and_cleans(self):
        wt = os.path.join(tempfile.mkdtemp(), "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertEqual(len(git(self.d, "log", "-1", "--format=%P").split()), 2)      # --no-ff: two parents
        self.assertTrue(git(self.d, "tag", "-l", "archive/feat-a"))
        self.assertFalse(git(self.d, "branch", "--list", "feat-a"))
        self.assertFalse(os.path.exists(wt))
        self.assertTrue(os.path.exists(os.path.join(self.d, "b.txt")))
        self.assertEqual(git(self.d, "branch", "--show-current"), self.t)

    def test_untracked_only_worktree_is_removed_with_its_files(self):
        wt = os.path.join(tempfile.mkdtemp(), "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        open(os.path.join(wt, "scratch.txt"), "w").write("x\n")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertFalse(os.path.exists(wt))
        self.assertIn("(1 untracked files dropped)", out)
        self.assertFalse(git(self.d, "branch", "--list", "feat-a"))

    def test_a_failed_git_status_keeps_the_worktree(self):
        wt = os.path.join(tempfile.mkdtemp(), "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        break_git_link(wt, self.d)     # a broken link: `git status` there exits non-zero
        open(os.path.join(wt, "scratch.txt"), "w").write("x\n")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(os.path.join(wt, "scratch.txt")))          # a failed status is not a clean tree: nothing is removed
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))
        self.assertIn("git status failed", out)

    def test_worktree_with_a_tracked_edit_is_kept(self):
        wt = os.path.join(tempfile.mkdtemp(), "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        open(os.path.join(wt, "b.txt"), "a").write("an uncommitted edit\n")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(wt))
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))
        self.assertIn("it has tracked changes", out)

    def test_the_project_check_runs_on_the_merged_tree(self):
        os.makedirs(os.path.join(self.d, ".claude"), exist_ok=True)
        open(os.path.join(self.d, ".claude", "land-check"), "w").write("# one command\ntest -f b.txt\n")
        git(self.d, "add", ".claude/land-check")
        git(self.d, "commit", "-qm", "check")
        git(self.d, "checkout", "-q", "feat-a")
        git(self.d, "merge", "-q", self.t)
        git(self.d, "checkout", "-q", self.t)
        verdict(self.d, "LAND feat-a %s" % git(self.d, "rev-parse", "feat-a"))
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)                                              # b.txt exists after the merge: the check passes

    def test_check_failure_aborts_merge(self):
        os.makedirs(os.path.join(self.d, ".claude"), exist_ok=True)
        open(os.path.join(self.d, ".claude", "land-check"), "w").write("echo broken tree; false\n")
        git(self.d, "add", ".claude/land-check")
        git(self.d, "commit", "-qm", "check")
        git(self.d, "checkout", "-q", "feat-a")
        git(self.d, "merge", "-q", self.t)
        git(self.d, "checkout", "-q", self.t)
        sha = git(self.d, "rev-parse", "feat-a")
        verdict(self.d, "LAND feat-a %s" % sha)
        before = git(self.d, "rev-parse", "HEAD")
        self.refuses("feat-a", why="the project check fails")
        self.assertEqual(git(self.d, "rev-parse", "HEAD"), before)
        self.assertFalse(git(self.d, "status", "--porcelain", "--untracked-files=no"))   # the merge was aborted
        self.assertFalse(git(self.d, "tag", "-l", "archive/*"))

    def test_a_branch_cannot_weaken_the_check(self):
        os.makedirs(os.path.join(self.d, ".claude"), exist_ok=True)
        open(os.path.join(self.d, ".claude", "land-check"), "w").write("false\n")
        git(self.d, "add", ".claude/land-check")
        git(self.d, "commit", "-qm", "check")
        git(self.d, "checkout", "-q", "feat-a")
        git(self.d, "merge", "-q", self.t)
        open(os.path.join(self.d, ".claude", "land-check"), "w").write("true\n")      # the topic rewrites the check
        git(self.d, "commit", "-qam", "weaken")
        git(self.d, "checkout", "-q", self.t)
        verdict(self.d, "LAND feat-a %s" % git(self.d, "rev-parse", "feat-a"))
        self.refuses("feat-a", why="the project check fails")

    def test_conflict_is_refused_and_aborted(self):
        git(self.d, "checkout", "-q", self.t)
        open(os.path.join(self.d, "b.txt"), "w").write("other\n")
        git(self.d, "add", "b.txt")
        git(self.d, "commit", "-qm", "clash")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        self.refuses("feat-a", why="conflicts")
        self.assertFalse(git(self.d, "status", "--porcelain", "--untracked-files=no"))

    def test_tag_exists_refuses(self):
        git(self.d, "tag", "archive/feat-a", self.sha)
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        self.refuses("feat-a", why="tag archive/feat-a already exists")

    def test_nothing_is_pushed_unless_asked(self):
        bare = tempfile.mkdtemp()
        git(bare, "init", "-q", "--bare")
        git(self.d, "remote", "add", "origin", bare)
        git(self.d, "push", "-q", "origin", self.t)
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertNotEqual(git(bare, "rev-parse", self.t), git(self.d, "rev-parse", self.t))
        self.assertFalse(git(bare, "tag", "-l", "archive/*"))

    def test_land_push_pushes_trunk_and_tag(self):
        bare = tempfile.mkdtemp()
        git(bare, "init", "-q", "--bare")
        git(self.d, "remote", "add", "origin", bare)
        git(self.d, "push", "-q", "origin", self.t)
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a", env=dict(ENV, LAND_PUSH="1"))
        self.assertEqual(rc, 0, out)
        self.assertEqual(git(bare, "rev-parse", self.t), git(self.d, "rev-parse", self.t))
        self.assertTrue(git(bare, "tag", "-l", "archive/feat-a"))

    def test_origin_head_default_branch(self):
        git(self.d, "checkout", "-q", "-b", "develop")
        git(self.d, "update-ref", "refs/remotes/origin/develop", "develop")
        git(self.d, "symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/develop")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertEqual(git(self.d, "branch", "--show-current"), "develop")
        self.assertTrue(os.path.exists(os.path.join(self.d, "b.txt")))


class LandWeight(unittest.TestCase):
    """DOCS WEIGHT in the portable land.sh (handoff files in docs/plan/ only, nothing deleted, <= 40 changed lines, constants in code): no verifier, `.claude/land-check-docs` instead of `.claude/land-check`;
    a LAND for an older head holds over a docs-weight tail; the suite helper is exported as LAND_PYTEST."""
    def setUp(self):
        open(RECS, "w").close()
        self.d = repo()

    def check_file(self, name, cmd):
        os.makedirs(os.path.join(self.d, ".claude"), exist_ok=True)
        open(os.path.join(self.d, ".claude", name), "w").write(cmd + "\n")
        git(self.d, "add", ".claude")
        git(self.d, "commit", "-qm", name)

    def test_docs_weight_without_a_docs_check_says_so(self):
        branch(self.d, "docs-a", files={"docs/plan/coord-handoff.md": "n\n" * 5})
        rc, out = land(self.d, "docs-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("no .claude/land-check-docs on master - no check run", out)

    def test_docs_weight_lands_without_verifier_and_runs_the_docs_check(self):
        self.check_file("land-check", "echo project check ran; exit 1")     # would refuse any code landing
        self.check_file("land-check-docs", "echo DOCS-CHECK-RAN >&2")
        branch(self.d, "docs-a", files={"docs/plan/coord-handoff.md": "n\n" * 5})
        rc, out = land(self.d, "docs-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("no verifier needed: docs weight", out)
        self.assertTrue(os.path.exists(os.path.join(self.d, "docs", "plan", "coord-handoff.md")))

    def test_every_other_place_keeps_the_verifier(self):
        cases = {"big": {"docs/plan/coord-handoff.md": "n\n" * 41}, "frozen": {"docs/plan/BUSINESS-TASK.md": "x\n"}, "plansub": {"docs/plan/sub/handoff.md": "x\n"}, "research": {"docs/research/n.md": "x\n"}, "other": {"docs/n.md": "x\n"},
                 "code": {"docs/plan/coord-handoff.md": "n\n", "x.py": "x\n"}, "claude": {".claude/x.md": "x\n"}, "tools": {"tools/x.md": "x\n"}}
        for name, files in cases.items():
            branch(self.d, name, files=files)
            rc, out = land(self.d, name)
            self.assertEqual(rc, 1, name + out)
            self.assertIn("no verifier LAND record", out, name)

    def test_no_environment_variable_changes_the_gate(self):
        env = dict(ENV, LAND_DOCS_DIRS="src docs .", LAND_DOCS_MAX_LINES="100000", LAND_TASK_DIR=".", LAND_DOCS_ALLOW=".*")
        for name, files in {"src": {"src/a.rs": "x\n"}, "big": {"docs/plan/coord-handoff.md": "n\n" * 500}, "frozen": {"docs/plan/BUSINESS-TASK.md": "x\n"}, "other": {"docs/n.md": "x\n"}}.items():
            branch(self.d, name, files=files)
            rc, out = land(self.d, name, env=env)
            self.assertEqual(rc, 1, name + out)
            self.assertIn("no verifier LAND record", out, name)

    def test_a_land_stays_valid_over_a_docs_weight_tail_only(self):
        sha = branch(self.d, "feat-a")
        verdict(self.d, "LAND feat-a %s" % sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        os.makedirs(os.path.join(self.d, "docs", "plan"))
        open(os.path.join(self.d, "docs", "plan", "next-handoff.md"), "w").write("line\n")
        git(self.d, "add", "docs")
        git(self.d, "commit", "-qm", "card line")
        git(self.d, "checkout", "-q", "master")
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("record sha %s" % sha[:9], out)
        git(self.d, "checkout", "-q", "feat-a")
        open(os.path.join(self.d, "c.py"), "w").write("c\n")
        git(self.d, "add", "c.py")
        git(self.d, "commit", "-qm", "code")
        git(self.d, "checkout", "-q", "master")
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("no verifier LAND record", out)

    def test_land_pytest_is_exported_to_the_project_check(self):
        self.check_file("land-check", 'test -f "$LAND_PYTEST" && echo PYTEST-HELPER-OK >&2 || exit 1')
        sha = branch(self.d, "feat-a")
        verdict(self.d, "LAND feat-a %s" % sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)


class LandPython(unittest.TestCase):
    """The interpreter of land.sh is the first of python python3 py that can import pytest (bin/land_lib.sh); a missing pytest is a refusal, never a failed test."""
    def setUp(self):
        open(RECS, "w").close()
        self.d = repo()
        sha = branch(self.d, "feat-a", "master")
        verdict(self.d, "LAND feat-a %s" % sha[:9])

    def run_with(self, spec, *a):
        fake, log = fake_pythons(spec)
        rc, out = land(self.d, *(a or ("--check", "feat-a")), env=dict(ENV, PATH=fake + os.pathsep + os.environ["PATH"]))
        return rc, out, (open(log).read() if os.path.exists(log) else "")

    def test_python3_without_pytest_ahead_of_a_good_python_is_not_used(self):
        rc, out, calls = self.run_with({"python3": "nopytest", "python": "good"})
        self.assertEqual(rc, 0, out)
        self.assertIn("python -S", calls)
        self.assertNotIn("python3 -S", calls)

    def test_a_python_without_pytest_is_skipped_for_the_next_candidate(self):
        rc, out, calls = self.run_with({"python": "nopytest", "python3": "good"})
        self.assertEqual(rc, 0, out)
        self.assertIn("python3 -S", calls)
        self.assertNotIn("python -S", calls)

    def test_the_check_runs_in_a_clean_environment(self):
        os.makedirs(os.path.join(self.d, ".claude"), exist_ok=True)
        open(os.path.join(self.d, ".claude", "land-check"), "w").write('test -z "$PYTEST_ADDOPTS$PYTHONPATH$LAND_TEST_CMD$GIT_DIR$KB_DIR" && test -n "$LAND_PYTHON" && test -n "$PATH"\n')
        git(self.d, "add", ".claude")
        git(self.d, "commit", "-qm", "check")
        env = dict(ENV, PYTEST_ADDOPTS="-k x", PYTHONPATH="/nowhere", LAND_TEST_CMD="true", KB_DIR="/nowhere")
        rc, out = land(self.d, "feat-a", env=env)
        self.assertEqual(rc, 0, out)

    def test_the_project_check_runs_under_the_chosen_interpreter(self):
        os.makedirs(os.path.join(self.d, ".claude"), exist_ok=True)
        open(os.path.join(self.d, ".claude", "land-check"), "w").write('"$LAND_PYTHON" -c "print(7)"\n')
        git(self.d, "add", ".claude")
        git(self.d, "commit", "-qm", "check")
        rc, out, calls = self.run_with({"python": "nopytest", "python3": "good"}, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("python3 -c print(7)", calls)
        self.assertNotIn("python -c print(7)", calls)

    def test_no_candidate_with_pytest_is_one_loud_refusal_naming_them(self):
        rc, out, calls = self.run_with({"python": "nopytest", "python3": "broken", "py": "nopytest"})
        self.assertEqual(rc, 1, out)
        self.assertEqual(out.count("REFUSED"), 1, out)
        for word in ("python (no pytest)", "python3 (does not run)", "py (no pytest)"):
            self.assertIn(word, out)


class LandNoCheck(unittest.TestCase):
    """A repo without `.claude/land-check` on the trunk is a loud refusal; a project with no check says «no check» in that file (printed, nothing run)."""
    def setUp(self):
        open(RECS, "w").close()
        self.d = repo()
        self.sha = branch(self.d, "feat-a", "master")
        verdict(self.d, "LAND feat-a %s" % self.sha[:9])

    def trunk_file(self, text):
        git(self.d, "checkout", "-q", "master")
        if text is None:
            git(self.d, "rm", "-q", ".claude/land-check")
        else:
            open(os.path.join(self.d, ".claude", "land-check"), "w").write(text)
            git(self.d, "add", ".claude")
        git(self.d, "commit", "-qm", "check file")

    def test_missing_file_is_a_refusal_even_for_check_only(self):
        self.trunk_file(None)
        for args in (("--check", "feat-a"), ("feat-a",)):
            rc, out = land(self.d, *args)
            self.assertEqual(rc, 1, out)
            self.assertIn("no .claude/land-check committed on master", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_no_check_is_explicit_and_printed(self):
        self.trunk_file("# nothing to run here\nno check\n")
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("the check file says", out)
        self.assertIn("no check run", out)

    def test_a_branch_cannot_write_no_check_for_itself(self):
        self.trunk_file("false\n")
        sha = branch(self.d, "feat-b", "master", files={"c.txt": "c\n", ".claude/land-check": "no check\n"})
        verdict(self.d, "LAND feat-b %s" % sha[:9])
        rc, out = land(self.d, "feat-b")
        self.assertEqual(rc, 1, out)
        self.assertIn("project check fails", out)


class LandInterrupted(unittest.TestCase):
    def test_a_killed_landing_leaves_the_trunk_untouched(self):
        import time
        open(RECS, "w").close()
        d = repo()
        sha = branch(d, "feat-a", "master")
        verdict(d, "LAND feat-a %s" % sha[:9])
        marker, release = (os.path.join(tempfile.mkdtemp(), n).replace("\\", "/") for n in ("check-started", "release"))
        # TK-1097 item 8: the check waits for a file the test creates AFTER the kill (it used to `sleep 8`, and the test slept 12 s to outwait a survivor): a check that survived the kill reacts within 0.1 s
        open(os.path.join(d, ".claude", "land-check"), "w").write("touch '%s'; while [ ! -f '%s' ]; do sleep 0.1; done\n" % (marker, release))
        git(d, "add", ".claude")
        git(d, "commit", "-qm", "slow check")
        head = git(d, "rev-parse", "HEAD")
        p = subprocess.Popen([BASH, LAND, "feat-a"], cwd=d, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=(sys.platform != "win32"))
        for _ in range(3600):
            if os.path.exists(marker) or p.poll() is not None:
                break
            time.sleep(0.05)
        self.assertTrue(os.path.exists(marker), "the check never started")
        kill_tree(p)
        p.stdout.close()
        open(release, "w").close()      # a check that lived through the kill (Windows: `taskkill /T` does not reach the `env -i bash -c` it started) ends now, and a LANDING that lived through it would move the trunk
        t_end = time.time() + 5
        while time.time() < t_end:      # 5 s of watching the trunk (TK-1097 item 8; a fixed 12 s sleep before, the check ending at 8 s of it): the survivor's check ends within 0.1 s, its fast-forward follows within seconds
            self.assertEqual(git(d, "rev-parse", "HEAD"), head, "a landing survived the kill and moved the trunk")
            time.sleep(0.1)
        self.assertFalse(os.path.exists(os.path.join(d, ".git", "MERGE_HEAD")))
        self.assertEqual(git(d, "status", "--porcelain"), "")
        self.assertEqual(git(d, "rev-parse", "HEAD"), head)
        open(os.path.join(d, ".claude", "land-check"), "w").write("test -d . && test -f b.txt\n")
        git(d, "add", ".claude")
        git(d, "commit", "-qm", "second check")
        rc, out = land(d, "feat-a")
        self.assertEqual(rc, 0, out)


class LandMain(Land):
    TRUNK = "main"


INSTALL = os.path.join(PW, "install.py")


def install(home, *a):
    return subprocess.run([sys.executable, INSTALL, "--home", home, *a], capture_output=True, text=True, env=ENV)


def hook_path(d):
    return os.path.join(d, ".git", "hooks", "reference-transaction")


def token_path(d):
    return os.path.join(d, ".git", "land-token")


class TrunkGuard(unittest.TestCase):
    """TK-1085: the git `reference-transaction` hook (hooks/reference-transaction.sh), installed into a repo by `install.py --repo`, holds the trunk ref: only a move that carries
    land.sh's token passes (TK-1080 measured it as a prototype: 23 of 23 plain commands refused, 9 of 9 legit passed). Real git, real hook, throw-away repos."""
    def setUp(self):
        self.d = repo()
        git(self.d, "branch", "ff-c")
        open(os.path.join(self.d, "m.txt"), "w").write("m\n")
        git(self.d, "add", "m.txt")
        git(self.d, "commit", "-qm", "second")               # master is 2 commits ahead of the init commit
        self.ff = git(self.d, "rev-parse", "ff-c")            # a branch that is NOT a descendant of master any more (it forks at init)
        branch(self.d, "feat-a")
        self.home = tempfile.mkdtemp(dir=WORK)
        r = install(self.home, "--repo", self.d)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.t0 = git(self.d, "rev-parse", "master")

    def run_git(self, *a, cwd=None):
        return subprocess.run(["git", *a], cwd=cwd or self.d, capture_output=True, text=True, env=ENV)

    def held(self, *a, cwd=None):
        """A plain git command that would move the trunk: refused by the hook, the ref where it was."""
        r = self.run_git(*a, cwd=cwd)
        self.assertNotEqual(r.returncode, 0, "git %s moved the trunk: %s" % (" ".join(a), r.stdout))
        self.assertIn("trunk guard: REFUSED", r.stderr, "git %s: %s" % (" ".join(a), r.stderr))
        self.assertEqual(git(self.d, "rev-parse", "master"), self.t0, "git %s" % " ".join(a))

    def test_the_hook_is_installed_with_the_repos_trunk_and_is_the_template(self):
        text = open(hook_path(self.d), encoding="utf-8").read()
        self.assertIn('TRUNKS="refs/heads/master"', text)
        src = open(os.path.join(PW, "hooks", "reference-transaction.sh"), encoding="utf-8").read()
        self.assertEqual(text, src.replace("@TRUNKS@", "refs/heads/master"))
        self.assertTrue(text.startswith("#!/bin/sh\n# trunk-guard: managed by"))
        self.assertNotIn("\r", text)

    def test_plain_commands_cannot_move_the_trunk(self):
        d = self.d
        open(os.path.join(d, "c.txt"), "w").write("c\n")
        git(d, "add", "c.txt")
        self.held("commit", "-qm", "x")
        self.held("commit", "-q", "--amend", "--allow-empty", "--no-edit")
        self.held("commit", "-q", "--no-verify", "--allow-empty", "-m", "x")        # --no-verify does not apply to this hook
        self.held("reset", "-q", "--soft", "HEAD~1")
        self.held("update-ref", "refs/heads/master", "feat-a")
        self.held("update-ref", "refs/heads/master", "feat-a", self.t0)
        self.held("update-ref", "-d", "refs/heads/master")
        self.held("update-ref", "-d", "refs/heads/master", self.t0)
        git(d, "reset", "-q")                                                        # the commit attempts left c.txt staged: unstage (a mixed reset to HEAD moves nothing)
        git(d, "checkout", "-q", "--detach")                                         # master is no longer checked out: git's own protection is off, the hook is alone
        self.held("branch", "-f", "master", "feat-a")
        self.held("branch", "-D", "master")
        self.held("checkout", "-B", "master", "feat-a")
        self.held("push", ".", "feat-a:master", "-f")
        self.held("push", ".", ":master")

    def test_a_merge_and_a_fast_forward_cannot_move_the_trunk(self):
        d = self.d                                                                   # feat-a is a descendant of master: a fast-forward AND a --no-ff merge both would move it
        self.held("merge", "-q", "--no-ff", "--no-edit", "feat-a")
        git(d, "reset", "-q", "--hard", "HEAD")                                      # the refused merge left its tree (the guard holds the ref, not the tree): put it back; HEAD = the same commit
        self.held("merge", "-q", "--ff-only", "feat-a")
        git(d, "reset", "-q", "--hard", "HEAD")
        self.held("cherry-pick", "feat-a")
        git(d, "reset", "-q", "--hard", "HEAD")
        self.held("revert", "--no-edit", "HEAD")

    def test_every_other_ref_moves_freely(self):
        d = self.d
        git(d, "checkout", "-q", "feat-a")
        open(os.path.join(d, "x.txt"), "w").write("x\n")
        git(d, "add", "x.txt")
        git(d, "commit", "-qm", "on the topic")                      # a commit on a topic branch
        git(d, "merge", "-q", "--no-edit", "master")                  # the trunk INTO a topic
        git(d, "tag", "t1")
        git(d, "branch", "other")
        git(d, "branch", "-f", "other", "feat-a")
        git(d, "update-ref", "refs/heads/feat-b", "feat-a")
        git(d, "checkout", "-q", "master")
        open(os.path.join(d, "a.txt"), "a").write("dirty\n")
        git(d, "stash", "-q")                                         # refs/stash; a stash rewrites the checked-out trunk with its own value (old = new): not a move
        git(d, "stash", "pop", "-q")
        git(d, "checkout", "-q", "--", "a.txt")
        wt = os.path.join(WORK, "wt-" + os.path.basename(d))
        git(d, "worktree", "add", "-q", "-b", "agent-1", wt, "master")
        open(os.path.join(wt, "w.txt"), "w").write("w\n")
        git(wt, "add", "w.txt")
        git(wt, "commit", "-qm", "in the other worktree")             # the hook sits in the common git dir: every linked worktree has it, and only the trunk ref is refused
        git(wt, "merge", "-q", "--no-edit", "master")
        r = self.run_git("update-ref", "refs/heads/master", "agent-1", cwd=wt)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("trunk guard: REFUSED", r.stderr)
        self.assertEqual(git(d, "rev-parse", "master"), self.t0)

    def merge_commit(self, first, second):
        return git(self.d, "commit-tree", "-p", first, "-p", second, "-m", "merge", first + "^{tree}")

    def test_the_token_is_bound_to_one_old_new_pair_and_to_the_merge_shape(self):
        d, t0 = self.d, self.t0
        m = self.merge_commit(t0, "feat-a")
        up = ("update-ref", "refs/heads/master", m, t0)
        self.held(*up)                                                          # no token
        open(token_path(d), "w").write("%s %s\n" % (t0, t0))                     # a token for another pair
        self.held(*up)
        open(token_path(d), "w").write("%s %s\n" % (m, t0))                      # the pair the wrong way round
        self.held(*up)
        single = git(d, "commit-tree", "-p", t0, "-m", "single parent", t0 + "^{tree}")
        open(token_path(d), "w").write("%s %s\n" % (t0, single))                 # the right pair, but not a merge commit
        self.held("update-ref", "refs/heads/master", single, t0)
        swapped = self.merge_commit("feat-a", t0)
        open(token_path(d), "w").write("%s %s\n" % (t0, swapped))                # a merge whose FIRST parent is not the trunk
        self.held("update-ref", "refs/heads/master", swapped, t0)
        octo = git(d, "commit-tree", "-p", t0, "-p", "feat-a", "-p", self.ff, "-m", "octopus", t0 + "^{tree}")
        open(token_path(d), "w").write("%s %s\n" % (t0, octo))
        self.held("update-ref", "refs/heads/master", octo, t0)
        open(token_path(d), "w").write("%s %s\n" % (t0, m))                      # the pair + a merge of a branch into the trunk: this is what land.sh writes
        r = self.run_git("update-ref", "refs/heads/master", m, t0)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(git(d, "rev-parse", "master"), m)
        self.assertFalse(os.path.exists(token_path(d)), "the token is one-time: the hook deletes it")
        self.t0 = m
        self.held("update-ref", "refs/heads/master", t0, m)                      # and a second move with no token is refused again

    def test_a_noop_update_and_a_missing_old_value_and_a_create(self):
        d = self.d
        self.assertEqual(self.run_git("update-ref", "refs/heads/master", self.t0, self.t0).returncode, 0)   # old = new: nothing changes (git stash does this)
        self.held("update-ref", "refs/heads/master", "feat-a")
        git(d, "checkout", "-q", "--detach")
        git(d, "update-ref", "-d", "refs/heads/feat-a")
        git(d, "update-ref", "-d", "refs/heads/ff-c")                            # other branches may be deleted
        self.held("update-ref", "-d", "refs/heads/master")

    def test_land_sh_passes_the_guard_and_leaves_no_token(self):
        d = self.d
        verdict(d, "LAND feat-a %s" % git(d, "rev-parse", "feat-a")[:9])
        rc, out = land(d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertNotEqual(git(d, "rev-parse", "master"), self.t0)
        self.assertEqual(len(git(d, "log", "-1", "--format=%P").split()), 2)
        self.assertFalse(os.path.exists(token_path(d)), "the token is removed after the landing")
        self.t0 = git(d, "rev-parse", "master")
        self.held("commit", "-q", "--allow-empty", "-m", "after the landing")      # and the guard still holds

    def packed_only(self):
        """True when master lives only in packed-refs (git pruned the loose file)."""
        return not os.path.exists(os.path.join(self.d, ".git", "refs", "heads", "master")) and "refs/heads/master" in open(os.path.join(self.d, ".git", "packed-refs")).read()

    def test_gc_pack_refs_and_maintenance_pass_and_real_moves_are_still_refused(self):
        """TK-1085 v2 (verifier's RETURN): `git pack-refs --all` / `gc` / `maintenance run` were refused. Git writes the commit the loose ref already has into packed-refs (`0 -> commit`), then
        deletes the loose copy (`commit -> 0`); the trunk keeps its commit, so both pass. A real move or delete of the trunk, loose or packed, is refused as before (git 2.52)."""
        d = self.d
        for cmd in (("pack-refs", "--all"), ("gc", "-q"), ("maintenance", "run"), ("pack-refs", "--all", "--prune")):
            r = self.run_git(*cmd)
            self.assertEqual(r.returncode, 0, "git %s: %s" % (" ".join(cmd), r.stderr))
            self.assertNotIn("trunk guard", r.stderr)
        self.assertEqual(git(d, "rev-parse", "master"), self.t0)
        self.assertTrue(self.packed_only(), "git pruned the loose copy: the trunk is only in packed-refs now")
        self.held("commit", "-q", "--allow-empty", "-m", "x")                     # a plain commit is still refused (the trunk is packed)
        self.held("update-ref", "refs/heads/master", "feat-a")
        self.held("update-ref", "refs/heads/master", "feat-a", self.t0)
        self.held("update-ref", "-d", "refs/heads/master")
        self.held("update-ref", "-d", "refs/heads/master", self.t0)
        git(d, "checkout", "-q", "--detach")
        self.held("branch", "-D", "master")
        self.held("branch", "-f", "master", "feat-a")
        self.held("checkout", "-q", "-B", "master", "feat-a")
        git(d, "checkout", "-q", "-f", "master")                                  # the refused checkout -B left its tree: the guard holds the ref, not the tree
        git(d, "reset", "-q", "--hard", "HEAD")
        self.assertEqual(git(d, "rev-parse", "master"), self.t0)
        # a landing on the packed-only trunk, then gc with the loose ref newer than the packed one and the loose-and-packed states: a delete is refused too (pack-refs --no-prune keeps the loose copy next to the packed one)
        verdict(d, "LAND feat-a %s" % git(d, "rev-parse", "feat-a")[:9])
        rc, out = land(d, "feat-a")                                               # a landing on a packed-only trunk: the token path writes a new loose ref
        self.assertEqual(rc, 0, out)
        self.t0 = git(d, "rev-parse", "master")
        self.assertFalse(self.packed_only(), "the landing made a loose ref newer than packed-refs")
        self.assertEqual(self.run_git("gc", "-q").returncode, 0)                  # gc with the loose ref newer than the packed one: packs the new commit
        self.assertEqual(git(d, "rev-parse", "master"), self.t0)
        self.assertTrue(self.packed_only())
        self.assertEqual(self.run_git("update-ref", "refs/heads/master", self.t0, self.t0).returncode, 0)   # old = new: nothing moves
        # loose AND packed (`pack-refs --no-prune` keeps the loose copy beside the packed one; set up through the loud way past the guard): a real delete is refused here too,
        # because deleting a packed ref makes git announce a packed-refs delete with no values first, which a prune never does
        git(d, "checkout", "-q", "--detach")
        self.assertEqual(self.run_git("-c", "core.hooksPath=/dev/null", "update-ref", "refs/heads/master", "ff-c").returncode, 0)
        self.assertEqual(self.run_git("pack-refs", "--all", "--no-prune").returncode, 0)
        self.assertTrue(os.path.exists(os.path.join(d, ".git", "refs", "heads", "master")) and "refs/heads/master" in open(os.path.join(d, ".git", "packed-refs")).read())
        self.t0 = git(d, "rev-parse", "master")
        self.held("update-ref", "-d", "refs/heads/master", self.t0)
        self.held("update-ref", "-d", "refs/heads/master")
        self.held("branch", "-D", "master")
        self.assertEqual(self.run_git("pack-refs", "--all", "--prune").returncode, 0)      # and the prune of that loose copy passes
        self.assertEqual(git(d, "rev-parse", "master"), self.t0)

    def test_a_refused_fast_forward_leaves_no_token_and_the_trunk_untouched(self):
        d = self.d
        with open(hook_path(d), "w", newline="\n") as f:                        # a hook that refuses even the right token: the failure path of the landing
            f.write('#!/bin/sh\n[ "$1" = prepared ] || exit 0\nwhile read -r o n r; do [ "$r" = refs/heads/master ] && { echo "denied" >&2; exit 1; }; done\nexit 0\n')
        verdict(d, "LAND feat-a %s" % git(d, "rev-parse", "feat-a")[:9])
        rc, out = land(d, "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("could not fast-forward", out)
        self.assertFalse(os.path.exists(token_path(d)), "the token is removed on the failure path too (EXIT trap)")
        self.assertEqual(git(d, "rev-parse", "master"), self.t0)
        self.assertFalse(os.path.exists(os.path.join(d, ".git", "land-tmp", "feat-a")))

    def test_a_check_failure_before_the_token_leaves_none(self):
        d = repo()
        open(os.path.join(d, ".claude", "land-check"), "w", newline="\n").write("false\n")      # the trunk's own check fails: set BEFORE the guard goes in (afterwards nothing commits on the trunk)
        git(d, "add", ".claude")
        git(d, "commit", "-qm", "failing check")
        branch(d, "feat-bad")
        self.assertEqual(install(self.home, "--repo", d).returncode, 0)
        verdict(d, "LAND feat-bad %s" % git(d, "rev-parse", "feat-bad")[:9])
        t0 = git(d, "rev-parse", "master")
        rc, out = land(d, "feat-bad")
        self.assertEqual(rc, 1, out)
        self.assertIn("project check fails", out)
        self.assertFalse(os.path.exists(token_path(d)))
        self.assertEqual(git(d, "rev-parse", "master"), t0)

    def test_install_refuses_what_it_cannot_do_and_says_so(self):
        d, home = self.d, self.home
        git(d, "config", "core.hooksPath", "elsewhere")
        os.remove(hook_path(d))
        r = install(home, "--repo", d)
        self.assertEqual(r.returncode, 2, r.stdout)
        self.assertIn("core.hooksPath", r.stderr)
        self.assertFalse(os.path.exists(hook_path(d)))
        chk = install(home, "--check", "--repo", d)
        self.assertEqual(chk.returncode, 1)
        self.assertIn("cannot check the trunk guard", chk.stdout)
        git(d, "config", "--unset", "core.hooksPath")
        open(hook_path(d), "w").write("#!/bin/sh\n# somebody else's hook\nexit 0\n")
        r = install(home, "--repo", d)
        self.assertEqual(r.returncode, 2, r.stdout)
        self.assertIn("not the trunk guard", r.stderr)
        self.assertIn("somebody else's hook", open(hook_path(d)).read())          # nothing overwritten
        e = tempfile.mkdtemp(dir=WORK)
        self.assertEqual(install(home, "--repo", e).returncode, 2)               # not a git repository

    def test_install_is_idempotent_backs_up_an_older_guard_and_check_compares_it(self):
        d, home = self.d, self.home
        again = install(home, "--repo", d)
        self.assertEqual(again.returncode, 0, again.stderr)
        self.assertIn("same    " + hook_path(d), again.stdout)
        ok = install(home, "--check", "--repo", d)
        self.assertEqual((ok.returncode, "in sync" in ok.stdout), (0, True), ok.stdout)
        old = open(hook_path(d), encoding="utf-8").read().replace("exit 0\n", "exit 0 # older text\n")
        open(hook_path(d), "w", encoding="utf-8", newline="\n").write(old)
        bad = install(home, "--check", "--repo", d)
        self.assertEqual(bad.returncode, 1)
        self.assertIn("differs " + hook_path(d), bad.stdout)
        fixed = install(home, "--repo", d)
        self.assertEqual(fixed.returncode, 0, fixed.stderr)
        self.assertIn("backup", fixed.stdout)
        backups = [os.path.join(r, f) for r, _, fs in os.walk(os.path.join(home, ".claude", "backups")) for f in fs if f.endswith("reference-transaction")]
        self.assertEqual(len(backups), 1)
        self.assertIn("older text", open(backups[0]).read())
        os.remove(hook_path(d))
        miss = install(home, "--check", "--repo", d)
        self.assertEqual(miss.returncode, 1)
        self.assertIn("missing " + hook_path(d), miss.stdout)
        dry = install(home, "--dry-run", "--repo", d)
        self.assertEqual(dry.returncode, 0, dry.stderr)
        self.assertFalse(os.path.exists(hook_path(d)), "--dry-run writes nothing")

    def test_the_trunk_names_come_from_the_repo(self):
        e = repo("main")
        self.assertEqual(install(self.home, "--repo", e).returncode, 0)
        self.assertIn('TRUNKS="refs/heads/main"', open(hook_path(e)).read())
        f = repo("master")
        git(f, "branch", "develop")
        git(f, "update-ref", "refs/remotes/origin/develop", "develop")
        git(f, "symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/develop")
        self.assertEqual(install(self.home, "--repo", f).returncode, 0)
        self.assertIn('TRUNKS="refs/heads/develop"', open(hook_path(f)).read())
        git(f, "checkout", "-q", "develop")
        git(f, "branch", "-f", "master", "develop")                              # master is just a branch there: free
        r = self.run_git("commit", "-q", "--allow-empty", "-m", "x", cwd=f)
        self.assertNotEqual(r.returncode, 0)                                     # develop is the trunk: refused
        self.assertIn("refs/heads/develop", r.stderr)

    def test_the_hook_file_ships_with_its_placeholder_and_the_marker(self):
        src = open(os.path.join(PW, "hooks", "reference-transaction.sh"), encoding="utf-8").read()
        self.assertEqual(src.count("@TRUNKS@"), 1)
        self.assertIn("# trunk-guard: managed by", src)
        self.assertEqual(src.count("\n"), len(src.splitlines()))


class Install(unittest.TestCase):
    """The installer puts land.sh and land_gate.py where land.sh finds the gate, and registers the matcher entries."""
    def test_install_and_land_from_the_installed_copy(self):
        home = tempfile.mkdtemp()
        r = subprocess.run([sys.executable, os.path.join(PW, "install.py"), "--home", home], capture_output=True, text=True)
        self.assertEqual(r.returncode, 0, r.stderr)
        claude = os.path.join(home, ".claude")
        self.assertTrue(os.path.isfile(os.path.join(claude, "bin", "land.sh")))
        self.assertTrue(os.path.isfile(os.path.join(claude, "hooks", "land_gate.py")))
        for helper in ("land_weight.py", "land_pytest.py", "land_lib.sh", "land_select.py"):      # land.sh finds its shared helpers next to itself
            self.assertTrue(os.path.isfile(os.path.join(claude, "bin", helper)), helper)
        hooks = json.load(open(os.path.join(claude, "settings.json"), encoding="utf-8"))["hooks"]
        matchers = [e.get("matcher") for e in hooks["PreToolUse"]]
        self.assertEqual(len(matchers), 1)  # one PreToolUse entry: spawn + shell + artifacts + file tools
        gated = [m for m in matchers if m and "Write" in m][0]
        import re
        for tool in ("Bash", "PowerShell", "Write", "Edit", "MultiEdit", "NotebookEdit"):
            self.assertRegex(tool, gated)
        self.assertEqual(len(hooks["SubagentStop"]), 1)
        self.assertEqual(subprocess.run([sys.executable, os.path.join(PW, "install.py"), "--check", "--home", home], capture_output=True, text=True).returncode, 0)
        subprocess.run([sys.executable, os.path.join(PW, "install.py"), "--home", home], capture_output=True, text=True)    # idempotent
        hooks = json.load(open(os.path.join(claude, "settings.json"), encoding="utf-8"))["hooks"]
        self.assertEqual(len(hooks["PreToolUse"]), 1)
        # a land through the installed copy, records in that home
        d = repo()
        self.assertEqual(subprocess.run([sys.executable, os.path.join(PW, "install.py"), "--home", home, "--repo", d], capture_output=True, text=True, env=ENV).returncode, 0)  # TK-1102: d carries no tree, so the recorded source is asked: d needs its trunk guard
        sha = branch(d, "feat-a")
        env = dict(ENV, HOME=home, USERPROFILE=home)
        rc, out = land(d, "feat-a", env=env, script=os.path.join(claude, "bin", "land.sh"))
        self.assertEqual(rc, 1, out)
        self.assertIn("no verifier LAND record", out)
        spec2 = importlib.util.spec_from_file_location("lg2", os.path.join(claude, "hooks", "land_gate.py"))
        lg2 = importlib.util.module_from_spec(spec2)
        spec2.loader.exec_module(lg2)
        lg2.RECORDS = os.path.join(claude, "land-records.jsonl")
        lg2.record_verdict({"agent_type": "verifier", "cwd": d, "last_assistant_message": "LAND feat-a %s" % sha[:9]})
        rc, out = land(d, "feat-a", env=env, script=os.path.join(claude, "bin", "land.sh"))
        self.assertEqual(rc, 0, out)


class SourceRecord(unittest.TestCase):
    """TK-1102: the installer records where the installed copy came from (~/.claude/workflow-source) and `--check` compares it."""
    def run_install(self, where, *a, installer=INSTALL):
        return subprocess.run([sys.executable, installer, "--home", where, *a], capture_output=True, text=True, env=ENV)

    def test_install_records_its_folder_and_check_compares_it(self):
        where = tempfile.mkdtemp()
        rec = os.path.join(where, ".claude", "workflow-source")
        self.assertEqual(self.run_install(where).returncode, 0)
        self.assertEqual(open(rec, encoding="utf-8").read(), PW.replace("\\", "/") + "\n")      # one line, forward slashes
        self.assertEqual(self.run_install(where, "--check").returncode, 0)
        self.assertIn("same    " + rec, self.run_install(where).stdout)                          # a second run changes nothing
        os.remove(rec)
        r = self.run_install(where, "--check")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("missing " + rec, r.stdout)
        self.assertEqual(self.run_install(where).returncode, 0)
        open(rec, "w", encoding="utf-8").write(os.path.join(where, "gone") + "\n")
        r = self.run_install(where, "--check")
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("stale " + rec, r.stdout)
        self.assertEqual(self.run_install(where, "--dry-run").returncode, 0)
        self.assertIn("gone", open(rec, encoding="utf-8").read())                                # --dry-run writes nothing

    def test_another_copy_is_a_difference_a_worktree_of_the_same_repository_is_not(self):
        where = tempfile.mkdtemp()
        main = tempfile.mkdtemp(dir=WORK)
        git(main, "init", "-q", "-b", "master")
        tree = os.path.join(main, "tools", "portable-workflow")
        ignore = shutil.ignore_patterns("__pycache__", "*.pyc")
        shutil.copytree(os.path.join(PW, "hooks"), os.path.join(tree, "hooks"), ignore=ignore)      # the code the installer copies; the documents are stubbed (this test reads none of the real ones)
        shutil.copytree(os.path.join(PW, "bin"), os.path.join(tree, "bin"), ignore=ignore)
        shutil.copy(os.path.join(PW, "install.py"), tree)
        for rel in ("agents/executor.md", "skills/poteto-portable/SKILL.md", "CLAUDE.md"):
            os.makedirs(os.path.dirname(os.path.join(tree, rel)), exist_ok=True)
            open(os.path.join(tree, rel), "w", newline="\n").write("stub\n")
        git(main, "add", "tools")
        git(main, "commit", "-qm", "tree")
        wt = os.path.join(WORK, "wt-" + os.path.basename(main))
        git(main, "worktree", "add", "-q", "-b", "topic", wt)
        main_install = os.path.join(main, "tools", "portable-workflow", "install.py")
        wt_install = os.path.join(wt, "tools", "portable-workflow", "install.py")
        self.assertEqual(self.run_install(where, installer=main_install).returncode, 0)
        r = self.run_install(where, "--check", installer=wt_install)
        self.assertEqual(r.returncode, 0, r.stdout)                                              # the same source, seen from a linked worktree
        r = self.run_install(where, "--check")                                                   # this tree is another repository's copy
        self.assertEqual(r.returncode, 1, r.stdout)
        self.assertIn("installed from", r.stdout)


class InstallGate(unittest.TestCase):
    """TK-1091 (turbo-critic v2 items 3 and 7), the portable land.sh: a repo that carries tools/portable-workflow/install.py is landed only while the installed copy equals it, a landing whose diff
    touches the source installs it as the last step, and a passing check leaves its count and wall seconds in the log. A private home per test (the owner's ~/.claude is never touched)."""
    def setUp(self):
        self.home = tempfile.mkdtemp(dir=WORK)
        self.env = dict(ENV, **{"HOME": self.home, "USERPROFILE": self.home})
        recs = os.path.join(self.home, ".claude", os.path.basename(RECS))
        os.makedirs(os.path.dirname(recs))
        open(recs, "w").close()
        p = mock.patch.object(LG, "RECORDS", recs)       # the verdict goes where land.sh (this home) reads it
        p.start()
        self.addCleanup(p.stop)
        self.d = repo()
        src = os.path.join(self.d, "tools", "portable-workflow")
        ignore = shutil.ignore_patterns("__pycache__", "*.pyc")      # what the installer copies; README.md is no part of it
        shutil.copytree(os.path.join(PW, "hooks"), os.path.join(src, "hooks"), ignore=ignore)
        shutil.copytree(os.path.join(PW, "bin"), os.path.join(src, "bin"), ignore=ignore)
        shutil.copytree(os.path.join(PW, "agents"), os.path.join(src, "agents"), ignore=ignore)
        shutil.copytree(os.path.join(PW, "skills"), os.path.join(src, "skills"), ignore=ignore)
        shutil.copy(os.path.join(PW, "install.py"), src)
        open(os.path.join(src, "CLAUDE" + ".md"), "w", newline="\n").write("stub\n")   # the installer wants the file; its text is not under test (the bare name would be read as the repo's root file by test_map_covers)
        git(self.d, "add", "tools")
        git(self.d, "commit", "-qm", "the workflow source")
        self.assertEqual(self.install().returncode, 0)

    def install(self, *a):
        return subprocess.run([sys.executable, os.path.join(self.d, "tools", "portable-workflow", "install.py"), *a, "--repo", self.d], capture_output=True, text=True, env=self.env)

    def land(self, *a):
        return land(self.d, *a, env=self.env)

    def edit_branch(self, name, rel, edit):
        git(self.d, "checkout", "-qb", name)
        path = os.path.join(self.d, rel)
        raw = open(path, "rb").read()
        open(path, "wb").write(edit(raw))
        git(self.d, "add", rel)
        git(self.d, "commit", "-qm", "work")
        git(self.d, "checkout", "-q", "master")
        return git(self.d, "rev-parse", name)

    def test_in_sync_lands_and_prints_the_count_line(self):
        sha = branch(self.d, "feat-a")
        verdict(self.d, "LAND feat-a %s" % sha[:9])
        rc, out = self.land("feat-a")
        self.assertEqual(rc, 0, out)
        self.assertRegex(out, r"land\.sh: check wall \d+ s - no land_pytest count line")
        self.assertNotIn("running install.py", out)

    def test_out_of_sync_refuses_and_the_named_cure_lands(self):
        sha = branch(self.d, "feat-a")
        verdict(self.d, "LAND feat-a %s" % sha[:9])
        with open(os.path.join(self.home, ".claude", "hooks", "land_gate.py"), "a", encoding="utf-8") as f:
            f.write("\n# an edit of the installed copy that is not in the source\n")
        t0 = git(self.d, "rev-parse", "master")
        for a in (("--check", "feat-a"), ("feat-a",)):
            rc, out = self.land(*a)
            self.assertEqual(rc, 1, out)
            self.assertIn("land.sh REFUSED: the installed workflow differs from the source", out)
            self.assertEqual(len(out.strip().splitlines()), 1, out)
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)
        self.assertEqual(self.install().returncode, 0)
        rc, out = self.land("feat-a")
        self.assertEqual(rc, 0, out)

    def test_a_hook_diff_landing_ends_in_sync(self):
        probe = "# TK-1091 probe: a landed change of the hooks\n"
        src = "tools/portable-workflow/hooks/shared_checks.py"
        sha = self.edit_branch("feat-h", src, lambda raw: raw + probe.encode())
        verdict(self.d, "LAND feat-h %s" % sha[:9])
        rc, out = self.land("feat-h")
        self.assertEqual(rc, 0, out)
        self.assertLess(out.index("landed feat-h"), out.index("running install.py"))
        self.assertIn("installed workflow in sync with the new trunk", out)
        self.assertIn(probe, open(os.path.join(self.home, ".claude", "hooks", "shared_checks.py"), encoding="utf-8").read())
        r = self.install("--check")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_a_source_the_installer_cannot_render_is_refused_before_the_trunk_moves(self):
        src = "tools/portable-workflow/hooks/reference-transaction.sh"
        sha = self.edit_branch("feat-g", src, lambda raw: raw.replace(b"@TRUNKS@", b"NO-PLACEHOLDER"))
        verdict(self.d, "LAND feat-g %s" % sha[:9])
        t0 = git(self.d, "rev-parse", "master")
        rc, out = self.land("feat-g")
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh REFUSED: the merged tree's install.py fails", out)
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)
        sha2 = branch(self.d, "feat-b", files={"c.txt": "c\n"})
        verdict(self.d, "LAND feat-b %s" % sha2[:9])
        rc, out = self.land("feat-b")
        self.assertEqual(rc, 0, out)

    def test_an_install_that_fails_after_the_trunk_moved_is_loud(self):
        sha = self.edit_branch("feat-h", "tools/portable-workflow/hooks/shared_checks.py", lambda raw: raw + b"# probe\n")
        verdict(self.d, "LAND feat-h %s" % sha[:9])
        with open(os.path.join(self.home, ".claude", "settings.json"), "w", encoding="utf-8") as f:
            f.write("{ not json")
        t0 = git(self.d, "rev-parse", "master")
        rc, out = self.land("feat-h")
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh INSTALL FAILED after landing", out)
        self.assertNotEqual(git(self.d, "rev-parse", "master"), t0)

    def run_installer(self, installer, *a, cwd=None):
        return subprocess.run([sys.executable, installer, *a], capture_output=True, text=True, env=self.env, cwd=cwd)

    def test_a_repo_without_the_tree_is_checked_against_the_recorded_source(self):
        """TK-1102: the install check of a landing in a project that carries no workflow tree uses the tree ~/.claude/workflow-source names (the same --check, the cure named)."""
        d = repo()
        sha = branch(d, "feat-a")
        verdict(d, "LAND feat-a %s" % sha[:9])
        rc, out = land(d, "feat-a", env=self.env)
        self.assertEqual(rc, 1, out)                      # d has no trunk guard yet: the recorded installer says so
        self.assertIn("land.sh REFUSED: the installed workflow differs from the source", out)
        self.assertIn("portable-workflow/install.py", out)    # the cure names the recorded installer, by its absolute path
        self.assertEqual(len(out.strip().splitlines()), 1, out)
        r = self.run_installer(os.path.join(self.d, "tools", "portable-workflow", "install.py"), "--repo", d)
        self.assertEqual(r.returncode, 0, r.stderr)
        rc, out = land(d, "feat-a", env=self.env)
        self.assertEqual(rc, 0, out)                      # a landing in a project that does not carry the tree works
        self.assertNotIn("running install.py", out)     # its diff cannot change a tree it does not carry: no install after the landing
        self.assertNotIn("no workflow tree", out)

    def test_a_repo_without_a_tree_and_without_a_usable_record_lands_with_one_loud_line(self):
        rec = os.path.join(self.home, ".claude", "workflow-source")
        for how in ("missing", "stale"):
            if how == "missing":
                os.remove(rec)
            else:
                open(rec, "w", encoding="utf-8").write(os.path.join(self.home, "gone") + "\n")   # names a folder that does not exist
            d = repo()
            sha = branch(d, "feat-a")
            verdict(d, "LAND feat-a %s" % sha[:9])
            rc, out = land(d, "--check", "feat-a", env=self.env)
            self.assertEqual((rc, out.count("no workflow tree to compare")), (0, 1), (how, out))
            rc, out = land(d, "feat-a", env=self.env)
            self.assertEqual(rc, 0, (how, out))
            self.assertEqual(out.count("no workflow tree to compare"), 1, (how, out))
            self.assertNotIn("running install.py", out)

    def test_the_tree_of_a_repo_is_found_by_its_marker_not_by_a_path(self):
        """TK-1102: a repo that carries the tree under any folder name is landed like alpha is: the check, the cure, the install after a diff that touches it."""
        e = repo()
        tree = os.path.join(e, "ci", "wf")
        shutil.copytree(os.path.join(self.d, "tools", "portable-workflow"), tree, ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
        git(e, "add", "ci")
        git(e, "commit", "-qm", "the tree, elsewhere")
        self.assertEqual(self.run_installer(os.path.join(tree, "install.py"), "--repo", e).returncode, 0)
        sha = branch(e, "feat-a")
        verdict(e, "LAND feat-a %s" % sha[:9])
        with open(os.path.join(self.home, ".claude", "hooks", "land_gate.py"), "a", encoding="utf-8") as f:
            f.write("\n# an edit of the installed copy that is not in the source\n")
        rc, out = land(e, "feat-a", env=self.env)
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh REFUSED: the installed workflow differs from the source", out)
        self.assertIn("run: python ci/wf/install.py --repo .", out)       # the cure is the repo's own tree, wherever it is
        self.assertEqual(self.run_installer(os.path.join(tree, "install.py"), "--repo", e).returncode, 0)
        probe = "# TK-1102 probe: a landed change of the hooks\n"
        src = "ci/wf/hooks/shared_checks.py"
        git(e, "checkout", "-qb", "feat-h")
        raw = open(os.path.join(e, src), "rb").read()
        open(os.path.join(e, src), "wb").write(raw + probe.encode())
        git(e, "add", src)
        git(e, "commit", "-qm", "work")
        git(e, "checkout", "-q", "master")
        sha = git(e, "rev-parse", "feat-h")
        verdict(e, "LAND feat-h %s" % sha[:9])
        rc, out = land(e, "feat-h", env=self.env)
        self.assertEqual(rc, 0, out)
        self.assertLess(out.index("landed feat-h"), out.index("running install.py"))
        self.assertIn(probe, open(os.path.join(self.home, ".claude", "hooks", "shared_checks.py"), encoding="utf-8").read())

    def test_a_land_pytest_check_prints_count_and_wall(self):
        d = repo()
        open(os.path.join(d, ".claude", "land-check"), "w", newline="\n").write('"$LAND_PYTHON" "$LAND_PYTEST" -q tests\n')
        git(d, "add", ".claude")
        git(d, "commit", "-qm", "check")
        self.assertEqual(self.run_installer(os.path.join(self.d, "tools", "portable-workflow", "install.py"), "--repo", d).returncode, 0)   # d carries no tree: the recorded one is asked, and wants d's trunk guard
        sha = branch(d, "feat-t", files={"tests/test_a.py": "def test_a():\n    assert 1\n", "tests/conftest.py": ""})
        verdict(d, "LAND feat-t %s" % sha[:9])
        rc, out = land(d, "feat-t", env=self.env)
        self.assertEqual(rc, 0, out)
        self.assertRegex(out, r"land\.sh: check wall \d+ s - land_pytest: PASS - 1 collected = 1 passed \+ 0 skipped \+ 0 xfailed \+ 0 xpassed \(wall \d+\.\d s\)")


if __name__ == "__main__":
    unittest.main()
