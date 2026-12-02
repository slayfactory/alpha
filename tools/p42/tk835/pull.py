#!/usr/bin/env python3
"""TK-835 (PS-1133) step 2: pull the book shards that hold the event symbols from the Storage Box, one file at a time, and cut the event windows.

Runs on srv (ssh alias `box` from /root/.ssh/config; only ls / rsync / sftp-get on the box, nothing is written or deleted there).
For each event window [trig - LOOKBACK, trig + AFTER] (exchange time) of every event day:
  1. day listing (sftp ls), run of the event = latest run start <= event time among that day's files;
  2. shard of a symbol: the symbols of every shard of the run are read from the first ~100 MB of a partial pull (map cached in shardmap.json);
  3. the shard file is rsynced to TMP, `zstd -dc | bookfilter windows` writes <book>/<day>_<run>_<shard>.tsv, the temp copy is deleted at once;
  4. SHA256SUMS of the day is compared with the pulled copy.
A symbol missing from its mapped shard is searched in the other shards of the run (reported).
Usage: pull.py EVENTS_CSV BOOK_DIR [DAY0 DAY1]; env TK835_THIN_MS=10000 - day mode (whole-day windows, thinned: spread of the coin over the day). Next file is prefetched while the current one is filtered (2 files in TMP at most).
"""
import hashlib
import json
import os
import re
import subprocess
import sys
import threading
from collections import defaultdict

import pandas as pd

LOOKBACK_MS = 120_000
AFTER_MS = 1_500
BOX = "alpha/collect/binance"
TMP = "/data/p42-tk835/tmp"
CODE = "/data/p42-tk835/code"
DAY_MS = 86_400_000
EPOCH_DAY0 = 1794528000  # 2026-11-13 00:00 UTC, s
RSYNC = ["rsync", "-e", "ssh -p 23 -i /root/.ssh/id_box -o StrictHostKeyChecking=accept-new", "--partial"]
BOXHOST = "u677479@u677479.your-storagebox.de"


def log(*a):
    print(*a, flush=True)


def sftp(cmd):
    return subprocess.run(["sftp", "-q", "-b", "-", "box"], input=cmd + "\n", capture_output=True, text=True, timeout=120).stdout


def list_day(day):
    out = sftp(f"ls -l {BOX}/{day}/")
    files = {}
    for ln in out.splitlines():
        m = re.search(r"(\d+) \w{3} +\d+ +[\d:]+ " + re.escape(BOX) + "/" + day + r"/(book(\d+)-(\d+)\.tsv\.zst)$", ln)
        if m:
            files[(int(m.group(4)), int(m.group(3)))] = (m.group(2), int(m.group(1)))
    return files  # (run, shard) -> (name, bytes)


def day_start_ms(day):
    return int(pd.Timestamp(day, tz="UTC").timestamp() * 1000)


def sample_symbols(day, name):
    dst = f"{TMP}/s_{name}"
    subprocess.run(["timeout", "4"] + RSYNC + [f"{BOXHOST}:{BOX}/{day}/{name}", dst], capture_output=True)
    p = subprocess.run(f"zstd -dc {dst} 2>/dev/null | head -c 120000000 | mawk -F'\\t' '$1==\"b\"{{print $5}}' | sort -u", shell=True, capture_output=True, text=True)
    os.remove(dst) if os.path.exists(dst) else None
    return set(p.stdout.split())


def fetch(day, name, dst):
    r = subprocess.run(RSYNC + [f"{BOXHOST}:{BOX}/{day}/{name}", dst], capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"rsync {name}: {r.stderr[-200:]}")


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 24):
            h.update(chunk)
    return h.hexdigest()


