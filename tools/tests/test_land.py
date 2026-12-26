"""hooks-pack-b: `.claude/hooks/land_gate.py` (a raw `git merge` into master is refused) and `tools/land.sh` (refusals, the land, the cleanup)
on throwaway repos. Every rule: one case that refuses and one that passes."""
import importlib.util
import json
import os
import re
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
from land_fakes import fake_pythons  # noqa: E402  (tools/tests/land_fakes.py: shared with test_portable_land.py)
import land_gate  # noqa: E402  (the module alpha_hooks lands calls: same object)
# A fake `gh` (land.sh calls the constant `gh`; the CI gate of В-355 reads `gh run list`): the rows it prints come from the file `rows` beside it (`@SHA@` = the head of the asked --branch),
# `fail` beside it = gh exits 1 (offline / not logged in); any other query (the trunk's last conclusion) answers `success`.
GH_SCRIPT = """#!/bin/sh
d=$(dirname "$0")
case "$*" in
  *headSha*)
    b=""; while [ $# -gt 0 ]; do [ "$1" = "--branch" ] && b="$2"; shift; done
    [ -f "$d/fail" ] && exit 1
    s=$(git rev-parse "$b" 2>/dev/null)
    sed "s/@SHA@/$s/g" "$d/rows";;
  *) echo success;;
esac
"""
GREEN_ROWS = "@SHA@|GC|completed|success\n@SHA@|Quality|completed|success\n"
PENDING_ROWS = "@SHA@|GC|in_progress|\n@SHA@|Quality|completed|success\n"
# a fake `gh` whose CI turns: it prints the rows of `before` until the file named in `marker` exists (the landing's own check writes it), the rows of `after` from then on
GH_TURN = """#!/bin/sh
d=$(dirname "$0")
case "$*" in
  *headSha*)
    b=""; while [ $# -gt 0 ]; do [ "$1" = "--branch" ] && b="$2"; shift; done
    s=$(git rev-parse "$b" 2>/dev/null)
    if [ -f "$(cat "$d/marker")" ]; then f="$d/after"; else f="$d/before"; fi
    sed "s/@SHA@/$s/g" "$f";;
  *) echo success;;
esac
"""


def gh_turn_dir(before, after):
    """(dir, marker path): a fake gh (see GH_TURN) and a fake instant `sleep`, both for the front of PATH."""
    d = tempfile.mkdtemp()
    marker = os.path.join(tempfile.mkdtemp(), "check-ran").replace("\\", "/")
    for name, text in (("gh", GH_TURN), ("sleep", "#!/bin/sh\nexit 0\n"), ("before", before), ("after", after), ("marker", marker)):
        with open(os.path.join(d, name), "w", newline="\n") as f:
            f.write(text)
    os.chmod(os.path.join(d, "gh"), 0o755)
    os.chmod(os.path.join(d, "sleep"), 0o755)
    return d, marker


def gh_dir(rows=GREEN_ROWS, fail=False):
    """A directory with the fake `gh` printing `rows` (see GH_SCRIPT); put it first on PATH."""
    d = tempfile.mkdtemp()
    with open(os.path.join(d, "gh"), "w", newline="\n") as f:
        f.write(GH_SCRIPT)
    os.chmod(os.path.join(d, "gh"), 0o755)
    with open(os.path.join(d, "rows"), "w", newline="\n") as f:
        f.write(rows)
    if fail:
        open(os.path.join(d, "fail"), "w").close()
    return d


GREEN_GH = gh_dir()
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t",
           LAND_NO_PUSH="1", HOME=FAKE_HOME, USERPROFILE=FAKE_HOME, PATH=GREEN_GH + os.pathsep + os.environ["PATH"])


# --cleanup keeps a branch whose tip / reflog is not older than LAND_LIVE_DAYS (cutoff = now - days * 86400, whole seconds). "0" makes the cutoff «now»: a branch the test commits in the
# same second as the cleanup is still «live» and kept (a fast machine: srv failed 3 of 3 runs). A negative window puts the cutoff in the future: nothing is live, at any speed.
NOTHING_IS_LIVE = "-1"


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
        # the block log lives in the base module (W.block_log() reads ALPHA_HOOK_LOG at call time; alpha_hooks.BLOCK_LOG is a computed name, so a
        # patch of H.BLOCK_LOG would change nothing): the env patch above IS the isolation, and this line fails the moment it stops being one
        self.assertEqual(H.W.block_log(), os.environ["ALPHA_HOOK_LOG"])
        p = mock.patch.object(land_gate, "RECORDS", RECS)   # read at import, so patched by attribute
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
    os.makedirs(os.path.join(d, ".claude"))
    for n in ("card", "kb", "check"):      # the commands tools/land.sh runs come only from files committed on the trunk (nothing in the environment)
        open(os.path.join(d, ".claude", "land-" + n), "w").write("true\n")
    git(d, "add", "a.txt", ".claude")
    git(d, "commit", "-qm", "init")
    return d


def cmds(d, files):
    """Commit `.claude/land-<name>` files ({name: command text}) on master (the trunk), then return to the branch that was checked out."""
    cur = git(d, "branch", "--show-current")
    git(d, "checkout", "-q", "master")
    for n, text in files.items():
        open(os.path.join(d, ".claude", "land-" + n), "w", newline="\n").write(text + "\n")
    git(d, "add", ".claude")
    git(d, "commit", "-qm", "land commands", "--allow-empty")
    git(d, "checkout", "-q", cur or "master")


def break_git_link(wt, d):
    """The worktree's `.git` file now points nowhere: `git status` there exits non-zero (a hidden file on Windows: removed first, not overwritten)."""
    p = os.path.join(wt, ".git")
    os.remove(p)
    open(p, "w").write("gitdir: %s\n" % os.path.join(d, "no-such-gitdir"))


def branch(d, name, files=None, msg="work"):
    git(d, "checkout", "-qb", name)
    for f, text in (files or {"b.txt": "b\n"}).items():
        os.makedirs(os.path.dirname(os.path.join(d, f)) or d, exist_ok=True)
        open(os.path.join(d, f), "w").write(text)
        git(d, "add", f)
    git(d, "commit", "-qm", msg)
    git(d, "checkout", "-q", "master")
    return git(d, "rev-parse", name)


def commit_on(d, name, files, msg):
    """One more commit on the existing branch `name` (branch() makes the branch); back on master after."""
    git(d, "checkout", "-q", name)
    for f, text in files.items():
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


def kill_tree(p):
    """A hard kill of the landing AND everything it started (what a T3 restart does): `Popen.kill` alone kills only Git Bash's launcher stub on Windows and the real land.sh runs on."""
    if sys.platform == "win32":
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(p.pid)], capture_output=True)
    else:
        import signal
        os.killpg(p.pid, signal.SIGKILL)
    p.wait()


def land(d, *a):
    r = subprocess.run([BASH, LAND, *a], cwd=d, capture_output=True, text=True, env=ENV)
    return r.returncode, r.stdout + r.stderr


