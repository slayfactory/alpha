"""The load check of the workflow (owner 15.12: «почему сервер не был загружен но мог? у нас же скорость аксиома?» and «нет раз в 5 минут не надо. но можно приделать хук при формировании процесса.
при окончании одного из процессов из цепочки - хукаем нагрузку»). It fires at two moments and never on a timer:
  (a) the coordinator spawns a child (PreToolUse on a spawn that passed the gates): one line into its context, a pending idle flag is cleared (the spawn IS the answer);
  (b) a child ends (SubagentStop): the line is kept for the coordinator's next event (a SubagentStop output cannot carry context; the next UserPromptSubmit / PostToolUse of the
      coordinator delivers it), and the idle flag is ARMED when the machine has room: P < 60 % and fewer than 3 live children.
While the flag is armed the coordinator's Stop is refused once, unless the turn carries a line «Простой: <причина>» (or a spawn cleared the flag first).

Generic: the machine comes from the project file `<project>/.claude/workflow-load-host` — line 1: an ssh host alias (the alias carries the key / known-hosts options in ~/.ssh/config) or `local`;
line 2 (optional): an absolute path of a lock file; «held» = a process holds a flock on it (read from /proc/locks: nothing is taken, nothing is disturbed). No file = no check; `WORKFLOW_LOAD_CHECK=off` = no check.
ONE ssh call (`nproc`, `/proc/loadavg`, the lock) under a hard timeout (SSH_S). Any failure = «нагрузка: не измерено» and the work goes on: this module never blocks, never raises into a hook.
The flag lives in `<CHILD_LIMIT_DIR or ~/.claude>/loadcheck-<session>.json` (next to the child-limit state; a session of a child has none: children never see the check)."""
import os
import re
import time

CFG = os.path.join(".claude", "workflow-load-host")
OFF_ENV = "WORKFLOW_LOAD_CHECK"
SSH_S = 4.5  # the hard cap of the one ssh call (the brief: <= 5 s); ssh's own ConnectTimeout is 3 s
ARM_PCT = 60.0  # P below this and ...
ARM_LIVE = 3  # ... fewer live children than this arm the flag
STALE_S = 2 * 3600  # a flag / a pending line older than this is not read (a lost event must not nag for ever)
HOST_OK = re.compile(r"^[A-Za-z0-9_][A-Za-z0-9_.@:-]*$")  # never a leading «-»: the value goes to ssh as an argument
LOCK_OK = re.compile(r"^/[\w./+@:,=-]+$")  # an absolute path on the remote machine, no space or shell character
ESCAPE = re.compile(r"^[ \t>*_-]*Простой[ \t]*:[ \t]*\S", re.I | re.M)
NOT_MEASURED = "нагрузка: не измерено"


def enabled():
    return os.environ.get(OFF_ENV, "").strip().lower() not in ("off", "0", "no", "false")


def read_cfg(dirs):
    """The first `<dir>/.claude/workflow-load-host` found: {"host", "lock", "ok"} (ok False = the file is there but names no usable host / lock: the line says «не измерено»);
    None when no directory has the file (or it is empty), or the check is switched off."""
    if not enabled():
        return None
    for p in dirs or []:
        try:
            with open(os.path.join(p, CFG), encoding="utf-8-sig", errors="replace") as f:
                rows = [ln.strip() for ln in f.read().splitlines() if ln.strip()]
        except OSError:
            continue
        if not rows:
            continue
        host, lock = rows[0], (rows[1] if len(rows) > 1 else None)
        ok = host == "local" or bool(HOST_OK.match(host))
        if ok and lock and host != "local" and not LOCK_OK.match(lock):
            ok = False
        return {"host": host, "lock": lock, "ok": ok}
    return None


def _remote(cfg, run, timeout):
    import shlex
    import subprocess
    run = run or subprocess.run
    script = "nproc; cat /proc/loadavg"
    if cfg["lock"]:  # a flock shows in /proc/locks as <major>:<minor>:<inode>; a missing file = nobody holds it
        script += '; i=$(stat -c %%i %s 2>/dev/null) && grep -q ":$i " /proc/locks && echo held || echo free' % shlex.quote(cfg["lock"])
    kw = {"creationflags": 0x08000000} if os.name == "nt" else {}  # CREATE_NO_WINDOW
    p = run(["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=3", cfg["host"], script], capture_output=True, text=True,
            stdin=subprocess.DEVNULL, timeout=timeout, **kw)
    if p.returncode != 0:
        return None
    rows = [x.strip() for x in p.stdout.splitlines() if x.strip()]
    cpus, load = int(rows[0]), float(rows[1].split()[0])
    lock = None
    if cfg["lock"]:
        lock = rows[2] if len(rows) > 2 and rows[2] in ("held", "free") else "?"
    return {"load": load, "cpus": cpus, "lock": lock}


