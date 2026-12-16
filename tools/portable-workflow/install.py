"""Install the portable workflow into ~/.claude (TK-1027, В-294). Idempotent; every file it would overwrite is backed up first.

    python tools/portable-workflow/install.py [--home DIR] [--dry-run]
    python tools/portable-workflow/install.py --check [--home DIR]    # writes nothing; exit 1 when <home>/.claude differs
    python tools/portable-workflow/install.py --repo DIR              # also the trunk guard into DIR's git hooks dir; with --check: compares it too

--repo DIR (TK-1085): installs hooks/reference-transaction.sh as the git `reference-transaction` hook of the repository at DIR (its common hooks dir, shared by every linked worktree), with the
trunk name(s) of that repo filled in (land_gate.trunks: $LAND_TRUNK, else origin/HEAD, else master / main). The hook refuses every move of the trunk ref that land.sh did not make (it holds the landing
token); see the header of that file for what it cannot stop. Refuses (exit 2, nothing written) when core.hooksPath is set (git would not look in that dir, or the dir is shared with other repos) or when
a reference-transaction hook that is not the trunk guard is already there. A trunk guard of an older text is backed up and replaced. Re-run it after the trunk of the repo changes.

Copies agents/*.md -> <home>/.claude/agents, skills/poteto-portable -> <home>/.claude/skills, hooks/workflow_hooks.py + child_limit.py + owner_lexicon.py + shared_checks.py + land_gate.py + session_state.py + load_check.py + subagent_start.py + launch.py (TK-1099: the launcher the hook commands run through) ->
<home>/.claude/hooks; bin/land.sh -> <home>/.claude/bin; merges CLAUDE.md into <home>/.claude/CLAUDE.md between two marker lines (the rest of that file is kept); writes <home>/.claude/workflow-source (one line: the absolute path of THIS folder, forward slashes;
`--check` compares it: missing, a folder that no longer carries the installer, or another repository's copy = a difference; a linked worktree of the same repository is the same source) so a landing in a
project that does not carry this folder can find the installer (bin/land_lib.sh);
registers the hook in <home>/.claude/settings.json (SessionStart, UserPromptSubmit, Stop, SubagentStop, PreToolUse + PostToolUse + PostToolUseFailure Agent|Task|delegate_task; SubagentStart runs its own
subagent_start.py: the child's task card + the seven moves for a critic / verifier, TK-1084), keeping every other entry, and sets the native child cap in its `env` (CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS=5, CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH=1). Backups: <home>/.claude/backups/workflow-portable-<time>/ (nothing is deleted)."""
import argparse
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
BEGIN, END = "<!-- workflow-portable:begin -->", "<!-- workflow-portable:end -->"
SKILL = "poteto-portable"  # not `poteto-mode`: a user-level skill beats a project one of the same name (Claude Code docs, Skills)
HOOK = "workflow_hooks.py"
LAUNCH = "launch.py"  # TK-1099: `python -S launch.py <hook>` runs the hook from its cached bytecode and regex cache (a plain `python -S <hook>` compiles it on every tool call)
# The contract: a project that runs a hook of its own declares it with the marker file `.claude/workflow-project-hook` (exactly one non-blank line: the repo-relative path of that hook). The installed hook goes quiet ONLY when
# the marker names a file that exists inside the project (workflow_hooks.silent decides the same way in Python); a missing / empty / multi-line marker, an absolute or `..` path, a file that is not there: the hook runs.
# The shell stops first and starts no Python (TK-1099) only for the plain case; anything else it leaves to Python. Builtins only (no fork), bash 3.2 / zsh: `read -r` of every line (a last line without a newline too),
# `$'\r'` strips the CR of a CRLF checkout and `$'\134'` is the backslash (a shell without `$'..'` keeps the text, the file test then fails and Python decides). No doubled backslash anywhere: Git bash on Windows halves every pair on the command line.
OWN_SKIP = r'''m="$CLAUDE_PROJECT_DIR/.claude/workflow-project-hook"; if [ -f "$m" ]; then l=; n=0; while IFS= read -r x || [ -n "$x" ]; do case $x in *[![:space:]]*) n=$((n+1)); l=${l:-${x%$'\r'}};; esac; done <"$m"; b=$'\134'; case $l in ''|/*|"$b"*|?:*|*..*) n=0;; esac; [ "$n" = 1 ] && [ -f "$CLAUDE_PROJECT_DIR/$l" ] && exit 0; fi; '''
SOURCE = "workflow-source"  # <home>/.claude/workflow-source: where this copy was installed from (land_lib.sh reads it in a project that carries no copy of this folder)
TREE_MARK = ("install.py", os.path.join("bin", "land_lib.sh"))  # a workflow tree is a folder that holds both (land_lib.sh finds the tree of a repo by the same pair, never by a fixed path)
START = "subagent_start.py"  # the SubagentStart hook (TK-1084): its own script, so its entry is told apart from the workflow_hooks.py ones
SPAWN = "Agent|Task|mcp__t3-code__delegate_task"  # the child limit counts every spawn tool
# Anchored, and only the tools a check reads (TK-1099; tools/tests/test_hook_launch.py compares both lists with the code): a tool outside them starts no hook process at all.
PRE = "^(" + SPAWN + "|mcp__t3-code__t3_thread_launch|mcp__t3-code__create_threads|mcp__t3-code__send_to_user|Bash|PowerShell|mcp__claude-artifacts__(publish_version|publish_files|create_from_type|edit_version)|Write|Edit|MultiEdit|NotebookEdit)$"  # + the other T3 spawns, the shell (force-push, land_gate), the artifact writes (not its read tools), the file tools, file edits (land_gate: the LAND records)
POST = "^(" + SPAWN + "|mcp__t3-code__task_cancel|SendMessage|mcp__t3-code__t3_thread_send)$"  # a cancelled delegated task frees its slot; a message to a stopped child resumes it (TK-1076)
POST_FAIL = "^(" + SPAWN + ")$"  # a spawn call that failed or was refused: no child exists, the child limit frees its slot
EVENTS = (("SessionStart", "startup|resume|compact|clear"), ("UserPromptSubmit", None), ("Stop", None), ("SubagentStop", None), ("PreToolUse", PRE), ("PostToolUse", POST), ("PostToolUseFailure", POST_FAIL))
TIMEOUT = {"PreToolUse": 20, "SubagentStart": 5}  # the 5th child waits for a 3 s RAM / CPU sample
BIN = ("land.sh", "land_weight.py", "land_pytest.py", "land_lib.sh", "land_select.py")  # bin/ -> <home>/.claude/bin (land.sh finds ../hooks/land_gate.py)
HELPERS = ("child_limit.py", "owner_lexicon.py", "shared_checks.py", "land_gate.py", "session_state.py", "load_check.py", START, LAUNCH)  # copied next to the hook
GIT_HOOK_SRC, GIT_HOOK, GUARD_MARK = "reference-transaction.sh", "reference-transaction", "# trunk-guard: managed by"  # source in hooks/ (never copied to <home>), the name git looks for, the marker of OUR hook
ENV = {"CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS": "5", "CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": "1"}  # native child cap (4 + 1 floating) and no nesting; Claude Code docs, env-vars, v2.1.217+


