"""Project-neutral checks shared by a project hook (the file its `.claude/workflow-project-hook` marker names) and the portable hook (`workflow_hooks.py`):
the numbered items of a brief and the child's report on them, the six owner-rule lines of a verifier / critic record, the shell parser
(heredocs, segments, `git <sub>`), the default branch, the T3 spawn tools. Pure functions, no I/O except the git / file reads named below.
Each hook words its own messages; this module only answers «what is in the text»."""
import glob
import json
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


# ---------- the owner-rule lines of a verifier / critic record ----------
RECORD_AGENTS = {"verifier", "critic", "turbo-critic"}
# required always: the two lines every step has an answer for. The other owner-rule lines (one remark ≠ rule, common part not blocked, owner task not
# waiting, page only what asked, repeated directive → agent file) are written only as a finding, never as «n/a» filler (TK-1067).
RECORD_LINES = ("Scope vs owner words", "Speed first")  # «Speed first»: owner 13.12 В-304/В-305 - how the step was made fast (jobs / subset / cache / wall)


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


# an absolute path (a Windows drive or a POSIX root) up to the first «.md», spaces allowed; an existing file decides, a wrong start is just not a file
SPACED_ABS_MD = re.compile(r"(?=((?:(?<![\w])[A-Za-z]:[\\/]|(?<![\w.~/\\:-])/)[^\n\r\"'`<>|*?]*?\.md\b))")


RECORD_NAME = re.compile(r"tk-?\d+-(?:[a-z0-9]+-)*[a-z]+-\d{4}-\d{2}-\d{2}\.md", re.I)  # the record form: task id, role, date
RECORDS_MAX = 10


def record_paths(text, d):
    """Existing .md files named in a report (a critic / verifier record): absolute, or relative to the cwd / the project / any worktree."""
    roots = [x for x in (d.get("cwd"), os.environ.get("CLAUDE_PROJECT_DIR")) if x]
    try:
        for r in list(roots):
            roots += checkout_roots(r)
    except Exception:
        pass
    found = []
    cands = [m.group(0) for m in re.finditer(r"[\w./\\:~-]+\.md\b", text)]
    cands += [m.group(1) for m in SPACED_ABS_MD.finditer(text)]  # an absolute path may hold spaces («C:\visual projects\…»): every start, overlapping
    seen = set()
    for c in cands:
        for base in [""] + roots:
            f = os.path.join(base, c) if base else c
            if os.path.isfile(f):
                if os.path.normcase(os.path.realpath(f)) not in seen:
                    seen.add(os.path.normcase(os.path.realpath(f)))
                    found.append(f)
                break
    # a record = a file under a `reviews` directory or named like one (tkNNN-<role>-<date>.md), wherever it lies: all of them (a sane bound), then
    # the other .md names fill the old cap of 3; the place in the report decides nothing
    rec = [f for f in found if RECORD_NAME.fullmatch(os.path.basename(f)) or "reviews" in re.split(r"[\\/]", f)[:-1]]
    return rec[:RECORDS_MAX] + [f for f in found if f not in rec][:max(0, 3 - len(rec))]


AXES_AGENTS = {"critic", "turbo-critic"}
AXES_LINES = ("False positive", "False negative")  # owner 14.12 В-309: the two graded axes of a critic record, numbers or «n/a — reason»
AXES_MSG = "Нет осей критика: строки False positive: и False negative: (с числами или n/a — причина)."


ID_NUM = re.compile(r"\b(?:TK|[ВS]|H)-\d+", re.I)  # task / decision / hypothesis ids: their digits are not a measured number


def _axis_value_ok(v):
    """A number (digits outside ids like TK-1060, В-309) or «n/a — <reason>» (a reason is required after the dash)."""
    return bool(re.search(r"\d", ID_NUM.sub("", v)) or re.search(r"n/a\s*[—–-]+\s*\S", v, re.I))


def axes_missing(body):
    """True when a line `False positive:` or `False negative:` is absent or its value has neither a number nor «n/a — reason»."""
    for n in AXES_LINES:
        vals = re.findall(r"(?im)^[\s>*_-]*" + re.escape(n) + r"[\s*_]*:[ \t*_]*(.*)$", body)
        if not any(_axis_value_ok(v) for v in vals):
            return True
    return False


DROP_AGENTS = {"critic", "turbo-critic"}
DROP_MSG = "Record lacks «Drop basis: N conditions, M checked as detectors, K only label» (numbers, or «n/a — <reason>»; В-350)."


def drop_missing(body):
    """True when a line `Drop basis:` is absent or its value has neither a number (outside ids) nor «n/a — <reason>» (В-350: how many conditions drop trades / cells and how many of them were checked)."""
    vals = re.findall(r"(?im)^[\s>*_-]*Drop basis[\s*_]*:[ \t*_]*(.*)$", body)
    return not any(_axis_value_ok(v) for v in vals)


def record_verdict(text, d, agent=None):
    """Verifier / critic report: the two always-required lines (RECORD_LINES) stand in the report or in the record it names;
    for a critic / turbo-critic also the two axis lines (AXES_LINES) and the line `Drop basis:` (В-350)."""
    body = text
    for f in record_paths(text, d):
        try:
            with open(f, encoding="utf-8", errors="ignore") as fh:
                body += "\n" + fh.read(300_000)
        except OSError:
            pass
    out = []
    miss = [n for n in RECORD_LINES if not re.search(r"(?im)^[\s>*_-]*" + re.escape(n) + r"[\s*_]*:", body)]
    if miss:
        out.append("Record lacks the lines: " + "; ".join(miss) + " (the other owner-rule lines only when a finding).")
    if agent in AXES_AGENTS and axes_missing(body):
        out.append(AXES_MSG)
    if agent in DROP_AGENTS and drop_missing(body):
        out.append(DROP_MSG)
    return " ".join(out) or None


