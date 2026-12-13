"""The child limit as a mechanism (owner «лимит 4 штуки + 1 если позволяют ресурсы», В-302): at most 4 children alive at once; a 5th only
if, right before the spawn, the PC has >= 4 GB free RAM and CPU < 70 % over a 3 s sample; a 6th never.

ONE module for both hooks (`.claude/hooks/alpha_hooks.py` loads it from tools/portable-workflow/hooks/, the portable
`workflow_hooks.py` from its own folder; install.py copies it next to the portable hook). State: one JSON file per session,
`<CHILD_LIMIT_DIR or ~/.claude>/children-<session_id>.json` = {"live": [{id, type, bg, t, agent}], "done": [ids]}.

A child is recorded in PreToolUse (Agent / Task / mcp__t3-code__delegate_task, after the brief gate passed) and leaves the list by:
- PostToolUse of a foreground call (an Agent without run_in_background, delegate_task mode wait) — by tool_use_id;
- a `<task-notification>` with status completed / failed / killed in UserPromptSubmit (background Agent) — by `<tool-use-id>`;
  «is waiting on its own background work» is not an end; the notification's task-id is the agent id;
- an async `delegate_task` child ends NOT with a task-notification but with a plain user message (read from real T3 sessions, only
  `[completed]` seen there): `Delegated task <taskId> (<title>) in child thread <threadId> [<status>]:\n<result>`; the taskId is the one
  the delegate_task response returned (PostToolUse notes it in the entry as "task"). Any status but a running one ends the child;
- `mcp__t3-code__task_cancel` (PostToolUse, `taskId` in the input) — by that task id;
- SubagentStop (a native child, by agent_id: the PostToolUse of a background launch noted the id in its entry);
  an agent id that already left through one path is in "done" and never removed twice;
- the main Stop: no foreground call can be running when the main turn has ended, so foreground entries are dropped;
- expiry: an entry older than 2 h is dropped (a lost event cannot lock spawning for ever).
- path ownership: an executor's entry keeps the brief's path-like tokens; a new executor brief naming one of a live executor's paths is refused
  («Файл X уже у исполнителя Y — режь иначе или цепочкой»); the paths leave with the entry.
Any failure of the limiter = pass (never block work on a hook bug); a failed RAM / CPU measurement for the 5th = refuse (the 5th needs the proof)."""
import json
import os
import re
import time

LIMIT = 4
STALE_S = 2 * 3600
SAMPLE_S = 3
MIN_FREE_GB = 4.0
MAX_CPU = 70.0
DONE_KEEP = 60
# Counted spawns. NOT counted: `mcp__t3-code__t3_thread_launch` and `mcp__t3-code__create_threads` — they create top-level threads the owner
# can open and talk to («Not delegation», T3 schema), not children of this session: no completion message ever returns to the parent
# (only an optional wake-up), so a counted entry could only leave through the 2 h expiry and would lock real spawns for hours.
SPAWN_NAMES = ("Agent", "Task", "mcp__t3-code__delegate_task")
CANCEL_NAME = "mcp__t3-code__task_cancel"
NOT_ENDED = ("running", "queued", "pending", "working", "in_progress", "waiting_for_children")
ENDED = ("completed", "failed", "killed")


def state_dir():
    return os.environ.get("CHILD_LIMIT_DIR") or os.path.join(os.path.expanduser("~"), ".claude")


def state_path(sid):
    return os.path.join(state_dir(), "children-" + re.sub(r"[^\w.-]", "_", str(sid)) + ".json")


class Lock:
    """A directory as a lock (atomic mkdir): parallel PreToolUse hooks of one assistant message must not lose each other's entry."""
    def __init__(self, sid):
        self.path = state_path(sid) + ".lock"

    def __enter__(self):
        end = time.time() + 2.5
        os.makedirs(state_dir(), exist_ok=True)
        while True:
            try:
                os.mkdir(self.path)
                return self
            except FileExistsError:
                try:
                    if time.time() - os.path.getmtime(self.path) > 10:  # a dead holder
                        os.rmdir(self.path)
                        continue
                except OSError:
                    pass
                if time.time() > end:
                    return self  # go on without the lock rather than block work
                time.sleep(0.02)

    def __exit__(self, *a):
        try:
            os.rmdir(self.path)
        except OSError:
            pass


def load(sid, now=None):
    now = now or time.time()
    try:
        with open(state_path(sid), encoding="utf-8") as f:
            st = json.load(f)
    except (OSError, ValueError):
        st = {}
    if not isinstance(st, dict):
        st = {}
    live = [e for e in st.get("live") or [] if isinstance(e, dict) and now - e.get("t", 0) <= STALE_S]
    return {"live": live, "done": [x for x in st.get("done") or [] if isinstance(x, str)][-DONE_KEEP:]}