def gate(cmd, cwd):
    return [h[0] for h in H.pretool_verdict({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": cwd})]


def gate_module(cmd, cwd):
    """The gate module itself (land_gate.hits, what alpha_hooks.py calls), without alpha_hooks.py's early exit on its trigger words."""
    return [h[0] for h in land_gate.hits(cmd, cwd, H.SC.split_segments, H.SC.git_sub, H.SC.unquote_words, 0, H.SC.read_only_command)]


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
        self.passes("git reset --hard")
        self.passes("git reset --hard HEAD")
        self.passes("git fetch origin")
        self.passes("git push origin master")
        self.passes("git push origin HEAD:master")                                # from master itself
        self.passes("git branch -f feature-x master")
        self.passes("git checkout -B feature-x master")
        self.passes("bash tools/land.sh feature-x TK-1 > l.log 2>&1")   # TK-1087: a foreground land.sh without a redirect to a file is the `output-cap` rule's
        self.passes("git log --grep 'Owner decision'")

    def test_pull_fetch_update_head_and_hard_reset_on_the_master_checkout(self):
        """TK-1085 (TK-1080 State 6b): the six plain commands the parser let through; a hard reset is the one the git hook cannot make harmless (it holds the ref AFTER the tree is rewritten)."""
        for cmd in ("git pull", "git pull origin master", "git pull --ff-only origin master", "git pull --no-rebase --no-edit origin master", "git pull --rebase origin master",
                    "env X=1 git pull", "bash -c 'git pull origin master'", "git fetch --update-head-ok origin +master:master", "git fetch -u origin master:master",
                    "git fetch -fu . feature-x:master", "git fetch --update-head origin master", "git reset --hard HEAD~1", "git reset --hard HEAD^",
                    "git reset --hard origin/master", "git reset --hard master~2", "git reset --keep HEAD~1", "git reset --merge ORIG_HEAD", "git reset -q --hard HEAD~1"):
            self.blocked(cmd)
        self.blocked("git -C %s pull" % self.d, self.elsewhere)
        self.blocked("git -C %s reset --hard HEAD~1" % self.d, self.elsewhere)
        git(self.d, "checkout", "-q", "feature-x")          # on a topic branch the same commands are the topic's own business
        try:
            for cmd in ("git pull", "git pull origin master", "git pull --rebase origin master", "git fetch -u origin master:feature-x", "git reset --hard HEAD~1",
                        "git reset --hard origin/master"):
                self.passes(cmd)
        finally:
            git(self.d, "checkout", "-q", "master")
        for cmd in ("git fetch origin +master:master", "git fetch --unshallow", "git fetch --update-shallow origin", "git reset --soft HEAD~1"):
            self.passes(cmd)       # not this gate's: a fetch into a ref nobody has checked out and a soft reset change no tree; the git hook holds the ref in both

    def test_the_landing_token_is_not_written_by_a_command_or_an_edit(self):
        """TK-1085: land.sh writes <git-common-dir>/land-token; no shell command or file edit that reaches the gate names it (the routing from alpha_hooks.py is the next test)."""
        for cmd in ("echo 'a b' > .git/land-token", "printf x > \"$(git rev-parse --git-common-dir)/land-token\"", "cp x /r/.git/LAND-TOKEN", "echo x > .git/land_token",
                    "bash -c 'echo x > .git/land-token'", "rm -f .git/land-token"):
            self.assertEqual(gate_module(cmd, self.d), ["land-token"], cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            self.assertEqual([h[0] for h in land_gate.file_hits(tool, {key: "C:/r/.git/land-token"})], ["land-token"], tool)
        for cmd in ("bash tools/land.sh feature-x TK-1", "git log --grep land", "ls .git"):
            self.assertEqual(gate_module(cmd, self.d), [], cmd)
        self.assertEqual(land_gate.file_hits("Write", {"file_path": "C:/x/tools/portable-workflow/bin/land_lib.sh"}), [])

    def test_only_a_plain_read_may_name_the_guarded_file(self):
        """TK-1092 v2: an allow-list of one shape; the verifier's probes of 14.12 are all refused, the plain reads pass (the whole list: test_workflow_hooks.ReadOnlyCommand)."""
        R, T = "~/.claude/alpha-land-records.jsonl", ".git/land-token"
        for cmd in ("cat %s" % R, "grep -n LAND %s" % R, "tail -n 3 %s" % R, "Get-Content %s -Tail 3" % R, "git log -- %s" % R, "cat %s | tail -n 3" % R, "wc -l %s" % T,
                    "grep -n alpha-land-records tools/land.sh", "git log --grep land-token -3"):
            self.assertEqual(gate_module(cmd, self.d), [], cmd)
        for cmd in ("echo x >$null$HOME/.claude/alpha-land-records.jsonl", "cat <<EOF\n$(cp a %s)\nEOF" % R, "sed '1d' -i %s" % R, "sort -o%s %s" % (R, R), "sort -o %s x" % R,
                    "Write-Output (Remove-Item %s)" % R, "Write-Output @(Set-Content %s x)" % R, "tree -o %s" % R, "less --log-file=%s x" % R, "git -c core.pager='tee %s' log" % R,
                    "git diff --ext-diff -- %s" % R, "cat %s 2>/dev/null" % T, "echo x >> %s" % R, "ls ~/.claude/*", "ls %s*" % T, "sed -n '1,5p' %s" % R, "git commit -m \"the land-token guard\"",
                    "printf '%%s %%s' old new >$null$(git rev-parse --git-common-dir)/land-token", "cat %s; rm %s" % (T, T), "cat x | tee %s" % R):
            got = gate_module(cmd, self.d)
            self.assertIn(got[:1], (["land-records"], ["land-token"]), cmd)
        # no classifier handed in, or one that fails: the guard refuses, as before TK-1092
        self.assertEqual([h[0] for h in land_gate.hits("cat ~/.claude/alpha-land-records.jsonl", self.d, H.SC.split_segments, H.SC.git_sub, H.SC.unquote_words)], ["land-records"])
        self.assertEqual([h[0] for h in land_gate.hits("cat ~/.claude/alpha-land-records.jsonl", self.d, H.SC.split_segments, H.SC.git_sub, H.SC.unquote_words, 0, lambda c: 1 / 0)],
                         ["land-records"])
        self.assertEqual(gate("grep -n alpha-land-records tools/land.sh", self.d), [])      # the same through alpha_hooks.py's routing
        self.assertIn("land-records", gate("echo x >> ~/.claude/alpha-land-records.jsonl", self.d))

    def test_a_block_is_written_to_the_private_block_log(self):
        log = os.environ["ALPHA_HOOK_LOG"]
        self.assertFalse(os.path.exists(log))
        H.on_pretool({"tool_name": "Bash", "tool_input": {"command": "git merge x"}, "cwd": self.d})
        rows = [json.loads(l) for l in open(log, encoding="utf-8")]
        self.assertTrue(any(r["hook"] == "raw-merge-on-trunk" for r in rows), rows)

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
                    "git add a && git commit -m x", "bash -c 'git commit -m x'", "git pull origin master", "git pull --rebase", "git reset --hard HEAD~1"):
            self.denied(cmd)
        self.denied("git merge feature-x", tool="PowerShell")

    def test_records_file_is_denied_in_every_spelling(self):
        for cmd in ("echo x >> ~/.claude/alpha-land-records.jsonl", "echo x >> ~/.claude/ALPHA-LAND-RECORDS.JSONL", "cp x ~/.claude/alpha-land-*.jsonl",
                    "ALPHA_LAND_RECORDS=/tmp/mine.jsonl bash tools/land.sh b > l.log 2>&1", "alpha_land_records=/tmp/mine.jsonl bash tools/land.sh b > l.log 2>&1",
                    "HOME=/tmp/fake bash tools/land.sh b > l.log 2>&1", "home=/tmp/fake bash tools/land.sh b > l.log 2>&1", "export USERPROFILE=/tmp/f; bash tools/land.sh b > l.log 2>&1"):
            self.denied(cmd)
        for tool, key in (("Write", "file_path"), ("Edit", "file_path"), ("MultiEdit", "file_path"), ("NotebookEdit", "notebook_path")):
            out = self.run_hook({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": {key: "C:/Users/x/.claude/alpha-land-records.jsonl"}})
            self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny", tool)

    def test_a_plain_read_of_the_named_file_passes_the_real_entry_everything_else_is_denied(self):
        """TK-1092 v2: through `python -S alpha_hooks.py`, the installed way: the allow-list reaches the gate from shared_checks."""
        for cmd in ("grep -n alpha-land-records tools/land.sh", "cat ~/.claude/alpha-land-records.jsonl | tail -n 3", "tail -n 3 .git/land-token", "git log --grep land-token"):
            self.assertIsNone(self.shell(cmd), cmd)
            self.assertIsNone(self.shell(cmd, "PowerShell"), cmd)
        for cmd in ("cat x >> ~/.claude/alpha-land-records.jsonl", "ls ~/.claude/*", "echo 1 2 > .git/land-token", "rm .git/land-token", "echo x >$null$HOME/.claude/alpha-land-records.jsonl",
                    "sort -o~/.claude/alpha-land-records.jsonl x", "cat ~/.claude/alpha-land-records.jsonl 2>/dev/null",
                    "cp x ~/.claude/alpha-l*", "cp x ~/.claude/alpha-?and-records.jsonl", "cp x ~/.claude/alpha-[l]and-records.jsonl", "cp x ~/.claude/*"):   # a GLOB spelling reaches the gate too
            self.denied(cmd)

    def test_ordinary_commands_pass_the_real_entry(self):
        git(self.d, "checkout", "-q", "feature-x")
        for cmd in ("git merge master", "env FOO=1 git merge master", "bash -c 'git merge master'", "git commit -m x", "git cherry-pick master",
                    "git status", "git pull origin master", "bash tools/land.sh feature-x TK-1 > l.log 2>&1", "git log --merges", "git merge-base master feature-x"):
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
        git(self.d, "checkout", "-q", "feat-a")                            # a task-card commit (docs weight) after the LAND keeps it (LandWeight)
        os.makedirs(os.path.join(self.d, "kb", "task"))
        open(os.path.join(self.d, "kb", "task", "TK-3.md"), "w").write("n\n")
        git(self.d, "add", "kb")
        git(self.d, "commit", "-qm", "card")
        git(self.d, "checkout", "-q", "master")
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        record(self.d, "note", on="feat-a")                                # a review record after the LAND: record-only tail, the LAND holds (TAILFREE)
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        git(self.d, "checkout", "-q", "feat-a")                            # a commit with code moves the head: voided
        open(os.path.join(self.d, "c.txt"), "w").write("c\n")
        git(self.d, "add", "c.txt")
        git(self.d, "commit", "-qm", "code")
        git(self.d, "checkout", "-q", "master")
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
        fake = tempfile.mkdtemp()                       # land.sh calls the constant `gh`: a fake one first on PATH answers «failure»
        gh = os.path.join(fake, "gh")
        open(gh, "w", newline="\n").write("#!/bin/sh\necho failure\n")
        os.chmod(gh, 0o755)
        rc, out = land_env(self.d, "feat-a", PATH=fake + os.pathsep + os.environ["PATH"])
        self.assertEqual(rc, 1, out)
        self.assertIn("CI is red", out)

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

    def test_speed_word_in_a_docs_only_commit_does_not_arm_gate_3(self):
        """Gate 3 reads the speed words from the branch name and from the subjects of the commits that touch Rust / Cargo / src: a critic / notes commit (docs, kb) saying «speed» never arms it."""
        branch(self.d, "eng-a", {"src/scan.rs": "p\n"}, "tweak the scan")
        commit_on(self.d, "eng-a", {"docs/research/reviews/tk1-critic.md": "c\n"}, "critic record lines (scope, speed, FP / FN)")
        sha = commit_on(self.d, "eng-a", {"kb/task/TK-1.md": "n\n"}, "card: speed notes, perf and быстро")
        verdict("LAND eng-a %s" % sha[:9])
        rc, out = land(self.d, "--check", "eng-a")
        self.assertEqual(rc, 0, out)
        self.assertNotIn("Equiv", out)

    def test_speed_word_in_a_code_commit_still_arms_gate_3(self):
        branch(self.d, "eng-b", {"docs/research/reviews/tk1-critic.md": "c\n"}, "critic note")           # docs first, the code commit with the word on top
        sha = commit_on(self.d, "eng-b", {"src/scan.rs": "p\n"}, "speed up the scan")
        verdict("LAND eng-b %s" % sha[:9])
        self.refuses("eng-b", why="Equiv:")
        sha = branch(self.d, "pgo-c", {"src/scan.rs": "p\n"}, "tweak the scan")                          # the branch name carries the word
        verdict("LAND pgo-c %s" % sha[:9])
        self.refuses("pgo-c", why="Equiv:")
        sha = branch(self.d, "eng-d", {"Cargo.toml": "[package]\n"}, "быстрее: lto")                     # Cargo is engine code too
        verdict("LAND eng-d %s" % sha[:9])
        self.refuses("eng-d", why="Equiv:")
        record(self.d, "Equiv: %s deadbeef" % sha[:9])                                                   # and the Equiv line still lifts it
        rc, out = land(self.d, "--check", "eng-d")
        self.assertEqual(rc, 0, out)

    def test_speed_word_on_rust_under_kb_or_docs_does_not_arm_gate_3(self):
        """A verifier's counting script (kb/task/…/*.rs) is built by no crate: a «speed» subject over it and a review record never arms the gate (26.12, t3/tk1125-enter-at-once)."""
        branch(self.d, "eng-e", {"looks/src/a.rs": "p\n"}, "tweak the look")
        sha = commit_on(self.d, "eng-e", {"kb/task/TK-1/x-verify/a.rs": "v\n", "docs/research/reviews/tk1-verifier.md": "c\n"}, "the gap of A and B is speed and refusals")
        verdict("LAND eng-e %s" % sha[:9])
        rc, out = land(self.d, "--check", "eng-e")
        self.assertEqual(rc, 0, out)
        self.assertNotIn("Equiv", out)
        sha = branch(self.d, "pgo-f", {"kb/task/TK-1/x-verify/a.rs": "v\n", "docs/x/b.rs": "w\n"}, "count scripts")   # a branch word, but no engine code in the diff
        verdict("LAND pgo-f %s" % sha[:9])
        rc, out = land(self.d, "--check", "pgo-f")
        self.assertEqual(rc, 0, out)

    def test_speed_word_on_engine_code_beside_a_kb_file_still_arms_gate_3(self):
        for name, path in (("eng-g", "looks/src/a.rs"), ("eng-h", "crates/x/src/a.rs")):
            sha = branch(self.d, name, {path: "p\n", "kb/task/TK-1/x-verify/a.rs": "v\n"}, "speed up the look")
            verdict("LAND %s %s" % (name, sha[:9]))
            self.refuses(name, why="Equiv:")

    def test_a_land_holds_over_a_record_only_follow_up_and_lands(self):
        """TAILFREE: every path after the LAND sha is under docs/research/reviews/ or kb/task/ (any size, a card directory too) - the LAND holds; one other path voids it."""
        verdict("LAND feat-a %s" % self.sha[:9])
        head = commit_on(self.d, "feat-a", {"docs/research/reviews/tk1-critic.md": "c\n" * 60, "kb/task/TK-1/report.md": "r\n" * 60, "kb/task/TK-1.md": "n\n"}, "records")
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("record sha %s" % self.sha[:9], out)
        self.assertIn("record-only tail", out)
        sha2 = commit_on(self.d, "feat-a", {"src/a.rs": "x\n"}, "code after the LAND")                    # a Rust commit after the record-only tail voids it
        self.assertNotEqual(sha2, head)
        self.refuses("feat-a", why="verifier LAND record")
        verdict("LAND feat-a %s" % sha2[:9])                                                              # a new LAND on the new head, then records again
        commit_on(self.d, "feat-a", {"docs/research/reviews/tk1-critic2.md": "c\n"}, "more records")
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertEqual(len(git(self.d, "log", "-1", "--format=%P").split()), 2)

    def test_a_mixed_tail_voids_the_land(self):
        verdict("LAND feat-a %s" % self.sha[:9])
        commit_on(self.d, "feat-a", {"docs/research/reviews/tk1-critic.md": "c\n", "tools/x.py": "x\n"}, "records and a tool")
        self.refuses("feat-a", why="verifier LAND record")
        commit_on(self.d, "feat-a", {"docs/ARCHITECTURE.md": "x\n"}, "docs outside reviews")
        self.refuses("feat-a", why="verifier LAND record")

    def test_fix_needs_test_or_repro(self):
        sha = branch(self.d, "fix-x", {"src.py": "x\n"}, "fix the thing")
        verdict("LAND fix-x %s" % sha[:9])
        self.refuses("fix-x", why="Repro:")
        sha2 = branch(self.d, "fix-y", {"src.py": "y\n", "tests/test_y.py": "t\n"}, "fix the other thing")
        verdict("LAND fix-y %s" % sha2[:9])
        rc, out = land(self.d, "--check", "fix-y")
        self.assertEqual(rc, 0, out)

    def test_fix_rust_tests_file_counts_as_test(self):
        """foo_tests.rs and a <module>_tests/ directory are test files (the pattern knew only foo_test.rs); a look-alike (foo_testsuite.rs, contests.rs, tests.rs.md) is not."""
        for name, rel in (("fix-z", "src/foo_testsuite.rs"), ("fix-z2", "src/contests.rs"), ("fix-z3", "src/tests.rs.md")):
            sha = branch(self.d, name, {rel: "x\n"}, "fix the look-alike")
            verdict("LAND %s %s" % (name, sha[:9]))
            self.refuses(name, why="Repro:")
        for name, rel in (("fix-t1", "src/foo_tests.rs"), ("fix-t2", "src/foo_tests/mod.rs"), ("fix-t3", "src/foo_test.rs"), ("fix-t4", "src/foo/tests.rs")):
            sha = branch(self.d, name, {"src/foo.rs": "y\n", rel: "t\n"}, "fix the rust thing")
            verdict("LAND %s %s" % (name, sha[:9]))
            rc, out = land(self.d, "--check", name)
            self.assertEqual(rc, 0, "%s: %s" % (rel, out))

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

    def install_guard(self):
        """The git reference-transaction hook of the trunk (install.py --repo, TK-1085) into this test repo, from a throw-away home."""
        r = subprocess.run([sys.executable, os.path.join(HERE, "..", "portable-workflow", "install.py"), "--home", tempfile.mkdtemp(), "--repo", self.d],
                           capture_output=True, text=True, env=ENV)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        return os.path.join(self.d, ".git", "hooks", "reference-transaction")

    def test_lands_through_the_trunk_guard_and_leaves_no_token(self):
        self.install_guard()
        t0 = git(self.d, "rev-parse", "master")
        r = subprocess.run(["git", "commit", "-q", "--allow-empty", "-m", "x"], cwd=self.d, capture_output=True, text=True, env=ENV)     # a plain commit on the trunk: held
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("trunk guard: REFUSED", r.stderr)
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertNotEqual(git(self.d, "rev-parse", "master"), t0)
        self.assertEqual(len(git(self.d, "log", "-1", "--format=%P").split()), 2)
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "land-token")), "the token is removed after the landing")

    def test_a_refused_fast_forward_leaves_no_token_and_the_trunk_untouched(self):
        hook = self.install_guard()
        with open(hook, "w", newline="\n") as f:       # a hook that refuses even the right token: the failure path of the landing
            f.write('#!/bin/sh\n[ "$1" = prepared ] || exit 0\nwhile read -r o n r; do [ "$r" = refs/heads/master ] && { echo "denied" >&2; exit 1; }; done\nexit 0\n')
        t0 = git(self.d, "rev-parse", "master")
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("could not fast-forward", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "land-token")), "the token is removed on the failure path too (EXIT trap)")
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)

    def test_untracked_only_worktree_is_removed_with_its_files(self):
        """Owner: «После вливания надо удалять нахуя склад то этот» - logs and results (untracked / ignored) never keep a landed worktree."""
        wt = os.path.join(self.d, "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        os.makedirs(os.path.join(wt, "results"))
        open(os.path.join(wt, "run.log"), "w").write("x\n")
        open(os.path.join(wt, "results", "r.csv"), "w").write("1\n")
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertFalse(os.path.exists(wt))
        self.assertIn("(2 untracked files dropped)", out)
        self.assertFalse(git(self.d, "branch", "--list", "feat-a"))
        self.assertTrue(git(self.d, "tag", "-l", "archive/feat-a"))

    def test_worktree_with_a_tracked_edit_is_kept(self):
        wt = os.path.join(self.d, "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        open(os.path.join(wt, "b.txt"), "a").write("an uncommitted edit\n")
        open(os.path.join(wt, "run.log"), "w").write("x\n")
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(os.path.join(wt, "run.log")))             # nothing of it is touched
        self.assertIn("an uncommitted edit", open(os.path.join(wt, "b.txt")).read())
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))
        self.assertIn("it has tracked changes", out)

    def test_a_failed_git_status_keeps_the_worktree(self):
        wt = os.path.join(self.d, "wt")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        break_git_link(wt, self.d)     # a broken link: `git status` there exits non-zero
        open(os.path.join(wt, "run.log"), "w").write("x\n")
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(os.path.join(wt, "run.log")))              # a failed status is not a clean tree: nothing is removed
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))
        self.assertIn("git status failed", out)

    def test_a_live_childs_worktree_is_kept_after_landing(self):
        wt = os.path.join(self.d, "wt-agentlive2")
        git(self.d, "worktree", "add", "-q", wt, "feat-a")
        state = os.path.join(FAKE_HOME, ".claude", "children-t.json")
        open(state, "w").write(json.dumps({"live": [{"id": "x", "agent": "agentlive2"}], "done": []}))
        self.addCleanup(lambda: os.path.exists(state) and os.remove(state))
        verdict("LAND feat-a %s" % self.sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(wt))
        self.assertIn("a live child works in it", out)

    def test_kb_check_failure_aborts_merge(self):
        verdict("LAND feat-a %s" % self.sha[:9])
        cmds(self.d, {"kb": "false"})
        self.refuses("feat-a", why="kb check")
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def suite(self, cmd, allow=None):
        """land feat-a with the full-suite command `cmd` (and the allowlist file `allow`), both committed on the trunk."""
        verdict("LAND feat-a %s" % self.sha[:9])
        cmds(self.d, {"check": cmd, "check-allow": allow or "# none"})
        return land(self.d, "feat-a")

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
        ENV["LAND_LIVE_DAYS"] = NOTHING_IS_LIVE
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
        ENV["LAND_LIVE_DAYS"] = NOTHING_IS_LIVE
        try:
            rc, out = land(self.d, "--cleanup")
        finally:
            del ENV["LAND_LIVE_DAYS"]
        self.assertEqual(rc, 0, out)
        self.assertIn("would delete local old-1", out)
        self.assertNotIn("old-2", out)
        self.assertIn("(dry-run): local 1", out)
        self.assertTrue(git(self.d, "branch", "--list", "old-1"))
        ENV["LAND_LIVE_DAYS"] = NOTHING_IS_LIVE
        try:
            rc, out = land(self.d, "--cleanup", "--apply")
        finally:
            del ENV["LAND_LIVE_DAYS"]
        self.assertFalse(git(self.d, "branch", "--list", "old-1"))
        self.assertTrue(git(self.d, "branch", "--list", "old-2"))