# ---------- the shell command: heredocs, segments, `git <sub>` ----------
TEXTUAL = {"git", "gh", "grep", "rg", "echo", "printf", "cat", "sed", "awk", "head", "tail", "ls", "less", "diff", "wc",
           "sort", "uniq", "cut", "tee", "type", "get-content", "select-string", "write-output", "write-host", "set-content",
           "add-content", "tr", "stat", "file", "basename", "dirname"}  # read-only / text verbs: a flag or a word in their arguments is text
WRAPPERS = {"sudo", "time", "nohup", "exec", "env", "command", "builtin", "nice", "then", "do", "else", "{", "(", "!"}
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1([^\n]*)\n.*?\n[ \t]*\2[ \t]*(?=\n|$)", re.S)
PS_HERE = re.compile(r"@(['\"]).*?\1@", re.S)
QUOTED = re.compile(r"\"(?:\\.|[^\"\\])*\"|'[^']*'")
FORCE_PUSH = re.compile(r"(?:^|\s)(?:--force\S*|-[a-zA-Z]*f[a-zA-Z]*|\+\S+)(?=\s|$)")  # -f, -fu, -uf, --force*, +refspec
GIT_ARG2 = ("-C", "-c", "--git-dir", "--work-tree", "--namespace", "--exec-path", "--config-env", "--super-prefix", "--attr-source")  # options whose value is the next word
SHELL_WORD = re.compile(r"(?:\"(?:\\.|[^\"\\])*\"|'[^']*'|\S)+")  # one shell word: quoted parts (with spaces) stay inside it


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
    toks = SHELL_WORD.findall(plain)  # a quoted argument with spaces is one word: `-c http.extraHeader='Authorization: basic x' push` is `push`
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


# ---------- the name guards of the land gate: a command that names the records file or the landing token passes only as a PLAIN READ (TK-1092 v2) ----------
# A deny-list of writers (a classifier of what a command can do) lost to the verifier's probes eight times in one round (`>$null$HOME/...`, `sed '1d' -i`, `sort -o<file>`, `tree -o`,
# `less --log-file`, `git -c`, a heredoc `$(...)`, PowerShell `(...)`). The rule is now an allow-list of ONE shape: a single simple command of `PLAIN_FIRST`, flags and paths only,
# optionally piped into `PLAIN_PIPE`. No redirect of any kind, no `$(` / backtick / `<<` / `(` / `@(` / `{`, no `;` / `&` / newline, no VAR=x or wrapper in front, no `git -c` / `-C`.
# Everything else that names the file is refused, as before TK-1092. `ls`, `sed`, `find`, `Select-String` are NOT on the list: a read through them is refused too.
PLAIN_FIRST = {"cat", "head", "tail", "grep", "wc", "get-content", "git"}
PLAIN_PIPE = {"head", "tail", "grep", "wc"}
PLAIN_GIT = {"log", "show"}
PLAIN_GIT_BAD = ("--output", "--ext-diff", "--textconv")  # `git log --output=<file>` writes; the other two run a configured program (an abbreviation of them is refused as well)
NOT_PLAIN = re.compile(r"[<>;&`(){}\r\n]")


def _plain_segment(seg, first):
    toks = seg.split()
    if not toks:
        return False
    prog = re.sub(r"\.exe$", "", toks[0].lower())
    if prog not in (PLAIN_FIRST if first else PLAIN_PIPE):
        return False
    if prog == "get-content" and any(re.fullmatch(r"-(?:\w*variable|[oewip]v)", a.lower()) for a in toks[1:]):
        return False  # -OutVariable / -ov and the other common parameters that store into a variable
    if prog == "git":
        if len(toks) < 2 or toks[1].lower() not in PLAIN_GIT:
            return False
        for a in toks[2:]:
            w = a.strip("\"'").split("=", 1)[0].lower()
            if w.startswith("--") and len(w) >= 4 and any(d.startswith(w) or w.startswith(d) for d in PLAIN_GIT_BAD):
                return False
    return True


def read_only_command(cmd):
    """True only for a plain read (see the block above). Any other shape, any doubt or failure = False: the name guard refuses."""
    try:
        if not isinstance(cmd, str) or not cmd.strip() or NOT_PLAIN.search(cmd):
            return False
        parts = cmd.split("|")
        return _plain_segment(parts[0], True) and all(_plain_segment(x, False) for x in parts[1:])
    except Exception:
        return False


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
# A delegated child (TK-1120, owner «видимо мне подходят только делегейты»): `mcp__t3-code__delegate_task` is the default child, because it survives the
# coordinator's /clear. The brief of such a child starts with ONE line `Child: <role>`; the spawn gate requires it (first non-empty line of `task`), and the
# child's own session finds it in its first prompt (T3 puts its header and an «Act as the … sub-agent» line in front, so the session reader looks at the first lines).
CHILD_LINE = re.compile(r"^[ \t]*Child:[ \t]*(executor|verifier|turbo-critic|critic|reader|light)[ \t]*\r?$", re.I)
CHILD_HEAD_LINES = 10  # the Child line stands within the first non-empty lines of the child's first prompt


def brief_child(task):
    """The role of the brief's FIRST non-empty line `Child: <role>` (the spawn gate of `delegate_task`), else None."""
    for ln in (task or "").splitlines():
        if ln.strip():
            m = CHILD_LINE.match(ln)
            return m.group(1).lower() if m else None
    return None


def prompt_child(prompt):
    """The role of a `Child: <role>` line among the first non-empty lines of a delegated child's first prompt (what the child session reads), else None."""
    n = 0
    for ln in (prompt or "").splitlines():
        if ln.strip():
            m = CHILD_LINE.match(ln)
            if m:
                return m.group(1).lower()
            n += 1
            if n >= CHILD_HEAD_LINES:
                break
    return None