def save(sid, st):
    os.makedirs(state_dir(), exist_ok=True)
    tmp = state_path(sid) + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(st, f, ensure_ascii=False)
    os.replace(tmp, state_path(sid))


def sample_resources():
    """(free RAM in GB, CPU load in % over SAMPLE_S) or None when it cannot be measured. Stdlib only."""
    try:
        if os.name == "nt":
            import ctypes

            class MemStat(ctypes.Structure):
                _fields_ = [("dwLength", ctypes.c_ulong), ("dwMemoryLoad", ctypes.c_ulong), ("ullTotalPhys", ctypes.c_ulonglong),
                            ("ullAvailPhys", ctypes.c_ulonglong), ("ullTotalPageFile", ctypes.c_ulonglong),
                            ("ullAvailPageFile", ctypes.c_ulonglong), ("ullTotalVirtual", ctypes.c_ulonglong),
                            ("ullAvailVirtual", ctypes.c_ulonglong), ("ullAvailExtendedVirtual", ctypes.c_ulonglong)]
            ms = MemStat()
            ms.dwLength = ctypes.sizeof(MemStat)
            if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(ms)):
                return None

            def times():
                idle, kern, user = (ctypes.c_ulonglong() for _ in range(3))
                if not ctypes.windll.kernel32.GetSystemTimes(ctypes.byref(idle), ctypes.byref(kern), ctypes.byref(user)):
                    return None
                return idle.value, kern.value + user.value  # kernel time includes idle
            a = times()
            time.sleep(SAMPLE_S)
            b = times()
            if not a or not b or b[1] <= a[1]:
                return None
            free = ms.ullAvailPhys / 2 ** 30
            return free, 100.0 * (1 - (b[0] - a[0]) / (b[1] - a[1]))
        with open("/proc/meminfo") as f:
            mem = {k: int(v.split()[0]) for k, v in (ln.split(":", 1) for ln in f if ":" in ln)}

        def cpu():
            with open("/proc/stat") as f:
                v = [int(x) for x in f.readline().split()[1:]]
            return v[3] + (v[4] if len(v) > 4 else 0), sum(v)
        a = cpu()
        time.sleep(SAMPLE_S)
        b = cpu()
        if b[1] <= a[1]:
            return None
        return mem["MemAvailable"] / 2 ** 20, 100.0 * (1 - (b[0] - a[0]) / (b[1] - a[1]))
    except Exception:
        return None


# Path ownership (owner «сократи вдвое ждать»): two live executors must not own the same file. The brief's path-like tokens (a directory part and an
# extension; bare names like AGENTS.md are shared reading) are stored in the executor's entry and leave with its slot; a new executor brief that
# names one of them is refused. A line that only fences a file off («do not touch», «не трогай») names no ownership.
PATH_TOKEN = re.compile(r"(?<![\w/\\.-])(?:\.{0,2}[/\\])?(?:[\w.-]+[/\\])+[\w.-]+\.\w{1,6}\b")
FENCE = re.compile(r"do not touch|don't touch|not touch|never touch|не трогай|не трогать|forbidden|read-only|only read", re.I)
EXECUTOR_ROLE = re.compile(r"\bRole:\s*(?:executor|исп)\b", re.I)
SHARED_DOCS = ("agents.md", "claude.md")


# A path is OWNED only when the brief has the executor change it: its line says edit / write / create / fix ..., or it stands in a list under a
# «files to change» header. A script that is only RUN (`python tools/kb.py check`, `bash tools/x.sh`, a command line) or only read is shared.
OWN_VERB = re.compile(r"\b(?:edit|write|create|fix|change|modify|patch|rewrite|refactor|implement|touch|update|add(?:\s+to)?|append|rename|delete|remove|make|build|extend|support|move|port|convert|replace|split|wire|"
                      r"правь|правит|измени|изменить|создай|создать|исправь|исправить|напиши|дополни|добавь|перепиши|переименуй|удали)\b", re.I)
OWN_HEADER = re.compile(r"^\W*(?:files?|paths?|modules?|scope)\s+(?:to\s+)?(?:change|edit|write|create|touch|modify|own|in scope)\b"
                        r"|^\W*(?:files?|scope|owned)\s*:\s*$|файлы\s+(?:на\s+)?(?:правк|изменени)", re.I)