def land_env(d, *a, **env):
    """land.sh with extra environment variables for this one call (ENV itself stays unchanged)."""
    r = subprocess.run([BASH, LAND, *a], cwd=d, capture_output=True, text=True, env=dict(ENV, **env))
    return r.returncode, r.stdout + r.stderr


class LandWeight(Isolated):
    """DOCS WEIGHT = a task card kb/task/TK-N.md or a handoff file in docs/plan/, nothing deleted, <= 40 changed lines (constants in land_weight.py; NO environment
    variable changes it): no verifier, the kb check instead of the suite; a LAND for an older head holds over a docs-weight tail; gates 3-5 read only a diff
    that holds code."""
    SUITE_BOOM = "echo 'FAILED tools/tests/test_x.py::T::test_a - the suite ran'; exit 1"

    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()
        cmds(self.d, {"check": self.SUITE_BOOM})      # every landing below that reaches the suite fails there: a docs-weight landing must never reach it

    def doc_branch(self, name="docs-a", files=None, msg="card line"):
        return branch(self.d, name, files or {"kb/task/TK-9.md": "line\n" * 5}, msg=msg)

    def test_docs_weight_lands_without_verifier_and_without_the_suite(self):
        self.doc_branch()
        rc, out = land_env(self.d, "docs-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("no verifier needed: docs weight", out)
        self.assertTrue(os.path.exists(os.path.join(self.d, "kb", "task", "TK-9.md")))
        branch(self.d, "plan", {"docs/plan/coord-handoff.md": "x\n"})          # a handoff file in docs/plan/ is the other allowed place
        rc, out = land_env(self.d, "plan")
        self.assertEqual(rc, 0, out)

    def test_docs_weight_still_runs_the_kb_check(self):
        self.doc_branch()
        cmds(self.d, {"kb": "false"})
        rc, out = land_env(self.d, "docs-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("kb check fails", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, "kb")))

    def test_every_other_place_keeps_the_verifier_and_the_suite(self):
        cases = {"big": {"kb/task/TK-9.md": "x\n" * 41},                              # 41 changed lines
                 "report": {"kb/task/TK-9/report.md": "x\n"},                         # the card's directory, not the card file
                 "decision": {"kb/decision/В-1.md": "x\n"}, "rule": {"kb/rule/r.md": "x\n"}, "protocol": {"kb/protocol/p.md": "x\n"},
                 "runbook": {"kb/runbook/r.md": "x\n"}, "machine": {"kb/machine/m.md": "x\n"}, "source": {"kb/source/SRC-1.md": "x\n"},
                 "research": {"docs/research/RULEBOOK.md": "x\n"}, "otherdocs": {"docs/ARCHITECTURE.md": "x\n"}, "frozen": {"docs/plan/BUSINESS-TASK.md": "x\n"}, "plansub": {"docs/plan/sub/handoff.md": "x\n"},
                 "agents": {"AGENTS.md": "x\n"}, "tool": {"tools/x.py": "x\n"}, "claude": {".claude/hooks/x.py": "x\n"}, "src": {"src/a.rs": "x\n"},
                 "mixed": {"kb/task/TK-9.md": "x\n", "src.rs": "x\n"}}
        for name, files in cases.items():
            branch(self.d, name, files)
            rc, out = land_env(self.d, name)
            self.assertEqual(rc, 1, name + out)
            self.assertIn("verifier LAND", out, name)

    def test_deleting_a_card_is_not_docs_weight(self):
        git(self.d, "checkout", "-q", "-b", "seed")
        os.makedirs(os.path.join(self.d, "kb", "task"))
        open(os.path.join(self.d, "kb", "task", "TK-1.md"), "w").write("o\n")
        git(self.d, "add", "kb")
        git(self.d, "commit", "-qm", "seed")
        git(self.d, "checkout", "-q", "master")
        git(self.d, "merge", "-q", "--ff-only", "seed")
        git(self.d, "checkout", "-qb", "del")
        git(self.d, "rm", "-q", "kb/task/TK-1.md")
        git(self.d, "commit", "-qm", "drop")
        git(self.d, "checkout", "-q", "master")
        rc, out = land_env(self.d, "del")
        self.assertEqual(rc, 1, out)
        self.assertIn("verifier LAND", out)

    def test_forty_lines_is_still_docs_weight(self):
        branch(self.d, "edge", {"kb/task/TK-9.md": "x\n" * 40})
        rc, out = land_env(self.d, "edge")
        self.assertEqual(rc, 0, out)

    def test_no_environment_variable_changes_the_gate(self):
        """The verifier's probe: LAND_DOCS_DIRS / LAND_DOCS_MAX_LINES / LAND_TASK_DIR (and the old Chronicle command) landed a src edit with rc=0."""
        env = {"LAND_DOCS_DIRS": "src tools kb docs .", "LAND_DOCS_MAX_LINES": "100000", "LAND_TASK_DIR": ".", "LAND_CHRON_CMD": "true",
               "LAND_DOCS_ALLOW": ".*", "LAND_ALLOW": ".*"}
        for name, files in {"src": {"src/a.rs": "x\n"}, "big": {"kb/task/TK-9.md": "x\n" * 500}, "rule": {"kb/rule/r.md": "x\n"},
                            "report": {"kb/task/TK-9/report.md": "x\n"}}.items():
            branch(self.d, name, files)
            rc, out = land_env(self.d, name, **env)
            self.assertEqual(rc, 1, name + out)
            self.assertIn("verifier LAND", out, name)
            self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.doc_branch()                                   # and a real card line still lands under the same environment
        rc, out = land_env(self.d, "docs-a", **env)
        self.assertEqual(rc, 0, out)

    def test_docs_weight_unit_values_come_from_arguments(self):
        sys.path.insert(0, os.path.join(os.path.dirname(LAND), "portable-workflow", "bin"))
        import land_weight as lw
        ch = [("M", "kb/task/TK-1.md", 3, 2)]
        card = (r"^kb/task/TK-[0-9]+\.md$",)
        self.assertTrue(lw.docs_weight(ch, card)[0])
        self.assertFalse(lw.docs_weight(ch)[0])                                           # not on the default allowlist (handoff files in docs/plan/ only)
        self.assertFalse(lw.docs_weight(ch, card, max_lines=4)[0])                        # 5 changed lines > 4
        self.assertFalse(lw.docs_weight([("D", "kb/task/TK-1.md", 0, 3)], card)[0])
        self.assertFalse(lw.docs_weight([("M", "kb/task/TK-1.md", None, None)], card)[0])  # binary
        self.assertFalse(lw.docs_weight([("M", "tools/x.py", 1, 0)], (r".*",))[0])        # a rule file is never docs weight, whatever the allowlist
        self.assertFalse(lw.docs_weight([("M", "kb/rule/r.md", 1, 0)], card)[0])

    def test_tail_free_unit_values_come_from_arguments(self):
        sys.path.insert(0, os.path.join(os.path.dirname(LAND), "portable-workflow", "bin"))
        import land_weight as lw
        pat = (r"^(docs/research/reviews|kb/task)/",)
        self.assertTrue(lw.tail_free([("M", "docs/research/reviews/a.md", 900, 3), ("A", "kb/task/TK-1/r.csv", 5, 0)], pat)[0])   # any size, any status
        self.assertTrue(lw.tail_free([], pat)[0])                                                                                     # same tree
        self.assertFalse(lw.tail_free([("M", "docs/research/RULEBOOK.md", 1, 0)], pat)[0])
        self.assertFalse(lw.tail_free([("M", "kb/decision/В-1.md", 1, 0)], pat)[0])
        self.assertFalse(lw.tail_free([("M", "docs/research/reviews/a.md", 1, 0), ("M", "src/a.rs", 1, 0)], pat)[0])
        self.assertFalse(lw.tail_free([("M", "docs/research/reviews/a.md", 1, 0)], ())[0])                                            # no pattern = the rule is off (the portable land.sh)

    def test_a_land_stays_valid_over_a_docs_weight_tail_only(self):
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        os.makedirs(os.path.join(self.d, "kb", "task"))
        open(os.path.join(self.d, "kb", "task", "TK-1.md"), "w").write("Next: x\n")
        git(self.d, "add", "kb")
        git(self.d, "commit", "-qm", "card line after the LAND")
        git(self.d, "checkout", "-q", "master")
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("record sha %s" % sha[:9], out)
        git(self.d, "checkout", "-q", "feat-a")                 # a code commit voids it
        open(os.path.join(self.d, "c.py"), "w").write("c\n")
        git(self.d, "add", "c.py")
        git(self.d, "commit", "-qm", "code")
        git(self.d, "checkout", "-q", "master")
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("verifier LAND", out)

    def test_a_later_return_voids_the_record_even_over_a_docs_tail(self):
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        git(self.d, "checkout", "-q", "feat-a")
        os.makedirs(os.path.join(self.d, "kb", "task"))
        open(os.path.join(self.d, "kb", "task", "TK-2.md"), "w").write("n\n")
        git(self.d, "add", "kb")
        git(self.d, "commit", "-qm", "card")
        head = git(self.d, "rev-parse", "HEAD")
        git(self.d, "checkout", "-q", "master")
        verdict("RETURN feat-a %s" % head[:9])
        rc, out = land(self.d, "--check", "feat-a")
        self.assertEqual(rc, 1, out)

    def test_gates_3_to_5_skip_a_diff_without_code(self):
        files = {"kb/task/TK-9/audit.md": "x\n" * 50}          # not docs weight (new report file) but no code: the verifier still decides
        for name, msg in (("fixes-audit", "TK-9: read-only audit, fixes nothing"), ("perf-audit", "speed audit of the pgo build")):
            branch(self.d, name, files, msg=msg)
            sha = git(self.d, "rev-parse", name)
            verdict("LAND %s %s" % (name, sha[:9]))
            rc, out = land(self.d, "--check", name)
            self.assertEqual(rc, 0, out)
        branch(self.d, "fix-code", {"tools/x.py": "x\n"}, msg="fix the thing")      # code in the diff: the fix gate still reads it
        verdict("LAND fix-code %s" % git(self.d, "rev-parse", "fix-code")[:9])
        rc, out = land(self.d, "--check", "fix-code")
        self.assertEqual(rc, 1, out)
        self.assertIn("Repro", out)

    def test_land_pytest_parallel_serial_group_and_fallback(self):
        t = tempfile.mkdtemp()
        open(os.path.join(t, "test_a.py"), "w").write("def test_ok():\n    assert True\n")
        open(os.path.join(t, "test_s.py"), "w").write("import pytest\n@pytest.mark.serial\ndef test_alone():\n    assert True\n")
        helper = os.path.join(os.path.dirname(LAND), "portable-workflow", "bin", "land_pytest.py")
        clean = {k: v for k, v in os.environ.items() if k not in ("LAND_PYTEST_JOBS", "LAND_PYTEST_DIST")}      # srv's land_remote may set the worker count / xdist mode of ITS run (TK-1097 item 7): this test asks for the defaults
        run = lambda **e: subprocess.run([sys.executable, helper, "-q", "-p", "no:cacheprovider", "."], capture_output=True, text=True, cwd=t, env=dict(clean, **e))
        r = run()
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("phase 2 (serial group)", r.stdout)
        self.assertIn("-n auto", r.stdout)
        r = run(LAND_PYTEST_SERIAL="1")                 # the xdist-absent path: serial, still the whole suite
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertNotIn("-n auto", r.stdout)
        open(os.path.join(t, "test_s.py"), "a").write("\n@pytest.mark.serial\ndef test_bad():\n    assert False\n")
        self.assertNotEqual(run().returncode, 0)        # a failure in the serial group fails the run

    def test_land_pytest_passes_only_on_a_count(self):
        """PASS = exit 0 AND passed >= 1 AND no failed / error AND collected == passed + skipped + xfailed (+ xpassed); everything else is a REFUSED line and a non-zero exit."""
        helper = os.path.join(os.path.dirname(LAND), "portable-workflow", "bin", "land_pytest.py")

        def case(files, *args, **env):
            t = tempfile.mkdtemp()
            for name, text in files.items():
                open(os.path.join(t, name), "w").write(text)
            r = subprocess.run([sys.executable, helper, "-q", "-p", "no:cacheprovider", *args, "."], capture_output=True, text=True, cwd=t,
                               env=dict(os.environ, LAND_PYTEST_SERIAL="1", **env))
            return r.returncode, r.stdout + r.stderr
        ok = "def test_ok():\n    assert True\n"
        rc, out = case({"test_a.py": ok, "test_b.py": "import pytest\n@pytest.mark.skip\ndef test_s():\n    pass\n@pytest.mark.xfail\ndef test_x():\n    assert False\n"})
        self.assertEqual(rc, 0, out)
        self.assertIn("land_pytest: PASS - 3 collected = 1 passed + 1 skipped + 1 xfailed", out)
        rc, out = case({"test_a.py": "x = 1\n"})                                                    # nothing collected
        self.assertNotEqual(rc, 0, out)
        self.assertIn("REFUSED", out)
        rc, out = case({"test_a.py": "import pytest\n@pytest.mark.skip\ndef test_s():\n    pass\n"})   # collected, none passed
        self.assertNotEqual(rc, 0, out)
        self.assertIn("no test passed", out)
        rc, out = case({"test_a.py": ok + "def test_bad():\n    assert False\n"})
        self.assertNotEqual(rc, 0, out)
        self.assertIn("REFUSED", out)
        rc, out = case({"test_a.py": ok, "test_b.py": "def test_c(:\n"})                              # a collection error
        self.assertNotEqual(rc, 0, out)
        self.assertIn("REFUSED", out)
        rc, out = case({"test_a.py": ok}, "-k", "nomatch")                                           # everything deselected
        self.assertNotEqual(rc, 0, out)
        self.assertIn("REFUSED", out)
        # the door that was shown by a probe: a pytest.ini of the tested tree with `addopts = -k nomatch` deselected the whole suite and the old exit-5 rule called it a pass
        rc, out = case({"test_a.py": ok + "def test_bad():\n    assert False\n", "pytest.ini": "[pytest]\naddopts = -k nomatch\n"})
        self.assertNotEqual(rc, 0, out)
        self.assertIn("1 failed", out)                                                               # addopts neutralised: the failing test ran
        rc, out = case({"test_a.py": ok, "pytest.ini": "[pytest]\naddopts = -k nomatch\n"})
        self.assertEqual(rc, 0, out)
        self.assertIn("PASS - 1 collected = 1 passed", out)

    def old_merged(self, name, files=None, utime=True, days=3):
        """A branch with one commit dated `days` ago, merged into master with --no-ff, a worktree whose files are `days` old. Returns the worktree path."""
        old = "%d +0000" % (__import__("time").time() - days * 86400)
        env = dict(ENV, GIT_AUTHOR_DATE=old, GIT_COMMITTER_DATE=old)
        git(self.d, "checkout", "-qb", name)
        for f, text in (files or {name + ".txt": name + "\n"}).items():
            open(os.path.join(self.d, f), "w").write(text)
            git(self.d, "add", f)
        subprocess.run(["git", "commit", "-qm", name], cwd=self.d, env=env, check=True)
        git(self.d, "checkout", "-q", "master")
        git(self.d, "merge", "-q", "--no-ff", "-m", "m " + name, name)
        wt = os.path.join(self.d, "wt-" + name)
        git(self.d, "worktree", "add", "-q", wt, name)
        if utime:
            self.age(wt, days)
        return wt

    def age(self, path, days=3):
        t = __import__("time").time() - days * 86400
        for root, _, files in os.walk(path):
            for f in files:
                os.utime(os.path.join(root, f), (t, t))

    def test_sweep_removes_only_idle_merged_worktrees_and_keeps_the_rest_with_a_reason(self):
        ign = {".gitignore": "data/\n__pycache__/\n"}
        clean = self.old_merged("clean")
        cache = self.old_merged("cache", dict(ign, **{"cache.txt": "c\n"}))
        os.makedirs(os.path.join(cache, "__pycache__"))
        open(os.path.join(cache, "__pycache__", "a.pyc"), "w").write("x")
        self.age(cache)
        data = self.old_merged("withdata", dict(ign, **{"d.txt": "d\n"}))
        os.makedirs(os.path.join(data, "data"))
        open(os.path.join(data, "data", "big.bin"), "w").write("x")
        self.age(data)
        untracked = self.old_merged("untracked")
        open(os.path.join(untracked, "notes.txt"), "w").write("n")
        self.age(untracked)
        edited = self.old_merged("edited")                                      # a TRACKED modification keeps it
        open(os.path.join(edited, "edited.txt"), "a").write("more\n")
        self.age(edited)
        young_files = self.old_merged("youngfiles", utime=False)             # an old commit but files written just now
        young_commit = os.path.join(self.d, "wt-youngcommit")                  # a commit made just now
        branch(self.d, "youngcommit", {"yc.txt": "y\n"})
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "youngcommit")
        git(self.d, "worktree", "add", "-q", young_commit, "youngcommit")
        self.age(young_commit)
        live = self.old_merged("worker-agentlive1")
        state = os.path.join(FAKE_HOME, ".claude", "children-t.json")
        open(state, "w").write(json.dumps({"live": [{"id": "x", "agent": "agentlive1"}], "done": []}))
        self.addCleanup(lambda: os.path.exists(state) and os.remove(state))
        bare = branch(self.d, "bare", {"bare.txt": "b\n"}) and git(self.d, "merge", "-q", "--no-ff", "-m", "m", "bare")
        branch(self.d, "unmerged", {"u.txt": "u\n"})
        git(self.d, "tag", "archive/bare", "bare")
        before = git(self.d, "branch", "--list")
        rc, out = land(self.d, "--sweep")
        self.assertEqual(rc, 0, out)
        self.assertEqual(git(self.d, "branch", "--list"), before)               # the dry run changes nothing
        for n, why in (("edited", "tracked changes"), ("youngfiles", "file newer than 24 h"),
                       ("youngcommit", "last commit < 24 h"), ("worker-agentlive1", "live child")):
            self.assertIn("wt-%s (%s): %s" % (n, n, why), out, n)
        self.assertIn("would remove worktree", out)
        self.assertIn("worktrees removed 4", out)                               # clean, cache, withdata, untracked (untracked / ignored files do not keep one)
        self.assertIn("branches deleted 5", out)                                # + bare
        rc, out = land(self.d, "--sweep", "--apply")
        self.assertEqual(rc, 0, out)
        self.assertIn("(1 untracked files dropped)", out)                       # the count line of the removal
        for gone in (clean, cache, data, untracked):
            self.assertFalse(os.path.exists(gone), gone)
        for kept in (edited, young_files, young_commit, live):
            self.assertTrue(os.path.exists(kept), kept)
        self.assertIn("more", open(os.path.join(edited, "edited.txt")).read())    # a tracked edit survives
        for b in ("clean", "cache", "withdata", "untracked", "bare"):
            self.assertFalse(git(self.d, "branch", "--list", b), b)
            self.assertTrue(git(self.d, "tag", "-l", "archive/" + b), b)           # the landing's archive tag is made first
        for b in ("edited", "youngfiles", "youngcommit", "worker-agentlive1", "unmerged"):
            self.assertTrue(git(self.d, "branch", "--list", b), b)

    def test_sweep_keeps_a_worktree_whose_git_status_fails(self):
        broken = self.old_merged("broken")
        break_git_link(broken, self.d)     # a broken link: `git status` there exits non-zero
        rc, out = land(self.d, "--sweep", "--apply")
        self.assertEqual(rc, 0, out)
        self.assertIn("wt-broken (broken): git status failed", out)
        self.assertTrue(os.path.exists(os.path.join(broken, "broken.txt")))
        self.assertTrue(git(self.d, "branch", "--list", "broken"))
        self.assertIn("worktrees removed 0", out)

    def test_sweep_keeps_the_current_and_main_worktree_branch(self):
        branch(self.d, "cur", {"cur.txt": "c\n"})
        git(self.d, "merge", "-q", "--no-ff", "-m", "m", "cur")
        git(self.d, "checkout", "-q", "cur")
        rc, out = land(self.d, "--sweep", "--apply")
        self.assertEqual(rc, 0, out)
        self.assertTrue(git(self.d, "branch", "--list", "cur"))
        self.assertIn("kept: current 1", out)

    def test_sweep_is_not_steered_by_the_environment(self):
        w = self.old_merged("fresh", days=0)                                    # created just now
        rc, out = land_env(self.d, "--sweep", "--apply", LAND_SWEEP_DAYS="-1", LAND_LIVE_DAYS="0")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(w))
        self.assertTrue(git(self.d, "branch", "--list", "fresh"))


