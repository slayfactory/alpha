"""The coordinator's state, printed at SessionStart (TK-1079; Claude Code hook event `SessionStart`, matchers startup / resume / compact / clear):
a new or compacted session needs no hand-written handoff for what the repository itself knows.

Read-only, at most MAX_LINES lines, a wall-clock budget of BUDGET_S seconds (every git call gets what is left of it), never raises:
a failure is appended to ERROR_LOG (`SESSION_STATE_LOG` or `~/.claude/session-state-errors.log`) and the session starts without the block.

Sections (TK-1090 order: what is alive and what waits comes before what is old):
  - live children of this session (the child-limit state file `children-<session_id>.json`: type, description, age, branch of its worktree);
  - worktrees besides the trunk: a branch with a verifier LAND record first, then RETURN, then no record, newest commit first inside each group;
    a worktree whose head is already inside the trunk is stale: one summary line, never a line each (a live child's worktree is in the first section);
  - the lines of a project extension (`extra(root)`, e.g. the open task cards), capped at EXTRA_MAX lines;
  - the last 10 landings on the trunk (first-parent merges only: a merge of the trunk INTO a branch is no landing);
  - the newest untracked `.claude/handoff*.md`.
Every section has its own cap, so the whole block stays under MAX_LINES without the tail (landings, handoff) being cut."""
import glob
import json
import os
import re
import subprocess
import threading
import time

MAX_LINES = 60
BUDGET_S = 1.6  # the whole block must stay under 2 s
WORKTREES_MAX = 12
CHILDREN_MAX = 6
EXTRA_MAX = 18
MERGES = 10
STALE_S = 2 * 3600  # child_limit.STALE_S: an entry older than this is a lost event, not a live child
STALE_LIST = 4  # names of stale worktrees in the summary line
RECORDS = os.path.join(os.path.expanduser("~"), ".claude", "land-records.jsonl")  # the verifier-stop hook writes it (land_gate.RECORDS); a project may re-point
ERROR_LOG = os.environ.get("SESSION_STATE_LOG") or os.path.join(os.path.expanduser("~"), ".claude", "session-state-errors.log")


class Clock:
    def __init__(self, budget=BUDGET_S):
        self.end = time.time() + budget

    def left(self):
        return max(0.05, self.end - time.time())

    def over(self):
        return time.time() >= self.end


def git_out(cwd, clock, *args):
    """stdout of one git call (stripped); None on any failure or when the time budget is spent (a failure is not an empty answer)."""
    if clock.over():
        return None
    try:
        p = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=clock.left())
        return p.stdout.strip() if p.returncode == 0 else None
    except Exception:
        return None


def git(cwd, clock, *args):
    """stdout of one git call (stripped), '' on any failure or when the time budget is spent."""
    out = git_out(cwd, clock, *args)
    return "" if out is None else out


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


def heads_state(cwd, clock, heads, trunk):
    """({head sha: (commit unix time, subject)}, {heads already inside the trunk}) from ONE git call (TK-1090 v4: it was two, `log --no-walk` and a 3000-sha `rev-list` of the trunk).
    `git log <heads> ^<trunk>` lists the commits the trunk does not hold, so a head that is NOT in its output is reachable from the trunk (at any depth, no window): stale. Such a head
    has no subject here (a live child just branched from the trunk head shows `[no record]` only). Without a trunk nothing is stale: `--no-walk`. A failed call gives ({}, set()):
    no head is called stale on a failure."""
    heads = [h for h in dict.fromkeys(heads) if h]
    if not heads:
        return {}, set()
    fmt = "--format=%H%x09%ct%x09%s"
    out = git_out(cwd, clock, "log", fmt, *heads, f"^refs/heads/{trunk}", "--") if trunk else git_out(cwd, clock, "log", "--no-walk", fmt, *heads, "--")
    if out is None:
        return {}, set()
    wanted, info = set(heads), {}
    for ln in out.splitlines():
        parts = ln.split("\t", 2)
        if len(parts) == 3 and parts[0] in wanted:
            try:
                info[parts[0]] = (int(parts[1]), parts[2])
            except ValueError:
                pass
    return info, ({h for h in heads if h not in info} if trunk else set())


def children_dir():
    return os.environ.get("CHILD_LIMIT_DIR") or os.path.join(os.path.expanduser("~"), ".claude")


def read_children(path, now):
    """The live entries of one child-limit state file (`child_limit.load` without the lock: a read-only view); [] on any failure."""
    try:
        with open(path, encoding="utf-8") as f:
            st = json.load(f)
        return [e for e in st.get("live") or [] if isinstance(e, dict) and now - float(e.get("t", 0) or 0) <= STALE_S]
    except (OSError, ValueError, TypeError, AttributeError):
        return []


def live_children(session_id, now=None):
    """[(entry, other)]: the live children of this session (the child-limit state file); when this session has none, those other sessions' state files
    still list (`other` = that session's id prefix: the session may have ended, the entry then lives out its 2 h). Newest first."""
    now = now or time.time()
    d = children_dir()
    mine = re.sub(r"[^\w.-]", "_", str(session_id or ""))
    out = [(e, "") for e in read_children(os.path.join(d, f"children-{mine}.json"), now)] if mine else []
    if not out:
        try:
            names = [n for n in os.listdir(d) if n.startswith("children-") and n.endswith(".json") and n != f"children-{mine}.json"]
        except OSError:
            names = []
        for n in names:
            out += [(e, n[len("children-"):-len(".json")][:8]) for e in read_children(os.path.join(d, n), now)]
    return sorted(out, key=lambda x: -float(x[0].get("t", 0) or 0))