# The brief declares its kind on one line (TK-1067): `Type: read | edit | run`; run = an engine run or an analysis where a silent error is possible.
# The spawn checks, the report checks and the effort rule read this line, never keywords of the text.
TYPE_LINE = re.compile(r"^Type:[ \t]*(read|edit|run)\b", re.M | re.I)
TYPE_ANY = re.compile(r"^Type:", re.M | re.I)
TYPE_MSG = "The executor brief has no «Type: read | edit | run» line (read = a source / audit, nothing written; edit = code / docs / config; run = an engine run or an analysis where a silent error is possible)."


def brief_type(prompt):
    """'read' | 'edit' | 'run' from the brief's `Type:` line; None when the line is missing or has another value."""
    m = TYPE_LINE.search(prompt or "")
    return m.group(1).lower() if m else None


# Executor effort (owner 14.12, В-315: «исполнитель - соннет иксхай или в некоторых случаях когде не касается счетов - хай» + «счет имел в виду какие то
# сложные вычисления»): xhigh is the default (the agent file's frontmatter); `high` only when the task has no complex computation. A brief that NAMES
# computing code - a path of the engine (`src/`, `*.rs`) or of the analysis scripts (`tools/p42/`), or an indicator / P&L / fills / statistics word - is
# computing; documents, cards, config, hooks and text are not. The path and the words are read from the brief; a false hit costs one retry without the parameter.
COMPUTING = re.compile(r"(?<![\w./-])(?:src/[\w./-]+|tools/p42/[\w./-]*)|\b[\w/-]+\.rs\b|\bindicators?\b|\bP\s?&\s?L\b|\bPnL\b|\bfills?\b|"
                       r"\bstatistic\w*|\bbootstrap\w*|\bbacktest\w*|\bsharpe\b|\bquantiles?\b", re.I)


def computing_hit(prompt):
    """The first thing in the brief that names computing code (a path or a word), else None."""
    m = COMPUTING.search(prompt or "")
    return m.group(0) if m else None


# speed axiom (owner 13.12 «все тесты прогоны и все остальное делается сперва быстрым»): every executor brief has a `Speed:` line naming the fastest lever
# (or n/a); a test pass names the subset (a path / test file / -k) or `-n N`; the report names the wall time when a run lever is named (wall_verdict)
SPEED_SUBSET = re.compile(r"(?<![\w-])-k\s*\S|(?<![\w-])-n\s*(?:\d+|auto)\b|\btests?/|\btest_\w+|\w+_test\.py|(?<![\w/.-])(?:[\w.-]+/)+[\w.-]+\.\w{1,6}\b|--deselect|--lf\b|--ff\b", re.I)
SPEED_LINE = re.compile(r"^Speed:[ \t]*(?=.*(?:" + SPEED_SUBSET.pattern + r"|\bjobs?\b|\bparallel|\bsubset|\bcache\w*|\bwall\b|\bworkers?\b|\bxdist\b|-n\s*\d|\bcores?\b|\bdriver\b|\bresident\b|\bengine\b|"
                        r"\bconcurren\w*|\bthreads?\b|\bshard\w*|\bdeselect|\b-k\b|\bonly\b|\bn/a\b|\d\s*(?:s|sec|min)\b)).+", re.M | re.I)  # a named subset / -n N is a lever too
WALL_LINE = re.compile(r"(?im)^[\s>*_-]*Wall[\s*_]*:[\s*_]*\S")
SPLIT_NONE = re.compile(r"^Split: none\b(.*)$", re.M)
SPLIT_DEP = re.compile(r"chain|depend|зависим|sequential|serial|one after|one at a time|blocked by|must follow|bandwidth|\block\b|одн\w+ за раз|one (?:daily |data |shared )?(?:procedure|pipeline|pipe|protocol|script)", re.I)
PATH = re.compile(r"(?<![\w/.-])(?:[\w.-]+/)+[\w.-]+\.\w{1,6}\b|(?<![\w/.-])[\w-]+\.(?:py|js|ts|tsx|md|json|sh|yml|yaml|html|css|go|rs)\b")
CODE_EXT = re.compile(r"\.(?:py|js|ts|tsx|rs|go|sh|html|css|yml|yaml)$", re.I)  # a module = a code file; cards, logs and data are not modules
RUN_CMD = re.compile(r"(?<![\w./-])(?:python3?|py|bash|sh|node|cargo)[ \t]+(?:-\S+[ \t]+)*[\w./-]+|\b(?:do not|don't|never)[ \t]+(?:run|touch|edit|change)[ \t]+`?[\w./-]+", re.I)  # a script that is only run (`python check.py`) is no module of the task
NUMBERED = re.compile(r"(?m)^\s*\(?\d{1,2}[.)]\s+\S")
UNIT = r"(?:files?|modules?|sites?|sheets?|chapters?|parts?|pages?|scripts?|tests?|dirs?|directories|projects?|repos?|packages?|файл\w*|модул\w*|сайт\w*|лист\w*|глав\w*|част\w*|страниц\w*|скрипт\w*|проект\w*)"
ALL_OF_N = re.compile(r"\b(?:all|every|each\s+of)\s+(\d+)\s+(?:\w+\s+)?" + UNIT + r"\b|\b(?:все|каждый\s+из)\s+(\d+)\s+(?:\w+\s+)?" + UNIT, re.I)  # «every 5 minutes» is no count of parts


