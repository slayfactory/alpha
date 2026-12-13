"""Project-neutral checks shared by the project hook (`.claude/hooks/alpha_hooks.py`) and the portable hook (`workflow_hooks.py`):
the numbered items of a brief and the child's report on them, the six owner-rule lines of a verifier / critic record, the shell parser
(heredocs, segments, `git <sub>`), the default branch, the T3 spawn tools. Pure functions, no I/O except the git / file reads named below.
Each hook words its own messages; this module only answers «what is in the text»."""
import glob
import os
import re
import subprocess

# ---------- the numbered items of a brief, the child's report on them ----------
ITEM = re.compile(r"^[ \t>*_-]*(\d{1,2})[.)][ \t]+\S", re.M)  # «1. do x» at the line start: a numbered item of a brief
ITEM_REPORT = re.compile(r"^[\s>*_`-]*\d{1,2}(?:\s*[–-]\s*\d{1,2})?(?:\s*[,&]\s*\d{1,2}(?:\s*[–-]\s*\d{1,2})?)*\s*[:.)—-]*\s*(?:not\s+done|done)\b", re.I)
NOT_BRIEF = re.compile(r"\s*(?:This session is being continued|Base directory for this skill|<system-reminder>|Caveat:)")  # a compaction summary / a loaded skill is no item list
ALL_DONE = re.compile(r"\ball\s+(\d{1,2})\s+(?:items?\s+)?(?:are\s+)?done\b", re.I)  # «All 4 items done <SHA>» (N must match the brief)
ITEM_NUMS = re.compile(r"\d{1,2}(?:\s*[–-]\s*\d{1,2})?")


def brief_items(prompts):
    """The set of numbered items of the brief and of the messages added later; empty unless it is a list (≥ 2 items, starting at 1)."""
    nums = set()
    for t in prompts:
        nums |= {int(n) for n in ITEM.findall(t)}
    return nums if len(nums) >= 2 and 1 in nums else set()


def accounted(text, nums=()):
    """The item numbers a report accounts for: lines «N: done …», «N: not done: …», «1–4: done …», or «All N items done» when N is the brief's last."""
    got = set()
    m = ALL_DONE.search(text)
    if m and nums and int(m.group(1)) == max(nums):
        got |= set(nums)
    for row in text.splitlines():
        m = ITEM_REPORT.match(row)
        if m:
            for n in ITEM_NUMS.findall(m.group(0)):
                a = [int(x) for x in re.split(r"\s*[–-]\s*", n)]
                got |= set(range(a[0], a[-1] + 1))
    return got


def items_verdict(text, nums):
    miss = sorted(nums - accounted(text, nums))
    if not miss:
        return None
    return ("Report accounts for each numbered item of the brief: «N: done <SHA|file> | not done: <why>» (or «1–4: done <SHA>»). Missing: "
            + ", ".join(map(str, miss)) + ".")


# ---------- the six owner-rule lines of a verifier / critic record ----------
RECORD_AGENTS = {"verifier", "critic", "turbo-critic"}
RECORD_LINES = ("Scope vs owner words", "One remark ≠ rule", "Common part not blocked", "Owner task not waiting", "Page only what asked",
                "Repeated directive → agent file")


def checkout_roots(root):
    """The project tree, the main checkout and every git worktree of the repo (a child's record lives in its own tree), read from
    `.git` / `<common>/worktrees/*/gitdir` files: no git call, no walk."""
    roots = [root]
    try:
        g = os.path.join(root, ".git")
        common = g if os.path.isdir(g) else None
        if common is None and os.path.isfile(g):
            with open(g, encoding="utf-8") as f:
                gd = os.path.normpath(os.path.join(root, f.read().split("gitdir:", 1)[1].strip()))  # <common>/worktrees/<name>
            common = os.path.dirname(os.path.dirname(gd))
        if common:
            roots.append(os.path.dirname(common))
            for gf in glob.glob(os.path.join(common, "worktrees", "*", "gitdir")):
                with open(gf, encoding="utf-8") as f:
                    roots.append(os.path.dirname(os.path.normpath(os.path.join(os.path.dirname(gf), f.read().strip()))))  # <tree>/.git
    except (OSError, IndexError):
        pass
    roots += glob.glob(os.path.join(root, ".claude", "worktrees", "*"))
    seen, out = set(), []
    for r in roots:
        k = os.path.normcase(os.path.normpath(r))
        if k not in seen:
            seen.add(k)
            out.append(r)
    return out