def age(seconds):
    m = int(max(0, seconds) // 60)
    return f"{m} min" if m < 120 else f"{m // 60} h" if m < 2880 else f"{m // 1440} d"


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


AGENT_DIR = re.compile(r"agent-([A-Za-z0-9]+)$")


def build(cwd, records=None, extra=None, clock=None, session_id=None, now=None):
    """The state text (<= MAX_LINES lines). `extra(root)` -> lines (a project's own section); root = the main worktree (the trunk's tree)."""
    clock = clock or Clock()
    now = now or time.time()
    lines = ["== Coordinator state at session start (git, land records, task cards; read-only, written by the SessionStart hook) =="]
    wts = worktree_list(cwd, clock)
    root = wts[0]["path"] if wts else cwd
    trunk = trunk_of(cwd, clock, wts)
    rows = land_rows(records)
    others = [w for w in wts[1:] if w["branch"] != trunk]
    landings_args = ("log", "--first-parent", "--merges", f"-{MERGES}", "--date=format:%d.%m %H:%M", "--format=%h %cd %s", trunk) if trunk else None
    got = {}   # two independent git calls (0.2-0.5 s each on a loaded Windows PC) in the time of the slower; with `worktree list` three processes in all.
    # A plain thread, not concurrent.futures (it imports logging: the import-set guard of TK-1093, ImportSet, forbids both in the SessionStart hook).
    t_info = threading.Thread(target=lambda: got.update(info=heads_state(cwd, clock, [w["head"] for w in others], trunk)), daemon=True)
    t_info.start()
    merges = git(cwd, clock, *landings_args) if landings_args else ""
    t_info.join()
    info, in_trunk = got.get("info", ({}, set()))
    try:
        kids = live_children(session_id, now)
    except Exception as e:  # the children section must not hide the generic ones
        log_error(f"children: {type(e).__name__}: {e}")
        kids = []
    by_agent = {}
    for w in others:
        m = AGENT_DIR.search(w["path"].replace("\\", "/").rstrip("/"))
        if m:
            by_agent[m.group(1)] = w

    def status(w):
        return land_status(rows, w["branch"], w["head"]) if w["branch"] else "no record"

    def tail(w):
        t, subj = info.get(w["head"], (0, ""))
        return f"[{status(w)}] {trim(subj, 90)}" + (f" ({age(now - t)})" if t else "")

    live_wts = set()
    if kids:
        lines.append(f"Live children ({len(kids)}" + ("; child-limit state of this session):" if not kids[0][1] else "; none in this session, so the entries of other sessions, which may be dead):"))
        for e, other in kids[:CHILDREN_MAX]:
            w = by_agent.get(str(e.get("agent") or ""))
            if w:
                live_wts.add(w["path"])
            where = f" -> {w['branch'] or '(detached)'} @ {w['head'][:9]} {tail(w)}" if w else ""
            lines.append(f"- {e.get('type') or '?'} «{trim(e.get('desc') or e.get('name') or e.get('id') or '', 80)}» {age(now - float(e.get('t', 0) or 0))}"
                         + (f" [session {other}]" if other else "") + where)
        if len(kids) > CHILDREN_MAX:
            lines.append(f"- … and {len(kids) - CHILDREN_MAX} more live children")
    rest = [w for w in others if w["path"] not in live_wts]
    stale = [w for w in rest if w["head"] in in_trunk]
    live = [w for w in rest if w not in stale]

    def rank(w):
        st = status(w)
        return (0 if st == "LAND" else 1 if st != "no record" else 2, -info.get(w["head"], (0, ""))[0])
    live.sort(key=rank)
    lines.append(f"Live worktrees besides the trunk{' and the live children' if live_wts else ''} ({len(live)}; LAND record first, newest commit first):")
    for w in live[:WORKTREES_MAX]:
        lines.append(f"- {w['branch'] or '(detached)'} @ {w['head'][:9]} {tail(w)}")
    if len(live) > WORKTREES_MAX:
        lines.append(f"- … and {len(live) - WORKTREES_MAX} more (git worktree list)")
    if stale:
        names = ", ".join(w["branch"] or os.path.basename(w["path"].replace("\\", "/").rstrip("/")) for w in stale[:STALE_LIST])
        lines.append(f"- stale worktrees, head already inside {trunk} (not listed): {len(stale)} — {names}{', …' if len(stale) > STALE_LIST else ''}")
    if extra:
        try:
            ex = [str(x) for x in extra(root)]
            lines += ex[:EXTRA_MAX] + ([f"… {len(ex) - EXTRA_MAX} more lines of the project section cut"] if len(ex) > EXTRA_MAX else [])
        except Exception as e:  # a project section must not hide the generic ones
            log_error(f"extra: {type(e).__name__}: {e}")
    if trunk:
        lines.append(f"Last {MERGES} landings on {trunk} (first-parent merges):")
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
        text = build(cwd, records, extra, session_id=d.get("session_id"))
        if text.count("\n") < 1 and "Live worktrees" not in text:
            return None
        return {"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}}
    except Exception as e:
        log_error(f"{type(e).__name__}: {e}")
        return None
