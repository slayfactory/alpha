#!/usr/bin/env python3
"""land_remote.py [--jobs N] [--tree DIR] [--keep] [pytest args] - land_pytest.py on the srv, every core (TK-1094, В-318, owner 14.12: «да можно на сервер и въебать там все ресурсы»).

Drop-in for `"$LAND_PYTHON" "$LAND_PYTEST" -q <test files>`: same arguments, same last line (`land_pytest: PASS ...` / `land_pytest: REFUSED ...`), same exit code (0 pass, the
pytest / land_pytest code otherwise). It does NOT edit land.sh or land_pytest.py: the land_pytest.py of land.sh (env LAND_PYTEST, else tools/portable-workflow/bin/) is shipped and run there, unchanged.
  1. preflight (one ssh): srv reachable, nproc, no engine running (`/data/p42-engine.lock` held or a `breakout tick` process = REFUSED, never a wait and never a fallback to this PC);
  2. the tree (the current directory, or --tree: the merged tree land.sh builds) becomes a tree object through a temporary index: TRACKED content only (what the index holds, a
     merge in progress and staged new files included, the working-tree edits of tracked files `git add -u` picks up); an untracked file (a stray .env) is never shipped, a new file must be
     `git add`ed first; is committed on top of the tree's HEAD (the real history: the session-start and landing tests read it) and pushed with `git push` to a bare repo on srv:
     only the objects srv has not seen travel (the first push carries the whole history);
  3. on srv, one queue (flock: one landing at a time at full speed), the tree is checked out as a git repo (branch master) in /tmp/land-remote/<run> (tmpfs), land_pytest.py runs there
     under `systemd-run --wait --pipe` (unit land-remote-<run>, MemoryMax, CPUWeight 50: an engine that starts meanwhile gets twice the CPU share under contention, nothing is stopped); xdist `-n auto` = the srv cores, or --jobs N;
  4. the run directory is removed on every exit.
Exit codes: land_pytest's own; 3 = an infrastructure refusal (`land_remote: REFUSED - ...`: srv unreachable / busy with an engine / queue timeout / transport broke): never a pass.
Options: --jobs N|auto (xdist workers; auto = the srv core count; a number sets LAND_PYTEST_JOBS, and test_land's `-n auto` check then fails), --tree DIR, --keep (leave the run dir,
for debugging), --host, --key, --known-hosts. Env LAND_REMOTE_HOST / _KEY / _KNOWN_HOSTS / _JOBS likewise (the landing scripts' clean environment drops them: use the options there).
"""
import os
import re
import shlex
import subprocess
import sys
import tempfile
import time
import uuid

HOST = "root@5.231.25.224"
BASE = "/data/land-remote"          # the bare repo, the venv (pytest + xdist), the queue lock
RUNS = "/tmp/land-remote"           # per-run directories (tmpfs)
ENGINE_LOCK = "/data/p42-engine.lock"
EXIT_MARK = "land_remote: EXIT "
MARK_PRE = "land_remote: PRE "


def refuse(msg, code=3):
    print("land_remote: REFUSED - " + msg, flush=True)
    sys.exit(code)


