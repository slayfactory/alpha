#!/usr/bin/env python3
"""TK-894 step 1: fetch Binance futures/um daily metrics zips (5-min OI etc.) missing from /data/p42-metrics for the days each c5n trade needs.
  python3 tk894_fetch.py plan|run  <trades.csv> <out_dir>      (srv, stdlib; own systemd-run unit; 6 threads)
Needed per trade: UTC days [entry_day - 8 .. exit_day] (7-day mean + 24 h look-back + the trade itself). Existing /data/p42-metrics zips are reused, not downloaded.
"""
import csv, datetime as dt, os, sys, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor

EXIST = "/data/p42-metrics"
BASE = "https://data.binance.vision/data/futures/um/daily/metrics"
LAST = "2026-12-04"


def day(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date()


def need(path):
    out = {}
    for r in csv.DictReader(open(path, newline="")):
        a, b = day(int(r["entry_ms"])), day(int(r["exit_ms"]))
        s = out.setdefault(r["sym"], set())
        d = a - dt.timedelta(days=8)
        while d <= b:
            s.add(d.isoformat())
            d += dt.timedelta(days=1)
    return out


def plan(path, outdir):
    todo = []
    have = 0
    for sym, days in need(path).items():
        for d in sorted(days):
            if d > LAST:
                continue
            fn = f"{sym}-metrics-{d}.zip"
            if os.path.exists(f"{EXIST}/{sym}/{fn}") or os.path.exists(f"{outdir}/{sym}/{fn}"):
                have += 1
            else:
                todo.append((sym, d, fn))
    return todo, have


def get(t, outdir):
    sym, d, fn = t
    os.makedirs(f"{outdir}/{sym}", exist_ok=True)
    url = f"{BASE}/{urllib.parse.quote(sym)}/{urllib.parse.quote(fn)}"
    for k in range(3):
        try:
            data = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "tk894"}), timeout=30).read()
            open(f"{outdir}/{sym}/{fn}.part", "wb").write(data)
            os.replace(f"{outdir}/{sym}/{fn}.part", f"{outdir}/{sym}/{fn}")
            return (t, "ok")
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return (t, "404")
        except Exception:
            pass
    return (t, "fail")


if __name__ == "__main__":
    mode, path, outdir = sys.argv[1:4]
    todo, have = plan(path, outdir)
    print(f"have {have}, to fetch {len(todo)}", flush=True)
    if mode == "run":
        res = {"ok": 0, "404": [], "fail": []}
        with ThreadPoolExecutor(6) as ex:
            for t, st in ex.map(lambda t: get(t, outdir), todo):
                if st == "ok":
                    res["ok"] += 1
                else:
                    res[st].append(t)
        print("ok", res["ok"], "404", len(res["404"]), "fail", len(res["fail"]))
        with open(f"{outdir}/missing.txt", "w") as f:
            for st in ("404", "fail"):
                for sym, d, fn in res[st]:
                    f.write(f"{st} {sym} {d}\n")