def split_none_verdict(prompt):
    """«Split: none» on a task that is plainly several parts -> message. All three must hold: >= 2 distinct modules / dirs named, >= 3 items (numbered lines,
    or «each of N <files|modules|sites|...>»), no «chain» / dependency reason in the Split line. Replayed on 39 real briefs (see TK-1027)."""
    m = SPLIT_NONE.search(prompt)
    if not m or SPLIT_DEP.search(m.group(1)):
        return None
    mods = {re.sub(r"^test_", "", x.rstrip(".").rsplit("/", 1)[-1].rsplit(".", 1)[0].lower())  # x.py = tools/x.py; a test file belongs to its module
            for x in PATH.findall(RUN_CMD.sub("", prompt)) if CODE_EXT.search(x.rstrip("."))}
    items = max([len(NUMBERED.findall(prompt))] + [int(x or y) for x, y in ALL_OF_N.findall(prompt)])
    if len(mods) < 2 or items < 3:
        return None
    return "Split: none на задачу из %d частей в %d модулях — режь до 4 исполнителей или назови зависимость («Split: none — chain: …»)." % (items, len(mods))


# ---------- the promise ban (owner 14.12: «запрет на словесные постановки и обещания в духе "я теперь буду делать так"», В-307) ----------
# A rule is a check, not a sentence: a coordinator's final reply that promises future behaviour in words is returned. Tight list; a promise needs the
# first-person future («буду», «сделаю») or the promise word itself - «буду ждать результата» is a plan for the task, not a promise about conduct.
PROMISE = re.compile(r"\bтеперь\s+(?:я\s+)?буду\b|\bвпредь\b|\bбольше\s+не\s+буду\b|\bобещаю\b|\bзапомню\b|\bучту\b|"
                     r"\bбуду\s+(?:делать|поступать|действовать)\s+так\b|\bбуду\s+так\s+(?:делать|поступать|действовать)\b|"
                     r"\bв\s+следующий\s+раз\s+(?:я\s+)?(?:буду|не\s+буду|сделаю|не\s+сделаю|проверю|учту|стану)\b", re.I)
PROMISE_MSG = "Обещание словами запрещено: сделай проверку (хук) или убери фразу."


def promise_verdict(text):
    """A coordinator's reply that promises future behaviour in words -> the one-line message (code, `inline code` and «owner quotes» are not our words)."""
    bare = re.sub(r"```.*?```", "", text or "", flags=re.S)
    bare = re.sub(r"«[^»]*»|`[^`]*`", "", bare)
    return PROMISE_MSG if PROMISE.search(bare) else None


# a TEST PASS line (owner 13.12 «сократи вдвое ждать»: the full suite runs only at landing): a `Speed:` line that names a test pass names the subset - a path /
# test file / -k - or `-n N`
TEST_WORDS = re.compile(r"\bpytest\b|\bunittest\b|test suite|all tests|full tests?\b|run (?:the )?tests\b|test pass", re.I)
SPEED_ANY = re.compile(r"^Speed:.*$", re.M | re.I)
SPEED_NA = re.compile(r"^Speed:[ \t]*n/a\b", re.M | re.I)


def speed_test_unnamed(prompt):
    """True: a `Speed:` line that names a test pass but neither a subset (paths / test file / -k) nor `-n N` (a missing line is speed_missing's)."""
    return any(TEST_WORDS.search(x) and not SPEED_SUBSET.search(x) for x in SPEED_ANY.findall(prompt))


def speed_missing(prompt):
    """True: an executor brief without a `Speed: <lever>` line (jobs / parallel / subset / cache / wall target / cores; `Speed: n/a — <reason>` is a line), or a
    test-pass line that names no subset / `-n N`."""
    return not SPEED_LINE.search(prompt) or speed_test_unnamed(prompt)


def names_run_lever(prompt):
    """True: the brief's `Speed:` line names a lever (anything but `n/a`): a test / run lever is promised, the report states its wall time."""
    return bool(SPEED_LINE.search(prompt)) and not SPEED_NA.search(prompt)


# TK-1098 items 5-6, В-319 (owner 14.12: «почему ничего не посчитано? в воркфлоу черным по белому написано скорость аксиома» · «игнорирование спеки и есть саботаж» ·
# «и сделать так чтобы скорость сразу была аксиомой»): an `edit | run` brief's `Speed:` line carries a MEASURED BASE - a number with a time unit and a label
# (base / measured / model / guess) saying what it measures; `n/a` only when the task runs nothing. The report's `Wall:` is compared with the base.
SPEED_NUM = re.compile(r"(?<![\w.])(\d+(?:[.,]\d+)?)\s*(ms|secs?|seconds?|s|mins?|minutes?|m|hrs?|hours?|h)\b", re.I)
SPEED_LABEL = re.compile(r"\bbase(?:line)?\b|\bmeasured\b|\bmodel\b|\bguess\b|измерен\w*|модел\w*|догадк\w*", re.I)
RUNS = re.compile(TEST_WORDS.pattern + r"|\bpytest\b|\bcargo\s+(?:test|build|run|bench|check|clippy)\b|\bsystemd-run|\bbacktest|\bsweeps?\b|\bbench\w*|--jobs\b|\bengine run\b", re.I)  # a task that runs something
SLOW_LINE = re.compile(r"(?im)^[\s>*_-]*Slow[\s*_]*:[\s*_]*\S")
WALL_TEXT = re.compile(r"(?im)^[\s>*_-]*Wall[\s*_]*:[\s*_]*(.*)$")
SPEED_BASE_MSG = ("«Speed:» carries a measured base - a number with a unit and what it measures, e.g. «Speed: base 116 s full suite (measured); lever: …»; "
                  "«Speed: n/a — <reason>» only when the task runs nothing.")


def _secs(num, unit):
    u = unit.lower()
    return float(num.replace(",", ".")) * (0.001 if u == "ms" else 1 if u.startswith("s") else 3600 if u.startswith("h") else 60)


