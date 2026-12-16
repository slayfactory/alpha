#!/usr/bin/env python3
"""land_remote.py [--jobs N] [--tree DIR] [--keep] [pytest args] - land_pytest.py on the srv, every core (TK-1094, В-318, owner 14.12: «да можно на сервер и въебать там все ресурсы»).

Drop-in for `"$LAND_PYTHON" "$LAND_PYTEST" -q <test files>`: same arguments, same last line (`land_pytest: PASS ...` / `land_pytest: REFUSED ...`), same exit code (0 pass, the
pytest / land_pytest code otherwise). It does NOT edit land.sh or land_pytest.py: the land_pytest.py of land.sh (env LAND_PYTEST, else tools/portable-workflow/bin/) is shipped and run there, unchanged.
  1. the tree (the current directory, or --tree: the merged tree land.sh builds) becomes a tree object through a temporary index: TRACKED content only (what the index holds, a merge in progress and
     staged new files included, the working-tree edits of tracked files `git add -u` picks up); an untracked file (a stray .env) is never shipped, a new file must be `git add`ed first; it is committed
     on top of the tree's HEAD (the real history: the session-start and landing tests read it) - all local, no connection yet;
  2. ONE ssh session per run (TK-1097 item 6; before: a preflight session, a `git push` session and a run session = three connections through an sshd that drops some): the script on srv checks srv
     (reachable, nproc, no engine running: `/data/p42-engine.lock` held or a `breakout tick` process = REFUSED, never a wait and never a fallback to this PC), says which commit it last ran
     (refs/keep/last), and reads from the session's stdin the thin pack the client makes against exactly that commit (`git pack-objects --thin`: only the objects srv has not seen), indexes it into the bare
     repo and checks it connects. Not usable (srv's last commit is unknown on this PC, the pack does not connect) = the old way: `git push`, then a second session that only runs;
  3. on srv, one queue (flock: one landing at a time at full speed), the tree is checked out as a git repo (branch master) in /tmp/land-remote/<run> (tmpfs), land_pytest.py runs there
     under `systemd-run --wait --pipe` (unit land-remote-<run>, MemoryMax, CPUWeight 50: an engine that starts meanwhile gets twice the CPU share under contention, nothing is stopped); xdist `-n auto` = the srv cores, or --jobs N;
  4. the run directory, the ref and the lock are removed on every exit (a signal - ssh dropped, kill - included: HUP / INT / TERM / PIPE run the same cleanup and stop the run's own unit); what a hard
     kill leaves is swept at the start of the NEXT run: every refs/runs/<id> older than MIN_AGE that no live run holds (a live run holds an flock on locks/<id>.lock for the life of its script, or its
     unit is active) is deleted, so is a run directory of the same kind; when repo.git outgrows GC_KIB (or MAX_PACKS packs) a background `git gc --prune=30.minutes.ago` (own unit, Nice 19) packs it again (TK-1097).
Exit codes: land_pytest's own; 3 = an infrastructure refusal (`land_remote: REFUSED - ...`: srv unreachable / busy with an engine / queue timeout / transport broke): never a pass.
Options: --jobs N|auto (xdist workers, default DEFAULT_JOBS; auto = the srv core count; sets LAND_PYTEST_JOBS), --dist MODE (xdist --dist, default DEFAULT_DIST = worksteal; LAND_PYTEST_DIST; empty = the xdist default), --tree DIR, --keep (leave the run dir,
for debugging), --host, --key, --known-hosts. Env LAND_REMOTE_HOST / _KEY / _KNOWN_HOSTS / _JOBS likewise (the landing scripts' clean environment drops them: use the options there).
"""
import os
import re
import shlex
import subprocess
import sys
import queue
import tempfile
import threading
import time
import uuid