OWN_LABEL = re.compile(r"\W*(?:scope|files?|owned|paths?)\s*:", re.I)
FENCE_AFTER = re.compile(r"do not touch|don't touch|not touch|never touch|не трогай|не трогать|forbidden|only read", re.I)  # the clause that follows fences
RUN_BEFORE = re.compile(r"(?:\b(?:python3?|py|bash|sh|node|npx|pytest|uv\s+run|cargo\s+run|source)|\$|\brun|\bзапусти(?:ть)?)\s+(?:-\S+\s+)*$", re.I)


def _owned_on_line(line, in_list):
    """The path tokens of one brief line that the brief hands to the executor (see above)."""
    found = list(PATH_TOKEN.finditer(line))
    if not found:
        return []
    verb = bool(OWN_VERB.search(line) or OWN_LABEL.match(line))
    out = []
    for m in found:
        before, after = line[:m.start()], line[m.end():]
        if RUN_BEFORE.search(before[-40:]):
            continue
        # a backtick span `path args...` is a command line: the path is its program
        if re.search(r"`$", before) and re.match(r"\s+\S", after.split("`", 1)[0]):
            continue
        if verb or in_list:
            out.append(m.group(0))
    return out


def brief_paths(text):
    """Sorted lower-cased OWNED path-like tokens of an executor brief (paths only; fenced-off lines, run-only scripts and plain reading skipped)."""
    out, in_list = set(), False
    for line in (text or "").splitlines():
        if not line.strip():
            in_list = False
            continue
        if OWN_HEADER.search(line):
            in_list = True
        if FENCE.search(line):
            f = FENCE_AFTER.search(line)
            if not f:
                continue
            line = line[:f.start()]  # «Write only X; do not touch Y»: X stays, Y is fenced off
        listed = in_list and bool(re.match(r"\s*(?:[-*\u2022]|\d+[.)])\s", line))
        for m in _owned_on_line(line, listed):
            p = m.replace("\\", "/").lower().lstrip("./") if m.startswith("./") else m.replace("\\", "/").lower()
            if p.rsplit("/", 1)[-1] not in SHARED_DOCS:
                out.add(p)
    return sorted(out)


def is_executor(tool, inp):
    if tool.endswith("delegate_task"):
        return inp.get("role") == "implementation" or bool(EXECUTOR_ROLE.search(str(inp.get("task") or "")))
    return inp.get("subagent_type") == "executor" or bool(EXECUTOR_ROLE.search(str(inp.get("prompt") or "")))


def clash(st, e):
    """(path, owner name) of the first file of the new executor entry that a live executor already owns, else None."""
    mine = set(e.get("paths") or [])
    if not mine:
        return None
    for x in st["live"]:
        both = sorted(mine & set(x.get("paths") or []))
        if both:
            return both[0], x.get("name") or x.get("agent") or str(x.get("id"))[-8:]
    return None


def clash_line(c):
    return f"Файл {c[0]} уже у исполнителя {c[1]} — режь иначе или цепочкой."


def entry_of(d):
    tool, inp = d.get("tool_name") or "", d.get("tool_input") or {}
    if not isinstance(inp, dict):
        inp = {}
    delegate = tool.endswith("delegate_task")
    bg = (inp.get("mode") or "async") != "wait" if delegate else bool(inp.get("run_in_background"))
    eid = d.get("tool_use_id") or "syn-%x-%d" % (hash(json.dumps(inp, sort_keys=True, default=str)) & 0xffffffff, int(time.time() * 1000))
    e = {"id": eid, "type": "t3" if delegate else (inp.get("subagent_type") or "general-purpose"), "bg": bg, "t": time.time()}
    if is_executor(tool, inp):
        e["paths"] = brief_paths(inp.get("task") if delegate else inp.get("prompt"))
        e["name"] = str(inp.get("description") or inp.get("title") or "")[:60] or eid[-8:]
    return e


def block_line(n, sample=None, unknown=False):
    if unknown:
        return f"Лимит детей: {n} живых, 5-й нужен замер RAM и CPU, а он не удался. Дождись результата одного из них."
    if sample:
        return (f"Лимит детей: {n} живых (4 + 1 при ≥ 4 ГБ RAM и CPU < 70 %): сейчас {sample[0]:.1f} ГБ и {sample[1]:.0f} %. "
                "Дождись результата.")
    return f"Лимит детей: {n} живых, 5 — предел. Дождись результата."