class RepoRefusal(Exception):
    """The repository cannot take the trunk guard (the message says why)."""


def _git(repo, *a):
    r = subprocess.run(["git", "-C", repo, *a], capture_output=True, text=True, encoding="utf-8", errors="replace")  # git writes paths as UTF-8; the locale codec of a Windows profile (cp1251) made a non-ASCII path unusable
    return r.stdout.strip() if r.returncode == 0 else None


def repo_target(repo):
    """-> (installed path, rendered text) of the trunk guard for the git repository at `repo`; RepoRefusal when it cannot take it."""
    if _git(repo, "rev-parse", "--git-common-dir") is None:
        raise RepoRefusal(f"{repo} is not a git repository")
    path = _git(repo, "config", "--get", "core.hooksPath")
    if path:
        raise RepoRefusal(f"core.hooksPath is set ({path}): git does not look in the repository's own hooks dir, or the dir is shared with other repositories - install the guard there by hand")
    hooks = os.path.abspath(os.path.join(repo, _git(repo, "rev-parse", "--git-path", "hooks")))
    spec = importlib.util.spec_from_file_location("land_gate_for_install", os.path.join(HERE, "hooks", "land_gate.py"))
    lg = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(lg)
    refs = " ".join("refs/heads/" + t for t in lg.trunks(repo))
    text = open(os.path.join(HERE, "hooks", GIT_HOOK_SRC), encoding="utf-8").read().replace("\r", "")
    assert text.count("@TRUNKS@") == 1, "the hook template lost its @TRUNKS@ placeholder"
    return os.path.join(hooks, GIT_HOOK), text.replace("@TRUNKS@", refs)


def is_tree(path):
    return all(os.path.isfile(os.path.join(path, m)) for m in TREE_MARK)


def source_path():
    """This folder as it is written to <home>/.claude/workflow-source: forward slashes, so a bash `[ -f ]` and python read the same line."""
    return HERE.replace("\\", "/")