HOST = "root@5.231.25.224"
BASE = "/data/land-remote"          # the bare repo, the venv (pytest + xdist), the queue lock
RUNS = "/tmp/land-remote"           # per-run directories (tmpfs)
ENGINE_LOCK = "/data/p42-engine.lock"
EXIT_MARK = "land_remote: EXIT "    # the script's last line is `land_remote: EXIT <run id> <code>`: the id keeps a line of the tests' own output from being taken for it (TK-1097)
MARK_PRE = "land_remote: PRE "
DEFAULT_JOBS = "12"                 # xdist workers on srv (8 cores): 12 + worksteal = 74 s of the 868-test suite against 107 s for `-n auto` with the default mode (kb/task/TK-1097.md, item 7); retune when srv changes
DEFAULT_DIST = "worksteal"          # xdist --dist mode; empty = the xdist default (load)
GC_KIB = 786432                     # repo.git past 768 MiB (its history alone is ~350 MiB, measured 14.12) = a background gc; the 4 full-history packs of the first pushes made 1.45 GiB
MAX_PACKS = 40                      # every run adds one small pack (index-pack of its delta): past this many a gc packs them again
FIRST_LINE_S = 5                    # a healthy session prints its first line within ~3 s (measured 1.7-2.9 s over 12 connections); none in 5 s = a stalled handshake, retried (4 of 12 connections to srv's sshd failed on 14.12, two of them only after ~21 s: «Connection reset»)
MIN_AGE = 600                       # a run ref / directory younger than this is never swept (its script may be about to start)


def parse_exit(line, run):
    """The exit code of THIS run from one output line, else None: only `land_remote: EXIT <run> <code>` counts, the marker of another id or the bare marker is test output."""
    pre = EXIT_MARK + run + " "
    if not line.startswith(pre):
        return None
    return int(re.sub(r"\D", "", line[len(pre):]) or 3)


def refuse(msg, code=3):
    print("land_remote: REFUSED - " + msg, flush=True)
    sys.exit(code)


def ssh_base(key, known):
    return ["ssh", "-i", key, "-o", "UserKnownHostsFile=" + known, "-o", "BatchMode=yes", "-o", "ConnectTimeout=4", "-o", "IdentitiesOnly=yes", "-o", "PreferredAuthentications=publickey", "-o", "GSSAPIAuthentication=no",
            "-o", "ServerAliveInterval=15", "-o", "ServerAliveCountMax=8"]