def _local(cfg):
    cpus = os.cpu_count()
    try:
        with open("/proc/loadavg", encoding="ascii") as f:
            load = float(f.read().split()[0])
    except OSError:
        load = os.getloadavg()[0]  # AttributeError on Windows: the caller turns it into «не измерено»
    lock = None
    if cfg["lock"]:
        lock = "?"
        if os.path.exists("/proc/locks"):
            try:
                ino = os.stat(cfg["lock"]).st_ino
            except OSError:
                lock = "free"
            else:
                with open("/proc/locks", encoding="ascii", errors="replace") as f:
                    lock = "held" if any((":%d " % ino) in row for row in f) else "free"
    return {"load": load, "cpus": cpus, "lock": lock}


def measure(cfg, run=None, timeout=SSH_S):
    """{"load", "cpus", "pct", "lock": held | free | ? | None (none named)} or None on ANY failure (a timeout, no ssh, a refusal, an odd answer). `run` = subprocess.run (a test passes its own)."""
    try:
        if not cfg or not cfg.get("ok"):
            return None
        m = _local(cfg) if cfg["host"] == "local" else _remote(cfg, run, timeout)
        if not m or not m["cpus"] or m["cpus"] < 1:
            return None
        m["pct"] = 100.0 * m["load"] / m["cpus"]
        return m
    except Exception:
        return None


def line(m, live):
    """«load L/C (P %), lock held|free, live children N» (the lock part only when the file names a lock; «?» = not known); «нагрузка: не измерено» when m is None."""
    if not m:
        return NOT_MEASURED
    lock = {"held": ", lock held", "free": ", lock free", "?": ", lock ?"}.get(m["lock"], "")
    return "load %.1f/%d (%.0f %%)%s, live children %s" % (m["load"], m["cpus"], m["pct"], lock, "?" if live is None else live)


def live_count(cl, sid, aid=None):
    """Live children from the child-limit state (`cl` = the child_limit module); None when unknown. aid = the child that just stopped: a foreground child keeps its entry until its
    PostToolUse, so when its id left nothing in `done` and a foreground entry stands, one is not counted."""
    try:
        if not cl or not sid:
            return None
        st = cl.load(sid)
        live = st.get("live") or []
        if aid and aid not in (st.get("done") or []) and any(not e.get("bg") for e in live):
            return len(live) - 1
        return len(live)
    except Exception:
        return None


# ---------- the flag ----------
def _path(sid):
    d = os.environ.get("CHILD_LIMIT_DIR") or os.path.join(os.path.expanduser("~"), ".claude")
    return os.path.join(d, "loadcheck-" + re.sub(r"[^\w.-]", "_", str(sid)) + ".json")


def _read(sid):
    import json
    try:
        with open(_path(sid), encoding="utf-8") as f:
            st = json.load(f)
    except (OSError, ValueError):
        return {}
    if not isinstance(st, dict) or time.time() - st.get("t", 0) > STALE_S:
        return {}
    return st


def _write(sid, st):
    import json
    p = _path(sid)
    try:
        if not st.get("armed") and not st.get("pending"):
            if os.path.exists(p):
                os.remove(p)
            return
        os.makedirs(os.path.dirname(p), exist_ok=True)
        tmp = "%s.%d.tmp" % (p, os.getpid())
        with open(tmp, "w", encoding="utf-8") as f:
            json.dump(dict(st, t=time.time()), f, ensure_ascii=False)
        os.replace(tmp, p)
    except OSError:
        pass


def armed(sid):
    return bool(_read(sid).get("armed"))


def at_spawn(sid, cfg, live):
    """(a) The line for the coordinator at a spawn that passed the gates (None: no sid). The spawn clears the idle flag and the unread (b) line. `live` = a function returning N."""
    if not sid:
        return None
    _write(sid, {})
    return line(measure(cfg), live())


def at_child_end(sid, cfg, live):
    """(b) A child ended: sample, keep the line for the coordinator's next event, arm the flag when P < ARM_PCT and N < ARM_LIVE (a measured busy machine disarms it: the flag follows the
    latest sample; a failed sample leaves it as it was). Returns the line."""
    if not sid:
        return None
    m, n = measure(cfg), live()
    text = line(m, n)
    st = _read(sid)
    st["pending"] = text
    if m and n is not None:
        st["armed"] = ("load %.1f/%d (%.0f %%)" % (m["load"], m["cpus"], m["pct"])) if (m["pct"] < ARM_PCT and n < ARM_LIVE) else None
    _write(sid, st)
    return text


def take_pending(sid):
    """The (b) line not yet delivered, once (the next event of the coordinator carries it); None when there is none."""
    if not sid or not os.path.exists(_path(sid)):
        return None
    st = _read(sid)
    text = st.pop("pending", None)
    if text:
        _write(sid, st)
    return text


def stop_verdict(sid, reply):
    """The coordinator's Stop: one Russian line while the flag is armed and the turn has no «Простой: <причина>» line; None otherwise. The flag is cleared at once (a retry never blocks twice)."""
    if not sid or not os.path.exists(_path(sid)):
        return None
    st = _read(sid)
    why = st.get("armed")
    if not why:
        return None
    st["armed"] = None
    _write(sid, st)
    if ESCAPE.search(reply or ""):
        return None
    return "Сервер простаивает, %s: запусти следующее звено или напиши «Простой: <причина>»." % why
