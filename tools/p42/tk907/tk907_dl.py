#!/usr/bin/env python3
"""TK-907: copy of TK-901 `tk901_dl.py` for Binance SPOT (only BASE and the guard file differ); TK-901: copy of TK-621 `tk621_dl.py` — no klines CSV extraction (В-258: only the klines zip is kept) and a disk guard.
  python3 tk907_dl.py <list_dir> <out_dir> [threads]
aggTrades -> <out>/aggtrades/<SYM>/<SYM>-aggTrades-<day>.zip (+ .sha256); klines -> <out>/klines/<SYM>/<SYM>-1m-<day>.zip (+ .sha256).
sha256 vs the published .CHECKSUM, size vs the S3 listing. Resumable: a file with its .sha256 and the listed size is skipped.
Guard: before each file, if free space of <out> < PAUSE_GIB (10) — wait until > RESUME_GIB (15); each PAUSE / RESUME is appended to GUARD_FILE.
Failures -> <out>/log/miss.tsv (kind, symbol, day, reason); counters -> <out>/log/progress.json."""
import hashlib
import json
import os
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

BASE = "https://data.binance.vision/data/spot/daily"
L, OUT = sys.argv[1], sys.argv[2]
THREADS = int(sys.argv[3]) if len(sys.argv) > 3 else 16
PAUSE_GIB = float(os.environ.get("PAUSE_GIB", 10))   # owner 06.12 «30 лимит меняй на 10»
RESUME_GIB = float(os.environ.get("RESUME_GIB", 15))
GUARD = os.environ.get("GUARD_FILE", "/data/spot/guard.state")   # PAUSE / RESUME events for the notifier
os.makedirs(OUT + "/log", exist_ok=True)
lock = threading.Lock()
cnt = {"done": 0, "skipped": 0, "bytes": 0, "miss": 0, "total": 0, "paused": False, "pauses": 0, "paused_s": 0}
state = {"paused": False}


def free_gib():
    st = os.statvfs(OUT)
    return st.f_bavail * st.f_frsize / 2**30


def note(ev, f, day):
    with open(GUARD, "a") as g:
        g.write("%s %s free %.1f GiB day %s\n" % (time.strftime("%FT%TZ", time.gmtime()), ev, f, day))


def room(day):
    while True:
        f = free_gib()
        with lock:
            if state["paused"] and f > RESUME_GIB:
                state["paused"] = False
                note("RESUME", f, day)
                print(time.strftime("%FT%TZ", time.gmtime()), "RESUME free %.1f GiB" % f, flush=True)
            elif not state["paused"] and f < PAUSE_GIB:
                state["paused"] = True
                cnt["pauses"] += 1
                note("PAUSE", f, day)
                print(time.strftime("%FT%TZ", time.gmtime()), "PAUSE free %.1f GiB" % f, flush=True)
            cnt["paused"] = state["paused"]
            if not state["paused"]:
                return
            cnt["paused_s"] += 30
        time.sleep(30)


def get(url, tries=6):
    url = urllib.parse.quote(url, safe=":/")
    for a in range(tries):
        try:
            with urllib.request.urlopen(url, timeout=120) as r:
                return r.status, r.read()
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return 404, b""
            err = e.code
        except OSError as e:
            err = str(e)
        time.sleep(1 + 2 * a)
    return -1, str(err).encode()


def get_file(url, part, tries=6):
    url = urllib.parse.quote(url, safe=":/")
    for a in range(tries):
        try:
            h, n = hashlib.sha256(), 0
            with urllib.request.urlopen(url, timeout=120) as r, open(part, "wb") as f:
                while True:
                    b = r.read(1 << 20)
                    if not b:
                        break
                    h.update(b)
                    f.write(b)
                    n += len(b)
            return 200, n, h.hexdigest()
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return 404, 0, ""
            err = e.code
        except OSError as e:
            err = str(e)
        time.sleep(1 + 2 * a)
    return -1, 0, str(err)


def one(row):
    kind, sym, day, size, _etag = row
    if kind == "aggTrades":
        rel = f"aggTrades/{sym}/{sym}-aggTrades-{day}.zip"
        dst = f"{OUT}/aggtrades/{sym}/{sym}-aggTrades-{day}.zip"
    else:
        rel = f"klines/{sym}/1m/{sym}-1m-{day}.zip"
        dst = f"{OUT}/klines/{sym}/{sym}-1m-{day}.zip"
    try:
        if os.path.exists(dst + ".sha256") and os.path.getsize(dst) == int(size):
            with lock:
                cnt["skipped"] += 1
            return
        room(day)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        part = dst + ".part"
        c, n, got = get_file(f"{BASE}/{rel}", part)
        if c != 200:
            raise RuntimeError(f"http {c} {got}".strip())
        if n != int(size):
            raise RuntimeError(f"size {n} != listed {size}")
        c, ck = get(f"{BASE}/{rel}.CHECKSUM")
        want = ck.split()[0].decode() if c == 200 and ck else ""
        if want != got:
            raise RuntimeError(f"sha256 {got} != {want or 'no checksum'}")
        os.replace(part, dst)
        with open(dst + ".sha256", "w") as f:
            f.write(f"{got}  {os.path.basename(dst)}\n")
        with lock:
            cnt["done"] += 1
            cnt["bytes"] += n
    except Exception as e:  # noqa: BLE001
        if os.path.exists(dst + ".part"):
            os.remove(dst + ".part")
        with lock:
            cnt["miss"] += 1
            with open(OUT + "/log/miss.tsv", "a") as f:
                f.write(f"{kind}\t{sym}\t{day}\t{e}\n")


def progress():
    while True:
        with lock:
            cnt["ts"] = time.strftime("%FT%TZ", time.gmtime())
            json.dump(cnt, open(OUT + "/log/progress.json", "w"))
        time.sleep(15)


rows = [l.rstrip("\n").split("\t") for l in open(L + "/missing.tsv")]
cnt["total"] = len(rows)
threading.Thread(target=progress, daemon=True).start()
t0 = time.time()
with ThreadPoolExecutor(THREADS) as pool:
    list(pool.map(one, rows))
cnt["ts"] = time.strftime("%FT%TZ", time.gmtime())
cnt["sec"] = round(time.time() - t0)
json.dump(cnt, open(OUT + "/log/progress.json", "w"))
open(OUT + "/log/done", "w").write(json.dumps(cnt))
print("DONE", cnt, "sec", round(time.time() - t0))