def git(tree, *a, env=None):
    r = subprocess.run(["git", "-C", tree] + list(a), capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    return r.returncode, r.stdout.strip(), r.stderr.strip()


def tree_object(tree):
    """The tree object of the TRACKED content: the index (a merge in progress, staged new files) plus the working-tree edits and deletions of tracked files (`git add -u`), through a
    temporary copy of the index. An untracked file is never in it (a stray .env must not reach srv), an ignored one neither."""
    rc, idx, err = git(tree, "rev-parse", "--path-format=absolute", "--git-path", "index")
    if rc:
        refuse("%s is not a git working tree (%s)" % (tree, err))
    tmpd = tempfile.mkdtemp(prefix="land-remote-idx-")
    tmp = os.path.join(tmpd, "index")
    try:
        if os.path.isfile(idx):
            with open(idx, "rb") as s, open(tmp, "wb") as d:
                d.write(s.read())
        env = dict(os.environ, GIT_INDEX_FILE=tmp)
        rc, _, err = git(tree, "add", "-u", env=env)
        if rc:
            refuse("git add -u on a temporary index failed: " + err[-300:])
        rc, t, err = git(tree, "write-tree", env=env)
        if rc or not re.fullmatch(r"[0-9a-f]{40,64}", t):
            refuse("git write-tree failed (an unmerged path?): " + err[-300:])
        return t
    finally:
        for f in (tmp, tmp + ".lock"):
            try:
                os.remove(f)
            except OSError:
                pass
        try:
            os.rmdir(tmpd)
        except OSError:
            pass


# a process whose command line only MENTIONS `breakout tick` (a shell, ssh, python / pytest of another agent, grep) is not an engine
ENGINE_FILTER = 'grep -vE "^[0-9]+ ([^ ]*/)?(bash|sh|ssh|sshd|python[0-9.]*|pytest|systemd-run|grep|flock|timeout|env|cat|tail|head|awk)( |$)"'
ENGINE_PS = 'pgrep -af "[b]reakout tick" 2>/dev/null | ' + ENGINE_FILTER + ' | head -1 | cut -c1-160'
# the engine check (TK-1115: the lock has two modes, tools/p42/tk1054/engine-lock.sh): prints why srv is busy, nothing when the tests may run.
#   an EXCLUSIVE holder (a timing proof; `flock -s -n` fails), or a live exclusive ticket in the queue (a timing proof waits for its turn) = busy: the tests would spoil its wall;
#   a SHARED holder (md5 / correctness runs, `flock -s -n` ok, `flock -n` fails) = not busy: those runs claim no wall and their engines are expected, so no process check;
#   the lock free = the old check: a lock-less `breakout tick` process is still an engine run. [b] keeps pgrep from matching this very command line.
ENGINE_QUEUE = "/data/p42-engine.queue"
ENGINE_BUSY_FN = r"""
engine_busy() {
  local f X
  if ! flock -s -n LOCKFILE true 2>/dev/null; then echo "engine lock LOCKFILE is held exclusively"; return 0; fi
  for f in QUEUEDIR/*; do [ -e "$f" ] && [ -d "/proc/${f##*-}" ] && { echo "an exclusive taker of the engine lock is queued (${f##*/})"; return 0; }; done
  if flock -n LOCKFILE true 2>/dev/null; then X=$(ENGINEPS); [ -n "$X" ] && echo "a breakout tick process is running: $X"; fi
  return 0
}
""".replace("LOCKFILE", ENGINE_LOCK).replace("QUEUEDIR", ENGINE_QUEUE).replace("ENGINEPS", ENGINE_PS).replace("%", "%%")
PRE = r"""
echo "%(pre)snproc=$(nproc) load=$(cut -d' ' -f1 /proc/loadavg)"
if [ ! -x %(base)s/venv/bin/python ] || [ ! -d %(base)s/repo.git ]; then echo "%(pre)ssetup=missing"; exit 0; fi
BUSY=$(engine_busy)
[ -n "$BUSY" ] && { echo "%(pre)sbusy=$BUSY"; exit 0; }
LAST=$(git --git-dir=%(base)s/repo.git rev-parse -q --verify refs/keep/last 2>/dev/null)
echo "%(pre)slast=$LAST"
"""
# the second half of the session (TK-1097 item 6): the client answers `ready` with ONE frame `<bytes>\n<thin pack>` made against `last` (only what srv has not seen); 0 = no pack, the client falls back to
# `git push` in a second session. The pack is indexed into repo.git and must connect (rev-list walks the delta only); the ref refs/runs/<run> then holds it against gc.
SHIP = r"""
echo "%(pre)sready=1"
read -r N
if [ "${N:-0}" -gt 0 ] 2>/dev/null; then
  if ERR=$(head -c "$N" | git --git-dir=$B/repo.git index-pack --stdin --fix-thin 2>&1 >/dev/null) && git --git-dir=$B/repo.git rev-list --objects $C --not ${LAST:+$LAST} >/dev/null 2>&1; then
    git --git-dir=$B/repo.git update-ref refs/runs/$RUN $C
    echo "%(pre)sship=ok"
  else
    echo "%(pre)sship=failed: $(printf '%%s' "$ERR" | tail -c 200 | tr '\n' ' ')"; exit 0
  fi
else
  echo "%(pre)sship=push"; exit 0
fi
"""

# the sweep of what earlier runs left (TK-1097): needs B (the base), RUNS, RUN (this run's id, never swept) and land_gc (a function); MINAGE / GCKIB are the bounds above. A ref or a directory is swept
# when it is older than MINAGE and no live run holds it - a live run holds an flock on $B/locks/<id>.lock (taken before the queue, so a queued run counts) or has its unit active; whatever cannot be
# probed counts as live; past 3 h (the longest a run lives: 30 min queue + RuntimeMaxSec 3600) nothing is live any more.
SWEEP = r"""
MINAGE=${MINAGE:-@MINAGE@}; GCKIB=${GCKIB:-@GCKIB@}; MAXPACKS=${MAXPACKS:-@MAXPACKS@}
land_live() {
  systemctl is-active --quiet "land-remote-$1.service" 2>/dev/null && return 0
  flock -n "$B/locks/$1.lock" true 2>/dev/null && return 1
  return 0
}
land_sweep() {
  local now id t p age kib packs
  now=$(date +%s)
  mkdir -p "$B/locks"
  git --git-dir="$B/repo.git" for-each-ref --format='%(refname:lstrip=2) %(committerdate:unix)' refs/runs 2>/dev/null | while read -r id t; do
    [ "$id" = "$RUN" ] && continue
    age=$(( now - ${t:-$now} ))
    [ "$age" -gt "$MINAGE" ] || continue
    if [ "$age" -le 10800 ] && land_live "$id"; then continue; fi
    git --git-dir="$B/repo.git" update-ref -d "refs/runs/$id" && rm -f "$B/locks/$id.lock" && echo "land_remote: swept the stale ref runs/$id ($age s old, no live run)"
  done
  for p in "$RUNS"/*; do
    [ -d "$p" ] || continue
    id=${p##*/}
    [ "$id" = "$RUN" ] && continue
    age=$(( now - $(stat -c %Y "$p" 2>/dev/null || echo "$now") ))
    [ "$age" -gt "$MINAGE" ] || continue
    if [ "$age" -le 10800 ] && land_live "$id"; then continue; fi
    rm -rf "$p"
    echo "land_remote: swept the stale run directory $id ($age s old, no live run)"
  done
  for p in "$B"/locks/*.lock; do
    [ -e "$p" ] || continue
    id=${p##*/}; id=${id%.lock}
    [ "$id" = "$RUN" ] && continue
    [ -d "$RUNS/$id" ] && continue
    git --git-dir="$B/repo.git" rev-parse -q --verify "refs/runs/$id" >/dev/null 2>&1 && continue
    age=$(( now - $(stat -c %Y "$p" 2>/dev/null || echo "$now") ))
    [ "$age" -gt "$MINAGE" ] || continue
    land_live "$id" || rm -f "$p"
  done
  set -- $(git --git-dir="$B/repo.git" count-objects -v 2>/dev/null | awk '/^(size|size-pack|size-garbage): /{s+=$2} /^packs: /{k=$2} END{print s+0, k+0}')
  kib=${1:-0}; packs=${2:-0}
  if [ "$kib" -gt "$GCKIB" ] || [ "$packs" -gt "$MAXPACKS" ]; then
    echo "land_remote: repo.git holds $((kib / 1024)) MiB in $packs packs, past the bound of $((GCKIB / 1024)) MiB / $MAXPACKS packs - gc started in the background"
    land_gc
  fi
  return 0
}
""".replace("@MINAGE@", str(MIN_AGE)).replace("@GCKIB@", str(GC_KIB)).replace("@MAXPACKS@", str(MAX_PACKS))

RUN = r"""
set -u
@BUSYFN@
echo "%(pre)sstart=1"      # the first line at once: in mode "have" nothing else is printed until the queue lets the run in, and the client's watchdog gives up on a session silent for FIRST_LINE_S
%(keep)s
RUN=%(run)s; D=%(runs)s/$RUN; B=%(base)s; C=%(commit)s; RUNS=%(runs)s
mkdir -p $RUNS $B/locks $D/tree $D/tmp $D/home
RC=3
cleanup() { cd /; systemctl stop land-remote-$RUN.service >/dev/null 2>&1; [ -n "${KEEP:-}" ] || rm -rf "$D"; git --git-dir=$B/repo.git update-ref -d refs/runs/$RUN 2>/dev/null; rm -f $B/locks/$RUN.lock; echo "%(exit)s$RUN $RC"; }
trap cleanup EXIT
trap 'exit 129' HUP; trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 141' PIPE
exec 8>$B/locks/$RUN.lock
flock -w 10 8 || true
land_gc() { systemd-run --unit=land-remote-gc --no-block --collect -q -p Nice=19 -p CPUWeight=10 -p MemoryMax=8G git --git-dir=$B/repo.git gc -q --prune=30.minutes.ago >/dev/null 2>&1 || true; }
""" + SWEEP.replace("%", "%%") + r"""
read -r N0
[ "${N0:-0}" -gt 0 ] 2>/dev/null || { echo "land_remote: REFUSED - the runner (land_pytest.py) did not arrive on stdin"; exit 0; }
head -c "$N0" > $D/land_pytest.py
@PHASES@
land_sweep
exec 9>$B/run.lock
T0=$(date +%%s)
flock -w 1800 9 || { echo "land_remote: REFUSED - waited 30 min in the queue of land_remote runs"; exit 0; }
echo "land_remote: queue wait $(( $(date +%%s) - T0 )) s"
BUSY=$(engine_busy)
if [ -n "$BUSY" ]; then echo "land_remote: REFUSED - srv is busy with an engine run (checked again after the queue): $BUSY"; exit 0; fi
T1=$(date +%%s.%%N)
JOBS=%(jobs)s; [ "$JOBS" = auto ] && JOBS=$(nproc)
export GIT_CONFIG_GLOBAL=$D/home/.gitconfig
printf '[user]\n\tname = land-remote\n\temail = land-remote@srv.invalid\n[init]\n\tdefaultBranch = master\n[safe]\n\tdirectory = *\n' > $D/home/.gitconfig
( git init -q -b master $D/tree && echo $B/repo.git/objects > $D/tree/.git/objects/info/alternates && cd $D/tree && git update-ref refs/heads/master $C && git checkout -q -f master ) \
  || { echo "land_remote: REFUSED - cannot check the tree $C out on srv"; exit 0; }
echo "land_remote: checked out in $(awk "BEGIN{printf \"%%.1f\", $(date +%%s.%%N) - $T1}") s; unit land-remote-$RUN, jobs $JOBS"
T2=$(date +%%s.%%N)
cd $D/tree
systemd-run --unit=land-remote-$RUN --wait --pipe --collect --quiet -p MemoryMax=48G -p CPUWeight=50 -p RuntimeMaxSec=3600 --working-directory=$D/tree \
  -E PATH=$B/venv/bin:/usr/local/bin:/usr/bin:/bin -E HOME=$D/home -E TMPDIR=$D/tmp %(jobsenv)s -E LC_ALL=C.UTF-8 \
  $B/venv/bin/python $D/land_pytest.py %(args)s < /dev/null
RC=$?
echo "land_remote: tests ran $(awk "BEGIN{printf \"%%.1f\", $(date +%%s.%%N) - $T2}") s"
git --git-dir=$B/repo.git update-ref refs/keep/last $C
exit 0
"""


def new_run_id():
    return "%s-%s" % (time.strftime("%H%M%S"), uuid.uuid4().hex[:6])


def send_frame(proc, data=None, path=None):
    """One frame on the session's stdin: `<bytes>\\n<data>` (data in memory, or the file at `path`); the script reads it with `read -r N; head -c $N`."""
    if path:
        n = os.path.getsize(path)
        proc.stdin.write(b"%d\n" % n)
        with open(path, "rb") as f:
            while True:
                chunk = f.read(1 << 20)
                if not chunk:
                    break
                proc.stdin.write(chunk)
    else:
        proc.stdin.write(b"%d\n" % len(data or b""))
        if data:
            proc.stdin.write(data)
    proc.stdin.flush()


def make_pack(tree, commit, base):
    """The thin pack of `commit` without what `base` (srv's refs/keep/last) already holds, in a temporary file (path) or None; base None = the whole history (the very first run on srv)."""
    fd, path = tempfile.mkstemp(prefix="land-remote-pack-")
    os.close(fd)
    spec = (commit + "\n" + (("^" + base + "\n") if base else "")).encode()
    with open(path, "wb") as f:
        p = subprocess.run(["git", "-C", tree, "pack-objects", "--revs", "--thin", "--stdout", "-q"], input=spec, stdout=f, stderr=subprocess.PIPE)
    if p.returncode:
        os.remove(path)
        return None
    return path


# what ssh itself says when the connection never came up: it is no output of the script (a retry is safe)
SSH_NOISE = re.compile(r"^(kex_exchange_identification|Connection (reset|closed|timed out|refused)|Connection to \S+ port \d+ (timed out|closed)|ssh: (connect to host|Could not resolve)|ssh_exchange_identification|Timeout, server|banner exchange|Read from remote host|client_loop|Permission denied|Host key verification failed|Warning: (Identity file|Permanently added))")


# what ssh says when trying again cannot help (a wrong host name, a refused key, a changed host key): no retry, no wait (the unreachable-host test took 6 s of retries)
SSH_PERMANENT = re.compile(r"Could not resolve|Permission denied|Host key verification failed|REMOTE HOST IDENTIFICATION HAS CHANGED")


def session(ssh, tree, commit, payload, args, o, mode, run):
    """ONE ssh session of the run script (preflight, then - mode "stream" - the delta pack sent through this same session, then queue / checkout / tests / cleanup); returns a dict:
    rc (the run's exit code or None), refused, got (lines of the script seen), info (its PRE lines), ship ("ok", "push", "failed: ...", ""), t_ready / t_shipped (wall times), kib, ssh_rc."""
    jobs = o["jobs"]
    text = RUN.replace("@BUSYFN@", ENGINE_BUSY_FN).replace("@PHASES@", (PRE + SHIP) if mode == "stream" else "")
    script = text % {"pre": MARK_PRE, "run": run, "runs": RUNS, "base": BASE, "lock": ENGINE_LOCK, "eng": ENGINE_PS, "commit": commit, "jobs": jobs,
                     "jobsenv": ("" if jobs == "auto" else "-E LAND_PYTEST_JOBS=" + jobs) + (" -E LAND_PYTEST_DIST=" + o["dist"] if o.get("dist") else ""), "exit": EXIT_MARK, "keep": "KEEP=1" if o["keep"] else "", "args": " ".join(shlex.quote(a) for a in args)}
    r = {"run": run, "rc": None, "refused": False, "got": 0, "info": {}, "ship": "", "t_ready": None, "t_shipped": None, "kib": 0, "ssh_rc": None, "noise": "", "stalled": False}
    proc = subprocess.Popen(ssh + ["bash -c " + shlex.quote(script)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    def feed():      # a thread: the stdin pipe of a Windows child holds ~4 KB, so writing the runner blocks until ssh is connected - the watchdog below must not wait behind it
        try:         # the script may end before it reads (a refusal) or ssh be killed: the pipe breaks, its message is still read below
            send_frame(proc, data=payload)
        except (BrokenPipeError, OSError, ValueError):
            pass
    threading.Thread(target=feed, daemon=True).start()
    lines = queue.Queue()      # a reader thread, so a stalled handshake can be given up on: ConnectTimeout does not cover it (measured 14.12: 20.8 s with ConnectTimeout=8, then "Connection reset")

    def pump():
        for raw_line in proc.stdout:
            lines.put(raw_line)
        lines.put(None)
    threading.Thread(target=pump, daemon=True).start()
    t_start = time.time()
    while True:
        try:
            raw = lines.get(timeout=max(0.2, FIRST_LINE_S - (time.time() - t_start))) if r["got"] == 0 else lines.get()
        except queue.Empty:
            if r["got"] == 0 and time.time() - t_start >= FIRST_LINE_S:      # nothing from the script in FIRST_LINE_S s: the connection is stuck; the script has not run
                proc.kill()
                r["stalled"] = True
                break
            continue
        if raw is None:
            break
        line = raw.decode("utf-8", errors="replace")
        code = parse_exit(line, run)
        if code is not None:
            r["rc"] = code
            continue
        if line.startswith(MARK_PRE):
            r["got"] += 1
            k, _, v = line[len(MARK_PRE):].rstrip("\r\n").partition("=")
            r["info"][k] = v
            if k == "ready":
                r["t_ready"] = time.time()
                path = None
                last = r["info"].get("last", "")
                if not last or git(tree, "cat-file", "-e", last + "^{commit}")[0] == 0:      # srv's last commit is known here (or srv is empty): ship only the delta
                    path = make_pack(tree, commit, last or None)
                try:
                    if path:
                        r["kib"] = (os.path.getsize(path) + 1023) // 1024
                        send_frame(proc, path=path)
                    else:
                        send_frame(proc, data=b"")
                except (BrokenPipeError, OSError):
                    pass
                finally:
                    if path:
                        os.remove(path)
            elif k == "ship":
                r["ship"], r["t_shipped"] = v, time.time()
                if v == "ok":
                    nproc = r["info"].get("nproc", "")
                    cores = nproc.split()[0] if nproc else "?"
                    print("land_remote: srv %s, %s cores, load %s, jobs %s; one ssh session, delta pack %d KiB shipped in %.1f s" % (o["host"], cores, nproc.partition("load=")[2] or "?",
                          cores if jobs == "auto" else jobs, r["kib"], r["t_shipped"] - r["t_ready"]), flush=True)
            continue
        if SSH_NOISE.match(line) and r["got"] == 0:      # ssh's own message, the script never started
            r["noise"] = (r["noise"] + " " + line.strip())[-300:]
            continue
        r["got"] += 1
        if line.startswith("land_remote: REFUSED"):
            r["refused"] = True
        sys.stdout.write(line)
        sys.stdout.flush()
    r["ssh_rc"] = proc.wait()
    return r


def converse(ssh, tree, commit, payload, args, o, mode, t_begin, run_fixed=None):
    """`session`, again (up to 5 times) while the connection itself never came up (ssh 255 or stalled, and not a line of the script seen: the script did not run, so another start is safe)."""
    for attempt in range(1, 6):
        r = session(ssh, tree, commit, payload, args, o, mode, run_fixed or new_run_id())
        if r["rc"] is None and (r["ssh_rc"] == 255 or r["stalled"]) and r["got"] == 0 and attempt < 5 and not SSH_PERMANENT.search(r["noise"]):
            print("land_remote: ssh connection %s before the run started (%.1f s since start) - again" % ("stalled" if r["stalled"] else "failed", time.time() - t_begin), flush=True)
            time.sleep(0.5)
            continue
        return r


def push_tree(tree, commit, run, o):
    """The fallback of a delta that did not fit (srv's last commit unknown here, or the pack did not connect): `git push` of the commit to refs/runs/<run> (git negotiates what srv has); loud on failure."""
    env = dict(os.environ, GIT_SSH_COMMAND=" ".join(shlex.quote(x) for x in ssh_base(o["key"], o["known"])))
    for attempt in (1, 2, 3):      # a push that died on the connection (not on a refusal of srv) is repeated: git resumes from what arrived
        p = subprocess.run(["git", "-C", tree, "push", "-q", "ssh://%s%s/repo.git" % (o["host"], BASE), "%s:refs/runs/%s" % (commit, run)], capture_output=True, text=True,
                           encoding="utf-8", errors="replace", env=env)
        if p.returncode == 0 or not re.search(r"banner exchange|Connection (reset|timed out|closed)|kex_exchange|Could not read from remote", p.stderr):
            break
        time.sleep(1)
    if p.returncode:
        refuse("git push of the tree to srv failed: " + (p.stderr.strip() or p.stdout.strip())[-300:])


def drop_ref(ssh, run):
    """Best effort: the push made refs/runs/<run> and no script took it over (the second session never connected); the next run's sweep removes it anyway."""
    try:
        subprocess.run(ssh + ["git --git-dir=%s/repo.git update-ref -d refs/runs/%s" % (BASE, run)], capture_output=True, timeout=30)
    except (subprocess.TimeoutExpired, OSError):
        pass


def main(argv):
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    userdir = os.path.expanduser("~").replace("\\", "/")
    opt = {"host": os.environ.get("LAND_REMOTE_HOST", HOST), "key": os.environ.get("LAND_REMOTE_KEY", userdir + "/.ssh/id_rsa"),
           "known": os.environ.get("LAND_REMOTE_KNOWN_HOSTS", userdir + "/.ssh/known_hosts"), "jobs": os.environ.get("LAND_REMOTE_JOBS", DEFAULT_JOBS),
           "dist": os.environ.get("LAND_REMOTE_DIST", DEFAULT_DIST), "tree": os.getcwd(), "keep": False}
    names = {"--jobs": "jobs", "--dist": "dist", "--tree": "tree", "--host": "host", "--key": "key", "--known-hosts": "known"}
    args, i = [], 0
    while i < len(argv):
        a = argv[i]
        if a in names and i + 1 < len(argv):
            opt[names[a]] = argv[i + 1]
            i += 2
            continue
        if a == "--keep":
            opt["keep"] = True
        else:
            args.append(a)
        i += 1
    if opt["jobs"] != "auto" and not re.fullmatch(r"\d+", opt["jobs"]):
        refuse("--jobs is a number or auto")
    if opt["dist"] and not re.fullmatch(r"[a-z]+", opt["dist"]):
        refuse("--dist is an xdist mode name (load, loadscope, loadfile, worksteal, ...) or empty")
    t_all = time.time()
    tree = os.path.abspath(opt["tree"])
    ssh = ssh_base(opt["key"], opt["known"]) + [opt["host"]]
    here = os.path.dirname(os.path.abspath(__file__))
    # the runner shipped is the one land.sh trusts (its LAND_PYTEST, from the trunk install), not a copy the tested branch may have edited; else the one of this tree
    mine = next((c for c in (os.environ.get("LAND_PYTEST", ""), os.path.join(here, "land_pytest.py"), os.path.join(here, "portable-workflow", "bin", "land_pytest.py")) if c and os.path.isfile(c)), "")
    if not mine:
        refuse("land_pytest.py not found (tools/portable-workflow/bin/)")
    with open(mine, "rb") as f:
        payload = f.read()
    # 1. the tree, locally (no connection yet)
    tr = tree_object(tree)
    cmd = ["commit-tree", tr, "-m", "land_remote tree"]
    rc, head, _ = git(tree, "rev-parse", "-q", "--verify", "HEAD^{commit}")
    if rc == 0:
        cmd += ["-p", head]      # the real history travels with the tree
    env = dict(os.environ, GIT_AUTHOR_NAME="land-remote", GIT_AUTHOR_EMAIL="land-remote@srv.invalid", GIT_COMMITTER_NAME="land-remote", GIT_COMMITTER_EMAIL="land-remote@srv.invalid")
    rc, commit, err = git(tree, *cmd, env=env)
    if rc:
        refuse("git commit-tree failed: " + err[-300:])
    t_tree = time.time() - t_all
    # 2. ONE ssh session: preflight, the delta pack, queue, tests, cleanup
    t_begin = time.time()
    r = converse(ssh, tree, commit, payload, args, opt, "stream", t_begin)
    info = r["info"]
    if info.get("setup") == "missing":
        refuse("srv has no %s (venv with pytest + xdist, bare repo): run the setup in kb/task/TK-1094.md" % BASE)
    if info.get("busy"):
        refuse("srv is busy with an engine run: " + info["busy"])
    t_pre = (r["t_ready"] or time.time()) - t_begin
    t_ship = (r["t_shipped"] - r["t_ready"]) if r["t_shipped"] and r["t_ready"] else 0.0
    if r["rc"] is None and (r["ship"] == "push" or r["ship"].startswith("failed")):
        # the delta did not fit: git push (its own negotiation), then a second session that only runs
        why = "srv's last commit is not known here" if r["ship"] == "push" else r["ship"]
        print("land_remote: the delta pack was not used (%s) - git push, then a second session" % why, flush=True)
        t0 = time.time()
        run2 = new_run_id()
        push_tree(tree, commit, run2, opt)
        t_ship = (t0 - r["t_ready"] if r["t_ready"] else 0.0) + (time.time() - t0)
        print("land_remote: tree %s shipped by git push in %.1f s" % (tr[:9], time.time() - t0), flush=True)
        r = converse(ssh, tree, commit, payload, args, opt, "have", t_begin, run_fixed=run2)
        if r["rc"] is None and r["got"] == 0:
            drop_ref(ssh, run2)
    if r["rc"] is None and r["got"] > 0 and r["ssh_rc"] == 255 and not r["refused"]:
        # the connection dropped after the script had started (its cleanup runs on the dropped pipe, its queue place is gone): one more run of the same tree, never a pass of the first (coordinator 14.12)
        print("land_remote: the connection dropped mid-run (ssh exit 255, no exit code seen) - the whole run again, once", flush=True)
        r = converse(ssh, tree, commit, payload, args, opt, "stream", t_begin)
        if r["info"].get("busy"):
            refuse("srv is busy with an engine run: " + r["info"]["busy"])
    if r["rc"] is None and r["got"] == 0:
        refuse("srv unreachable (ssh exit %s): %s" % (r["ssh_rc"], r["noise"].strip() or "no answer"))
    total = time.time() - t_all
    print("land_remote: wall %.1f s (tree %.1f, preflight %.1f, ship %.1f, srv %.1f)" % (total, t_tree, t_pre, t_ship, total - t_tree - t_pre - t_ship), flush=True)
    if r["rc"] is None:
        refuse("the transport broke before the run reported its exit code (ssh exit %s): not a pass" % r["ssh_rc"])
    return 3 if r["refused"] else r["rc"]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