def main():
    ev_csv, book = sys.argv[1], sys.argv[2]
    os.makedirs(book, exist_ok=True)
    os.makedirs(TMP, exist_ok=True)
    ev = pd.read_csv(ev_csv)
    if len(sys.argv) > 4:
        ev = ev[(ev.day >= sys.argv[3]) & (ev.day <= sys.argv[4])]
    mp_path = f"{os.path.dirname(book.rstrip('/'))}/shardmap.json"
    smap = json.load(open(mp_path)) if os.path.exists(mp_path) else {}  # run -> {sym: shard}
    # segments: one per (event, UTC day touched by the window)
    segs = defaultdict(list)  # day -> [(sym, lo, hi)]
    for r in ev.itertuples():
        lo, hi = int(r.trig_ms) - LOOKBACK_MS, int(r.trig_ms) + AFTER_MS
        for d in sorted({pd.Timestamp(lo, unit="ms").strftime("%Y-%m-%d"), pd.Timestamp(hi, unit="ms").strftime("%Y-%m-%d")}):
            segs[d].append((r.sym, max(lo, day_start_ms(d)), min(hi, day_start_ms(d) + DAY_MS - 1)))
    thin = int(os.environ.get("TK835_THIN_MS", "0"))
    if thin:  # day mode: one whole-day window per (day, symbol), one row per symbol per `thin` ms - sample of the coin's day spread
        for d in list(segs):
            segs[d] = [(sy, day_start_ms(d), day_start_ms(d) + DAY_MS - 1) for sy in sorted({x[0] for x in segs[d]})]
    manifest = []
    for day in sorted(segs):
        files = list_day(day)
        runs = sorted({k[0] for k in files})
        sums = {}
        sm = sftp(f"get {BOX}/{day}/SHA256SUMS {TMP}/SUMS_{day}")
        if os.path.exists(f"{TMP}/SUMS_{day}"):
            for ln in open(f"{TMP}/SUMS_{day}"):
                p = ln.split()
                if len(p) == 2:
                    sums[os.path.basename(p[1])] = p[0]
        by_run_shard = defaultdict(list)  # (run, shard) -> windows
        need = defaultdict(set)  # run -> symbols
        for sym, lo, hi in segs[day]:
            run = max([r for r in runs if r <= lo // 1000 + 5] or runs[:1])
            need[run].add(sym)
        for run, syms in need.items():
            m = smap.setdefault(str(run), {})
            todo = [s for s in syms if s not in m]
            if todo:
                shards = sorted(k[1] for k in files if k[0] == run)
                for sh in shards:
                    got = sample_symbols(day, files[(run, sh)][0])
                    for s in got:
                        m.setdefault(s, sh)
                    if all(s in m for s in syms):
                        break
                json.dump(smap, open(mp_path, "w"))
                log(f"map run {run} day {day}: missing after sampling {[s for s in syms if s not in m]}")
        for sym, lo, hi in segs[day]:
            run = max([r for r in runs if r <= lo // 1000 + 5] or runs[:1])
            sh = smap[str(run)].get(sym)
            if sh is None:
                log(f"NO SHARD {day} {run} {sym}")
                manifest.append({"day": day, "run": run, "sym": sym, "note": "no shard found"})
                continue
            by_run_shard[(run, sh)].append((sym, lo, hi))
        jobs = sorted(by_run_shard)
        pf = {}

        def prefetch(job):
            run, sh = job
            name = files[(run, sh)][0]
            dst = f"{TMP}/{day}_{name}"
            fetch(day, name, dst)

        th = None
        for i, job in enumerate(jobs):
            run, sh = job
            name = files[job][0]
            dst = f"{TMP}/{day}_{name}"
            if i == 0:
                fetch(day, name, dst)
            else:
                th.join()
            if i + 1 < len(jobs):
                th = threading.Thread(target=prefetch, args=(jobs[i + 1],))
                th.start()
            ok = sha(dst) == sums.get(name)
            wf = f"{TMP}/w_{day}_{run}_{sh}.txt"
            with open(wf, "w") as f:
                for sym, lo, hi in by_run_shard[job]:
                    f.write(f"{sym} {lo} {hi}\n")
            out = f"{book}/{day}_{run}_{sh:02d}.tsv"
            p = subprocess.run(f"zstd -dc {dst} | {CODE}/bookfilter {wf} {thin or ''} > {out}", shell=True, capture_output=True, text=True, executable="/bin/bash")
            os.remove(dst)
            os.remove(wf)
            st = p.stderr.strip().splitlines()[-1] if p.stderr.strip() else ""
            manifest.append({"day": day, "run": run, "shard": sh, "file": name, "sha256_ok": bool(ok), "bytes": files[job][1], "filter": st})
            log(f"{day} {name} sha_ok={ok} {st}")
        for s in (f"{TMP}/SUMS_{day}",):
            if os.path.exists(s):
                os.remove(s)
        json.dump(manifest, open(f"{os.path.dirname(book.rstrip('/'))}/pull_manifest{'_day' if thin else ''}.json", "w"), indent=1)
    log("DONE")


if __name__ == "__main__":
    main()