def speed_base(prompt):
    """The measured base of the brief's `Speed:` line in seconds (the first number with a time unit, after «base» when the word is there), else None."""
    for ln in SPEED_ANY.findall(prompt or ""):
        if SPEED_NA.search(ln):
            continue
        # a time number is a base when the line labels it (base / measured / model / guess) or the number is followed by what it measures («116 s full suite»)
        nums = [m for m in SPEED_NUM.finditer(ln) if SPEED_LABEL.search(ln) or re.match(r"\s+(?!(?:on|of|in|at|to|per)\b)[A-Za-zА-Яа-я]{3,}", ln[m.end():])]
        m = re.search(r"\bbase(?:line)?\b[^;\n]*?" + SPEED_NUM.pattern, ln, re.I) or (nums[0] if nums else None)
        if m:
            return _secs(m.group(m.re.groups - 1), m.group(m.re.groups))
    return None


def speed_base_missing(prompt):
    """True: an `edit | run` brief whose `Speed:` line has no measured base (a number with a time unit and a label). `n/a` passes only for an `edit` brief that
    names no run (no tests / engine / sweep / check command); a `read` brief and a brief with no `Speed:` line at all (speed_missing's) are not asked."""
    if brief_type(prompt) not in ("edit", "run") or not SPEED_ANY.search(prompt or ""):
        return False
    if speed_base(prompt) is not None:
        return False
    return not (SPEED_NA.search(prompt) and brief_type(prompt) == "edit" and not RUNS.search(prompt))


def wall_seconds(text):
    """The first time (a chain «1 h 5 min» is summed) on the report's `Wall:` line in seconds, else None («Wall: n/a»)."""
    m = WALL_TEXT.search(text or "")
    c = re.match(r"\W*((?:" + SPEED_NUM.pattern + r"[\s,]*){1,3})", m.group(1)) if m else None
    return sum(_secs(n, u) for n, u in SPEED_NUM.findall(c.group(1))) if c else None


def slow_verdict(text, prompt):
    """COUNTED only: the brief's `Speed:` line had a base and the report's `Wall:` is over twice that base with no «Slow: <why>» line."""
    base, wall = speed_base(prompt), wall_seconds(text)
    if base is None or wall is None or wall <= 2 * base or SLOW_LINE.search(text or ""):
        return None
    return "Wall %.0f s is over twice the brief's base %.0f s: add «Slow: <why>»." % (wall, base)


def wall_verdict(text, prompt):
    """«Wall: <time>» (or «Wall: n/a») is required of the report of a `Type: run` brief and of a brief whose `Speed:` names a run / test lever; the brief unknown = nothing to say."""
    if not prompt or WALL_LINE.search(text) or not (brief_type(prompt) == "run" or names_run_lever(prompt) or speed_base(prompt) is not None):
        return None
    return "Report lacks «Wall: <time>» (the brief is Type: run or its Speed: names a lever: state the time, the lever used); nothing ran → «Wall: n/a»."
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


# ---------- a long foreground shell call of the coordinator (TK-1058) ----------
FG_MAX_MS = 120_000  # a foreground shell call longer than this keeps the owner's messages out for its whole run
FG_MSG = "Дольше 2 мин — только run_in_background, иначе владелец ждёт молча."


def long_foreground(d):
    """True for a coordinator's (no `agent_id`) Bash / PowerShell call with timeout > FG_MAX_MS and no run_in_background. A subagent is not affected."""
    if d.get("agent_id") or (d.get("tool_name") or "") not in ("Bash", "PowerShell"):
        return False
    inp = d.get("tool_input")
    if not isinstance(inp, dict):
        return False
    bg = inp.get("run_in_background")
    if bg is True or str(bg).strip().lower() == "true":
        return False
    try:
        return float(inp.get("timeout")) > FG_MAX_MS
    except (TypeError, ValueError):
        return False


# ---------- idle: the executor's report with a commit waits for a verifier (the coordinator's Stop) ----------
SHA = re.compile(r"(?<![\w/\\.-])(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}(?![\w/\\-])")  # a hex run that is a path component (`\Temp\claude\8454f16901d6feb2\x`, `/a/8454f16/`) is no SHA


def _repo_dirs(cwd):
    """The directories a SHA is asked in: the project dir (CLAUDE_PROJECT_DIR; the session's cwd may be another repo or no repo), then the cwd. [] without a cwd."""
    dirs = []
    for x in (os.environ.get("CLAUDE_PROJECT_DIR"), cwd) if cwd else ():
        if x and os.path.isdir(x) and not any(os.path.realpath(x) == os.path.realpath(y) for y in dirs):
            dirs.append(x)
    return dirs


def git_commit(sha, cwd):
    """TK-1098: True / False = `sha` is / is not a commit of the repo of the project dir or the cwd (git rev-parse --verify); None = cannot be told
    (no cwd, no repo among them, no git). A commit found in any of them is True."""
    verdict = None
    for d in _repo_dirs(cwd):
        try:
            r = subprocess.run(["git", "-C", d, "rev-parse", "--verify", "--quiet", sha + "^{commit}"], capture_output=True, timeout=5)
        except Exception:
            continue
        if r.returncode == 0:
            return True
        if r.returncode == 1:
            verdict = False
    return verdict


def first_commit_sha(text, cwd=None):
    """The first SHA a report names that is a commit (or that git cannot judge: no cwd, no repo - the lexical candidate stays, as before), else None.
    Stops at the first one; at most 20 candidates are asked."""
    seen = []
    for m in list(SHA.finditer(text or ""))[:20]:
        c = m.group(0)
        if c not in seen:
            seen.append(c)
            if git_commit(c, cwd) is not False:
                return c
    return None


