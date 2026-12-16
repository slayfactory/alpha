#!/usr/bin/env python3
"""engine_lock.py - the pure part of the shared / exclusive engine lock /data/p42-engine.lock (TK-1115; the shell part is engine-lock.sh next to this file).

Owner (16.12.2026): «нагружай сервер по максимуму чтобы ускориться».

Two modes of one flock file:
  exclusive (default, the old behaviour, every raw `flock` of the old scripts is one too): a timing proof - nothing else runs an engine meanwhile;
  shared (P42_MODE=shared): a correctness run (md5 / byte-equal / null checks) - up to MAX_RUNS of them at once, never beside an exclusive holder.
A waiting exclusive taker (a live ticket in the queue directory) keeps NEW shared takers out, so a stream of shared runs cannot starve it.

Admission of a shared taker (a refusal names the failing number, never a silent wait):
  runs now + 1 <= MAX_RUNS (2) | MemoryMax of the new run <= MAX_EACH (20 GiB) | summed MemoryMax of the running ones + the new one <= MAX_SUM (48 GiB) | free bytes on the data disk >= MIN_FREE (15 GiB).
The MemoryMax of the new run is read from ITS OWN cgroup (the cap the kernel enforces), never from a declaration: a run in no capped unit, or with `infinity`, or above 20 GiB is refused. The units are the registry of live shared holders ($P42_SHARED, one file per holder).

CLI (called by engine-lock.sh, one process per take, under the admission flock):
  engine_lock.py admit   --registry DIR --pid N [--name S] [--path /data]   exit 0 = admitted and registered, 1 = refused (the message on stderr)
  engine_lock.py release --registry DIR --pid N
  engine_lock.py status  --registry DIR [--path /data]
"""
import argparse
import json
import os
import re
import shutil
import sys
import time

GIB = 1 << 30
MAX_RUNS = 2
MAX_EACH = 20 * GIB
MAX_SUM = 48 * GIB
MIN_FREE = 15 * GIB

_UNITS = {"": 1, "B": 1, "K": 1 << 10, "M": 1 << 20, "G": 1 << 30, "T": 1 << 40}


def parse_mem(s):
    """A systemd size (`20G`, `512M`, `1048576`, `1.5G`) in bytes; None for unbounded or unreadable (`infinity`, `max`, ``, `50%`, junk). Powers of 1024, like systemd's MemoryMax."""
    if s is None:
        return None
    t = str(s).strip()
    m = re.fullmatch(r"(\d+(?:\.\d+)?)\s*([KMGT]?)B?", t, re.I)
    if not m:
        return None
    return int(float(m.group(1)) * _UNITS[m.group(2).upper()])


def fmt_gib(b):
    return "unbounded" if b is None else "%.1f GiB" % (b / GIB)