def spawn_gate(d):
    """PreToolUse of a spawn that passed the brief gate: None to allow (the child is recorded), or a one-line refusal."""
    sid = d.get("session_id")
    if not sid:
        return None
    try:
        e = entry_of(d)
        with Lock(sid):
            st = load(sid)
            if any(x.get("id") == e["id"] for x in st["live"]):
                return None  # the same call again
            c = clash(st, e)
            if c:
                return clash_line(c)
            n = len(st["live"])
            if n < LIMIT:
                st["live"].append(e)
                save(sid, st)
                return None
            if n > LIMIT:
                return block_line(n)
        sample = sample_resources()  # outside the lock: 3 s
        with Lock(sid):
            st = load(sid)
            c = clash(st, e)
            if c:
                return clash_line(c)
            n = len(st["live"])
            if n > LIMIT:
                return block_line(n)
            if n < LIMIT:
                st["live"].append(e)
                save(sid, st)
                return None
            if sample is None:
                return block_line(n, unknown=True)
            if sample[0] >= MIN_FREE_GB and sample[1] < MAX_CPU:
                st["live"].append(e)
                save(sid, st)
                return None
            return block_line(n, sample)
    except Exception:
        return None


def _drop(st, pred):
    for i, x in enumerate(st["live"]):
        if pred(x):
            del st["live"][i]
            return True
    return False


def _mark_done(st, key):
    if key and key not in st["done"]:
        st["done"].append(key)
        st["done"] = st["done"][-DONE_KEEP:]


def _update(sid, fn):
    if not sid or not os.path.exists(state_path(sid)):
        return
    try:
        with Lock(sid):
            st = load(sid)
            before = json.dumps(st, sort_keys=True)
            fn(st)
            if json.dumps(st, sort_keys=True) != before:
                save(sid, st)
    except Exception:
        pass


AGENT_ID = re.compile(r"agentId\W{1,4}([0-9a-z]{8,})")
TASK_ID = re.compile(r"taskId\W{1,12}(node:[^\s\"\\]+)")  # {"taskId":"node:delegated-task:...", "childThreadId": ...}


def on_post(d):
    """PostToolUse: a foreground call is over (its entry leaves); a background launch only starts (its agent id is noted, so that
    SubagentStop can find the entry)."""
    if (d.get("tool_name") or "") == CANCEL_NAME:
        inp = d.get("tool_input") if isinstance(d.get("tool_input"), dict) else {}
        task = inp.get("taskId")
        if task:
            def cancel(st):
                if _drop(st, lambda x: x.get("task") == task):
                    _mark_done(st, task)
            _update(d.get("session_id"), cancel)
        return
    tid = d.get("tool_use_id")
    if not tid:
        return
    resp = json.dumps(d.get("tool_response"), ensure_ascii=False, default=str)[:4000]
    m = AGENT_ID.search(resp)
    mt = TASK_ID.search(resp)

    def fn(st):
        for x in st["live"]:
            if x.get("id") == tid:
                if x.get("bg"):
                    if m:
                        x["agent"] = m.group(1)
                    if mt and x.get("type") == "t3":
                        x["task"] = mt.group(1)
                else:
                    st["live"].remove(x)
                return
    _update(d.get("session_id"), fn)


def on_subagent_stop(d):
    """SubagentStop of a native child: the entry whose agent id it is (a foreground child leaves in PostToolUse, a background one
    without a known id in its notification)."""
    aid = d.get("agent_id")

    def fn(st):
        if not aid or aid in st["done"]:
            return
        if _drop(st, lambda x: x.get("agent") == aid):
            _mark_done(st, aid)
    _update(d.get("session_id"), fn)


NOTE = re.compile(r"<task-notification>(.*?)</task-notification>", re.S)
DELEGATED = re.compile(r"^[ \t]*Delegated task (\S+) .*? in child thread \S+ \[(\w+)\]", re.M)


def _tag(block, name):
    m = re.search(r"<%s>(.*?)</%s>" % (name, name), block, re.S)
    return m.group(1).strip() if m else ""


def on_notification(sid, prompt):
    """UserPromptSubmit: a task notification that ends a child."""
    blocks = NOTE.findall(prompt or "") or ([prompt] if prompt and "<status>" in prompt else [])
    ended = [m.group(1) for m in DELEGATED.finditer(prompt or "") if m.group(2).lower() not in NOT_ENDED]

    def fn(st):
        for task in ended:
            if task not in st["done"] and _drop(st, lambda x: x.get("task") == task):
                _mark_done(st, task)
        for b in blocks:
            if _tag(b, "status") not in ENDED or "waiting on its own background work" in _tag(b, "summary"):
                continue
            task, tid = _tag(b, "task-id"), _tag(b, "tool-use-id")
            if task and task in st["done"]:
                continue
            if tid and _drop(st, lambda x: x.get("id") == tid):
                _mark_done(st, task)
    _update(sid, fn)


def on_stop(sid):
    """The main turn ended: no foreground call is running any more."""
    _update(sid, lambda st: st.__setitem__("live", [x for x in st["live"] if x.get("bg")]))