def record_paths(text, d):
    """Existing .md files named in a report (a critic / verifier record): absolute, or relative to the cwd / the project / any worktree."""
    roots = [x for x in (d.get("cwd"), os.environ.get("CLAUDE_PROJECT_DIR")) if x]
    try:
        for r in list(roots):
            roots += checkout_roots(r)
    except Exception:
        pass
    found = []
    for m in re.finditer(r"[\w./\\:~-]+\.md\b", text):
        for base in [""] + roots:
            f = os.path.join(base, m.group(0)) if base else m.group(0)
            if os.path.isfile(f):
                found.append(f)
                break
    return found[:3]


def record_verdict(text, d):
    """Verifier / critic report: the six owner-rule lines (value «n/a» allowed) stand in the report or in the record it names."""
    body = text
    for f in record_paths(text, d):
        try:
            with open(f, encoding="utf-8", errors="ignore") as fh:
                body += "\n" + fh.read(300_000)
        except OSError:
            pass
    miss = [n for n in RECORD_LINES if not re.search(r"(?im)^[\s>*_-]*" + re.escape(n) + r"[\s*_]*:", body)]
    if not miss:
        return None
    return "Record lacks owner-rule lines (value «n/a» allowed): " + "; ".join(miss) + "."


# ---------- the shell command: heredocs, segments, `git <sub>` ----------
TEXTUAL = {"git", "gh", "grep", "rg", "echo", "printf", "cat", "sed", "awk", "head", "tail", "ls", "less", "diff", "wc",
           "sort", "uniq", "cut", "tee", "type", "get-content", "select-string", "write-output", "write-host", "set-content",
           "add-content", "tr", "stat", "file", "basename", "dirname"}  # read-only / text verbs: a flag or a word in their arguments is text
WRAPPERS = {"sudo", "time", "nohup", "exec", "env", "command", "builtin", "nice", "then", "do", "else", "{", "(", "!"}
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1([^\n]*)\n.*?\n[ \t]*\2[ \t]*(?=\n|$)", re.S)
PS_HERE = re.compile(r"@(['\"]).*?\1@", re.S)
QUOTED = re.compile(r"\"(?:\\.|[^\"\\])*\"|'[^']*'")
FORCE_PUSH = re.compile(r"(?:^|\s)(?:--force\S*|-[a-zA-Z]*f[a-zA-Z]*|\+\S+)(?=\s|$)")  # -f, -fu, -uf, --force*, +refspec
GIT_ARG2 = ("-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path")


def strip_heredocs(cmd):
    return PS_HERE.sub("@''@", HEREDOC.sub(r"<<\2\3", cmd))


def split_segments(cmd):
    """Split a command line at unquoted ; | & and newlines. Quoted text (an ssh remote command) stays inside its segment."""
    segs, cur, q, i = [], [], None, 0
    while i < len(cmd):
        c = cmd[i]
        if q:
            cur.append(c)
            if c == "\\" and q == '"' and i + 1 < len(cmd):
                i += 1
                cur.append(cmd[i])
            elif c == q:
                q = None
        elif c in "\"'":
            q = c
            cur.append(c)
        elif c in ";|&\n":
            segs.append("".join(cur))
            cur = []
        else:
            cur.append(c)
        i += 1
    segs.append("".join(cur))
    return [s.strip() for s in segs if s.strip()]


def git_sub(plain):
    """(subcommand, the words after it) of a `git [-C x] [-c k=v] <sub> …` segment — `git add -f tools/push.sh` is `add`, not a push."""
    toks = plain.split()
    i = 1
    while i < len(toks) and toks[i].startswith("-"):
        i += 2 if toks[i] in GIT_ARG2 else 1
    return (toks[i], " ".join(toks[i + 1:])) if i < len(toks) else ("", "")


