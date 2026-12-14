"""The coordinator's state, printed at SessionStart (TK-1079; Claude Code hook event `SessionStart`, matchers startup / resume / compact / clear):
a new or compacted session needs no hand-written handoff for what the repository itself knows.

Read-only, at most MAX_LINES lines, a wall-clock budget of BUDGET_S seconds (every git call gets what is left of it), never raises:
a failure is appended to ERROR_LOG (`SESSION_STATE_LOG` or `~/.claude/session-state-errors.log`) and the session starts without the block.

Sections: live worktrees (branch, last commit subject, whether a verifier LAND / RETURN record stands for the head), the last 10 merges on the trunk,
the newest untracked `.claude/handoff*.md`, plus the lines of a project extension (`extra(root)`, e.g. the open task cards)."""
import glob
import json
import os
import subprocess
import time

MAX_LINES = 60
BUDGET_S = 1.6  # the whole block must stay under 2 s
WORKTREES_MAX = 12
MERGES = 10
RECORDS = os.path.join(os.path.expanduser("~"), ".claude", "land-records.jsonl")  # the verifier-stop hook writes it (land_gate.RECORDS); a project may re-point
ERROR_LOG = os.environ.get("SESSION_STATE_LOG") or os.path.join(os.path.expanduser("~"), ".claude", "session-state-errors.log")


class Clock:
    def __init__(self, budget=BUDGET_S):
        self.end = time.time() + budget

    def left(self):
        return max(0.05, self.end - time.time())

    def over(self):
        return time.time() >= self.end


def git(cwd, clock, *args):
    """stdout of one git call (stripped), '' on any failure or when the time budget is spent."""
    if clock.over():
        return ""
    try:
        p = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=clock.left())
        return p.stdout.strip() if p.returncode == 0 else ""
    except Exception:
        return ""


def trunk_of(cwd, clock, wts=()):
    names = [n for n in (os.environ.get("LAND_TRUNK") or "master,main").split(",") if n]
    for w in wts:  # the trunk is normally checked out in the main worktree: no extra git call (each costs 0.1-0.25 s on Windows)
        if w["branch"] in names:
            return w["branch"]
    for name in names:
        if git(cwd, clock, "rev-parse", "--verify", "-q", "refs/heads/" + name):
            return name
    return None


def worktree_list(cwd, clock):
    """[{path, head, branch}] from `git worktree list --porcelain`; branch '' for a detached head."""
    out, cur = [], {}
    for line in git(cwd, clock, "worktree", "list", "--porcelain").splitlines() + [""]:
        if not line.strip():
            if cur.get("path"):
                out.append({"path": cur["path"], "head": cur.get("head", ""), "branch": cur.get("branch", "")})
            cur = {}
        elif line.startswith("worktree "):
            cur["path"] = line[9:]
        elif line.startswith("HEAD "):
            cur["head"] = line[5:]
        elif line.startswith("branch "):
            cur["branch"] = line[7:].replace("refs/heads/", "", 1)
    return out


def land_rows(path=None):
    """The record rows (newest last); [] when the file is missing or unreadable."""
    rows = []
    try:
        for ln in open(path or RECORDS, encoding="utf-8").read().splitlines():
            try:
                r = json.loads(ln)
                if isinstance(r, dict):
                    rows.append(r)
            except ValueError:
                pass
    except OSError:
        pass
    return rows


def land_status(rows, branch, head):
    """'LAND' / 'RETURN' when the LAST row for this branch whose sha is the head says so; 'no record' otherwise (a new commit voids an older row)."""
    last = None
    for r in rows:
        sha = str(r.get("sha") or "")
        if r.get("branch") == branch and len(sha) >= 7 and head.startswith(sha):
            last = r
    return (last.get("verdict") or "no record") if last else "no record"


def subjects(cwd, clock, heads):
    """{head sha: subject} in one `git log --no-walk` call."""
    heads = [h for h in dict.fromkeys(heads) if h]
    if not heads:
        return {}
    out = git(cwd, clock, "log", "--no-walk", "--format=%H\t%s", *heads)
    return dict(ln.split("\t", 1) for ln in out.splitlines() if "\t" in ln)


def newest_handoff(roots):
    best = None
    for root in roots:
        for f in glob.glob(os.path.join(root, ".claude", "handoff*.md")):
            try:
                m = os.path.getmtime(f)
            except OSError:
                continue
            if not best or m > best[0]:
                best = (m, f)
    return best


def trim(s, n=150):
    s = " ".join(str(s).split())
    return s if len(s) <= n else s[: n - 1] + "…"


def build(cwd, records=None, extra=None, clock=None):
    """The state text (<= MAX_LINES lines). `extra(root)` -> lines (a project's own section); root = the main worktree (the trunk's tree)."""
    clock = clock or Clock()
    lines = ["== Coordinator state at session start (git, land records, task cards; read-only, written by the SessionStart hook) =="]
    wts = worktree_list(cwd, clock)
    root = wts[0]["path"] if wts else cwd
    trunk = trunk_of(cwd, clock, wts)
    rows = land_rows(records)
    live = [w for w in wts[1:] if w["branch"] != trunk]
    subj = subjects(cwd, clock, [w["head"] for w in live])
    lines.append(f"Live worktrees besides the trunk ({len(live)}):")
    for w in live[:WORKTREES_MAX]:
        br = w["branch"] or "(detached)"
        lines.append(f"- {br} @ {w['head'][:9]} [{land_status(rows, w['branch'], w['head']) if w['branch'] else 'no record'}] {trim(subj.get(w['head'], ''), 90)}")
    if len(live) > WORKTREES_MAX:
        lines.append(f"- … and {len(live) - WORKTREES_MAX} more (git worktree list)")
    if extra:
        try:
            lines += list(extra(root))
        except Exception as e:  # a project section must not hide the generic ones
            log_error(f"extra: {type(e).__name__}: {e}")
    if trunk:
        merges = git(cwd, clock, "log", "--merges", f"-{MERGES}", "--oneline", trunk)
        lines.append(f"Last {MERGES} landings on {trunk}:")
        lines += ["- " + trim(m, 140) for m in merges.splitlines()]
    h = newest_handoff([root] + ([cwd] if os.path.abspath(cwd) != os.path.abspath(root) else []))
    if h:
        lines.append("Newest handoff file (untracked): " + h[1].replace("\\", "/") + " (" + time.strftime("%d.%m %H:%M", time.localtime(h[0])) + ")")
    if len(lines) > MAX_LINES:
        lines = lines[: MAX_LINES - 1] + [f"… cut at {MAX_LINES} lines"]
    return "\n".join(lines)


def log_error(msg):
    try:
        os.makedirs(os.path.dirname(ERROR_LOG), exist_ok=True)
        with open(ERROR_LOG, "a", encoding="utf-8") as f:
            f.write(time.strftime("%Y-%m-%d %H:%M:%S ") + msg + "\n")
    except Exception:
        pass


def session_start(d, records=None, extra=None):
    """The hook output for a SessionStart payload, or None (any failure is logged, never raised)."""
    try:
        cwd = d.get("cwd") or os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd()
        if not os.path.isdir(cwd):
            return None
        text = build(cwd, records, extra)
        if text.count("\n") < 1 and "Live worktrees" not in text:
            return None
        return {"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}}
    except Exception as e:
        log_error(f"{type(e).__name__}: {e}")
        return None