def _common_dir(path):
    out = _git(path, "rev-parse", "--git-common-dir")
    return os.path.normcase(os.path.realpath(os.path.join(path, out))) if out else None


def same_source(recorded, here):
    """True when the recorded folder is `here` or a copy of it in a linked worktree of the same git repository (same common git dir)."""
    if os.path.normcase(os.path.realpath(recorded)) == os.path.normcase(os.path.realpath(here)):
        return True
    a = _common_dir(recorded)
    return a is not None and a == _common_dir(here) and os.path.relpath(os.path.realpath(recorded), _toplevel(recorded)) == os.path.relpath(os.path.realpath(here), _toplevel(here))


def _toplevel(path):
    return os.path.realpath(_git(path, "rev-parse", "--show-toplevel") or path)


def same_text(a, b):
    """Byte-equal after dropping CR: a git checkout with autocrlf gives CRLF, the installed copy may be LF."""
    return open(a, "rb").read().replace(b"\r", b"") == open(b, "rb").read().replace(b"\r", b"")


class Run:
    def __init__(self, home, dry):
        self.claude = os.path.join(home, ".claude")
        self.dry = dry
        self.stamp = time.strftime("%Y%m%d-%H%M%S")
        self.backup = os.path.join(self.claude, "backups", "workflow-portable-" + self.stamp)

    def say(self, msg):
        print(("[dry-run] " if self.dry else "") + msg)

    def save_old(self, path):
        """Move an existing file or directory into the backup folder (never deleted)."""
        rel = os.path.relpath(path, self.claude)
        dest = os.path.join(self.backup, rel)
        self.say(f"backup {path} -> {dest}")
        if not self.dry:
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            shutil.copy2(path, dest) if os.path.isfile(path) else shutil.copytree(path, dest)

    def copy_file(self, src, dst):
        if os.path.exists(dst):
            if same_text(src, dst):
                self.say(f"same    {dst}")
                return
            self.save_old(dst)
        self.say(f"copy    {dst}")
        if not self.dry:
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copy2(src, dst)

    def copy_tree(self, src, dst):
        for root, _, files in os.walk(src):
            for name in sorted(files):
                if name.endswith(".pyc"):
                    continue
                s = os.path.join(root, name)
                self.copy_file(s, os.path.join(dst, os.path.relpath(s, src)))

    def claude_block(self):
        src = open(os.path.join(HERE, "CLAUDE.md"), encoding="utf-8").read().strip()
        return f"{BEGIN}\n{src}\n{END}\n"

    def merge_claude_md(self):
        block = self.claude_block()
        dst = os.path.join(self.claude, "CLAUDE.md")
        old = open(dst, encoding="utf-8").read() if os.path.exists(dst) else None
        if old is None:
            new = block
        elif BEGIN in old and END in old:
            head, rest = old.split(BEGIN, 1)
            new = head + block + rest.split(END, 1)[1].lstrip("\n")
        else:
            new = old.rstrip("\n") + "\n\n" + block
        if new == old:
            self.say(f"same    {dst}")
            return
        if old is not None:
            self.save_old(dst)
        self.say(f"write   {dst} (the workflow block between the two marker lines)")
        if not self.dry:
            open(dst, "w", encoding="utf-8", newline="\n").write(new)

    def source_line(self):
        return source_path() + "\n"

    def install_source(self):
        """<home>/.claude/workflow-source: the folder this installer lives in (a backup of an older line first)."""
        dst, new = os.path.join(self.claude, SOURCE), self.source_line()
        old = open(dst, encoding="utf-8", errors="replace").read() if os.path.exists(dst) else None
        if old == new:
            self.say(f"same    {dst}")
            return
        if old is not None:
            self.save_old(dst)
        self.say(f"write   {dst} ({new.strip()})")
        if not self.dry:
            os.makedirs(self.claude, exist_ok=True)
            open(dst, "w", encoding="utf-8", newline="\n").write(new)

    def check_source(self):
        """The differences of <home>/.claude/workflow-source from this folder (a list of lines)."""
        dst = os.path.join(self.claude, SOURCE)
        if not os.path.exists(dst):
            return [f"missing {dst} (the folder this copy was installed from: re-run install.py)"]
        rec = (open(dst, encoding="utf-8", errors="replace").read().strip().splitlines() or [""])[0].strip()
        if rec and os.path.normcase(os.path.realpath(rec)) == os.path.normcase(os.path.realpath(HERE)):
            return []
        if not rec or not is_tree(rec):
            return [f"stale {dst}: names {rec or '(nothing)'}, which carries no installer (re-run install.py)"]
        if same_source(rec, HERE):
            return []
        return [f"differs {dst}: installed from {rec}, this is {source_path()} (re-run install.py)"]

    def hook_command(self, script=HOOK):
        home = os.path.dirname(self.claude)
        if os.name == "nt":
            if not home.isascii() and os.path.isdir(home):  # a Cyrillic HOME breaks the shell: use the ASCII 8.3 path of the home folder
                import ctypes
                buf = ctypes.create_unicode_buffer(1024)
                if ctypes.windll.kernel32.GetShortPathNameW(home, buf, 1024):
                    home = buf.value  # `.claude/hooks/workflow_hooks.py` stays as is: it is the marker that makes a second install a no-op
            py, path = "python -S", lambda n: os.path.join(home, ".claude", "hooks", n).replace("\\", "/")
        else:
            py, path = "python3 -S", lambda n: os.path.join(home, ".claude", "hooks", n)
        if script == START:  # one start per child: its own plain command
            return '%s "%s"' % (py, path(script))
        # TK-1099, per tool call: in a project whose marker names an existing hook the shell stops here (builtins, no Python start); elsewhere the launcher runs the hook from its bytecode
        return OWN_SKIP + '%s "%s" "%s"' % (py, path(LAUNCH), path(script))

    def source_files(self):
        """[(source, installed)] for every plain file the installer copies."""
        out = []
        agents = os.path.join(HERE, "agents")
        out += [(os.path.join(agents, n), os.path.join(self.claude, "agents", n)) for n in sorted(os.listdir(agents))]
        skill = os.path.join(HERE, "skills", SKILL)
        for root, _, files in os.walk(skill):
            out += [(os.path.join(root, n), os.path.join(self.claude, "skills", SKILL, os.path.relpath(os.path.join(root, n), skill)))
                    for n in sorted(files) if not n.endswith(".pyc")]
        out.append((os.path.join(HERE, "hooks", HOOK), os.path.join(self.claude, "hooks", HOOK)))
        out += [(os.path.join(HERE, "hooks", n), os.path.join(self.claude, "hooks", n)) for n in HELPERS]
        out += [(os.path.join(HERE, "bin", n), os.path.join(self.claude, "bin", n)) for n in BIN]
        return out

    def install_repo(self, repo):
        """The trunk guard into the repository's hooks dir. Returns 0, or 2 (a refusal, nothing written)."""
        try:
            dst, text = repo_target(repo)
        except RepoRefusal as e:
            print(f"REFUSED: {e}", file=sys.stderr)
            return 2
        if os.path.exists(dst):
            cur = open(dst, encoding="utf-8", errors="replace").read().replace("\r", "")
            if cur == text:
                self.say(f"same    {dst}" + ("" if self.dry or os.name == "nt" or os.access(dst, os.X_OK) else " (made executable)"))
                if not self.dry and os.name != "nt":
                    os.chmod(dst, 0o755)
                return 0
            if GUARD_MARK not in cur:
                print(f"REFUSED: {dst} is a reference-transaction hook that is not the trunk guard - chain the two by hand (nothing written)", file=sys.stderr)
                return 2
            keep = os.path.join(self.backup, "repo-hooks", os.path.abspath(repo).replace(":", "").replace("\\", "_").replace("/", "_") + "-" + GIT_HOOK)
            self.say(f"backup {dst} -> {keep}")
            if not self.dry:
                os.makedirs(os.path.dirname(keep), exist_ok=True)
                shutil.copy2(dst, keep)
        self.say(f"write   {dst} (the trunk guard; trunk refs: {text.split('TRUNKS=', 1)[1].split(chr(10))[0]})")
        if not self.dry:
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            open(dst, "w", encoding="utf-8", newline="\n").write(text)
            os.chmod(dst, 0o755)
        return 0

    def check_repo(self, repo):
        """The differences of the repository's trunk guard from the rendered template (a list of lines)."""
        try:
            dst, text = repo_target(repo)
        except RepoRefusal as e:
            return [f"cannot check the trunk guard: {e}"]
        if not os.path.exists(dst):
            return [f"missing {dst}"]
        if open(dst, encoding="utf-8", errors="replace").read().replace("\r", "") != text:
            return [f"differs {dst} (the trunk guard: re-run install.py --repo)"]
        if os.name != "nt" and not os.access(dst, os.X_OK):
            return [f"not executable {dst}"]
        return []

    def check(self, repo=None):
        """Compare <home>/.claude (and, with `repo`, that repository's trunk guard) with this folder; print every difference, write nothing. Returns the number of differences."""
        bad = []
        for src, dst in self.source_files():
            if not os.path.exists(dst):
                bad.append(f"missing {dst}")
            elif not same_text(src, dst):
                bad.append(f"differs {dst}")
        bad += self.check_source()
        md = os.path.join(self.claude, "CLAUDE.md")
        text = open(md, encoding="utf-8").read() if os.path.exists(md) else ""
        if self.claude_block() not in text:
            bad.append(f"differs {md} (the workflow block between the marker lines)")
        sp = os.path.join(self.claude, "settings.json")
        hooks = (json.load(open(sp, encoding="utf-8")) if os.path.exists(sp) else {}).get("hooks", {})
        cmd = self.hook_command()
        for event, matcher in EVENTS:
            if not any(e.get("matcher") == matcher and any(h.get("command") == cmd for h in e.get("hooks", [])) for e in hooks.get(event, [])):
                bad.append(f"missing {sp}: hook {event}" + (f" [{matcher}]" if matcher else ""))
        start = self.hook_command(START)
        if not any(h.get("command") == start for e in hooks.get("SubagentStart", []) for h in e.get("hooks", [])):
            bad.append(f"missing {sp}: hook SubagentStart ({START})")
        env = (json.load(open(sp, encoding="utf-8")) if os.path.exists(sp) else {}).get("env", {})
        for k, v in ENV.items():
            if env.get(k) != v:
                bad.append(f"missing {sp}: env {k}={v}")
        if repo:
            bad += self.check_repo(repo)
        for line in bad:
            print(line)
        print(f"{len(bad)} difference(s)" if bad else "in sync: " + self.claude + (f" + the trunk guard of {repo}" if repo else ""))
        return len(bad)

    def register(self):
        path = os.path.join(self.claude, "settings.json")
        raw = open(path, encoding="utf-8").read() if os.path.exists(path) else "{}"
        data = json.loads(raw)
        cmd = self.hook_command()
        data.setdefault("env", {}).update(ENV)
        hooks = data.setdefault("hooks", {})
        for event in dict.fromkeys(e for e, _ in EVENTS):  # one pass per event: drop our old entries, then add every matcher
            hooks[event] = [e for e in hooks.get(event, []) if not any(HOOK in (h.get("command") or "") for h in e.get("hooks", []))]
        hooks["SubagentStart"] = [e for e in hooks.get("SubagentStart", []) if not any(START in (h.get("command") or "") for h in e.get("hooks", []))]
        hooks["SubagentStart"].append({"hooks": [{"type": "command", "command": self.hook_command(START), "timeout": TIMEOUT["SubagentStart"]}]})
        for event, matcher in EVENTS:
            entries = hooks[event]
            entry = {"hooks": [{"type": "command", "command": cmd, "timeout": TIMEOUT.get(event, 10)}]}
            if matcher:
                entry = {"matcher": matcher, **entry}
            hooks[event] = entries + [entry]
        new = json.dumps(data, indent=2, ensure_ascii=False) + "\n"
        if new == raw:
            self.say(f"same    {path}")
            return
        if os.path.exists(path):
            self.save_old(path)
        self.say(f"write   {path} (hook entries: {', '.join([e for e, _ in EVENTS] + ['SubagentStart'])}; command: {cmd})")
        if not self.dry:
            open(path, "w", encoding="utf-8", newline="\n").write(new)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--home", default=os.path.expanduser("~"), help="the user's home (default ~); its .claude is the target")
    ap.add_argument("--dry-run", action="store_true")
    ap.add_argument("--check", action="store_true", help="write nothing; exit 1 when <home>/.claude (and the --repo trunk guard) differs from this folder")
    ap.add_argument("--repo", metavar="DIR", help="also install the trunk guard (git reference-transaction hook) into the hooks dir of the git repository at DIR")
    a = ap.parse_args()
    r = Run(os.path.abspath(a.home), a.dry_run)
    if a.check:
        return 1 if r.check(a.repo) else 0
    agents = os.path.join(HERE, "agents")
    for name in sorted(os.listdir(agents)):
        r.copy_file(os.path.join(agents, name), os.path.join(r.claude, "agents", name))
    r.copy_tree(os.path.join(HERE, "skills", SKILL), os.path.join(r.claude, "skills", SKILL))
    for name in (HOOK,) + HELPERS:
        r.copy_file(os.path.join(HERE, "hooks", name), os.path.join(r.claude, "hooks", name))
    for name in BIN:
        r.copy_file(os.path.join(HERE, "bin", name), os.path.join(r.claude, "bin", name))
    r.merge_claude_md()
    r.install_source()
    r.register()  # last: the hook file exists, so a Windows short path can be taken
    return r.install_repo(a.repo) if a.repo else 0


if __name__ == "__main__":
    sys.exit(main())