REQUIRED_LINE = re.compile(r"^[\s>*_-]*(?:Pre-check|Wall)[\s*_]*:", re.I)  # lines a report must carry: not counted toward the line cap
PRECHECK_LINE = re.compile(r"(?im)^[\s>*_-]*Pre-check[\s*_]*:[\s*_]*(\S.*)$")
LATER_ESCAPE = re.compile(r"(?im)^[\s>*_-]*(?:Verifier later|Проверяющий позже)\s*:\s*\S")
NOTE_BLOCK = re.compile(r"<task-notification>(.*?)</task-notification>", re.S)
NOTE_TITLE = re.compile(r'Agent "([^"]+)" finished')
DELEGATED_RE = re.compile(r"^[ \t]*Delegated task (\S+) \(([^\n]*?)\)(?: in child thread (\S+))? \[(\w+)\]:?[ \t]*\n?((?s:.*?))(?=^[ \t]*Delegated task \S+ \(|\Z)", re.M)
# TK-1120: an async end is `Delegated task <id> (<title>) [completed]:` (no «in child thread <id>»); several ends may stand in one prompt, each result stops at the next «Delegated task»
EXEC_TITLE = re.compile(r"^\s*(?:исп|executor)\b[ ·:-]*(?:[A-Z][A-Z0-9]*-\d+ · )?([a-z0-9]+(?:-[a-z0-9]+)*)?", re.I)
VERIFIER_TASK = re.compile(r"\bRole:\s*(?:verifier|пров)\b|^\s*пров\b|\bverifier\b", re.I)
RETURN_TOOLS = ("SendMessage", "t3_thread_send")


def _tag(block, name):
    m = re.search(r"<%s>(.*?)</%s>" % (name, name), block, re.S)
    return m.group(1).strip() if m else ""


def executor_reports(prompt, cwd=None):
    """[(task id, title, topic, result, sha)] of the executors whose end stands in a prompt (a task notification, or a T3 «Delegated task …» message)
    and whose report carries a commit SHA (the first one that is a commit, see first_commit_sha)."""
    out = []
    for b in NOTE_BLOCK.findall(prompt or ""):
        if _tag(b, "status") != "completed":
            continue
        t = NOTE_TITLE.search(_tag(b, "summary"))
        title = t.group(1) if t else ""
        out.append((_tag(b, "task-id"), title, _tag(b, "result")))
    for m in DELEGATED_RE.finditer(prompt or ""):
        if m.group(4).lower() == "completed":
            out.append((m.group(1), m.group(2), m.group(5)))
    res = []
    for tid, title, result in out:
        m = EXEC_TITLE.match(title)
        sha = first_commit_sha(result, cwd) if m else None
        if sha:
            res.append((tid, title, (m.group(1) or "").lower(), result, sha))
    return res


def report_threads(prompt):
    """{delegate task id: child thread id} of the «Delegated task … in child thread <id> […]» ends that stand in a prompt (an async end may carry no thread)."""
    return {m.group(1): m.group(3) for m in DELEGATED_RE.finditer(prompt or "") if m.group(3)}


def _user_text(e):
    c = (e.get("message") or {}).get("content")
    if isinstance(c, str):
        return c
    return "\n".join(p.get("text", "") for p in c or [] if isinstance(p, dict) and p.get("type") == "text" and "<system-reminder>" not in p.get("text", ""))


def turn_entries(path):
    """The transcript entries AFTER the last prompt (a user message or a queued task notification): the coordinator's current turn."""
    size = os.path.getsize(path)
    for tail in (1_500_000, 12_000_000, 128_000_000):
        with open(path, "rb") as f:
            f.seek(max(0, size - tail))
            lines = f.read().decode("utf-8", "ignore").splitlines()
        ents = []
        for ln in lines:
            if '"user"' in ln or "queued_command" in ln or '"tool_use"' in ln or '"tool_result"' in ln:
                try:
                    ents.append(json.loads(ln))
                except ValueError:
                    pass
        last = None
        for i in range(len(ents) - 1, -1, -1):
            e = ents[i]
            if e.get("type") == "user" and _user_text(e) or e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
                last = i
                break
        if last is not None or tail >= size:
            break
    return ents[(last or 0) + 1:] if last is not None else []


def turn_calls(path):
    """The tool calls [(name, input)] the assistant made AFTER the last prompt of the transcript: the coordinator's current turn."""
    calls = []
    for e in turn_entries(path):
        if e.get("type") != "assistant" or e.get("isSidechain"):
            continue
        for c in (e.get("message") or {}).get("content") or []:
            if isinstance(c, dict) and c.get("type") == "tool_use":
                calls.append((c.get("name") or "", c.get("input") or {}))
    return calls


SEND_TOOL = "mcp__t3-code__send_to_user"  # the T3 tool that shows a Markdown message to the owner; a PreToolUse hook checks it BEFORE he sees it


def message_text(inp):
    """The text a send_to_user call shows («message»; the other names are a guard against a renamed field)."""
    if isinstance(inp, dict):
        for k in ("message", "text", "content", "body"):
            if isinstance(inp.get(k), str):
                return inp[k]
    return None


def turn_sent(path):
    """The messages of this turn that really reached the owner through send_to_user: a call whose tool_result is not an error
    (a call the PreToolUse hook denied is in the transcript too, with an error result: it delivered nothing)."""
    ents = turn_entries(path)
    failed = set()
    for e in ents:
        if e.get("type") == "user":
            for c in (e.get("message") or {}).get("content") or []:
                if isinstance(c, dict) and c.get("type") == "tool_result" and c.get("is_error"):
                    failed.add(c.get("tool_use_id"))
    out = []
    for e in ents:
        if e.get("type") != "assistant" or e.get("isSidechain"):
            continue
        for c in (e.get("message") or {}).get("content") or []:
            if isinstance(c, dict) and c.get("type") == "tool_use" and c.get("name") == SEND_TOOL and c.get("id") not in failed:
                t = message_text(c.get("input"))
                if t and t.strip():
                    out.append(t)
    return out