def admit(running, new_mem, free_bytes, max_runs=MAX_RUNS, max_each=MAX_EACH, max_sum=MAX_SUM, min_free=MIN_FREE):
    """The admission of one more shared run. running = [(name, mem_bytes or None)], new_mem = bytes or None, free_bytes = free space of the data disk or None (unreadable).
    Returns (ok, reasons): every failing condition with its number, empty when admitted."""
    why = []
    if len(running) + 1 > max_runs:
        why.append("%d engine runs would run, limit %d (running: %s)" % (len(running) + 1, max_runs, ", ".join("%s %s" % (n, fmt_gib(m)) for n, m in running) or "-"))
    if new_mem is None:
        why.append("MemoryMax of this run is unknown or unbounded (start it as `systemd-run -p MemoryMax=%dG`; a number declared in the environment is not accepted, the cgroup is the cap that is enforced)" % (max_each // GIB))
    elif new_mem > max_each:
        why.append("MemoryMax %s of this run exceeds %s each" % (fmt_gib(new_mem), fmt_gib(max_each)))
    if new_mem is not None:
        if any(m is None for _, m in running):
            why.append("a running shared unit has no MemoryMax, the sum cannot be bounded (%s)" % ", ".join(n for n, m in running if m is None))
        else:
            tot = sum(m for _, m in running) + new_mem
            if tot > max_sum:
                why.append("summed MemoryMax %s (running %s + this %s) exceeds %s" % (fmt_gib(tot), fmt_gib(tot - new_mem), fmt_gib(new_mem), fmt_gib(max_sum)))
    if free_bytes is None:
        why.append("free space of the data disk is unreadable")
    elif free_bytes < min_free:
        why.append("data disk free %s is below %s" % (fmt_gib(free_bytes), fmt_gib(min_free)))
    return (not why), why


def exclusive_waiting(tickets, alive):
    """The live tickets of the exclusive queue (names), the holder's included: a new shared taker waits while there is one. tickets = ticket file names `<class>-<ns>-<pid>`, alive(pid) -> bool."""
    out = []
    for t in tickets:
        m = re.fullmatch(r"\d+-\d+-(\d+)", t)
        if m and alive(int(m.group(1))):
            out.append(t)
    return sorted(out)


def cgroup_memory_max(cgroup_line, root="/sys/fs/cgroup"):
    """MemoryMax in bytes of the unit a process runs in, from the contents of /proc/<pid>/cgroup (cgroup v2: `0::/system.slice/x.service`): the first level from the process up that carries a
    numeric memory.max, slices never (a slice limit is shared by everything in it). None when the process is in no limited unit."""
    path = ""
    for ln in cgroup_line.splitlines():
        parts = ln.split(":", 2)
        if len(parts) == 3 and parts[1] == "":
            path = parts[2].strip()
    comps = [c for c in path.split("/") if c]
    while comps:
        if not comps[-1].endswith(".slice"):
            try:
                with open(os.path.join(root, *comps, "memory.max")) as f:
                    v = f.read().strip()
            except OSError:
                v = "max"
            if v != "max":
                return parse_mem(v)
        comps.pop()
    return None


def pid_alive(pid):
    return os.path.isdir("/proc/%d" % pid)


def taker_memory_max(pid, root=None):
    """The MemoryMax the kernel enforces on process pid: its own unit's cgroup (cgroup_memory_max), None when it is in no capped unit or the cgroup cannot be read.
    root: the cgroup file system (env P42_TEST_CGROUP_ROOT remaps it for the tests of this file only)."""
    root = root or os.environ.get("P42_TEST_CGROUP_ROOT") or "/sys/fs/cgroup"
    try:
        with open("/proc/%d/cgroup" % pid) as f:
            return cgroup_memory_max(f.read(), root)
    except OSError:
        return None


def read_registry(reg, alive=None, prune=True):
    """The live shared holders [(name, mem_bytes or None, pid)]; the file of a dead pid is removed (prune)."""
    alive = alive or pid_alive
    out = []
    try:
        names = sorted(os.listdir(reg))
    except OSError:
        return out
    for n in names:
        p = os.path.join(reg, n)
        try:
            with open(p) as f:
                d = json.load(f)
            pid = int(d["pid"])
        except (OSError, ValueError, KeyError, TypeError):
            if prune:
                _rm(p)
            continue
        if not alive(pid):
            if prune:
                _rm(p)
            continue
        out.append((str(d.get("name") or n), d.get("mem"), pid))
    return out


def _rm(p):
    try:
        os.remove(p)
    except OSError:
        pass


def entry_path(reg, pid):
    return os.path.join(reg, "%d.run" % pid)


def cmd_admit(a):
    os.makedirs(a.registry, exist_ok=True)
    mem = taker_memory_max(a.pid)      # the enforced cap of the taker's unit; no declaration is read
    running = [(n, m) for n, m, _ in read_registry(a.registry)]
    try:
        free = shutil.disk_usage(a.path).free
    except OSError:
        free = None
    ok, why = admit(running, mem, free, a.max_runs, int(a.max_each * GIB), int(a.max_sum * GIB), int(a.min_free * GIB))
    if not ok:
        sys.stderr.write("engine lock: shared take REFUSED - " + "; ".join(why) + "\n")
        return 1
    with open(entry_path(a.registry, a.pid), "w") as f:
        json.dump({"pid": a.pid, "name": a.name or ("pid%d" % a.pid), "mem": mem, "since": int(time.time())}, f)
    print("engine lock: shared take admitted - run %d of %d, MemoryMax %s, summed %s, data free %s" % (
        len(running) + 1, a.max_runs, fmt_gib(mem), fmt_gib(sum(m for _, m in running if m) + mem), fmt_gib(free)))
    return 0


def cmd_release(a):
    _rm(entry_path(a.registry, a.pid))
    return 0


def cmd_status(a):
    running = read_registry(a.registry, prune=False)
    try:
        free = shutil.disk_usage(a.path).free
    except OSError:
        free = None
    print("shared runs %d of %d, summed MemoryMax %s of %s, data free %s (min %s)" % (
        len(running), MAX_RUNS, fmt_gib(sum(m for _, m, _ in running if m)), fmt_gib(MAX_SUM), fmt_gib(free), fmt_gib(MIN_FREE)))
    for n, m, pid in running:
        print("  %s pid %d MemoryMax %s" % (n, pid, fmt_gib(m)))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("admit", "release", "status"):
        p = sub.add_parser(name)
        p.add_argument("--registry", required=True)
        p.add_argument("--path", default=os.environ.get("P42_TEST_DATA", "/data"))
        if name != "status":
            p.add_argument("--pid", type=int, required=True)
        if name == "admit":
            p.add_argument("--name", default="")
            # the limits are the critic's conditions (kb/decision/В-329): flags, no environment knob loosens a real run; only the disk floor has a test-named one (the temp dir of a test is small)
            p.add_argument("--max-runs", type=int, default=MAX_RUNS)
            p.add_argument("--max-each", type=float, default=MAX_EACH // GIB, help="GiB")
            p.add_argument("--max-sum", type=float, default=MAX_SUM // GIB, help="GiB")
            p.add_argument("--min-free", type=float, default=float(os.environ.get("P42_TEST_MIN_FREE_GB", MIN_FREE // GIB)), help="GiB")
    a = ap.parse_args(argv)
    return {"admit": cmd_admit, "release": cmd_release, "status": cmd_status}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())