def unquote_words(sg):
    """Quoted strings of one word lose their quotes (`"+main"` is a refspec); quoted text with spaces (a message) is blanked."""
    return QUOTED.sub(lambda m: m.group(0)[1:-1] if " " not in m.group(0) else '""', sg)


def verb(seg):
    """The program a segment runs: first word, skipping VAR=x, sudo / time / nohup, `timeout N`."""
    toks = seg.split()
    i = 0
    while i < len(toks):
        t = toks[i]
        if re.fullmatch(r"\w+=\S*", t) or t.lower() in WRAPPERS:
            i += 1
        elif t == "timeout" and i + 1 < len(toks):
            i += 2
        else:
            break
    if i >= len(toks):
        return ""
    return re.sub(r"\.exe$", "", toks[i].replace("\\", "/").rsplit("/", 1)[-1].lower())


# ---------- the default branch ----------
def _git(cwd, *args):
    try:
        p = subprocess.run(["git", "-C", cwd, *args], capture_output=True, text=True, timeout=5)
        return p.stdout.strip() if p.returncode == 0 else ""
    except Exception:
        return ""


def default_branches(cwd):
    """{the default branch of the repo at cwd}: `origin/HEAD`, else the local `master` / `main` that exist, else both names. Empty: not a directory."""
    if not cwd or not os.path.isdir(cwd):
        return set()
    ref = _git(cwd, "symbolic-ref", "--short", "refs/remotes/origin/HEAD")  # «origin/main»
    if ref:
        return {ref.split("/", 1)[-1]}
    have = {b for b in ("master", "main") if _git(cwd, "rev-parse", "--verify", "-q", "refs/heads/" + b)}
    return have or {"master", "main"}


def current_branch(cwd):
    return _git(cwd, "rev-parse", "--abbrev-ref", "HEAD") if cwd and os.path.isdir(cwd) else ""


def pushes_default_branch(rest, cwd):
    """True when the words after `git push` send the default branch: `--all` / `--mirror`, a refspec (`main`, `+main`, `HEAD:main`,
    `x:refs/heads/main`, `:main`) naming it, `HEAD`, or no refspec while the current branch is the default one."""
    defaults = default_branches(cwd)
    if not defaults:
        return False
    words = rest.split()
    if "--mirror" in words or "--all" in words:
        return True
    pos = [w for w in words if not w.startswith("-")]  # every flag (`--force*` included) leaves: remote, then refspecs
    refspecs = pos[1:]
    if not refspecs:
        return current_branch(cwd) in defaults
    for r in refspecs:
        r = r.lstrip("+")
        dst = r.split(":", 1)[1] if ":" in r else r
        dst = re.sub(r"^refs/heads/", "", dst)
        if dst == "HEAD":
            dst = current_branch(cwd)
        if dst in defaults:
            return True
    return False


# ---------- the spawn tools ----------
T3_SPAWN = ("delegate_task", "t3_thread_launch", "create_threads")  # mcp__t3-code__<name>: spawns that bypass the Agent gate
EXECUTOR_BRIEF = re.compile(r"\bRole:\s*(?:executor|исп)\b", re.I)
SPAWN_KINDS = {"executor", "verifier", "critic", "turbo-critic", "reader", "light", "Explore", "claude-code-guide"}  # a child = an agent file
SPLIT_LINE = re.compile(r"^Split: (?:\d+ of \d+ by .+|none — .+)", re.M)  # the size of the task is counted before the spawn
OWNER_QUOTE = re.compile(r"«[^»]+»")
OWNER_NA = re.compile(r"Owner words\s*:\s*n/a\b", re.I)
BRIEF_MAX = 12_000  # a brief is pointers, never pasted files


def t3_jobs(tool, inp):
    """[(brief text, is an implementation task)] of a T3 spawn tool call."""
    name = tool.rsplit("__", 1)[-1]
    if name == "delegate_task":
        return [(inp.get("task"), inp.get("role") == "implementation")]
    if name == "t3_thread_launch":
        return [(inp.get("message"), False)]
    return [(t.get("prompt"), False) for t in inp.get("threads") or [] if isinstance(t, dict)]