def send_tool_state(path, head=1_500_000):
    """What the session's own tool list says about send_to_user, read from the head of the transcript: an `api-request-shape` / `prompt_snapshot` entry
    with a `tools` list (written in the first lines; measured 43 of 43 listing transcripts within the first 300 KB).
    'listed' = a list names the tool · 'absent' = a list exists and does not name it (no tool: nothing to enforce) ·
    'unknown' = no entry with a tools list in the head (the transcript format may have changed, or the file is unreadable): the caller must say so, not pass silently."""
    try:
        with open(path, "rb") as f:
            lines = f.read(head).decode("utf-8", "ignore").splitlines()
    except OSError:
        return "unknown"
    seen = False
    for ln in lines:
        if "api-request-shape" not in ln and "prompt_snapshot" not in ln:
            continue
        try:
            e = json.loads(ln)
        except ValueError:
            continue
        a = e.get("attachment") if isinstance(e.get("attachment"), dict) else {}
        tools = (e.get("shape") or {}).get("tools") if e.get("type") == "api-request-shape" and isinstance(e.get("shape"), dict) \
            else a.get("tools") if a.get("type") == "prompt_snapshot" else None
        if not isinstance(tools, list):
            continue
        seen = True
        if any(isinstance(t, dict) and t.get("name") == SEND_TOOL for t in tools):
            return "listed"
    return "absent" if seen else "unknown"


def send_tool_listed(path, head=1_500_000):
    return send_tool_state(path, head) == "listed"


PLAIN_REPLY = "Длинный текстовый ответ (> {n} зн. или > 1 строки) при доступном send_to_user: текст разрешён (В-317), только счёт в журнале; send_to_user — добровольный путь без дубля."


def plain_reply_check(path, text, sent, closing_max=60):
    """The coordinator's closing plain text (`text`, what the owner already sees) is over one line / `closing_max` characters while the session has
    send_to_user (a call in this turn = `sent`, or the tool in the session's tool list). -> (reason, blind): `reason` = a line when the reply is over the
    limit (В-317: the Stop hook only COUNTS it, no refusal, plain text is allowed), or None; `blind` = the check could not decide because the transcript head has no tool list at all (the caller writes a count row, no refusal).
    The caller exempts children and the retry after a refusal (never twice)."""
    t = (text or "").strip()
    if not t or (len(t.splitlines()) <= 1 and len(t) <= closing_max):
        return None, False
    if sent:
        return PLAIN_REPLY.format(n=closing_max), False
    state = send_tool_state(path)
    return (PLAIN_REPLY.format(n=closing_max) if state == "listed" else None), state == "unknown"


def _spawns_verifier(name, inp, keys):
    """A verifier spawn that names the report: its topic or the report's SHA (7+ chars) stands in the brief / description (titles of an executor
    and its verifier differ in practice: «hooks-t3-test» / «hooks-t3»). No keys = any verifier."""
    keys = [k for k in (keys if isinstance(keys, (list, tuple, set)) else [keys]) if k]

    def names(t):
        t = t.lower()
        return not keys or any(k in t for k in keys)
    if name in ("Agent", "Task"):
        return inp.get("subagent_type") == "verifier" and names((inp.get("description") or "") + " " + (inp.get("prompt") or ""))
    if name.rsplit("__", 1)[-1] in T3_SPAWN:
        return any(role in ("verifier", "пров") and names(t + " " + title) for role, t, title in _t3_briefs(inp))
    return False


def _t3_briefs(inp):
    """[(role, brief text, title)] of a T3 spawn call (delegate_task: `task` + `title`; thread launches: `message` / `threads[].prompt`). The role is the brief's
    first line `Child: <role>` (TK-1120) when it has one, else a verifier mention in its first 400 characters reads as «verifier» (the older `Role: verifier` form)."""
    title = inp.get("title") if isinstance(inp.get("title"), str) else ""
    pairs = [(inp.get("task"), title), (inp.get("message"), title)]
    pairs += [(t.get("prompt"), t.get("title") if isinstance(t.get("title"), str) else title) for t in inp.get("threads") or [] if isinstance(t, dict)]
    out = []
    for t, ti in pairs:
        if not isinstance(t, str):
            continue
        role = brief_child(t) or ("verifier" if VERIFIER_TASK.search(t[:400]) else "")  # brief_child: the first non-empty line `Child: <role>` of a valid role
        out.append((role, t, ti))
    return out


REVERIFY = re.compile(r"re-?verif|verif|провер|\bпров\b", re.I)
CRITIC_KINDS = ("critic", "turbo-critic")
CLAUDE_RUN = re.compile(r"\bclaude\b[^\n|;]*?\s(?:-p\b|--print\b)")
SHELL_VAR = re.compile(r"(?:^|[;&\s])(\w+)=(?:\"([^\"\n]*)\"|'([^'\n]*)'|([^\s;&\"']+))")
FILE_ARG = re.compile(r"\$\(\s*cat\s+[\"']?([^\s\"')]+)|<\s*[\"']?([^\s\"'|;&<>]+)")