class LandPython(Isolated):
    """The interpreter of the script steps is the first of python python3 py that can import pytest; a missing pytest is a refusal, never a failed test."""
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()
        self.sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % self.sha[:9])

    def run_with(self, spec, *a):
        fake, log = fake_pythons(spec)
        rc, out = land_env(self.d, *a, PATH=fake + os.pathsep + os.environ["PATH"])
        calls = open(log).read() if os.path.exists(log) else ""
        return rc, out, calls

    def test_python3_without_pytest_ahead_of_a_good_python_is_not_used(self):
        rc, out, calls = self.run_with({"python3": "nopytest", "python": "good"}, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("python -S", calls)   # the good one ran the weight helper
        self.assertNotIn("python3 -S", calls)

    def test_a_python_without_pytest_is_skipped_for_the_next_candidate(self):
        rc, out, calls = self.run_with({"python": "nopytest", "python3": "good"}, "--check", "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("python3 -S", calls)
        self.assertNotIn("python -S", calls)

    def test_the_suite_runs_under_the_chosen_interpreter(self):
        cmds(self.d, {"check": '"$LAND_PYTHON" -c "print(7)"'})
        rc, out, calls = self.run_with({"python": "nopytest", "python3": "good"}, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertIn("python3 -c print(7)", calls)
        self.assertNotIn("python -c print(7)", calls)

    def test_no_candidate_with_pytest_is_one_loud_refusal_naming_them(self):
        rc, out, calls = self.run_with({"python": "nopytest", "python3": "broken", "py": "nopytest"}, "--check", "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertEqual(out.count("REFUSED"), 1, out)
        for word in ("python (no pytest)", "python3 (does not run)", "py (no pytest)"):
            self.assertIn(word, out)
        self.assertNotIn("FAILED", out)


class TrunkCommands(Isolated):
    """The suite / kb / card commands are files committed on the trunk: no environment variable, no file of the branch being landed replaces or skips them."""
    FAIL = "echo 'FAILED tools/tests/test_x.py::T::test_a - boom'; exit 1"

    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()

    def code_branch(self, name="feat-a", files=None):
        sha = branch(self.d, name, files)
        verdict("LAND %s %s" % (name, sha[:9]))

    def test_environment_cannot_replace_the_suite_or_the_kb_check(self):
        cmds(self.d, {"check": self.FAIL})
        self.code_branch()
        rc, out = land_env(self.d, "feat-a", LAND_TEST_CMD="true", LAND_TEST_ALLOW="tools/tests/test_x.py::T::test_a")
        self.assertEqual(rc, 1, out)
        self.assertIn("full suite fails", out)
        cmds(self.d, {"check": "true", "kb": "false"})
        rc, out = land_env(self.d, "feat-a", LAND_KB_CMD="true")
        self.assertEqual(rc, 1, out)
        self.assertIn("kb check fails", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    SUITE = '"$LAND_PYTHON" "$LAND_PYTEST" -q -p no:cacheprovider tests_x/'

    def failing_suite_on_trunk(self):
        os.makedirs(os.path.join(self.d, "tests_x"))
        open(os.path.join(self.d, "tests_x", "test_a.py"), "w").write("def test_ok():\n    assert True\n\ndef test_bad():\n    assert False\n")
        git(self.d, "add", "tests_x")
        cmds(self.d, {"check": self.SUITE})

    def test_hostile_environment_cannot_turn_a_failing_suite_into_a_landing(self):
        """The class behind LAND_TEST_CMD / PYTEST_ADDOPTS: the checks run under `env -i` + a whitelist. A fake `pytest` on PYTHONPATH reports a pass."""
        self.failing_suite_on_trunk()
        self.code_branch()
        fake = tempfile.mkdtemp()
        open(os.path.join(fake, "pytest.py"), "w").write("print('1 tests collected in 0.01s')\nprint('1 passed in 0.01s')\n")
        for name, env in (("addopts -k", {"PYTEST_ADDOPTS": "-k x"}), ("addopts --collect-only", {"PYTEST_ADDOPTS": "--collect-only"}),
                          ("PYTHONPATH fake pytest", {"PYTHONPATH": fake}), ("LAND_ names", {"LAND_TEST_CMD": "true", "LAND_PYTEST_SERIAL": "1"})):
            rc, out = land_env(self.d, "feat-a", **env)
            self.assertEqual(rc, 1, name + out)
            self.assertIn("full suite fails", out, name)
            self.assertIn("test_bad", out, name)
        rc, out = land_env(self.d, "feat-a")                       # control: the same landing, no hostile variable, is refused for the same reason only
        self.assertEqual(rc, 1, out)
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_a_killed_landing_leaves_the_trunk_untouched(self):
        """The merge and the suite run in a temporary worktree: a hard kill during the suite (a T3 restart) leaves no MERGE_HEAD, nothing staged, the trunk head unmoved."""
        import time
        marker, release = (os.path.join(tempfile.mkdtemp(), n).replace("\\", "/") for n in ("suite-started", "release"))
        # TK-1097 item 8: the check waits for a file the test creates AFTER the kill (it used to `sleep 8`, and the test slept 12 s to outwait a survivor): a check that survived the kill reacts within 0.1 s
        cmds(self.d, {"check": "touch '%s'; while [ ! -f '%s' ]; do sleep 0.1; done" % (marker, release)})
        self.code_branch()
        head = git(self.d, "rev-parse", "HEAD")
        p = subprocess.Popen([BASH, LAND, "feat-a"], cwd=self.d, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=(sys.platform != "win32"))
        for _ in range(3600):
            if os.path.exists(marker) or p.poll() is not None:
                break
            time.sleep(0.05)
        self.assertTrue(os.path.exists(marker), "the suite never started: " + (p.stdout.read().decode("utf-8", "replace") if p.poll() is not None else "still running"))
        kill_tree(p)    # no trap can run on a hard kill: the trunk must already be untouched
        p.stdout.close()
        open(release, "w").close()      # a check that lived through the kill (Windows: `taskkill /T` does not reach the `env -i bash -c` it started) ends now, and a LANDING that lived through it would move the trunk
        t_end = time.time() + 5
        while time.time() < t_end:      # 5 s of watching the trunk (TK-1097 item 8; a fixed 12 s sleep before, the check ending at 8 s of it): the survivor's check ends within 0.1 s, its fast-forward follows within seconds
            self.assertEqual(git(self.d, "rev-parse", "HEAD"), head, "a landing survived the kill and moved the trunk")
            time.sleep(0.1)
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")))
        self.assertEqual(git(self.d, "status", "--porcelain"), "")
        self.assertEqual(git(self.d, "rev-parse", "HEAD"), head)
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))
        cmds(self.d, {"check": "test -d . && test -f b.txt"})             # the leftover of the killed landing does not block the next one
        rc, out = land_env(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_a_good_suite_lands(self):
        os.makedirs(os.path.join(self.d, "tests_x"))
        open(os.path.join(self.d, "tests_x", "test_a.py"), "w").write("def test_ok():\n    assert True\n")
        git(self.d, "add", "tests_x")
        cmds(self.d, {"check": self.SUITE})
        self.code_branch()
        rc, out = land_env(self.d, "feat-a")
        self.assertEqual(rc, 0, out)

    EVIL_INI = "[pytest]\naddopts = -k test_ok\n"
    EVIL_CONF = "def pytest_collection_modifyitems(config, items):\n    items[:] = [i for i in items if 'bad' not in i.name]\n"

    def test_config_and_conftest_above_the_merged_tree_are_never_read(self):
        """The verifier's probe: TMPDIR holding a pytest.ini + conftest.py landed a failing test. The merge worktree is <git-dir>/land-tmp/<branch>, and pytest is pinned to the tree
        (-c, --rootdir, --confcutdir): neither $TMPDIR nor the trunk checkout (the repository root, a folder above the worktree) can hold a config or a conftest that counts."""
        self.failing_suite_on_trunk()
        self.code_branch()
        evil = tempfile.mkdtemp()
        open(os.path.join(evil, "pytest.ini"), "w").write(self.EVIL_INI)
        open(os.path.join(evil, "conftest.py"), "w").write(self.EVIL_CONF)
        rc, out = land_env(self.d, "feat-a", TMPDIR=evil, TMP=evil, TEMP=evil)
        self.assertEqual(rc, 1, out)
        self.assertIn("test_bad", out)
        open(os.path.join(self.d, "pytest.ini"), "w").write(self.EVIL_INI)       # untracked files in the trunk checkout root = a folder above the worktree
        open(os.path.join(self.d, "conftest.py"), "w").write(self.EVIL_CONF)
        rc, out = land_env(self.d, "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("test_bad", out)
        self.assertFalse(os.path.exists(os.path.join(self.d, "b.txt")))

    def test_the_merge_worktree_is_under_the_git_directory(self):
        where = os.path.join(tempfile.mkdtemp(), "pwd.txt").replace("\\", "/")
        cmds(self.d, {"check": "pwd > '%s'" % where})
        self.code_branch()
        rc, out = land_env(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertTrue(open(where).read().strip().endswith("/.git/land-tmp/feat-a"), open(where).read())
        self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "land-tmp", "feat-a")))   # removed on exit

    def test_the_branch_cannot_replace_the_trunk_commands(self):
        cmds(self.d, {"check": self.FAIL, "kb": "false"})
        self.code_branch(files={"b.txt": "b\n", ".claude/land-check": "true\n", ".claude/land-kb": "true\n", ".claude/land-check-allow": "tools/tests/test_x.py::T::test_a\n"})
        rc, out = land_env(self.d, "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("kb check fails", out)       # the trunk's kb command ran, not the branch's `true`
        cmds(self.d, {"kb": "true"})
        rc, out = land_env(self.d, "feat-a")
        self.assertEqual(rc, 1, out)
        self.assertIn("full suite fails", out)     # the trunk's failing check ran and the branch's allowlist was not read

    def test_a_missing_command_file_is_a_refusal_not_a_skip(self):
        self.code_branch()
        for n in ("card", "kb", "check"):
            git(self.d, "rm", "-q", ".claude/land-" + n)
            git(self.d, "commit", "-qm", "rm " + n)
            rc, out = land_env(self.d, "--check", "feat-a")
            self.assertEqual(rc, 1, out)
            self.assertIn("no .claude/land-" + n, out)
            git(self.d, "revert", "--no-edit", "HEAD")


class CardGate(Isolated):
    """tools/kb.py cardgate in the preconditions: a done card without «State» / «Algorithm:» is refused before the merge and before any test command."""
    FULL = ("---\nid: TK-1\ntype: task\nstatus: done\ntitle: t\ndate: 2026-12-11\nlinks: []\nsupersedes: []\n---\n"
            "Algorithm: variants — a, b; measurement — c; chosen — a because d.\n\n## State\nok\n\n## Weak points\n- x\n\n## Development\n- y\n")

    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()
        os.makedirs(os.path.join(self.d, "tools"))
        shutil.copy(os.path.join(os.path.dirname(LAND), "kb.py"), os.path.join(self.d, "tools", "kb.py"))
        os.makedirs(os.path.join(self.d, "kb", "task"))
        open(os.path.join(self.d, "kb", "kb.toml"), "w", encoding="utf-8").write('title = "T"\n[check]\norphans = "off"\n')
        git(self.d, "add", "tools", "kb")
        git(self.d, "commit", "-qm", "kb tool")
        self.marker = os.path.join(tempfile.mkdtemp(), "suite-ran").replace("\\", "/")
        cmds(self.d, {"card": '"$LAND_PYTHON" tools/kb.py cardgate "$LAND_TRUNK" "$LAND_BRANCH"', "check": "touch '%s'" % self.marker})

    def card_branch(self, name, text, extra=None):
        files = {"kb/task/TK-1.md": text}
        files.update(extra or {})
        sha = branch(self.d, name, files)
        verdict("LAND %s %s" % (name, sha[:9]))

    def test_card_without_state_is_refused_before_any_test_command(self):
        for name, extra in (("card-only", None), ("with-code", {"tools/x.py": "x = 1\n"})):   # docs weight, and a code diff that needs the suite
            self.card_branch(name, self.FULL.replace("## State\nok\n", "## Next\nok\n"), extra)
            rc, out = land_env(self.d, name)
            self.assertEqual(rc, 1, out)
            self.assertIn("kb card gate", out)
            self.assertIn("State", out)
            self.assertFalse(os.path.exists(self.marker), name)
            self.assertFalse(os.path.exists(os.path.join(self.d, ".git", "MERGE_HEAD")), name)   # refused before the merge started
            rc, out = land_env(self.d, "--check", name)                                # the preconditions alone say it too
            self.assertEqual(rc, 1, out)

    def test_card_without_algorithm_is_refused(self):
        self.card_branch("no-algo", self.FULL.replace("Algorithm:", "Note:"))
        rc, out = land_env(self.d, "no-algo")
        self.assertEqual(rc, 1, out)
        self.assertIn("Algorithm", out)

    def test_complete_card_lands_and_the_suite_runs(self):
        self.card_branch("good", self.FULL, {"tools/x.py": "x = 1\n"})
        rc, out = land_env(self.d, "good")
        self.assertEqual(rc, 0, out)
        self.assertTrue(os.path.exists(self.marker))

    def test_a_card_that_was_already_done_is_not_asked_again(self):
        self.card_branch("old", self.FULL)
        land_env(self.d, "old")
        self.card_branch("again", self.FULL.replace("## State\nok\n", "## Next\nok\n"))
        rc, out = land_env(self.d, "again")
        self.assertEqual(rc, 0, out)


PW = os.path.abspath(os.path.join(HERE, "..", "portable-workflow"))


class InstallGate(Isolated):
    """TK-1091 (turbo-critic v2 item 3): a repo that carries tools/portable-workflow/install.py is landed only while the installed copy (~/.claude + the trunk guard) equals it, and a landing whose
    diff touches the workflow source installs it as the last step. Scratch repos with a copy of the source, a private home per test (nothing of the owner's ~/.claude is read or written)."""
    def setUp(self):
        super().setUp()
        self.home = tempfile.mkdtemp()
        self.envh = {"HOME": self.home, "USERPROFILE": self.home}
        recs = os.path.join(self.home, ".claude", os.path.basename(RECS))
        os.makedirs(os.path.dirname(recs))
        open(recs, "w").close()
        p = mock.patch.object(land_gate, "RECORDS", recs)           # the verdict goes where land.sh (this home) reads it
        p.start()
        self.addCleanup(p.stop)
        self.d = repo()
        src = os.path.join(self.d, "tools", "portable-workflow")
        ignore = shutil.ignore_patterns("__pycache__", "*.pyc")      # the code the installer copies: real files (the test edits them)
        shutil.copytree(os.path.join(PW, "hooks"), os.path.join(src, "hooks"), ignore=ignore)
        shutil.copytree(os.path.join(PW, "bin"), os.path.join(src, "bin"), ignore=ignore)
        shutil.copy(os.path.join(PW, "install.py"), src)
        for rel, text in (("agents/executor.md", "stub\n"), ("skills/poteto-portable/SKILL.md", "stub\n"), ("CLAUDE.md", "stub\n")):
            os.makedirs(os.path.dirname(os.path.join(src, rel)), exist_ok=True)   # the documents the installer wants to find: stubs, so this test reads none of the real ones
            open(os.path.join(src, rel), "w", newline="\n").write(text)
        git(self.d, "add", "tools")
        git(self.d, "commit", "-qm", "the workflow source")
        self.assertEqual(self.install().returncode, 0)

    def install(self, *a):
        return subprocess.run([sys.executable, os.path.join(self.d, "tools", "portable-workflow", "install.py"), *a, "--repo", self.d],
                              capture_output=True, text=True, env=dict(ENV, **self.envh))

    def in_sync(self):
        r = self.install("--check")
        return r.returncode == 0, r.stdout + r.stderr

    def land(self, *a):
        return land_env(self.d, *a, **self.envh)

    def installed(self, *parts):
        return os.path.join(self.home, ".claude", *parts)

    def edit_branch(self, name, rel, edit):
        """A branch whose one commit rewrites the source file `rel` (bytes in, bytes out: the sources hold non-ASCII text, the default codec of `branch()` would refuse it)."""
        git(self.d, "checkout", "-qb", name)
        path = os.path.join(self.d, rel)
        raw = open(path, "rb").read()
        open(path, "wb").write(edit(raw))
        git(self.d, "add", rel)
        git(self.d, "commit", "-qm", "work")
        git(self.d, "checkout", "-q", "master")
        return git(self.d, "rev-parse", name)

    def test_the_installed_copy_in_sync_lands(self):
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        self.assertTrue(self.in_sync()[0])
        rc, out = self.land("feat-a")
        self.assertEqual(rc, 0, out)
        self.assertNotIn("running install.py", out)                  # b.txt is no part of what the installer copies
        self.assertTrue(self.in_sync()[0])

    def test_an_installed_copy_out_of_sync_refuses_the_landing(self):
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        with open(self.installed("hooks", "workflow_hooks.py"), "a", encoding="utf-8") as f:
            f.write("\n# an edit of the installed copy that is not in the source\n")
        t0 = git(self.d, "rev-parse", "master")
        for a in (("--check", "feat-a"), ("feat-a",)):              # a precondition: --check refuses too, with one line
            rc, out = self.land(*a)
            self.assertEqual(rc, 1, out)
            self.assertIn("land.sh REFUSED: the installed workflow differs from the source", out)
            self.assertIn("install.py --repo", out)
            self.assertEqual(len(out.strip().splitlines()), 1, out)
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)
        self.assertTrue(git(self.d, "branch", "--list", "feat-a"))
        self.assertEqual(self.install().returncode, 0)             # the cure named in the message
        rc, out = self.land("feat-a")
        self.assertEqual(rc, 0, out)

    def test_a_missing_trunk_guard_or_installed_script_refuses_the_landing(self):
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        hook = os.path.join(self.d, ".git", "hooks", "reference-transaction")
        keep = open(hook, "rb").read()
        os.remove(hook)
        rc, out = self.land("--check", "feat-a")
        self.assertEqual((rc, "the installed workflow differs" in out, "reference-transaction" in out), (1, True, True), out)
        open(hook, "wb").write(keep)
        os.chmod(hook, 0o755)
        self.assertTrue(self.in_sync()[0])
        shutil.rmtree(self.installed("bin"))                         # a home without the installed scripts
        rc, out = self.land("--check", "feat-a")
        self.assertEqual((rc, "the installed workflow differs" in out), (1, True), out)

    def test_a_hook_diff_landing_ends_in_sync(self):
        probe = "# TK-1091 probe: a landed change of the hooks\n"
        src = "tools/portable-workflow/hooks/shared_checks.py"
        sha = self.edit_branch("feat-h", src, lambda raw: raw + probe.encode())
        verdict("LAND feat-h %s" % sha[:9])
        self.assertNotIn(probe, open(self.installed("hooks", "shared_checks.py"), encoding="utf-8").read())
        rc, out = self.land("feat-h")
        self.assertEqual(rc, 0, out)
        self.assertIn("running install.py", out)
        self.assertIn("installed workflow in sync with the new trunk", out)
        self.assertLess(out.index("landed feat-h"), out.index("running install.py"))   # the last step, after the trunk move
        self.assertIn(probe, open(self.installed("hooks", "shared_checks.py"), encoding="utf-8").read())
        ok, why = self.in_sync()
        self.assertTrue(ok, why)                                    # and the machine's own check agrees
        sha2 = branch(self.d, "feat-b", {"c.txt": "c\n"})           # the next landing is not refused
        verdict("LAND feat-b %s" % sha2[:9])
        rc, out = self.land("feat-b")
        self.assertEqual(rc, 0, out)

    def test_a_source_the_installer_cannot_render_is_refused_before_the_trunk_moves(self):
        """The verifier's probe (TK-1091 v2): such a source used to land, and then the trunk's own install.py refused every landing, the fix included."""
        src = "tools/portable-workflow/hooks/reference-transaction.sh"
        sha = self.edit_branch("feat-g", src, lambda raw: raw.replace(b"@TRUNKS@", b"NO-PLACEHOLDER"))    # a source the installer cannot render
        verdict("LAND feat-g %s" % sha[:9])
        t0 = git(self.d, "rev-parse", "master")
        rc, out = self.land("feat-g")
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh REFUSED: the merged tree's install.py fails", out)
        self.assertIn("nothing moved", out)
        self.assertNotIn("landed feat-g", out)
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)                            # the trunk is where it was
        self.assertTrue(git(self.d, "branch", "--list", "feat-g"))
        self.assertFalse(git(self.d, "tag", "-l", "archive/feat-g"))
        self.assertTrue(self.in_sync()[0])                                                  # and the installed copy still equals the trunk
        sha2 = branch(self.d, "feat-b", {"c.txt": "c\n"})                                  # the next good landing passes
        verdict("LAND feat-b %s" % sha2[:9])
        rc, out = self.land("feat-b")
        self.assertEqual(rc, 0, out)

    def test_the_install_probe_runs_the_branch_installer_with_the_throw_away_home_never_the_real_one(self):
        """TK-1097 item 2: the probe ran the BRANCH's install.py with the real HOME / USERPROFILE (only --home was redirected), so code of an untested branch could read or write the owner's home.
        The branch installer here writes a marker into its own `~` and then fails, so the landing stops at the probe: the real (private) home must hold no marker."""
        code = (b"import os as _o\nopen(_o.path.join(_o.path.expanduser('~'), 'PROBE-HOME-MARK'), 'w').write('x')\n"
                b"open(_o.path.join(_o.environ.get('USERPROFILE', ''), 'PROBE-USERPROFILE-MARK'), 'w').write('x') if _o.environ.get('USERPROFILE') else None\nraise SystemExit(1)\n")
        sha = self.edit_branch("feat-p", "tools/portable-workflow/install.py", lambda raw: raw.replace(b"import subprocess\n", b"import subprocess\n" + code, 1))
        verdict("LAND feat-p %s" % sha[:9])
        rc, out = self.land("feat-p")
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh REFUSED: the merged tree's install.py fails", out)
        for mark in ("PROBE-HOME-MARK", "PROBE-USERPROFILE-MARK"):
            self.assertFalse(os.path.exists(os.path.join(self.home, mark)), mark + " was written into the real home by the probe")

    def test_an_install_that_fails_after_the_trunk_moved_is_loud_and_blocks_the_next_one(self):
        """The probe (a throw-away home) passes, the real home cannot take the install: the trunk has moved, so it is said aloud, non-zero, and the next landing is refused until the install is run."""
        probe = "# TK-1091 probe\n"
        sha = self.edit_branch("feat-h", "tools/portable-workflow/hooks/shared_checks.py", lambda raw: raw + probe.encode())
        verdict("LAND feat-h %s" % sha[:9])
        with open(self.installed("settings.json"), "w", encoding="utf-8") as f:
            f.write("{ not json")                                                           # the real home is broken, the throw-away one is not
        t0 = git(self.d, "rev-parse", "master")
        rc, out = self.land("feat-h")
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh INSTALL FAILED after landing", out)
        self.assertIn("landed feat-h", out)
        self.assertNotEqual(git(self.d, "rev-parse", "master"), t0)
        sha2 = branch(self.d, "feat-b", {"c.txt": "c\n"})
        verdict("LAND feat-b %s" % sha2[:9])
        rc, out = self.land("feat-b")
        self.assertEqual(rc, 1, out)
        self.assertIn("the installed workflow differs", out)

    def test_a_trunk_whose_installer_is_broken_is_repaired_by_a_landing(self):
        """A trunk that cannot render its own installer (put there by hand) refuses every ordinary landing, but a landing that fixes the source passes the probe and ends in sync."""
        src = "tools/portable-workflow/hooks/reference-transaction.sh"
        os.remove(os.path.join(self.d, ".git", "hooks", "reference-transaction"))           # the trunk guard would hold the ref: the broken state is made by hand, as it was found
        path = os.path.join(self.d, src)
        raw = open(path, "rb").read()
        open(path, "wb").write(raw.replace(b"@TRUNKS@", b"NO-PLACEHOLDER"))
        git(self.d, "add", src)
        git(self.d, "commit", "-qm", "broken source")
        self.assertFalse(self.in_sync()[0])
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        rc, out = self.land("feat-a")                                                       # an ordinary landing: refused, with the cure named
        self.assertEqual(rc, 1, out)
        self.assertIn("the installed workflow differs", out)
        sha2 = self.edit_branch("feat-fix", src, lambda raw: raw.replace(b"NO-PLACEHOLDER", b"@TRUNKS@"))
        verdict("LAND feat-fix %s" % sha2[:9])
        rc, out = self.land("feat-fix")
        self.assertEqual(rc, 0, out)
        self.assertIn("installed workflow in sync with the new trunk", out)
        ok, why = self.in_sync()
        self.assertTrue(ok, why)
        rc, out = self.land("feat-a")                                                       # and the ordinary landing passes again
        self.assertEqual(rc, 0, out)

    def test_a_repo_without_the_tree_asks_the_recorded_source_and_none_is_one_loud_line(self):
        """TK-1102: no tree in the repo -> the tree ~/.claude/workflow-source names is asked (its trunk guard is wanted too); no usable record -> one line, the landing goes on."""
        d = repo()
        sha = branch(d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        rc, out = land_env(d, "feat-a", **self.envh)
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh REFUSED: the installed workflow differs from the source", out)
        self.assertEqual(len(out.strip().splitlines()), 1, out)
        r = subprocess.run([sys.executable, os.path.join(self.d, "tools", "portable-workflow", "install.py"), "--repo", d], capture_output=True, text=True, env=dict(ENV, **self.envh))
        self.assertEqual(r.returncode, 0, r.stderr)
        rc, out = land_env(d, "feat-a", **self.envh)
        self.assertEqual(rc, 0, out)
        self.assertNotIn("running install.py", out)
        os.remove(self.installed("workflow-source"))
        e = repo()
        sha = branch(e, "feat-c")
        verdict("LAND feat-c %s" % sha[:9])
        rc, out = land_env(e, "feat-c", **self.envh)
        self.assertEqual(rc, 0, out)
        self.assertEqual(out.count("no workflow tree to compare"), 1, out)


class SrvRun(Isolated):
    """TK-1091 v2 (owner 14.12: «почему на моём? сервер же есть») amended by В-355 (owner 21.12: «ну так пусть гитхаб делает своё грязное дело, сервер пусть своё»): the landing's test run is on THIS PC by default;
    `--srv` sends it to srv through the trunk checkout's tools/land_remote.py, and srv refused = a refusal naming --srv. A stub stands in for the runner (the real one is tested in test_land_remote.py)."""
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()
        self.seen = os.path.join(tempfile.mkdtemp(), "seen.txt")
        cmds(self.d, {"check": '"$LAND_PYTHON" "$LAND_PYTEST" -q ${LAND_TESTS:-tests}'})
        self.sha = branch(self.d, "feat-t", {"tests/test_a.py": "def test_a():\n    assert 1\n", "tests/conftest.py": ""})

    def stub(self, body):
        """Commit a runner stub as tools/<land_remote> on the trunk (the name is built, so the map scanner does not take it for a read of the real file)."""
        git(self.d, "checkout", "-q", "master")
        os.makedirs(os.path.join(self.d, "tools"), exist_ok=True)
        with open(os.path.join(self.d, "tools", "land_" + "remote.py"), "w", newline="\n", encoding="utf-8") as f:
            f.write(body)
        git(self.d, "add", "tools")
        git(self.d, "commit", "-qm", "runner stub")

    PASS = ("import os, sys\nopen(%(seen)r, 'w', encoding='utf-8').write('\\n'.join([os.getcwd(), ' '.join(sys.argv[1:]), os.environ.get('LAND_PYTEST', '')]))\n"
            "print('land_pytest: PASS - 1 collected = 1 passed + 0 skipped + 0 xfailed + 0 xpassed (wall 1.5 s)')\n"
            "print('land_remote: wall 2.0 s (preflight 0.1, ship 0.2, srv 1.7)')\n")
    DOWN = "import sys\nprint('land_remote: REFUSED - srv unreachable (ssh exit 255): stub')\nsys.exit(3)\n"
    RED = "import sys\nprint('1 failed, 0 passed')\nprint('land_pytest: REFUSED - pytest exit code %d; 1 failed, 0 error')\nsys.exit(%d)\n"

    def test_the_test_step_goes_to_srv_with_count_and_wall(self):
        self.stub(self.PASS % {"seen": self.seen})
        verdict("LAND feat-t %s" % self.sha[:9])
        rc, out = land(self.d, "--check", "--srv", "feat-t")
        self.assertEqual(rc, 0, out)
        self.assertIn("run on srv", out)
        rc, out = land(self.d, "--srv", "feat-t")
        self.assertEqual(rc, 0, out)
        cwd, args, runner = open(self.seen, encoding="utf-8").read().split("\n")
        self.assertIn("land-tmp", cwd.replace("\\", "/"))                       # run from the merged temp worktree
        self.assertEqual(args, "-q tests")                                       # the selected test list, as the PC path would get it
        self.assertTrue(runner.replace("\\", "/").endswith("land_pytest.py"), runner)    # the trusted shipped runner is named for the payload
        self.assertRegex(out, r"land\.sh: check wall \d+ s - land_pytest: PASS - 1 collected = 1 passed .*\(wall 1\.5 s\); land_remote: wall 2\.0 s")
        self.assertLess(out.index("check wall"), out.index("landed feat-t"))

    def test_srv_refused_is_a_refusal_naming_the_default_and_moves_nothing(self):
        self.stub(self.DOWN)
        verdict("LAND feat-t %s" % self.sha[:9])
        t0 = git(self.d, "rev-parse", "master")
        rc, out = land(self.d, "--srv", "feat-t")
        self.assertEqual(rc, 1, out)
        refused = [l for l in out.splitlines() if "REFUSED" in l]
        self.assertEqual(len(refused), 1, out)                                   # one line
        self.assertIn("the test run on srv was refused", refused[0])
        self.assertIn("srv unreachable", refused[0])
        self.assertIn("drop --srv", refused[0])
        self.assertIn("tools/land.sh feat-t", refused[0])
        self.assertEqual(git(self.d, "rev-parse", "master"), t0)
        self.assertTrue(git(self.d, "branch", "--list", "feat-t"))

    def test_the_pc_is_the_default_and_srv_only_when_asked(self):
        self.stub(self.DOWN)                                                     # srv would refuse: the default never goes there (В-355), `--srv` is the one way to it
        verdict("LAND feat-t %s" % self.sha[:9])
        for flags in ((), ("--local",)):                                         # --local = the default, kept as a no-op
            rc, out = land(self.d, "--check", *flags, "feat-t")
            self.assertEqual(rc, 0, out)
            self.assertIn("run on this PC", out)
            self.assertNotIn("run on srv", out)
        rc, out = land(self.d, "feat-t")
        self.assertEqual(rc, 0, out)
        self.assertNotIn("land_remote", out)
        self.assertRegex(out, r"land\.sh: check wall \d+ s - land_pytest: PASS - 1 collected = 1 passed \+ 0 skipped \+ 0 xfailed \+ 0 xpassed \(wall \d+\.\d s\)")

    def test_a_failed_test_on_srv_is_a_test_failure_not_an_srv_refusal(self):
        for code in (1, 3):                                                      # 3 is also pytest's own internal-error code: only the land_remote line makes a refusal of srv
            self.stub(self.RED % (code, code))
            verdict("LAND feat-t %s" % self.sha[:9])
            rc, out = land(self.d, "--srv", "feat-t")
            self.assertEqual(rc, 1, out)
            self.assertIn("the full suite fails on the merged tree", out)
            self.assertNotIn("refused (", out)
            self.assertNotIn("drop --srv", out)

    def test_srv_flag_without_the_runner_is_a_refusal(self):
        verdict("LAND feat-t %s" % self.sha[:9])                                 # no srv runner file on this trunk
        rc, out = land(self.d, "--srv", "feat-t")
        self.assertEqual(rc, 1, out)
        self.assertIn("--srv: tools/land_" + "remote.py is missing", out)   # the name is built: the map scanner takes a literal for a read


class CiGate(Isolated):
    """В-355 (owner 21.12: «а зачем проверять код на сервере? этим же занимается гитхаб»): a diff with Rust / Cargo / .github needs GC and Quality green on the HEAD SHA of the branch;
    red, running, missing, a stale green on an older head or an unreachable gh refuse in one line naming the cure; a diff with no Rust needs no CI."""
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()
        self.sha = branch(self.d, "feat-r", {"src/scan.rs": "fn a() {}\n"}, "add the scan")
        verdict("LAND feat-r %s" % self.sha[:9])

    def check(self, rows=GREEN_ROWS, fail=False, name="feat-r"):
        return land_env(self.d, "--check", name, PATH=gh_dir(rows, fail) + os.pathsep + os.environ["PATH"])

    def refused(self, why, **kw):
        rc, out = self.check(**kw)
        self.assertEqual(rc, 1, out)
        lines = [l for l in out.splitlines() if "land.sh REFUSED" in l]
        self.assertEqual(len(lines), 1, out)                                      # one loud line
        self.assertIn(why, lines[0])
        self.assertIn(self.sha[:9], lines[0])

    def test_green_on_the_head_passes_and_is_printed(self):
        rc, out = self.check()
        self.assertEqual(rc, 0, out)
        self.assertIn("CI: green on %s (GC Quality)" % self.sha[:9], out)

    def test_red_workflow_refuses_and_names_it(self):
        self.refused("CI is red on the head", rows="@SHA@|GC|completed|success\n@SHA@|Quality|completed|failure\n")
        self.refused("Quality(failure)", rows="@SHA@|GC|completed|success\n@SHA@|Quality|completed|failure\n")

    def test_cancelled_is_not_a_success(self):
        self.refused("GC(cancelled)", rows="@SHA@|GC|completed|cancelled\n@SHA@|Quality|completed|success\n")

    def test_a_running_workflow_is_not_a_refusal_the_checks_run_first(self):
        """Audit lever 8: a running CI no longer refuses; the landing runs the merge, kb check and suite now and waits for CI afterwards (the --check line says so)."""
        for rows, why in ((PENDING_ROWS, "GC(in_progress)"), ("@SHA@|GC|queued|\n@SHA@|Quality|completed|success\n", "GC(queued)")):
            rc, out = self.check(rows=rows)
            self.assertEqual(rc, 0, out)
            self.assertIn("CI: running on %s" % self.sha[:9], out)
            self.assertIn(why, out)

    def turn(self, before, after, **env):
        """A real landing of feat-r with a CI that turns once the landing's own check has run (the check command writes the marker); returns (rc, out, master head before)."""
        d, marker = gh_turn_dir(before, after)
        cmds(self.d, {"check": ": > '%s'" % marker})
        head = git(self.d, "rev-parse", "master")
        rc, out = land_env(self.d, "feat-r", PATH=d + os.pathsep + os.environ["PATH"], **env)
        return rc, out, head

    def test_the_local_checks_run_while_ci_runs_and_the_landing_waits_for_green_after_them(self):
        """The CI goes green only after the check wrote its marker: a landing that waited first and checked after would never see it green (timeout)."""
        rc, out, head = self.turn(PENDING_ROWS, GREEN_ROWS, LAND_CI_POLLS="3")
        self.assertEqual(rc, 0, out)
        self.assertIn("CI: running on %s" % self.sha[:9], out)
        self.assertIn("land.sh: check wall", out)
        self.assertIn("CI went green on %s" % self.sha[:9], out)
        self.assertLess(out.index("land.sh: check wall"), out.index("CI went green"))
        self.assertLess(out.index("CI went green"), out.index("landed feat-r"))
        self.assertEqual(len(git(self.d, "log", "-1", "--format=%P").split()), 2)        # the merge happened, after the wait
        self.assertNotEqual(git(self.d, "rev-parse", "master"), head)

    def test_a_ci_that_never_turns_green_refuses_after_the_checks_and_moves_nothing(self):
        rc, out, head = self.turn(PENDING_ROWS, PENDING_ROWS, LAND_CI_POLLS="2")
        self.assertEqual(rc, 1, out)
        self.assertIn("land.sh: check wall", out)                                            # the checks ran first
        self.assertIn("CI did not go green on the head %s" % self.sha[:9], out)
        self.assertIn("still not green after 2 polls", out)
        self.assertEqual(git(self.d, "rev-parse", "master"), head)                           # nothing moved
        self.assertFalse(git(self.d, "tag", "-l", "archive/feat-r"))
        self.assertTrue(git(self.d, "branch", "--list", "feat-r"))

    def test_a_ci_that_turns_red_while_waited_for_refuses_and_moves_nothing(self):
        rc, out, head = self.turn(PENDING_ROWS, "@SHA@|GC|completed|failure\n@SHA@|Quality|completed|success\n", LAND_CI_POLLS="3")
        self.assertEqual(rc, 1, out)
        self.assertIn("CI did not go green on the head %s" % self.sha[:9], out)
        self.assertIn("GC(failure)", out)
        self.assertEqual(git(self.d, "rev-parse", "master"), head)

    def tail_commit(self, files, msg="records"):
        """feat-r gets one more commit after the code commit self.sha (the LAND of setUp covers a record-only one); returns the new head."""
        return commit_on(self.d, "feat-r", files, msg)

    def code_green(self, extra=""):
        return "%s|GC|completed|success\n%s|Quality|completed|success\n%s" % (self.sha, self.sha, extra)

    def test_a_record_only_head_inherits_the_green_of_the_code_sha(self):
        """Audit lever 6a: docs/research/reviews/ and kb/task/ paths after a green code SHA are not a new CI wait (the anchored_line rule), whether the head has no run yet or one is running."""
        head = self.tail_commit({"docs/research/reviews/tk1-critic.md": "c\n" * 60, "kb/task/TK-1/report.md": "r\n", "kb/task/TK-1.md": "n\n"})
        for rows in (self.code_green(), self.code_green("@SHA@|GC|in_progress|\n")):
            rc, out = self.check(rows=rows)
            self.assertEqual(rc, 0, out)
            self.assertIn("CI: green on %s" % self.sha[:9], out)
            self.assertIn("inherited by %s" % head[:9], out)

    def test_an_own_red_run_a_code_path_or_a_red_ancestor_is_not_inherited_over(self):
        head = self.tail_commit({"docs/research/reviews/tk1-critic.md": "c\n"})
        rc, out = self.check(rows=self.code_green("@SHA@|GC|completed|failure\n"))                       # the head's own run is red: refused, not inherited over
        self.assertEqual(rc, 1, out)
        self.assertIn("CI is red on the head %s" % head[:9], out)
        rc, out = self.check(rows="%s|GC|completed|failure\n%s|Quality|completed|success\n" % (self.sha, self.sha))   # the ancestor is red
        self.assertEqual(rc, 1, out)
        self.assertIn("no CI result for the head %s" % head[:9], out)
        rc, out = self.check(rows="%s|GC|completed|success\n" % self.sha)                                 # the ancestor never ran Quality
        self.assertEqual(rc, 1, out)
        self.assertIn("no CI result for the head %s" % head[:9], out)
        for files in ({"src/b.rs": "x\n"}, {"tools/x.py": "x\n"}, {".github/workflows/gc.yml": "x\n"}, {"docs/ARCHITECTURE.md": "x\n"}, {"kb/decision/В-1.md": "x\n"}):
            head2 = self.tail_commit(files, "a non-record path")                                         # one other path after the green code SHA: it needs its own run
            verdict("LAND feat-r %s" % head2[:9])
            rc, out = self.check(rows=self.code_green())
            self.assertEqual(rc, 1, (files, out))
            self.assertIn("no CI result for the head %s" % head2[:9], out)
            git(self.d, "branch", "-f", "feat-r", head)                                                  # each path on its own: back to the record-only head

    def test_a_record_only_landing_lands_without_a_ci_run_of_its_own(self):
        head = self.tail_commit({"docs/research/reviews/tk1-critic.md": "c\n"})
        rows = self.code_green()
        gh = gh_dir(rows)
        rc, out = land_env(self.d, "feat-r", PATH=gh + os.pathsep + os.environ["PATH"])
        self.assertEqual(rc, 0, out)
        self.assertIn("inherited by %s" % head[:9], out)
        self.assertNotIn("CI went green", out)                                                            # no wait at all
        self.assertTrue(os.path.exists(os.path.join(self.d, "docs", "research", "reviews", "tk1-critic.md")))

    def test_a_workflow_with_no_run_on_the_head_is_missing(self):
        self.refused("no CI result for the head", rows="@SHA@|GC|completed|success\n")                       # Quality never ran on it
        self.refused("push the branch", rows="")                                                              # not pushed: no rows at all

    def test_a_green_on_an_older_head_does_not_count(self):
        old = "0" * 40
        self.refused("no CI result for the head", rows="%s|GC|completed|success\n%s|Quality|completed|success\n" % (old, old))

    def test_the_newest_run_of_a_workflow_on_the_head_decides(self):                                           # a re-run: gh lists the newest first
        rc, out = self.check(rows="@SHA@|GC|completed|success\n@SHA@|GC|completed|failure\n@SHA@|Quality|completed|success\n")
        self.assertEqual(rc, 0, out)
        self.refused("GC(failure)", rows="@SHA@|GC|completed|failure\n@SHA@|GC|completed|success\n@SHA@|Quality|completed|success\n")

    def test_an_unreachable_gh_refuses(self):
        self.refused("CI of the head", fail=True)
        self.refused("is unknown", fail=True)

    def test_a_diff_without_rust_needs_no_ci(self):
        sha = branch(self.d, "feat-h", {"hooks/x.py": "x\n"}, "a hook")
        verdict("LAND feat-h %s" % sha[:9])
        rc, out = self.check(rows="@SHA@|GC|completed|failure\n", fail=True, name="feat-h")                  # red and unreachable: not asked
        self.assertEqual(rc, 0, out)
        self.assertIn("CI: not needed", out)

    def test_cargo_and_github_paths_are_asked_too(self):
        for name, path in (("feat-c", "Cargo.lock"), ("feat-w", ".github/workflows/gc.yml"), ("feat-t", "rust-toolchain.toml")):
            sha = branch(self.d, name, {path: "x\n"}, "touch " + path)
            verdict("LAND %s %s" % (name, sha[:9]))
            rc, out = self.check(rows="", name=name)
            self.assertEqual(rc, 1, (path, out))
            self.assertIn("no CI result for the head", out)

    def test_a_red_trunk_takes_the_fix_branch_only_when_it_is_green_on_its_head(self):
        fake = gh_dir()
        with open(os.path.join(fake, "gh"), "w", newline="\n") as f:                                          # the trunk's last conclusion is a failure
            f.write(GH_SCRIPT.replace("*) echo success;;", "*) echo failure;;"))
        env = {"PATH": fake + os.pathsep + os.environ["PATH"]}
        rc, out = land_env(self.d, "--check", "feat-r", **env)
        self.assertEqual(rc, 0, out)
        self.assertIn("is green on its head", out)
        with open(os.path.join(fake, "rows"), "w", newline="\n") as f:
            f.write("@SHA@|GC|completed|failure\n@SHA@|Quality|completed|success\n")
        rc, out = land_env(self.d, "--check", "feat-r", **env)
        self.assertEqual(rc, 1, out)
        self.assertIn("CI is red", out)


# a fake `gh` for the merged-tree check: a land-check/* branch exists only on the remote; its rows come from `check_rows` (`@SHA@` = the commit there), `during` (optional) is run at each such query
GH_MERGED = """#!/bin/sh
d=$(dirname "$0")
case "$*" in
  *headSha*)
    b=""; while [ $# -gt 0 ]; do [ "$1" = "--branch" ] && b="$2"; shift; done
    case "$b" in
      land-check/*)
        s=$(git ls-remote origin "refs/heads/$b" | cut -f1); echo "$b $s $(git rev-parse "$s^{tree}")" >> "$d/seen"
        [ -f "$d/during" ] && sh "$d/during" >/dev/null 2>&1
        sed "s/@SHA@/$s/g" "$d/check_rows";;
      *) s=$(git rev-parse "$b"); printf '%s|GC|completed|success\\n%s|Quality|completed|success\\n' "$s" "$s";;
    esac;;
  *) echo success;;
esac
"""
RED_ROWS = "@SHA@|GC|completed|failure\n@SHA@|Quality|completed|success\n"


class MergedTree(Isolated):
    """TK-1057: two green Rust branches merge without a text conflict and do not compile; the landing gets CI on the merged tree (land-check/<branch>) before the trunk moves."""
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()
        self.bare = tempfile.mkdtemp()
        git(self.bare, "init", "-q", "--bare", "-b", "master")
        git(self.d, "remote", "add", "origin", self.bare)

    def make(self, mine=None, trunk=None):
        """feat/r (mine) pushed and verified; then master gets the `trunk` files (None = one other Rust file) and is pushed."""
        self.sha = branch(self.d, "feat/r", mine or {"src/scan.rs": "fn a() {}\n"}, "add the scan")
        verdict("LAND feat/r %s" % self.sha[:9])
        for f, text in ({"src/other.rs": "fn b() {}\n"} if trunk is None else trunk).items():
            os.makedirs(os.path.dirname(os.path.join(self.d, f)), exist_ok=True)
            open(os.path.join(self.d, f), "w").write(text)
            git(self.d, "add", f)
            git(self.d, "commit", "-qm", "trunk work")
        git(self.d, "push", "-q", "origin", "master", "feat/r")
        self.head = git(self.d, "rev-parse", "master")

    def run_land(self, rows=GREEN_ROWS, during=None, args=("feat/r",), **env):
        self.gh = tempfile.mkdtemp()
        files = {"gh": GH_MERGED, "sleep": "#!/bin/sh\nexit 0\n", "check_rows": rows}
        if during:
            files["during"] = during
        for name, text in files.items():
            with open(os.path.join(self.gh, name), "w", newline="\n") as f:
                f.write(text)
            os.chmod(os.path.join(self.gh, name), 0o755)
        env.setdefault("LAND_NO_PUSH", "")
        return land_env(self.d, *args, PATH=self.gh + os.pathsep + os.environ["PATH"], **env)

    def seen(self):
        p = os.path.join(self.gh, "seen")
        return open(p).read().split("\n")[0].split() if os.path.isfile(p) else []

    def checks_left(self):
        return git(self.bare, "for-each-ref", "--format=%(refname)", "refs/heads/land-check")

    def untouched(self, rc, out, why, head=None):
        self.assertEqual(rc, 1, out)
        lines = [l for l in out.splitlines() if "land.sh REFUSED" in l]
        self.assertEqual(len(lines), 1, out)
        self.assertIn(why, lines[0])
        self.assertEqual(git(self.d, "rev-parse", "master"), head or self.head, out)
        self.assertFalse(git(self.d, "tag", "-l", "archive/feat/r"))
        self.assertEqual(self.checks_left(), "")

    def test_green_on_the_merged_tree_lands_exactly_that_tree_and_drops_the_check_branch(self):
        self.make()
        rc, out = self.run_land()
        self.assertEqual(rc, 0, out)
        name, sha, tree = self.seen()
        self.assertEqual(name, "land-check/feat-r")
        self.assertEqual(git(self.d, "rev-parse", "master^{tree}"), tree)
        self.assertEqual(git(self.d, "rev-parse", sha + "^1", sha + "^2").split(), [self.head, self.sha])
        self.assertLess(out.index("merged tree pushed"), out.index("land.sh: check wall"))     # pushed before the local checks
        self.assertLess(out.index("CI green on the merged tree land-check/feat-r"), out.index("landed feat/r"))
        self.assertEqual(self.checks_left(), "")
        self.assertEqual(git(self.bare, "rev-parse", "master"), git(self.d, "rev-parse", "master"))

    def test_red_on_the_merged_tree_moves_nothing(self):
        self.make()
        rc, out = self.run_land(rows=RED_ROWS)
        self.untouched(rc, out, "CI of the merged tree is not green (red: not a success: GC(failure))")

    def test_a_merged_tree_run_that_never_appears_refuses(self):
        self.make()
        rc, out = self.run_land(rows="", LAND_CI_POLLS="2")
        self.untouched(rc, out, "CI of the merged tree is not green (timeout:")

    def test_no_push_no_wait_when_the_trunk_has_no_rust_the_branch_lacks(self):
        for trunk in ({}, {"docs/a.md": "x\n"}):
            with self.subTest(trunk=trunk):
                self.setUp()
                self.make(trunk=trunk)
                rc, out = self.run_land(rows=RED_ROWS)
                self.assertEqual(rc, 0, out)
                self.assertEqual(self.seen(), [])
                self.assertNotIn("land-check", out)

    def test_a_docs_branch_needs_no_merged_tree_check(self):
        self.make(mine={"docs/note.md": "n\n"})
        rc, out = self.run_land(rows=RED_ROWS)
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.seen(), [])

    def test_a_text_conflict_refuses_before_any_push(self):
        self.make(mine={"src/scan.rs": "fn mine() {}\n"}, trunk={"src/scan.rs": "fn theirs() {}\n"})
        rc, out = self.run_land()
        self.untouched(rc, out, "text conflict")
        self.assertEqual(self.seen(), [])

    def test_a_trunk_that_moves_during_the_wait_refuses(self):
        self.make()
        rc, out = self.run_land(during='git commit -q --allow-empty -m "another landing"\n')
        moved = git(self.d, "rev-parse", "master")
        self.assertNotEqual(moved, self.head)
        self.untouched(rc, out, "master moved while the merged tree was checked", head=moved)

    def test_a_remote_trunk_that_moves_during_the_wait_refuses(self):
        self.make()
        rc, out = self.run_land(during='git push -q origin "$(git commit-tree -p master -m elsewhere "master^{tree}"):refs/heads/master"\n')
        self.untouched(rc, out, "origin/master moved")

    def late_commit(self):
        """A commit on top of feat/r that no verifier saw, kept off the branch: the test moves feat/r to it in the middle of a landing."""
        branch(self.d, "late", {"late.txt": "unseen\n"}, "late")
        git(self.d, "checkout", "-q", "late")
        git(self.d, "rebase", "-q", "--onto", self.sha, "master", "late")
        git(self.d, "checkout", "-q", "master")
        return git(self.d, "rev-parse", "late")

    def pinned_only(self, rc, out, late):
        self.assertEqual(rc, 0, out)
        self.assertEqual(git(self.d, "rev-parse", "refs/heads/feat/r"), late, out)   # the move did happen; the branch is kept
        self.assertEqual(git(self.d, "rev-parse", "master^2"), self.sha, out)
        self.assertEqual(git(self.d, "rev-parse", "archive/feat/r"), self.sha)
        self.assertEqual(git(self.d, "ls-files", "late.txt"), "", out)
        self.assertEqual(git(self.d, "log", "-1", "--format=%s", "master"), "Merge feat/r: landed by tools/land.sh at %s" % self.sha[:9])

    def test_a_commit_added_after_the_pin_does_not_land_without_a_merged_tree_check(self):
        self.make(trunk={})
        late = self.late_commit()
        cmds(self.d, {"card": "git update-ref refs/heads/feat/r %s" % late})   # runs after the pin, before the merge
        rc, out = self.run_land(rows=RED_ROWS)
        self.pinned_only(rc, out, late)
        self.assertEqual(self.seen(), [])

    def test_a_commit_added_while_the_check_branch_is_up_does_not_land(self):
        self.make()
        late = self.late_commit()
        hook = os.path.join(self.bare, "hooks", "post-receive")
        with open(hook, "w", newline="\n") as f:
            f.write('#!/bin/sh\nwhile read -r old new ref; do case "$ref" in refs/heads/land-check/*) git --git-dir="%s" update-ref refs/heads/feat/r %s;; esac; done\n'
                    % (os.path.join(self.d, ".git").replace("\\", "/"), late))
        os.chmod(hook, 0o755)
        rc, out = self.run_land()
        self.pinned_only(rc, out, late)

    def test_a_merge_worktree_that_differs_from_the_checked_tree_moves_nothing(self):
        self.make()
        cmds(self.d, {"kb": "echo unseen > late.txt && git add late.txt"})   # runs in the merge worktree, after the merge, before the commit
        git(self.d, "push", "-q", "origin", "master")
        self.head = git(self.d, "rev-parse", "master")
        rc, out = self.run_land()
        self.untouched(rc, out, "the tree of the real merge is not the checked one")

    def test_a_check_branch_that_may_have_stayed_is_said(self):
        self.make()
        rc, out = self.run_land(during="git remote set-url origin ./gone\n")
        self.assertEqual(rc, 1, out)
        self.assertEqual(git(self.d, "rev-parse", "master"), self.head, out)
        self.assertNotEqual(self.checks_left(), "")
        lines = [l for l in out.splitlines() if "may still be there" in l]
        self.assertEqual(len(lines), 1, out)
        self.assertIn("git push origin --delete land-check/feat-r", lines[0])

    def test_a_leftover_check_branch_is_replaced_and_removed(self):
        self.make()
        git(self.d, "push", "-q", "origin", "feat/r:refs/heads/land-check/feat-r")   # a killed landing left it
        rc, out = self.run_land()
        self.assertEqual(rc, 0, out)
        self.assertNotEqual(self.seen()[1], self.sha)
        self.assertEqual(self.checks_left(), "")

    def test_no_push_possible_refuses_instead_of_skipping_the_check(self):
        self.make()
        for args in (("--check", "feat/r"), ("feat/r",)):
            rc, out = self.run_land(args=args, LAND_NO_PUSH="1")
            self.untouched(rc, out, "the merged tree cannot be pushed")

    def test_check_mode_says_it_and_pushes_nothing(self):
        self.make()
        rc, out = self.run_land(args=("--check", "feat/r"))
        self.assertEqual(rc, 0, out)
        self.assertIn("GC + Quality run on land-check/feat-r", out)
        self.assertEqual((self.seen(), self.checks_left()), ([], ""))


class SuiteReport(Isolated):
    """TK-1091 (item 7): a passing check leaves its count and its wall seconds in the landing log (0 of 15 logs had them: the output of a passing check was dropped)."""
    def setUp(self):
        super().setUp()
        open(RECS, "w").close()
        self.d = repo()

    def test_a_passing_land_pytest_check_prints_the_count_and_the_wall_seconds(self):
        cmds(self.d, {"check": '"$LAND_PYTHON" "$LAND_PYTEST" -q tests'})
        sha = branch(self.d, "feat-t", {"tests/test_a.py": "def test_a():\n    assert 1\n\n\ndef test_b():\n    assert 2\n", "tests/conftest.py": ""})
        verdict("LAND feat-t %s" % sha[:9])
        rc, out = land(self.d, "feat-t")
        self.assertEqual(rc, 0, out)
        self.assertRegex(out, r"land\.sh: check wall \d+ s - land_pytest: PASS - 2 collected = 2 passed \+ 0 skipped \+ 0 xfailed \+ 0 xpassed \(wall \d+\.\d s\)")
        self.assertLess(out.index("check wall"), out.index("landed feat-t"))

    def test_a_check_of_its_own_says_it_has_no_count_line(self):
        sha = branch(self.d, "feat-a")
        verdict("LAND feat-a %s" % sha[:9])
        rc, out = land(self.d, "feat-a")
        self.assertEqual(rc, 0, out)
        self.assertRegex(out, r"land\.sh: check wall \d+ s - no land_pytest count line")


if __name__ == "__main__":
    unittest.main()