def ssh_base(key, known):
    return ["ssh", "-i", key, "-o", "UserKnownHostsFile=" + known, "-o", "BatchMode=yes", "-o", "ConnectTimeout=20",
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
# the engine check: the lock file the engine campaigns hold (kb/runbook/p42-fast-run.md) and a running `breakout tick`; [b] keeps pgrep from matching this very command line
PRE = r"""
echo "%(pre)snproc=$(nproc) load=$(cut -d' ' -f1 /proc/loadavg)"
if [ ! -x %(base)s/venv/bin/python ] || [ ! -d %(base)s/repo.git ]; then echo "%(pre)ssetup=missing"; exit 0; fi
flock -n %(lock)s true 2>/dev/null || echo "%(pre)sbusy=engine lock %(lock)s is held"
X=$(%(eng)s); [ -n "$X" ] && echo "%(pre)sbusy=a breakout tick process is running: $X"
echo "%(pre)slast=$(git --git-dir=%(base)s/repo.git rev-parse -q --verify refs/keep/last 2>/dev/null)"
exit 0
"""

RUN = r"""
set -u
%(keep)s
RUN=%(run)s; D=%(runs)s/$RUN; B=%(base)s; C=%(commit)s
mkdir -p %(runs)s
RC=3
cleanup() { cd /; [ -n "${KEEP:-}" ] || rm -rf "$D"; git --git-dir=$B/repo.git update-ref -d refs/runs/$RUN 2>/dev/null; echo "%(exit)s$RC"; }
trap cleanup EXIT
NOW=$(date +%%s)
for p in %(runs)s/*; do [ -d "$p" ] && [ "$p" != "$D" ] && [ $(( NOW - $(stat -c %%Y "$p" 2>/dev/null || echo $NOW) )) -gt 10800 ] && rm -rf "$p"; done
git --git-dir=$B/repo.git for-each-ref --format='%%(refname) %%(committerdate:unix)' refs/runs 2>/dev/null | while read r t; do [ $(( NOW - ${t:-$NOW} )) -gt 10800 ] && git --git-dir=$B/repo.git update-ref -d "$r"; done
exec 9>$B/run.lock
T0=$(date +%%s)
flock -w 1800 9 || { echo "land_remote: REFUSED - waited 30 min in the queue of land_remote runs"; exit 0; }
echo "land_remote: queue wait $(( $(date +%%s) - T0 )) s"
X=$(%(eng)s)
if ! flock -n %(lock)s true 2>/dev/null || [ -n "$X" ]; then echo "land_remote: REFUSED - srv is busy with an engine run (checked again after the queue): ${X:-lock held}"; exit 0; fi
mkdir -p $D/tree $D/tmp $D/home
T1=$(date +%%s.%%N)
cat > $D/land_pytest.py
export GIT_CONFIG_GLOBAL=$D/home/.gitconfig
printf '[user]\n\tname = land-remote\n\temail = land-remote@srv.invalid\n[init]\n\tdefaultBranch = master\n[safe]\n\tdirectory = *\n' > $D/home/.gitconfig
( git init -q -b master $D/tree && echo $B/repo.git/objects > $D/tree/.git/objects/info/alternates && cd $D/tree && git update-ref refs/heads/master $C && git checkout -q -f master ) \
  || { echo "land_remote: REFUSED - cannot check the tree $C out on srv"; exit 0; }
echo "land_remote: checked out in $(awk "BEGIN{printf \"%%.1f\", $(date +%%s.%%N) - $T1}") s; unit land-remote-$RUN, jobs %(jobs)s"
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


def main(argv):
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    home = os.path.expanduser("~").replace("\\", "/")
    opt = {"host": os.environ.get("LAND_REMOTE_HOST", HOST), "key": os.environ.get("LAND_REMOTE_KEY", home + "/.ssh/id_rsa"),
           "known": os.environ.get("LAND_REMOTE_KNOWN_HOSTS", home + "/.ssh/known_hosts"), "jobs": os.environ.get("LAND_REMOTE_JOBS", "auto"),
           "tree": os.getcwd(), "keep": False}
    names = {"--jobs": "jobs", "--tree": "tree", "--host": "host", "--key": "key", "--known-hosts": "known"}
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
    t_all = time.time()
    tree = os.path.abspath(opt["tree"])
    ssh = ssh_base(opt["key"], opt["known"]) + [opt["host"]]
    # 1. preflight
    t0 = time.time()
    for attempt in (1, 2, 3):      # retries on a transport failure only (255: srv's sshd is on the open internet, its pre-auth slots are shared with scanners and drop a connection now and then); then loud
        try:
            r = subprocess.run(ssh + ["bash -c " + shlex.quote(PRE % {"pre": MARK_PRE, "base": BASE, "lock": ENGINE_LOCK, "eng": ENGINE_PS})], capture_output=True, text=True,
                               encoding="utf-8", errors="replace", timeout=60)
        except subprocess.TimeoutExpired:
            refuse("srv did not answer within 60 s (preflight)")
        if r.returncode != 255:
            break
        time.sleep(2)
    if r.returncode:
        refuse("srv unreachable (ssh exit %d): %s" % (r.returncode, (r.stderr.strip() or r.stdout.strip())[-300:]))
    info = dict(l[len(MARK_PRE):].split("=", 1) for l in r.stdout.splitlines() if l.startswith(MARK_PRE) and "=" in l)
    if info.get("setup") == "missing":
        refuse("srv has no %s (venv with pytest + xdist, bare repo): run the setup in kb/task/TK-1094.md" % BASE)
    if info.get("busy"):
        refuse("srv is busy with an engine run: " + info["busy"])
    nproc = int(info["nproc"].split()[0]) if info.get("nproc") else 8
    jobs = str(nproc) if opt["jobs"] == "auto" else opt["jobs"]
    if not re.fullmatch(r"\d+", jobs):
        refuse("--jobs is a number or auto")
    t_pre = time.time() - t0
    # 2. ship
    t0 = time.time()
    tr = tree_object(tree)
    cmd = ["commit-tree", tr, "-m", "land_remote tree"]
    rc, head, _ = git(tree, "rev-parse", "-q", "--verify", "HEAD^{commit}")
    if rc == 0:
        cmd += ["-p", head]      # the real history travels with the tree (the first push only)
    env = dict(os.environ, GIT_AUTHOR_NAME="land-remote", GIT_AUTHOR_EMAIL="land-remote@srv.invalid", GIT_COMMITTER_NAME="land-remote", GIT_COMMITTER_EMAIL="land-remote@srv.invalid")
    rc, commit, err = git(tree, *cmd, env=env)
    if rc:
        refuse("git commit-tree failed: " + err[-300:])
    run = "%s-%s" % (time.strftime("%H%M%S"), uuid.uuid4().hex[:6])
    env = dict(os.environ, GIT_SSH_COMMAND=" ".join(shlex.quote(x) for x in ssh_base(opt["key"], opt["known"])))
    for attempt in (1, 2, 3):      # a push that died on the connection (not on a refusal of srv) is repeated: git resumes from what arrived
        p = subprocess.run(["git", "-C", tree, "push", "-q", "ssh://%s%s/repo.git" % (opt["host"], BASE), "%s:refs/runs/%s" % (commit, run)], capture_output=True, text=True,
                           encoding="utf-8", errors="replace", env=env)
        if p.returncode == 0 or not re.search(r"banner exchange|Connection (reset|timed out|closed)|kex_exchange|Could not read from remote", p.stderr):
            break
        time.sleep(2)
    if p.returncode:
        refuse("git push of the tree to srv failed: " + (p.stderr.strip() or p.stdout.strip())[-300:])
    t_ship = time.time() - t0
    print("land_remote: srv %s, %d cores, load %s, jobs %s; preflight %.1f s, tree %s shipped in %.1f s" % (opt["host"], nproc, info.get("nproc", "").partition("load=")[2] or "?", jobs, t_pre, tr[:9], t_ship), flush=True)
    # 3. run
    script = RUN % {"run": run, "runs": RUNS, "base": BASE, "lock": ENGINE_LOCK, "eng": ENGINE_PS, "commit": commit, "jobs": jobs, "jobsenv": "" if opt["jobs"] == "auto" else "-E LAND_PYTEST_JOBS=" + jobs, "exit": EXIT_MARK,
                    "keep": "KEEP=1" if opt["keep"] else "", "args": " ".join(shlex.quote(a) for a in args)}
    here = os.path.dirname(os.path.abspath(__file__))
    # the runner shipped is the one land.sh trusts (its LAND_PYTEST, from the trunk install), not a copy the tested branch may have edited; else the one of this tree
    mine = next((c for c in (os.environ.get("LAND_PYTEST", ""), os.path.join(here, "land_pytest.py"), os.path.join(here, "portable-workflow", "bin", "land_pytest.py")) if c and os.path.isfile(c)), "")
    if not mine:
        refuse("land_pytest.py not found (tools/portable-workflow/bin/)")
    payload = open(mine, "rb").read()
    for attempt in (1, 2, 3):
        proc = subprocess.Popen(ssh + ["bash -c " + shlex.quote(script)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        try:      # the script may end before it reads land_pytest.py (a refusal): the pipe breaks, its message is still read below
            proc.stdin.write(payload)
            proc.stdin.close()
        except (BrokenPipeError, OSError):
            pass
        rc_remote = None
        refused = False
        got = 0
        for raw in proc.stdout:
            line = raw.decode("utf-8", errors="replace")
            if line.startswith(EXIT_MARK):
                rc_remote = int(re.sub(r"\D", "", line[len(EXIT_MARK):]) or 3)
                continue
            if line.startswith("Connection reset by") and got == 0:      # ssh's own message, the script never started
                continue
            got += 1
            if line.startswith("land_remote: REFUSED"):
                refused = True
            sys.stdout.write(line)
            sys.stdout.flush()
        ssh_rc = proc.wait()
        if rc_remote is None and ssh_rc == 255 and got == 0 and attempt < 3:      # the connection never came up: the script did not run, so a second start is safe
            print("land_remote: ssh connection failed before the run started - again", flush=True)
            time.sleep(2)
            continue
        break
    print("land_remote: wall %.1f s (preflight %.1f, ship %.1f, srv %.1f)" % (time.time() - t_all, t_pre, t_ship, time.time() - t_all - t_pre - t_ship), flush=True)
    if rc_remote is None:
        refuse("the transport broke before the run reported its exit code (ssh exit %d): not a pass" % ssh_rc)
    return 3 if refused else rc_remote


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