def _also_starts_verifier(name, inp, keys):
    """Other ways a verifier (or an equal check) starts for this report: a SendMessage to an existing verifier asking to re-verify at the SHA / topic,
    a critic spawn naming the topic, a headless `claude -p` Bash run whose prompt (inline or a `$(cat file)` task file) spawns a verifier."""
    keys = [k for k in keys if k]

    def names(t):
        t = t.lower()
        return not keys or any(k in t for k in keys)
    tool = name.rsplit("__", 1)[-1]
    if tool in RETURN_TOOLS:
        msg = " ".join(str(inp.get(k) or "") for k in ("message", "text", "prompt", "summary"))
        return bool(keys) and bool(REVERIFY.search(msg)) and names(msg)
    if name in ("Agent", "Task"):
        return inp.get("subagent_type") in CRITIC_KINDS and bool(keys) and names((inp.get("description") or "") + " " + (inp.get("prompt") or ""))
    if tool in T3_SPAWN:  # a delegate critic (`Child: critic`) naming the topic / SHA, as the native critic spawn
        return bool(keys) and any(role in CRITIC_KINDS and names(t + " " + title) for role, t, title in _t3_briefs(inp))
    if name in ("Bash", "PowerShell"):
        cmd = str(inp.get("command") or "")
        if not CLAUDE_RUN.search(cmd):
            return False
        text = cmd
        env = {m.group(1): m.group(2) or m.group(3) or m.group(4) or "" for m in SHELL_VAR.finditer(cmd)}
        for m in FILE_ARG.finditer(cmd):
            f = m.group(1) or m.group(2)
            f = re.sub(r"\$\{?(\w+)\}?", lambda v: env.get(v.group(1), v.group(0)), f)
            try:
                with open(os.path.expanduser(f), encoding="utf-8", errors="ignore") as fh:
                    text += "\n" + fh.read(60000)
            except (OSError, ValueError):
                pass
        return bool(re.search(r"\bverifier\b|\bпров\b", text, re.I)) and names(text)
    return False


def _returns(name, inp, tid, thread=None):
    """A RETURN to the executor: a SendMessage to its agent id, or (a delegate child, TK-1120) a t3_thread_send to its child thread. `thread` = that thread when
    known (the report's «in child thread <id>», or the child-limit state's task -> thread map); a delegate whose thread is unknown accepts any t3_thread_send (fail open)."""
    tool = name.rsplit("__", 1)[-1]
    if tool not in RETURN_TOOLS:
        return False
    to = str(inp.get("to") or inp.get("threadId") or inp.get("taskId") or "")
    if not tid or not to or tid in to or to in tid or (thread and (thread in to or to in thread)):
        return True
    return tool == "t3_thread_send" and not thread and str(tid).startswith("node:")


def idle_verdict(path, last_user, text, cwd=None, threads=None):
    """Stop of a turn woken by an executor that ended with a commit SHA: the turn must spawn that topic's verifier (Agent, or a delegate_task whose brief's first
    line is `Child: verifier`) or send the executor a RETURN (SendMessage to its agent id, t3_thread_send to its child thread); else the work waits for the
    coordinator's next wake - one hour once (13.12). `threads` = {delegate task id: child thread id} from the child-limit state. None = fine."""
    if not path or not os.path.exists(path) or LATER_ESCAPE.search(text or ""):
        return None
    reports = executor_reports(last_user, cwd)
    if not reports:
        return None
    calls = turn_calls(path)
    known = dict(threads or {})
    known.update(report_threads(last_user))
    waiting = []
    for tid, title, topic, result, sha in reports:
        keys = [k for k in (topic, sha[:7]) if k]
        if not any(_spawns_verifier(n, i, keys) or _returns(n, i, tid, known.get(tid)) or _also_starts_verifier(n, i, keys) for n, i in calls):
            waiting.append("%s @ %s" % (title or tid, sha))
    if not waiting:
        return None
    return ("Отчёт с коммитом — запусти проверяющего сейчас (" + "; ".join(waiting) + "): Agent verifier на этот коммит, SendMessage-RETURN исполнителю или SendMessage проверяющему «перепроверь @ SHA». "
            "Ждать нельзя; цепочка за другой задачей → строка «Verifier later: <чего ждём>». Текст уже показан — не повторяй его: только запусти проверяющего и закрой одной короткой строкой.")


# ---------- fewer RETURN rounds: the executor runs the verifier's gates before the report ----------
def land_check_cmd(d):
    """The project's declared check (`.claude/land-check`: one command), looked up in the child's cwd / the project / its worktrees; '' when none."""
    roots = [x for x in (d.get("cwd"), os.environ.get("CLAUDE_PROJECT_DIR")) if x]
    try:
        for r in list(roots):
            roots += checkout_roots(r)
    except Exception:
        pass
    for r in roots:
        f = os.path.join(r, ".claude", "land-check")
        if os.path.isfile(f):
            try:
                with open(f, encoding="utf-8", errors="ignore") as fh:
                    for ln in fh:
                        if ln.strip() and not ln.lstrip().startswith("#"):
                            return " ".join(ln.split())
            except OSError:
                pass
    return ""


def precheck_verdict(text, d=None, prompt=None):
    """Only a `Type: edit | run` brief (a read-only audit has nothing to pre-check; a brief with no Type line is treated as edit). An executor report with a commit SHA carries «Pre-check: <commands run> → <pass/fail counts>» (or «Pre-check: n/a — <reason>»): the gates the
    verifier runs are run before the report, so a RETURN round for a red gate does not happen. A project that declares `.claude/land-check` is named in it."""
    if not first_commit_sha(text, (d or {}).get("cwd")) or brief_type(prompt) == "read":
        return None
    m = PRECHECK_LINE.search(text)
    if not m:
        return ("Report with a commit lacks «Pre-check: <commands run> → <pass/fail counts>» (the tests of the touched modules and the project check, "
                "the same gates the verifier runs); nothing runnable → «Pre-check: n/a — <reason>».")
    line = m.group(1)
    if not re.search(r"\d|\bn/a\b", line, re.I):
        return "«Pre-check:» carries the pass / fail counts of the commands (a number), not only their names; nothing runnable → «Pre-check: n/a — <reason>»."
    cmd = land_check_cmd(d or {})
    if cmd and not re.match(r"\s*n/a\b", line, re.I) and "land-check" not in line.lower() and " ".join(cmd.split()).lower() not in " ".join(line.split()).lower():
        return "The project declares a check (`.claude/land-check`: %s): «Pre-check:» names its result or «land-check: not run — <why>»." % cmd[:120]
    return None
